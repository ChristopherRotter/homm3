//! The meeting's exchange screen on the adventure map (E24 M6 T4b1 to T4b3b,
//! `docs/epics/E24-design-m6.md` §6.16 to §6.19): the window `swap_manager_open` 0x5AE750 builds
//! (`swap_screen_create` 0x5AAA80: the whole screen, 800 × 600, no shadow) and fills (the open
//! itself, `swap_selection_reset` 0x5AE5B0, `swap_screen_refresh` 0x5B0EF0 with
//! `swap_worn_refresh` 0x5AEF00, and `swap_backpack_refresh` 0x5AF150) as a meeting of two of the
//! viewer's heroes, or since T4b3b of the viewer's hero with an ally's, opens (GAM-DEC-003,
//! GAM-TEM-003), the visitor on the left. [`of`] is what it shows of the two heroes in the
//! engine's view ([`Meeting`]: each hero as its hero screen shows it, [`crate::hero::of`], an
//! ally's [`crate::hero::met`]), [`layout`] its items in the executable's order with what the
//! open gives them, [`Open`] its status line ([`hint`]).
//!
//! The original's rules:
//! - **The window**: its background (`trade2.pcx`, before SoD `trade.pcx`) in the viewing
//!   player's colours; with the visited hero not the viewer's (an ally's, GAM-TEM-003) the right
//!   arrow `trarrowr.pcx` over the middle (`swap_screen_create`'s branch for a local game), which
//!   takes the colours instead: the background then in its own (T4b3b, [`layout`]; in play the
//!   player's too, MCL-Q215 (b)).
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
//! - **The moves** (E24 M6 T4b2b, design §6.18; [`Open::press`], [`Open::release`]): an army
//!   slot's left press selects a stack of the viewer's hero (`swap_army_click` 0x5AF2B0: its frame
//!   `TradeSel.pcx` drawn over the window, both Splits enabled); a second press views the selected
//!   stack (its creature dialog, modal, Dismiss offered while its army holds another), splits it
//!   in the split mode or with Shift onto an empty slot or its own creature (the split dialog, both
//!   flags set) or moves it (`swap_army_move` 0x5B0DA0: never a hero's last stack into the other
//!   army's empty slot nor merged away), then resets the selection. A worn position's or a
//!   backpack place's left press picks its artifact up onto the cursor (the Catapult's and the
//!   Spell Book's positions refused, GENRLTXT 22), drops the held one on either hero (a worn
//!   position that takes it, the swap through the cursor, SoD's combination question; a backpack
//!   at the place, its refusal's box). The buttons' clicks (`swap_button_click` 0x5B10D0): Split
//!   the split mode, the arrows their backpack rotated, OK the close (the held artifact given to
//!   the visitor, `swap_manager_close` 0x5AED20). Each left press ends with the window refreshed
//!   and drawn whole, which draws the chat's edit 300 (the last item, the line's picture) over
//!   the status line until a hover draws it again (observed).
//! - **An ally's hero** (E24 M6 T4b3b, design §6.19): the owner tests above take the viewing
//!   player's heroes alone ([`Meeting::own`]), so the ally's hero takes gifts and gives nothing: its
//!   stacks are not selected, a stack of the visitor's goes into its empty slot or merges onto its
//!   own creature (MCL-Q212: `swap_army_move` merges before any owner test) but swaps with no
//!   other, no split dialog opens onto it, its artifacts are not picked up nor swapped (one held
//!   stays held), a held one goes onto its empty worn position or into its backpack, its
//!   portrait opens nothing, its backpack's right press shows nothing; its stacks' creature
//!   dialogs and its worn artifacts' boxes show as an own hero's. *Deviation* (MCL-Q213): its
//!   combinations ask nothing (a right press its plain box, a gift completing its set no
//!   question).
//!
//! - **The artifacts' moves** are the host's to switch on ([`Open::with_artifact_moves`]: its
//!   reads of the engine without the held artifact; E24 M6 T4b4, `h3-map-view meeting` and play's
//!   session); without them the pick-ups and the arrows take nothing.
//!
//! - **A network game's trade** (E24 M6 T9, design §6.61; GAM-TEM-005): two humans' heroes met,
//!   open on both machines, the visitor on the left on both ([`Meeting::trade`]). The arrow over
//!   the middle shows who acts (`swap_trade_show` 0x5AE430: `trarrowr.pcx` the visitor's player,
//!   `trarrowl.pcx` the visited's), its button 302 passes the action to the other. The player that
//!   acts moves its own hero's things and gives them, either side by one rule (MCL-Q256 (b)); the
//!   other looks, turns either backpack in its window and leaves by OK. What the other player
//!   changed is laid out at once ([`Open::synced`]). An artifact held as the action is passed goes
//!   back where it was (the user, with MCL-Q257).
//!
//! - **The chat**, every game's (E24 M6 T9, design §6.61): Tab opens the edit 300 over the status
//!   line ([`Open::chat`]; the map's edit's keys, `chat_edit_key` 0x4021F0, its line sent by
//!   `swap_chat_send` 0x5AE370, `chat_send` alone: no single game's codes), and while it is open the
//!   hover writes nothing. The screen chat's lines show in the text 301 between the armies, bottom
//!   up, from the first change of the chat after the opening on ([`Open::said`]), each change
//!   redrawing the window whole (0x5B06E1: no frames, the message buffer the refresh's number).
//!
//! - **The Quest Log** (E24 L9) of the viewer's hero opens the viewer's quest log over the screen
//!   (`h3_ui::quest_log`); an ally's hero's nothing.
//!
//! *Not built:* a campaign's refusal of the Grail (`swap_worn_click` 0x5AF7F0).
//! *Deviation* (MCL-Q214 (a), the user): a hot seat's team-mate's hero gifts-only as every ally's.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    ArmyCommand, ArtifactAt, ArtifactPlace, Decision, GameCommand, GameObservation, HeldStep,
    Manage,
};
use h3_render::Bugs;
use h3_ui::chat::{ChatEdit, ChatKey, Sent};
use h3_ui::edit::{Edit, RETURN, Scan};
use h3_ui::message::{self, MessageBox, Outcome, Style};
use h3_ui::stats::Memory;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};
use serde::Deserialize;

use crate::creature::{self, At, HERO_SCREEN, Sources};
use crate::hero::{
    self, ArmyClick, Asked, BOOK_AT, CATAPULT_AT, Child, Done, Held, HeroLayout, Kit, Lift, PLACES,
    POSITIONS, Portraits, SKILL_PLACES, Screen, Told, army_click, asked_after, assembly, described,
    framed, helped, moves, refused, rotation,
};
use crate::split::{self, Shared};

/// The catalogue's keys the screen shows beside the hero screen's ([`hero::KEYS`]) and the status
/// window's thousands (`map.status.thousands`).
pub const KEYS: [&str; 3] = [TITLE, HINT_ARMY, BOX_UNTRADED];

/// "%s, Level %d %s" (GENRLTXT 139): the name, the level and the class.
const TITLE: &str = "map.meeting.title";
/// "View %s Info" (HEROSCRN 1) with an army slot's creature's plural.
const HINT_ARMY: &str = "map.meeting.hint.army";
/// "This item can't be traded." (GENRLTXT 22): the Spell Book's right press (`swap_worn_click`
/// 0x5AF5FF, at the boxes' top).
const BOX_UNTRADED: &str = "map.meeting.box.untraded";
/// The Spell Book's number.
const BOOK: u32 = 0;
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
/// The chat's edit over the status line, 127 characters with the terminator (0x5AAC4C).
pub const EDIT: u16 = 300;
/// The chat's lines between the armies (0x5AABEF).
pub const TEXT: u16 = 301;
/// The chat's lines' most wrapped lines (0x5B06E4).
pub const TEXT_LINES: i64 = 20;
/// Where the chat's lines lie, and how large their text and the edit are.
const TEXT_AT: [i32; 2] = [325, 250];
/// The text's size.
pub const TEXT_SIZE: [i32; 2] = [148, 306];
/// The edit's size.
pub const EDIT_SIZE: [i32; 2] = [724, 18];
/// The edit's room with the terminator.
const EDIT_ROOM: usize = 127;
/// A trade's button, which passes the action (`trrecb.def`).
pub const PASS: u16 = 302;
/// OK (Enter).
pub const OK: u16 = 0x7800;
/// The selection's frame's picture in what the layout gives ([`layout`]'s `pictures`): no item
/// (`TradeSel.pcx`, the manager's +0x3C, which `swap_army_frames` 0x5AEDC0 draws over the
/// window, E24 M6 T4b2b).
pub const SELECTION: u16 = 124;

/// The army's slots.
const SLOTS: usize = 7;
/// Where the selection's frames lie (`swap_army_frames` 0x5AEDC0: the visitor's first slot's at
/// (65, 129), each 36 further, the visited's 418 right), 36 × 36.
const FRAME_AT: [i32; 2] = [65, 129];
/// The frames' size.
const FRAME_SIZE: i32 = 36;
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
    /// The arrow over the middle at a meeting with an ally's hero (`trarrowr.pcx`, 67 × 271): in a
    /// trade while the visitor's player acts.
    pub arrow: String,
    /// The arrow in a trade while the visited hero's player acts (`trarrowl.pcx`, as large).
    pub arrow_back: String,
    /// A trade's button (`trrecb.def`, 98 × 48).
    pub pass: String,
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
    /// The army's selection's frame (`TradeSel.pcx`, E24 M6 T4b2b: drawn over the window by
    /// `swap_army_frames` 0x5AEDC0, no item).
    pub selection: String,
}

/// What the screen shows of a meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    /// The visitor (left), then the visited hero (right), each as its hero screen shows it.
    pub heroes: [Screen; 2],
    /// The side of the hero that is not the viewer's, an ally's: the visited hero's, or the
    /// visitor's in a trade the viewer is visited in; none between two of the viewer's.
    pub ally: Option<usize>,
    /// Each hero's whole backpack in the engine's order, each artifact with a Spell Scroll's spell,
    /// where the arrows turn it in the window alone (E24 M6 T8, design §6.54, [`Open::release`]):
    /// an ally's, in a trade the viewer's too (while the other acts); else empty.
    pub bags: [Vec<(u32, Option<u16>)>; 2],
    /// Who acts in a trade; none in any other meeting.
    pub trade: Option<Trade>,
}

/// Who acts in a network game's trade (GAM-TEM-005; the manager's +0x5D, `swap_trade_show`
/// 0x5AE430).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade {
    /// The visited hero's player, else the visitor's: which arrow shows.
    pub visited: bool,
    /// The viewer: its button is enabled, its hero's things move.
    pub acts: bool,
}

impl Meeting {
    /// Whether the viewer moves the things of the hero on `side`: its own hero's, in a trade while
    /// it acts (the owner tests of the selection, the split, the moves onto a stack, the pick-ups
    /// and swaps, a portrait's and a backpack's press: `swap_army_click` 0x5AF2B0,
    /// `swap_army_move` 0x5B0DA0, `swap_worn_click` 0x5AF590, `swap_backpack_click` 0x5AF990, each
    /// with +0x5D before it).
    #[must_use]
    pub fn own(&self, side: usize) -> bool {
        self.ally != Some(side) && self.trade.is_none_or(|trade| trade.acts)
    }
}

/// What the screen shows of the meeting the viewer of `view` is in: its decision's two heroes, or
/// its trade's (E24 M6 T9: the visited hero's player has no decision); each hero as its hero
/// screen does ([`hero::of`] with `layout` and `portraits`), since T4b3b an ally's as the view
/// gives it while the meeting is open ([`hero::met`]: GAM-TEM-003). None without a meeting, or for
/// a hero neither shows.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    (layout, portraits): (&HeroLayout, Portraits<'_>),
) -> Option<Meeting> {
    let viewer = view.adventure.viewer;
    let trade = view.trade.as_ref();
    let heroes = match (trade, &view.decision) {
        (Some(trade), _) => trade.heroes,
        (None, Some(Decision::Meeting { heroes })) => *heroes,
        _ => return None,
    };
    let screen = |hero: u16| {
        hero::of(sources, view, hero, (layout, portraits, false))
            .or_else(|| hero::met(sources, view, hero, (layout, portraits)))
    };
    let heroes = [screen(heroes[0])?, screen(heroes[1])?];
    let ally = heroes.iter().position(|hero| hero.owner != viewer);
    let bags = [0, 1].map(|side| {
        let turns = ally == Some(side) || trade.is_some();
        let hero = view.heroes.iter().find(|h| h.id == heroes[side].hero);
        (hero.filter(|_| turns))
            .and_then(|h| h.details.as_ref())
            .map(|d| {
                (d.backpack.iter())
                    .map(|a| {
                        let spell = hero::scroll(sources.rules.core(), Some(*a));
                        (u32::from(a.artifact), spell)
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    Some(Meeting {
        heroes,
        ally,
        bags,
        trade: trade.map(|trade| Trade {
            visited: trade.visited,
            acts: trade.players[usize::from(trade.visited)] == viewer,
        }),
    })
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
/// fills it, its background in the colours of `player` (the viewing player's; with an ally's hero
/// the original's keeps its own, the arrow taking them: T4b3b; `bugs` fixed, play's, the player's
/// there too: MCL-Q215 (b)); `sod` the map's: before SoD the other background and no fifth misc
/// position (ids 45, 64, 168, 187).
#[must_use]
pub fn layout(
    layout: &MeetingLayout,
    meeting: &Meeting,
    (player, sod, bugs): (u8, bool, Bugs),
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
    // In a trade the original lays both arrows out, one of them hidden.
    let arrow = match meeting.trade {
        Some(Trade { visited: true, .. }) => Some(&layout.arrow_back),
        Some(_) => Some(&layout.arrow),
        None => meeting.ally.map(|_| &layout.arrow),
    };
    items.extend(arrow.map(|arrow| picture(BACKGROUND, arrow, [366, 250], [67, 271])));
    items.push(label(TEXT, TEXT_AT, TEXT_SIZE, (&layout.font, 13, 8)));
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
    items.push(label(EDIT, [4, 578], EDIT_SIZE, (&layout.font, 4, 0)));
    if meeting.trade.is_some() {
        items.push(button(PASS, &layout.pass, [351, 189], [98, 48]));
    }
    MessageBox {
        dialog: Dialog {
            place: PLACE,
            shadow: None,
            items,
        },
        shown: shown(layout, meeting, (player, positions, bugs), texts),
    }
}

/// What the open gives the items of `meeting` (`swap_manager_open` 0x5AE750,
/// `swap_selection_reset` 0x5AE5B0, `swap_screen_refresh` 0x5B0EF0, `swap_worn_refresh`
/// 0x5AEF00, `swap_backpack_refresh` 0x5AF150) on a screen of `positions` worn positions, the
/// background's colours in the profile `bugs` ([`layout`]).
fn shown(
    layout: &MeetingLayout,
    meeting: &Meeting,
    (player, positions, bugs): (u8, usize, Bugs),
    texts: &Catalogue,
) -> Shown {
    let hidden = State {
        hidden: true,
        ..State::default()
    };
    let i = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    let number = |n: i64| texts.text(NUMBER, &Args::new().number("number", n));
    let mut shown = Shown::default();
    // The viewing player's colours (0x200/0xD to id 0, `swap_manager_open` 0x5AE7E9) go to the
    // items newest first until one takes them (`dialog_send_to_items` 0x5FEDE0; a picture of the
    // id takes them and answers 1, `dialog_picture_message` 0x4505B6): with an ally's hero the
    // arrow (id 0 too, added after the background) takes them, and having no player colours
    // shows none; the background keeps trade2.pcx's own (blue: observed, `ally`; T4b3b). Play's
    // takes the player's there too (MCL-Q215 (b), the user, 2026-12-22).
    if meeting.ally.is_none() || bugs == Bugs::Fixed {
        shown.players.insert(BACKGROUND, player);
    }
    shown.pictures.insert(SELECTION, layout.selection.clone());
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
        // The positions that take a held artifact lit (`swap_worn_refresh` 0x5AEF00, T4b2b).
        hero::worn_shown(
            &mut shown,
            screen,
            (on(WORN, side, 19), on(UNDER, side, 19)),
            positions,
        );
    }
    if let Some(trade) = meeting.trade {
        shown.states.entry(PASS).or_default().disabled = !trade.acts;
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

/// Whether a right press's box on item `id` is formatted in the executable's message buffer (the
/// specialty's, the experience's and the spell points' pictures', a secondary skill's, luck's:
/// `swap_manager_proc` 0x5B0057 to 0x5B04E3, `hero_luck_box` 0x4F357F; the other boxes take their
/// texts elsewhere).
fn buffered(id: u16) -> bool {
    [SPECIALTY, LUCK, EXPERIENCE_ICON, MANA_ICON]
        .into_iter()
        .any(|first| sided(id, first, 1).is_some())
        || sided(id, SKILLS, 8).is_some()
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

/// What a press on the screen shows over it ([`pressed`], design §6.17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pressed {
    /// A box.
    Told(Told),
    /// The stack at this slot of this side's army in its creature dialog, held at the hero
    /// screen's place (`creature_dialog` 0x4C6C50 from 0x5AF2F0 at (119, 20): no Dismiss).
    Creature(usize, u8),
    /// This side's hero's screen (`hero_screen_show` 0x4E1800 from 0x5B00DB, Dismiss disabled).
    Hero(usize),
}

/// What a press of the right button (`right`) or the left on item `id` of `meeting` shows over
/// the screen (`swap_manager_proc` 0x5AFDF0's presses, the left button's 0x200/12 and the right
/// button's 0x200/14 alike, design §6.17), none for an item without one (the Quest Log's, the
/// arrows' and OK's right presses among them) or whose left press moves (T4b2b's):
/// - a portrait, either button: its hero's screen when the hero is the viewer's (0x5B00BE);
/// - either button, its side's hero's box as the hero screen shows it ([`hero::told`]): a primary
///   skill's number (each side's own), its shared picture (the visited hero's: 0x5B05BC), the
///   specialty, the experience's and the spell points' pictures, morale, luck, a secondary
///   skill's place below the hero's count;
/// - the right button alone: an army slot's or count's stack its creature dialog held
///   ([`Pressed::Creature`], an ally's too: no owner test); a worn artifact its box
///   ([`hero::pressed`]: in SoD a combination's question; an ally's hero's its plain box,
///   MCL-Q213), the Spell Book's "This item can't be traded." (GENRLTXT 22) at the boxes' top
///   instead; a backpack artifact of a hero of the viewer's its box (`swap_backpack_click`'s
///   owner test, 0x5AFA65); Split its text (HEROSCRN 32, enabled or not).
#[must_use]
pub fn pressed(meeting: &Meeting, id: u16, right: bool, texts: &Catalogue) -> Option<Pressed> {
    let own = |side: usize| meeting.own(side);
    let told =
        |side: usize, item: u16| hero::told(&meeting.heroes[side], item, texts).map(Pressed::Told);
    // The right button's boxes of the hero screen's items.
    let held =
        |side: usize, item: u16| match hero::pressed(&meeting.heroes[side], item, true, texts) {
            Some(hero::Pressed::Told(told)) if right => Some(Pressed::Told(told)),
            _ => None,
        };
    // Item numbers inside one side's group (at most 19).
    let index = |k: usize| u16::try_from(k).unwrap_or(u16::MAX);
    if let Some((side, _)) = sided(id, PORTRAIT, 1) {
        return own(side).then_some(Pressed::Hero(side));
    }
    if let Some((side, k)) = sided(id, PRIMARY, 5).filter(|&(_, k)| k < 4) {
        return told(side, hero::PRIMARY_ICONS + index(k));
    }
    if let Some(k @ 0..4) = id.checked_sub(PRIMARY_ICONS) {
        return told(1, hero::PRIMARY_ICONS + k);
    }
    if let Some((side, s)) = sided(id, ARMY, 7).or_else(|| sided(id, COUNTS, 7)) {
        let stack = meeting.heroes[side].army.get(s).copied().flatten();
        let slot = u8::try_from(s).unwrap_or(u8::MAX);
        return (right && stack.is_some()).then_some(Pressed::Creature(side, slot));
    }
    if let Some((side, p)) = sided(id, WORN, 19) {
        let screen = &meeting.heroes[side];
        let artifact = screen.artifacts.get(p).copied().flatten()?;
        if right && artifact == BOOK {
            return Some(Pressed::Told(Told {
                top: Some(hero::BOX_TOP),
                ..Told::plain(texts.text(BOX_UNTRADED, &Args::new()))
            }));
        }
        if !own(side) {
            // MCL-Q213 (the user's, 2026-12-10; a deliberate deviation): an ally's hero's
            // combination, or a part of a set it wears whole, asks nothing (the original's
            // question, `swap_worn_click` 0x5AF590's right press with no owner test, its yes
            // 0x5AF636, asks what the engine refuses on an ally's hero): its plain box.
            let spell = screen.scrolls.get(p).copied().flatten();
            return right.then(|| Pressed::Told(hero::artifact_box(texts, artifact, spell)));
        }
        return held(side, hero::WORN + index(p));
    }
    if let Some((side, k)) = sided(id, BACKPACK, 5) {
        return own(side).then(|| held(side, hero::BACKPACK + index(k)))?;
    }
    if let Some((side, k)) = sided(id, SKILLS, 8) {
        return told(side, hero::SKILLS + index(k));
    }
    let single = |first: u16| sided(id, first, 1).map(|(side, _)| side);
    if let Some(side) = single(SPLIT) {
        return held(side, hero::SPLIT);
    }
    [
        (SPECIALTY, hero::SPECIALTY),
        (MORALE, hero::MORALE),
        (LUCK, hero::LUCK),
        (EXPERIENCE_ICON, hero::EXPERIENCE_ICON),
        (MANA_ICON, hero::MANA_ICON),
    ]
    .into_iter()
    .find_map(|(first, item)| single(first).map(|side| (side, item)))
    .and_then(|(side, item)| told(side, item))
}

/// What the host opens over the screen for a press ([`Open::press`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A box of this style: a left press's OK box, a right press's held one (`Style::Popup`), a
    /// question (`Style::OkCancel`, modal by either button).
    Told(Told, Style),
    /// The creature dialog of this side's stack at this slot, held ([`Pressed::Creature`]).
    Creature(usize, u8),
    /// The selected stack's creature dialog run modally (T4b2b: `swap_army_click` 0x5AF459, the
    /// selected slot pressed again), its Dismiss offered while that army holds another stack.
    View {
        /// The side.
        side: usize,
        /// The slot.
        slot: u8,
        /// Its Dismiss offered.
        dismiss: bool,
    },
    /// The split dialog of the selected stack and the slot pressed, both flags set (T4b2b:
    /// `split_dialog` 0x449E90 from 0x5AF57A).
    Split(Shared),
    /// The viewer's quest log (its own hero's Quest Log's click, 0x5B1170; E24 L9).
    Quests,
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
    /// The creature dialog's description under a right press (its text and picture; E24 M6 T6h,
    /// design §6.49): the host lays it out as a popup (style 4) and gives it back
    /// ([`Open::describe`]).
    Described(String, Option<message::Picture>),
    /// This side's hero's screen: the host shows it over the meeting (Dismiss disabled), then
    /// gives the meeting the engine's view again at its close ([`Open::refresh`]).
    Hero(usize),
    /// The engine's command the host sends (T4b2b: a stack's move, split or dismissal; an
    /// artifact's move, a combination's assembly or disassembly), then gives the screen the
    /// engine's view again ([`Open::update`]) whether the engine took it or not.
    Command(GameCommand),
    /// The engine's commands the host sends in order (a drop's move and the assembly its
    /// question's yes asked), then gives the screen the engine's view once.
    Commands(Vec<GameCommand>),
    /// The artifact held on the cursor changed without a command (one picked up, or put back
    /// where it was): the host lays the screen out again, its heroes without the one held now
    /// ([`Open::held`]), and gives it ([`Open::update`]).
    Refresh,
    /// OK: the host gives the artifact held, if any, to the visitor (`swap_manager_close`
    /// 0x5AED20: `hero_give_artifact`; in a trade it stays where it was) and closes the screen.
    Close,
}

/// The child of `opening` over `open` laid out from `view` with `kit`: a box (modal, or held for
/// a right press's popup), the creature dialog held or modal at [`HERO_SCREEN`]
/// (`creature_dialog`'s (119, 20) from 0x5AF2E3 and 0x5AF44E: Dismiss offered by the modal one's
/// flag) in its hero's owner's colours, the split dialog at its own place; none when it does not
/// lay out.
#[must_use]
pub fn child(
    open: &mut Open,
    kit: &Kit<'_>,
    view: &GameObservation,
    opening: Opening,
) -> Option<Child> {
    let (side, slot, held, dismiss) = match opening {
        Opening::Told(told, style) => {
            let laid = (kit.told)(&told, style)?;
            return Some(if style == Style::Popup {
                Child::Held(laid)
            } else {
                Child::Told(helped(laid, kit.sources.catalogue, told.picture))
            });
        }
        Opening::Split(shared) => {
            return split::open(
                kit.sources,
                view,
                shared,
                (kit.split, kit.player, open.memory.bugs()),
            )
            .map(|split| Child::Split(Box::new(split)));
        }
        Opening::Quests => return Some(kit.log(view, open.memory.bugs())),
        Opening::Creature(side, slot) => (side, slot, true, false),
        Opening::View {
            side,
            slot,
            dismiss,
        } => (side, slot, false, dismiss),
    };
    let screen = open.meeting.heroes.get(side)?;
    // In its hero's owner's colours (`creature_dialog_create` 0x5F3CE6 to 0x5F3D0C: the hero's
    // +0x22, the viewing player's without one): an ally's stack's in the ally's (observed,
    // `ally-rpress-army`; T4b3b).
    let (hero, colours) = (screen.hero, screen.owner);
    // A specialist's own stack's Upgrade (E24 M6, design-m6 §6.71: 0x5AF427 passes the hero of the
    // stack's side); none for a trade's visited hero's player, as its Dismiss.
    let offers = (dismiss, open.meeting.ally != Some(0));
    let dialog = creature::open_away(
        kit.sources,
        view,
        ((hero, slot).into(), !held, offers),
        (kit.stats, HERO_SCREEN, colours, kit.sizes),
        (kit.question.clone(), kit.upgrade),
        &mut open.memory,
    )?;
    Some(if held {
        Child::Held(dialog.modal.open.message)
    } else {
        Child::Creature(Box::new(dialog))
    })
}

/// Whether item `id` keeps in the original what it showed at the return from a portrait's hero
/// screen opened by the `right` button or the left (design §6.17, MCL-Q207): the backpacks' places
/// and arrows always (`swap_backpack_refresh` 0x5AF150 is not called); after a right press the primary
/// skills' numbers, the armies' pictures and counts, the worn positions and their layers too
/// (the procedure ends without `swap_screen_refresh`).
fn kept(id: u16, right: bool) -> bool {
    let refreshed = sided(id, PRIMARY, 5).is_some()
        || sided(id, ARMY, 7).is_some()
        || sided(id, COUNTS, 7).is_some()
        || sided(id, WORN, 19).is_some()
        || sided(id, UNDER, 19).is_some();
    (BACKPACK..SPLIT).contains(&id) || (right && refreshed)
}

/// Item `id` given in `shown` what it showed in `old`: its text, DEF, picture, frame and state
/// (none where it had none).
fn keep(old: &Shown, shown: &mut Shown, id: u16) {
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
}

/// What the end of a left press does once what it opened closes or its command is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// Nothing waits.
    Nothing,
    /// A left press's end (`swap_manager_proc` 0x5B060C): the selection reset where the press
    /// asked it, the screen refreshed (its last number in the message buffer), redrawn whole and
    /// the selection's frames drawn over it.
    Press,
    /// A right press's question's yes (`swap_worn_click` 0x5AF689): refreshed and redrawn whole,
    /// no frames.
    Redraw,
}

/// The meeting's screen open: its window, what it shows, the item at the last mouse move, the
/// executable's message buffer (the hover's last text), what shows over it (a press's box or
/// creature dialog, T4b2a; the modal creature dialog and the split dialog, T4b2b) and the creature
/// dialogs' memory; since T4b2b the army's selection and split mode, the frames drawn, the
/// artifact held on the cursor, a question's yes and the player's combinations asked.
#[derive(Debug, Clone)]
pub struct Open {
    /// The laid-out screen ([`layout`]) and its buttons' input.
    pub window: message::Open,
    /// What it shows ([`of`]).
    pub meeting: Meeting,
    last: Option<Option<u16>>,
    /// The message buffer; none: the refresh's last number ([`opening_buffer`]).
    buffer: Option<String>,
    child: Option<Child>,
    memory: Memory,
    selected: Option<(usize, u8)>,
    split: bool,
    frames: Vec<(usize, usize)>,
    held: Option<(usize, Held)>,
    /// What was done with the artifacts held since the first was taken up, while the last has no
    /// place ([`Self::steps`]).
    steps: Vec<HeldStep>,
    asked: Asked,
    combinations: BTreeSet<u32>,
    artifacts: bool,
    end: End,
    reset: bool,
    covered: bool,
    /// The first artifact shown of each backpack ([`Meeting::bags`]' index: its arrows' turns in the
    /// window alone).
    turned: [usize; 2],
    /// The place of the ally's [`Meeting::bags`] a gift sent goes to, until the view after it.
    gift: Option<usize>,
    /// The chat's edit.
    chat: ChatEdit,
    /// The chat's lines as the text shows them.
    said: String,
}

impl Open {
    /// The screen `window` showing `meeting`, no mouse move yet, the message buffer the refresh's
    /// last number ([`opening_buffer`]), nothing selected, nothing held; the creature dialogs it
    /// opens remembering in `memory`.
    #[must_use]
    pub fn new(window: MessageBox, meeting: Meeting, memory: Memory) -> Self {
        let original = memory.bugs() == Bugs::Original;
        Self {
            window: message::Open::new(window),
            meeting,
            last: None,
            buffer: None,
            child: None,
            memory,
            selected: None,
            split: false,
            frames: Vec::new(),
            held: None,
            steps: Vec::new(),
            asked: Asked::Nothing,
            combinations: BTreeSet::new(),
            artifacts: false,
            end: End::Nothing,
            reset: false,
            covered: original,
            turned: [0, 0],
            gift: None,
            chat: ChatEdit::new(EDIT_ROOM).emptied(),
            said: String::new(),
        }
    }

    /// The chat's line being typed; none while its edit is closed.
    #[must_use]
    pub fn chatting(&self) -> Option<&str> {
        self.chat.open().map(Edit::text)
    }

    /// A key of the chat's (`chat_edit_key` 0x4021F0; Tab's with nothing over the screen): the line
    /// it sent, if any. Closed, the edit draws empty over the status line until a hover writes it
    /// (`chat_edit_close` 0x402280).
    pub fn chat(&mut self, key: ChatKey) -> Option<Sent> {
        let sent = self.chat.key(key);
        self.covered = true;
        sent
    }

    /// The chat's lines changed: `text` between the armies, the screen refreshed and redrawn whole
    /// (0x5B06E1 to 0x5B0725: the selection's frames gone, the message buffer the refresh's number,
    /// the status line covered).
    pub fn said(&mut self, text: String) {
        self.said = text;
        self.window
            .message
            .shown
            .texts
            .insert(TEXT, self.said.clone());
        self.buffer = None;
        self.frames.clear();
        self.covered = true;
    }

    /// The window laid out again as `window`, its status line and its chat's lines kept.
    fn laid(&mut self, window: MessageBox) {
        let status = String::from(self.status());
        self.window = message::Open::new(window);
        let texts = &mut self.window.message.shown.texts;
        texts.insert(STATUS, status);
        texts.insert(TEXT, self.said.clone());
    }

    /// The screen of a player whose questions after a drop were asked of these combinations, or
    /// who equipped them (the hero screen's memory, design §6.13: the host's per session).
    #[must_use]
    pub fn with_combinations(mut self, combinations: BTreeSet<u32>) -> Self {
        self.combinations = combinations;
        self
    }

    /// The combinations the player was asked of after a drop or equipped, these included: the
    /// host keeps them.
    #[must_use]
    pub const fn combinations(&self) -> &BTreeSet<u32> {
        &self.combinations
    }

    /// The screen with the artifacts' moves (T4b2b: a worn or carried artifact picked up onto the
    /// cursor, dropped on either hero, the backpacks' arrows): its host reads the engine for both
    /// heroes without the held artifact ([`Answer::Refresh`]) and gives it to the visitor at the
    /// close (`h3-map-view meeting`'s own engine; play's session where it reads them, E24 M6
    /// T4b4). Without them (a session that reads none) those presses
    /// and clicks take nothing but the Catapult's and the Spell Book's box (the hero screen's
    /// `hero::Open::with_artifact_moves`); the combinations' questions of a right press stay.
    #[must_use]
    pub const fn with_artifact_moves(mut self) -> Self {
        self.artifacts = true;
        self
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

    /// What shows over the screen, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows over the screen, to change what it draws (a recording's creature's frame).
    pub const fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// `h3_ui::press`): the screen's own (its OK, each side's quests, Split and backpack arrows;
    /// none for a disabled one),
    /// then what shows over it (`hero::Child::sounds`), taken. Its host takes them after each
    /// input: a window over it goes at its button's release.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.window.sounds();
        sounds.extend(self.child.iter_mut().flat_map(Child::sounds));
        sounds
    }

    /// The selected stack (its side and slot) and the split mode (`swap_split_mode` 0x6A3D08).
    #[must_use]
    pub const fn selection(&self) -> (Option<(usize, u8)>, bool) {
        (self.selected, self.split)
    }

    /// The artifact held on the cursor and the side of the hero it is off (`held_artifact`
    /// 0x698A88; in the engine still at its place there): the host lays the screen out with both
    /// heroes as the original shows them ([`Answer::Refresh`]).
    #[must_use]
    pub fn held(&self) -> Option<(usize, &Held)> {
        self.held.as_ref().map(|(side, held)| (*side, held))
    }

    /// What was done since the held artifact's place was left, in order (HER-ART-009; design §6.68):
    /// drops whose artifact had no other place than the hand, as the original always has it there,
    /// and combinations built at one. The engine still has every artifact where it was: its read
    /// takes these beside [`Self::held`], whose place is the first one's, and the host shows both
    /// heroes so. Empty while a drop is a move of its own.
    #[must_use]
    pub fn steps(&self) -> &[HeldStep] {
        &self.steps
    }

    /// The cursor's `artifact.def` frame while an artifact is held and nothing shows over the
    /// screen (`mouse_set_cursor` with type 4, 0x5AF972; a box's loop draws the default cursor),
    /// else none.
    #[must_use]
    pub fn cursor(&self) -> Option<u32> {
        self.held
            .filter(|_| self.child.is_none())
            .map(|(_, held)| held.artifact)
    }

    /// The drop's moves a question waits for (the original's hero wears the artifact while it
    /// shows), none while no drop's question shows, and none while another artifact is in hand (the
    /// host reads both heroes after [`Self::steps`] then).
    #[must_use]
    pub fn pending(&self) -> Vec<GameCommand> {
        match self.asked {
            Asked::InHand { from, .. } if self.held.is_none() => {
                let steps = self.steps.clone();
                Vec::from([GameCommand::Manage {
                    manage: Manage::Held { from, steps },
                }])
            }
            asked => asked.pending(),
        }
    }

    /// Whether the viewer moves the things of the hero on `side` ([`Meeting::own`]). An ally's hero
    /// (T4b3b) takes gifts alone. *Deviation* (MCL-Q214 (a), the user): in a hot seat the original's
    /// test takes the viewer's team, so a team-mate's artifacts could be taken; every ally's hero
    /// is gifts-only here (GAM-TEM-003).
    fn own(&self, side: usize) -> bool {
        self.meeting.own(side)
    }

    /// The mouse moved to `point`: over what shows over the screen, its own (a held one takes
    /// nothing); else a button the mouse holds follows it; else over another item than at the last
    /// move, the status line takes that item's text ([`hint`]; the buffer takes it too, items 122
    /// and 123 drawn again: an artifact held changes nothing). Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        if let Some(child) = &mut self.child {
            return child.moved(point, &mut self.memory);
        }
        if self.window.holds_mouse() {
            return self.window.moved(point) != Outcome::Nothing;
        }
        let now = self.item_at(point);
        if self.last == Some(now) {
            return false;
        }
        self.last = Some(now);
        // Nothing while the chat's edit is open (`swap_screen_hover` 0x5B08B0: its +0x6D).
        if self.chatting().is_some() {
            return false;
        }
        let buffer = self
            .buffer
            .clone()
            .unwrap_or_else(|| opening_buffer(&self.meeting, texts));
        // No item (off the screen, which the window covers whole): as an item of no case.
        let text = now.map_or_else(String::new, |id| hint(&self.meeting, id, &buffer, texts));
        self.buffer = Some(text.clone());
        self.window.message.shown.texts.insert(STATUS, text);
        self.covered = false;
        true
    }

    /// A button pressed at `point`, the right (`right`) or the left, Shift held or not: what
    /// shows over the screen takes the left; else a button's left press holds it down (its click
    /// at the release, [`Self::release`]); else the press's case (`swap_manager_proc` 0x5AFDF0's
    /// switch, [`Self::left_press`], [`Self::right_press`]). The procedure leaves the window
    /// manager's last item as it is (no reset at a press, unlike the hero screen's 0x4DD3BC): the
    /// next move over the same item writes nothing. A left press ends with the screen refreshed,
    /// redrawn and its selection's frames drawn (0x5B060C), once what it opened closed or its
    /// command was played; a right press's box formatted in the buffer (the specialty's, the
    /// experience's, the spell points', a secondary skill's, luck's: 0x5B0057 to 0x5B04E3,
    /// `hero_luck_box` 0x4F357F) leaves its text there.
    pub fn press(
        &mut self,
        point: [i32; 2],
        (right, shift): (bool, bool),
        texts: &Catalogue,
    ) -> Answer {
        if let Some(child) = &mut self.child {
            if right {
                return described(child, point, Answer::Described, Answer::Nothing);
            }
            let done = child.press(point);
            return self.done(done);
        }
        let Some(id) = self.item_at(point) else {
            return Answer::Nothing;
        };
        if right {
            return self.right_press(id, texts);
        }
        if self.window.message.dialog.button_at(point).is_some() {
            return match self.window.press(point) {
                Outcome::Nothing => Answer::Nothing,
                _ => Answer::Changed,
            };
        }
        let answer = self.left_press(id, shift, texts);
        match answer {
            Answer::Hero(_) => {}
            Answer::Open(_) | Answer::Command(_) | Answer::Commands(_) | Answer::Refresh => {
                self.end = End::Press;
            }
            _ => self.press_end(),
        }
        answer
    }

    /// The right button's press on item `id` ([`pressed`]: the style the button's, a question's
    /// modal, its yes the engine's assembly or disassembly at the position). With an artifact
    /// held only Split's box shows (the worn positions' and the backpack's cases show none with
    /// one held, every other case tests it: 0x5AFFEE to 0x5B0238).
    fn right_press(&mut self, id: u16, texts: &Catalogue) -> Answer {
        if self.held.is_some() && sided(id, SPLIT, 1).is_none() {
            return Answer::Nothing;
        }
        let answer = match pressed(&self.meeting, id, true, texts) {
            Some(Pressed::Told(told)) => {
                let style = if told.asks {
                    Style::OkCancel
                } else {
                    Style::Popup
                };
                self.asked = self.right_asked(id);
                Answer::Open(Opening::Told(told, style))
            }
            Some(Pressed::Creature(side, slot)) => Answer::Open(Opening::Creature(side, slot)),
            Some(Pressed::Hero(side)) => Answer::Hero(side),
            None => Answer::Nothing,
        };
        if let Answer::Open(Opening::Told(told, _)) = &answer
            && buffered(id)
        {
            self.buffer = Some(told.text.clone());
        }
        answer
    }

    /// What the yes of a right press's question on item `id` does (`swap_worn_click` 0x5AF636 to
    /// 0x5AF684): on a worn position with a question ([`Screen::asks`]) the engine's
    /// disassembly or assembly at its position of that side's hero; nothing for any other.
    fn right_asked(&self, id: u16) -> Asked {
        // MCL-Q213: an ally's hero asks nothing ([`pressed`]).
        let Some((side, p)) = sided(id, WORN, 19).filter(|&(side, _)| self.own(side)) else {
            return Asked::Nothing;
        };
        let screen = &self.meeting.heroes[side];
        let position = screen.positions.get(p).copied().unwrap_or(u16::MAX);
        match screen.asks.get(p).copied().flatten() {
            Some(hero::Ask::Disassemble) => Asked::Disassemble(screen.hero, position),
            Some(hero::Ask::Assemble(_)) => Asked::Assemble(screen.hero, position),
            None => Asked::Nothing,
        }
    }

    /// The left button's press on item `id`, Shift held or not: a worn position's
    /// ([`Self::worn_press`]) and a backpack place's ([`Self::backpack_press`]); with an artifact
    /// held nothing else; an army slot's or count's ([`Self::army_press`]); else the box or the
    /// hero screen ([`pressed`]: an OK box, a portrait's hero screen).
    fn left_press(&mut self, id: u16, shift: bool, texts: &Catalogue) -> Answer {
        if let Some((side, p)) = sided(id, WORN, 19) {
            return self.worn_press(side, p, texts);
        }
        if let Some((side, k)) = sided(id, BACKPACK, 5) {
            return self.backpack_press(side, k, texts);
        }
        if self.held.is_some() {
            return Answer::Changed;
        }
        if let Some((side, s)) = sided(id, ARMY, 7).or_else(|| sided(id, COUNTS, 7)) {
            return self.army_press(side, u8::try_from(s).unwrap_or(u8::MAX), shift);
        }
        match pressed(&self.meeting, id, false, texts) {
            Some(Pressed::Told(told)) => Answer::Open(Opening::Told(told, Style::Ok)),
            Some(Pressed::Hero(side)) => Answer::Hero(side),
            _ => Answer::Changed,
        }
    }

    /// The left press on army slot `slot` of `side` (`swap_army_click` 0x5AF2B0), Shift held or
    /// not: with nothing selected a stack of the viewer's hero selected, both Splits enabled
    /// (0x5AF3D2); else the selected slot again its creature dialog, modal, Dismiss offered while
    /// that army holds another stack; a selected stack of a hero not the viewer's nothing; in the
    /// split mode or with Shift an empty slot or one of the same creature of the viewer's hero
    /// the split dialog with both flags (the split mode off first); else the move
    /// ([`Self::army_move`]). Each of these resets the selection after it
    /// (`swap_selection_reset` 0x5AE5B0: nothing selected, the split mode off, both Splits
    /// disabled).
    fn army_press(&mut self, side: usize, slot: u8, shift: bool) -> Answer {
        let creature = |side: usize, slot: u8| {
            self.meeting.heroes[side]
                .army
                .get(usize::from(slot))
                .copied()
                .flatten()
                .map(|(c, _)| c)
        };
        let Some((from_side, from)) = self.selected else {
            if creature(side, slot).is_some() && self.own(side) {
                self.selected = Some((side, slot));
            }
            return Answer::Changed;
        };
        self.reset = true;
        let click = army_click(
            (from_side, from) == (side, slot),
            creature(side, slot),
            creature(from_side, from),
            self.split || shift,
        );
        let stacks = self.meeting.heroes[from_side].army.iter().flatten().count();
        match click {
            ArmyClick::View => Answer::Open(Opening::View {
                side: from_side,
                slot: from,
                // Never by a trade's visited hero's player, whose turn it is not
                // (`creature_dialog_run`).
                dismiss: stacks > 1 && self.meeting.ally != Some(0),
            }),
            _ if !self.own(from_side) => Answer::Changed,
            ArmyClick::Split => {
                self.split = false;
                if !self.own(side) {
                    return Answer::Changed;
                }
                let hero = |side: usize| self.meeting.heroes[side].hero;
                Answer::Open(Opening::Split(Shared {
                    from: At::from((hero(from_side), from)),
                    to: At::from((hero(side), slot)),
                    keep: [true, true],
                }))
            }
            ArmyClick::Move => self
                .army_move((from_side, from), (side, slot))
                .map_or(Answer::Changed, Answer::Command),
        }
    }

    /// The selected stack at `from` moved onto `to` (`swap_army_move` 0x5B0DA0), the engine's
    /// `Move` (a merge, a move or a swap): onto its own creature unless its army holds no other
    /// stack; within one army always; into the other army unless its last stack would go into an
    /// empty slot, and onto a stack only of the viewer's hero (a team-mate's empty slot alone).
    /// None where the original moves nothing.
    fn army_move(&self, from: (usize, u8), to: (usize, u8)) -> Option<GameCommand> {
        let stack = |(side, slot): (usize, u8)| {
            self.meeting.heroes[side]
                .army
                .get(usize::from(slot))
                .copied()
                .flatten()
                .map(|(c, _)| c)
        };
        let stacks = self.meeting.heroes[from.0].army.iter().flatten().count();
        let there = stack(to);
        let moves = if there == stack(from) {
            stacks > 1
        } else {
            from.0 == to.0
                || (!(stacks == 1 && there.is_none()) && (self.own(to.0) || there.is_none()))
        };
        let at =
            |(side, slot): (usize, u8)| At::from((self.meeting.heroes[side].hero, slot)).slot();
        moves.then(|| GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Move {
                    from: at(from),
                    to: at(to),
                },
            },
        })
    }

    /// Where the engine keeps an artifact at `place` of the hero on `side`.
    fn artifact_at(&self, side: usize, place: ArtifactPlace) -> ArtifactAt {
        ArtifactAt {
            hero: self.meeting.heroes[side].hero,
            place,
        }
    }

    /// The left press on worn position `p` of `side` (`swap_worn_click` 0x5AF590): with an
    /// artifact held its drop ([`Self::drop_worn`]); else an empty or locked position nothing;
    /// the Catapult's and the Spell Book's positions "This item can't be traded." (GENRLTXT 22) in
    /// an OK box, centred (0x5AF7B6); a hero's not the viewer's nothing (without the artifacts'
    /// moves every hero's, [`Self::with_artifact_moves`]); else its artifact picked up onto the
    /// cursor, off the hero (`hero_remove_artifact`), the selection reset after it (0x5AF977).
    fn worn_press(&mut self, side: usize, p: usize, texts: &Catalogue) -> Answer {
        if let Some(held) = self.held {
            return self.drop_worn(held, side, p, texts);
        }
        let Some(held) = Held::worn(&self.meeting.heroes[side], p) else {
            return Answer::Changed;
        };
        if p == CATAPULT_AT || p == BOOK_AT {
            let told = Told::plain(texts.text(BOX_UNTRADED, &Args::new()));
            return Answer::Open(Opening::Told(told, Style::Ok));
        }
        if !self.own(side) || !self.artifacts {
            return Answer::Changed;
        }
        self.held = Some((side, held));
        self.reset = true;
        Answer::Refresh
    }

    /// The artifact `held` off the hero on side `.0` dropped on worn position `p` of `side`
    /// (0x5AF7D4): nothing where it does not go (`hero_can_replace_artifact` 0x4E2840:
    /// [`Screen::lit`]) or onto an artifact of a hero not the viewer's; back where it was off,
    /// no command; else the engine's move from its place, the position's artifact going back
    /// there, which the original holds on the cursor instead (a swap, 0x5AF94B); since E24 M6 T9
    /// (design §6.57) in two moves where it does not go back there ([`Screen::lifts`]), or, both
    /// backpacks full, none before nothing is in hand ([`Self::drop_in_hand`]). In SoD
    /// (0x5AF88D, 0x5AF946: `combination_prompt_after_equip` 0x4DC100) the hero screen's
    /// question, the move sent at its answer. The selection reset after it. *Not built:* a
    /// campaign's refusal of the Grail (0x5AF7F0).
    fn drop_worn(
        &mut self,
        (from_side, held): (usize, Held),
        side: usize,
        p: usize,
        texts: &Catalogue,
    ) -> Answer {
        let screen = &self.meeting.heroes[side];
        let occupied = screen.artifacts.get(p).copied().flatten().is_some();
        if !screen.lit.get(p).copied().unwrap_or_default() || (occupied && !self.own(side)) {
            return Answer::Changed;
        }
        let position = screen.positions.get(p).copied().unwrap_or(u16::MAX);
        let back = from_side == side && held.at == Some(p);
        // The position's artifact out of the way first, where the held one's position does not take
        // it (E24 M6 T9, [`Screen::lifts`]): it is held there then, or in hand alone.
        let single = self.steps.is_empty();
        let lifts = match screen.lifts.get(p).copied().flatten().filter(|_| !back) {
            None if single => None,
            Some(Lift::To(to)) if single => Some(to),
            _ => return self.drop_in_hand((from_side, held), (side, p), position, texts),
        };
        let moved = (!back).then(|| {
            (
                self.artifact_at(from_side, held.place),
                self.artifact_at(side, ArtifactPlace::Worn { position }),
            )
        });
        let lifted = lifts.map(|to| {
            let position = ArtifactPlace::Worn { position };
            (self.artifact_at(side, position), to)
        });
        self.held = moved
            .and_then(|_| held.swapped(screen, p))
            .map(|swapped| match lifts {
                Some(ArtifactAt { hero, place }) => (
                    usize::from(hero != self.meeting.heroes[0].hero),
                    Held {
                        place,
                        at: None,
                        ..swapped
                    },
                ),
                None => (from_side, swapped),
            });
        self.reset = true;
        // MCL-Q213: a gift to an ally's hero that completes its set asks nothing and remembers
        // nothing (the engine refuses assembly on an ally's hero; the original's
        // `combination_prompt_after_equip` at 0x5AF88D asks with no owner test).
        let dropped = screen
            .dropped
            .get(p)
            .copied()
            .flatten()
            .filter(|_| self.own(side));
        if let Some(whole) = asked_after(dropped, &mut self.combinations) {
            self.asked = Asked::Dropped {
                lifted,
                moved,
                hero: screen.hero,
                at: position,
            };
            return Answer::Open(Opening::Told(assembly(texts, whole), Style::OkCancel));
        }
        let mut commands = moves([lifted, moved]);
        match commands.pop() {
            None => Answer::Refresh,
            Some(command) if commands.is_empty() => Answer::Command(command),
            Some(command) => {
                commands.push(command);
                Answer::Commands(commands)
            }
        }
    }

    /// [`Self::drop_worn`] where what lies there has no place but the hand (HER-ART-009; design
    /// §6.68): one more of [`Self::steps`], or the last of them undone where the drop is where that
    /// was; the drop's question as ever, its assembly a step. The artifact that lay there is held
    /// next, for the engine still off the first one's place; with none there the steps are sent.
    fn drop_in_hand(
        &mut self,
        (from_side, held): (usize, Held),
        (side, p): (usize, usize),
        position: u16,
        texts: &Catalogue,
    ) -> Answer {
        let from = self.artifact_at(from_side, held.place);
        let to = self.artifact_at(side, ArtifactPlace::Worn { position });
        let drop = HeldStep::Drop { to };
        if self.steps.last() == Some(&drop) {
            self.steps.pop();
        } else {
            self.steps.push(drop);
        }
        let screen = &self.meeting.heroes[side];
        // MCL-Q213: a gift to an ally's hero asks nothing.
        let dropped = (screen.dropped.get(p).copied().flatten()).filter(|_| self.own(side));
        let next = held.swapped(screen, p);
        // The first one held again, its own position lit (a drop there puts it back).
        let first = &self.meeting.heroes[from_side].positions;
        let own = (first.iter()).position(|&at| held.place == ArtifactPlace::Worn { position: at });
        let at = own.filter(|_| self.steps.is_empty());
        self.held = next.map(|next| (from_side, Held { at, ..next }));
        self.reset = true;
        if let Some(whole) = asked_after(dropped, &mut self.combinations) {
            self.asked = Asked::InHand {
                from,
                hero: to.hero,
                at: position,
            };
            return Answer::Open(Opening::Told(assembly(texts, whole), Style::OkCancel));
        }
        self.handed(from)
    }

    /// After a step: the screen laid out again while an artifact is in hand, else the steps sent,
    /// the first one taken from `from`: the engine makes all of them or none.
    fn handed(&mut self, from: ArtifactAt) -> Answer {
        if self.held.is_some() {
            return Answer::Refresh;
        }
        let steps = core::mem::take(&mut self.steps);
        Answer::Command(GameCommand::Manage {
            manage: Manage::Held { from, steps },
        })
    }

    /// The left press on backpack place `k` of `side` (`swap_backpack_click` 0x5AF990): with an
    /// artifact held its drop ([`Self::drop_backpack`]); else an empty place nothing, a hero's not
    /// the viewer's nothing (without the artifacts' moves every hero's); else its artifact picked
    /// up, off the backpack (the later ones move down: `hero_remove_backpack_artifact` 0x4E2D50).
    /// No selection reset in the original's profile; play's reset as a worn one's (MCL-Q209 (b)).
    fn backpack_press(&mut self, side: usize, k: usize, texts: &Catalogue) -> Answer {
        if let Some(held) = self.held {
            return self.drop_backpack(held, side, k, texts);
        }
        let Some(held) = Held::carried(&self.meeting.heroes[side], k) else {
            return Answer::Changed;
        };
        if !self.own(side) || !self.artifacts {
            return Answer::Changed;
        }
        self.held = Some((side, held));
        self.reset |= self.memory.bugs() == Bugs::Fixed;
        Answer::Refresh
    }

    /// The artifact `held` off the hero on side `.0` dropped on backpack place `k` of `side`
    /// (0x5AFAE7: `hero_give_backpack_artifact` at the place, any hero's): a backpack that refuses
    /// it shows why in an OK box, centred, the artifact still held (`backpack_refusal_text`
    /// 0x4E2ED0); else the engine's move into that backpack at the place, past its end at its end
    /// (MCL-Q205), the cursor the default. Back where it was off, no command.
    fn drop_backpack(
        &mut self,
        (from_side, held): (usize, Held),
        side: usize,
        k: usize,
        texts: &Catalogue,
    ) -> Answer {
        let screen = &self.meeting.heroes[side];
        if let Some(refusal) = screen.refusal {
            let told = refused(refusal, held.artifact, texts);
            return Answer::Open(Opening::Told(told, Style::Ok));
        }
        let mut index = k.min(screen.carried);
        if self.meeting.ally == Some(side) {
            // The place shown there of the backpack as its arrows turned it ([`Self::turn`]).
            let turned = self.turned[side];
            if turned > 0 {
                index = (turned + k) % screen.carried;
            }
            self.gift = Some(index);
        }
        let index = u16::try_from(index).unwrap_or(u16::MAX);
        let from = self.artifact_at(from_side, held.place);
        let to = self.artifact_at(side, ArtifactPlace::Backpack { index });
        self.held = None;
        if !self.steps.is_empty() {
            self.steps.push(HeldStep::Drop { to });
            return self.handed(from);
        }
        if from == to {
            return Answer::Refresh;
        }
        Answer::Command(GameCommand::Manage {
            manage: Manage::Artifact { from, to },
        })
    }

    /// The engine refused an artifact's move of the meeting's (as `crate::hero::Open::
    /// move_refused`, E24 M6 T8, R2-8): none is held any more, each is where the engine has it.
    pub fn move_refused(&mut self) {
        self.held = None;
        self.steps.clear();
    }

    /// Button `id` clicked (`sub_5B10D0`, the release of the left button over it or its key's):
    /// Split the split mode on, the screen refreshed and redrawn and the frames drawn (0x5B11AD);
    /// an arrow its side's backpack rotated ([`Self::rotate`]); the Quest Log its hero's for the
    /// viewer's (`quest_log_open` 0x52E430, E24 L9); a trade's button the action passed
    /// (0x5B1245); OK the close.
    fn clicked(&mut self, id: u16) -> Answer {
        if sided(id, SPLIT, 1).is_some() {
            self.split = true;
            self.press_end();
            return Answer::Changed;
        }
        if let Some((side, _)) = sided(id, LEFT, 1) {
            return self.rotate(side, true);
        }
        if let Some((side, _)) = sided(id, RIGHT, 1) {
            return self.rotate(side, false);
        }
        if id == OK {
            return Answer::Close;
        }
        if id == PASS {
            // The window drawn whole, the selection kept without its frames (0x5B124C); the
            // artifact held back where it was (the user, 2026-12-22; the original's stays on this
            // machine's cursor and is lost to the other's).
            self.move_refused();
            self.frames.clear();
            self.covered = true;
            return Answer::Command(GameCommand::Manage {
                manage: Manage::Pass {},
            });
        }
        // An ally's hero's opens nothing (0x5B1162: the hero's owner is not the viewing player). The
        // log is the viewer's own: the original's is the current player's (0x5B116A), the same but
        // for a trade's player who does not act, who would be shown the other's (MCL-Q565).
        match sided(id, QUESTS, 1) {
            Some((side, _)) if self.meeting.ally != Some(side) => Answer::Open(Opening::Quests),
            _ => Answer::Nothing,
        }
    }

    /// The backpack of `side` rotated by an arrow (99 and 100 the last first,
    /// `hero_backpack_last_first` 0x4DBDB0; 101 and 102 the first last, 0x4DBE10) as the engine's
    /// move of one artifact within it ([`rotation`]: with one held off it, its index moved
    /// along); the window redrawn whole without the frames and not refreshed (the buffer as it
    /// was). Nothing without the artifacts' moves ([`Self::with_artifact_moves`]). An ally's hero's
    /// turns in the window alone (E24 M6 T8, design §6.54: the original's reorders the ally's own,
    /// with no owner test; the engine takes no change of an ally's things, GAM-TEM-003); in a trade
    /// the viewer's own too while the other player acts (each machine's copy, 0x5B1130).
    fn rotate(&mut self, side: usize, last_first: bool) -> Answer {
        let n = self.meeting.heroes[side].carried;
        if !self.own(side) {
            if n <= PLACES {
                return Answer::Nothing;
            }
            self.turned[side] += if last_first { n - 1 } else { 1 };
            self.turn();
            self.redrawn();
            return Answer::Changed;
        }
        if n <= PLACES || !self.artifacts {
            return Answer::Nothing;
        }
        let off = self
            .held
            .filter(|(from, _)| *from == side)
            .and_then(|(_, held)| held.carried_at());
        let (source, target, after) = rotation(n, off, last_first);
        let place = |index: usize| ArtifactPlace::Backpack {
            index: u16::try_from(index).unwrap_or(u16::MAX),
        };
        if let (Some((_, held)), Some(index)) = (&mut self.held, after) {
            held.place = place(index);
        }
        self.redrawn();
        Answer::Command(GameCommand::Manage {
            manage: Manage::Artifact {
                from: self.artifact_at(side, place(source)),
                to: self.artifact_at(side, place(target)),
            },
        })
    }

    /// Each backpack its arrows turn in the window alone shown as they turned it
    /// ([`Self::rotate`]): five artifacts from the one at `turned` on, round the backpack's end; as
    /// the engine has it with no more than five.
    fn turn(&mut self) {
        for (side, bag) in self.meeting.bags.iter().enumerate() {
            let turned = &mut self.turned[side];
            if bag.len() <= PLACES {
                *turned = 0;
                continue;
            }
            *turned %= bag.len();
            let from = bag.iter().cycle().skip(*turned);
            let five: Vec<(u32, Option<u16>)> = from.take(PLACES).copied().collect();
            let frames = &mut self.window.message.shown.frames;
            for (id, &(artifact, _)) in (on(BACKPACK, side, 5)..).zip(&five) {
                frames.insert(id, artifact);
            }
            let screen = &mut self.meeting.heroes[side];
            (screen.backpack, screen.backpack_scrolls) = five.into_iter().unzip();
        }
    }

    /// The left button released: what shows over the screen takes it; else the button it held
    /// clicks ([`Self::clicked`]).
    pub fn release(&mut self) -> Answer {
        if let Some(child) = &mut self.child {
            let done = child.release();
            return self.done(done);
        }
        let outcome = self.window.release();
        self.window_answer(outcome)
    }

    /// The screen's own button's `outcome`: its click ([`Self::clicked`]).
    fn window_answer(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Closed(id) => self.clicked(id),
            Outcome::Changed => Answer::Changed,
            Outcome::Nothing => Answer::Nothing,
        }
    }

    /// The description `popup` laid out by the host for [`Answer::Described`], held over the
    /// creature dialog or a box.
    pub fn describe(&mut self, popup: MessageBox) -> Answer {
        (self.child.iter_mut()).for_each(|child| child.hold(popup.clone()));
        Answer::Changed
    }

    /// The right button released: the box or dialog it held closes, or the description held over
    /// the creature dialog; so does a left press or release under it, the click dropped
    /// (`popup_run_held` 0x602A40, design §6.52). A button the mouse holds, the screen's or one over
    /// it, clicks as at the left's release (design §6.63).
    pub fn right_release(&mut self) -> Answer {
        let held = match &self.child {
            Some(child) => child.holds_mouse(),
            None => self.window.holds_mouse(),
        };
        if held {
            return self.release();
        }
        if matches!(self.child, Some(Child::Held(_))) {
            self.child = None;
            return Answer::Changed;
        }
        match self.child.as_mut().map(Child::right_release) {
            Some(Done::Changed) => Answer::Changed,
            _ => Answer::Nothing,
        }
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): what
    /// shows over the screen takes it; else Enter holds OK down (its hotkey).
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        if let Some(child) = &mut self.child {
            let done = child.key(scan, by);
            return self.done(done);
        }
        if scan.code != RETURN {
            return Answer::Nothing;
        }
        match self.window.key_on(OK, by) {
            Outcome::Nothing => Answer::Nothing,
            _ => Answer::Changed,
        }
    }

    /// The key `by` released: what shows over the screen takes it; else the button its key held
    /// clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        if let Some(child) = &mut self.child {
            let done = child.key_up(by);
            if matches!(done, Done::LetGo) {
                let outcome = self.window.let_go(Some(by));
                return self.window_answer(outcome);
            }
            return self.done(done);
        }
        let outcome = self.window.key_up(by);
        self.window_answer(outcome)
    }

    /// A character typed (the window's text input): the split dialog's focused edit's, else the
    /// chat's while it is open.
    pub fn typed(&mut self, c: char) -> Answer {
        let chatting = self.chatting().is_some();
        match &mut self.child {
            Some(child) => {
                let done = child.typed(c);
                self.done(done)
            }
            None if chatting => {
                self.chat.typed(c);
                Answer::Changed
            }
            None => Answer::Nothing,
        }
    }

    /// What shows over the screen `done` with an input: a box's close ends the press, a
    /// question's answer doing what it asked ([`Self::box_closed`]); the creature dialog's close
    /// ends the press, its dismissal is the engine's command; the split dialog's OK its command,
    /// or the press's end when it has none.
    fn done(&mut self, done: Done) -> Answer {
        match done {
            Done::Nothing | Done::LetGo => Answer::Nothing,
            Done::Changed => Answer::Changed,
            Done::Ended => self.right_release(),
            Done::Closed(id) => self.box_closed(id),
            Done::Viewed | Done::Split(None) => {
                self.child = None;
                self.child_end();
                Answer::Changed
            }
            Done::Command(command) | Done::Split(Some(command)) => {
                self.child = None;
                Answer::Command(command)
            }
        }
    }

    /// A box closed by its button `id`: a question's answer does what it asked (the hero
    /// screen's, [`Asked::commands`]); a right press's yes ends with the screen refreshed and
    /// redrawn (0x5AF689), a drop's with its press's end.
    fn box_closed(&mut self, id: u16) -> Answer {
        self.child = None;
        let asked = core::mem::replace(&mut self.asked, Asked::Nothing);
        let right = matches!(asked, Asked::Assemble(..) | Asked::Disassemble(..));
        if let Asked::InHand { from, hero, at } = asked {
            if id == message::YES {
                self.steps.push(HeldStep::Assemble { hero, at });
            }
            return self.handed(from);
        }
        let Some(mut commands) = asked.commands(id == message::YES) else {
            self.child_end();
            return Answer::Changed;
        };
        if right {
            self.end = End::Redraw;
        }
        match commands.len() {
            0 => Answer::Refresh,
            1 => commands.pop().map_or(Answer::Refresh, Answer::Command),
            _ => Answer::Commands(commands),
        }
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the screen
    /// until it closes; none (it did not lay out) ends the press at once, as one closed.
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        self.child = child;
        // The modal creature dialog's run draws the screen under it whole (observed: `view-keep`,
        // its status line covered).
        if matches!(self.child, Some(Child::Creature(_))) {
            self.cover();
        }
        if self.child.is_none() {
            self.asked = Asked::Nothing;
            self.child_end();
        }
        Answer::Changed
    }

    /// What showed over the screen gone without a command: the press's end when one waits.
    fn child_end(&mut self) {
        if self.end == End::Press {
            self.press_end();
        }
    }

    /// A left press's end (0x5B060C): the selection reset when the press asked it
    /// (`swap_selection_reset` 0x5AE5B0), the refresh's last number in the message buffer, the
    /// window drawn whole (the status line covered by the chat's edit), the selection's frames
    /// drawn ([`Self::army_frames`]).
    fn press_end(&mut self) {
        self.end = End::Nothing;
        if core::mem::take(&mut self.reset) {
            self.selected = None;
            self.split = false;
        }
        self.buffer = None;
        self.frames = self.army_frames();
        self.cover();
        self.split_shown();
    }

    /// The window drawn whole but by a press's end (a backpack arrow's click, 0x5B10D0; a right
    /// press's question's yes, 0x5AF689): in the original's profile without the selection's
    /// frames, the stack still selected; play's drawn again with them (MCL-Q209 (b), design §6.57).
    fn redrawn(&mut self) {
        self.frames.clear();
        if self.memory.bugs() == Bugs::Fixed {
            self.frames = self.army_frames();
        }
        self.cover();
    }

    /// The status line covered by the chat's edit after a whole redraw, in the original's profile
    /// alone; play's keeps its text (MCL-Q210 (b), design §6.57).
    fn cover(&mut self) {
        self.covered |= self.memory.bugs() == Bugs::Original;
    }

    /// Both Splits enabled while a stack is selected, else disabled (the select's 0x200/6 at
    /// 0x5AF3D2, the reset's 0x200/5).
    fn split_shown(&mut self) {
        let states = &mut self.window.message.shown.states;
        for id in [SPLIT, SPLIT + 1] {
            states.entry(id).or_default().disabled = self.selected.is_none();
        }
    }

    /// The slots framed now (`swap_army_frames` 0x5AEDC0, each side's in order): with a stack
    /// selected, out of the split mode its own; in it every other slot of both armies that is
    /// empty or holds its creature ([`hero::framed`]); none without one.
    fn army_frames(&self) -> Vec<(usize, usize)> {
        let Some((side, slot)) = self.selected else {
            return Vec::new();
        };
        let creature = |side: usize, s: usize| {
            self.meeting.heroes[side]
                .army
                .get(s)
                .copied()
                .flatten()
                .map(|(c, _)| c)
        };
        let chosen = creature(side, usize::from(slot));
        (0..2)
            .flat_map(|at| (0..SLOTS).map(move |s| (at, s)))
            .filter(|&(at, s)| {
                framed(
                    creature(at, s),
                    (at, s) == (side, usize::from(slot)),
                    chosen,
                    self.split,
                )
            })
            .collect()
    }

    /// The screen after the host's command or the held artifact's change (an [`Answer::Command`],
    /// [`Answer::Commands`], [`Answer::Refresh`]): `window` laid out again from the engine's view
    /// (with an artifact held, the heroes as the original shows them) and `meeting` what it shows
    /// now, the status line kept; then what waits: a left press's end, or a right press's yes's
    /// redraw (the frames gone, the buffer the refresh's, the status line covered); the Splits by
    /// the selection.
    pub fn update(&mut self, window: MessageBox, meeting: Meeting) {
        self.laid(window);
        // A gift taken into the ally's backpack before the first artifact shown of it: that one is
        // a place further on.
        if let (Some(at), Some(side)) = (self.gift.take(), meeting.ally) {
            let came = meeting.bags[side].len() > self.meeting.bags[side].len();
            self.turned[side] += usize::from(came && at < self.turned[side]);
        }
        self.meeting = meeting;
        self.turn();
        match core::mem::replace(&mut self.end, End::Nothing) {
            End::Press => self.press_end(),
            End::Redraw => {
                self.buffer = None;
                self.redrawn();
            }
            End::Nothing => {}
        }
        self.split_shown();
    }

    /// The screen of a trade after the other player's change of it (`swap_network_message`
    /// 0x5AEB00, GAM-TEM-005): `window` laid out again from the engine's view and `meeting` what it
    /// shows now, what shows over it kept. A change of a hero (1066: both heroes written over this
    /// machine's) gives the backpacks as they are, their turns gone, and the refresh's last number
    /// in the buffer; the action passed (1070) the arrow and the button alone. The window drawn
    /// whole, no frames; the status line kept.
    pub fn synced(&mut self, window: MessageBox, meeting: Meeting) {
        self.laid(window);
        let passed = meeting.trade != self.meeting.trade;
        self.meeting = meeting;
        if !passed {
            self.turned = [0, 0];
            self.buffer = None;
        }
        // The viewer's own backpack is the engine's once it acts.
        for side in 0..2 {
            if self.own(side) {
                self.turned[side] = 0;
            }
        }
        self.turn();
        self.frames.clear();
        self.covered = true;
        self.split_shown();
    }

    /// The screen after the hero screen a portrait opened by the `right` button's press or the
    /// left's closed (0x5B00E0 to 0x5B011B, then the left press's refresh 0x5B060C): `window` laid
    /// out again from the engine's view and `meeting` what it shows now, but for the items the
    /// original leaves as they were ([`kept`]: the backpacks and their arrows always,
    /// `swap_backpack_refresh` not called, MCL-Q207; after a right press the primary skills, the
    /// armies and the worn positions too, `swap_screen_refresh` not called); in the client's
    /// profile the whole screen is given again (MCL-Q207 (b)); the selection reset
    /// (`swap_selection_reset`) and the window redrawn whole (no frames); the refresh's last
    /// number in the buffer; the status line kept; the next mouse move writes the line again (the
    /// hero screen's moves and presses changed the window manager's last item). *Provisional*:
    /// after a right press the buffer keeps the hero screen's last text; ours takes the refresh's
    /// number.
    pub fn refresh(&mut self, window: MessageBox, meeting: Meeting, right: bool) {
        let old = core::mem::take(&mut self.window.message.shown);
        let status = old.texts.get(&STATUS).cloned().unwrap_or_default();
        let original = self.memory.bugs() == Bugs::Original;
        self.window = message::Open::new(window);
        let message = &mut self.window.message;
        for id in message.dialog.items.iter().map(Item::id) {
            if original && kept(id, right) {
                keep(&old, &mut message.shown, id);
            }
        }
        let texts = &mut self.window.message.shown.texts;
        texts.insert(STATUS, status);
        texts.insert(TEXT, self.said.clone());
        self.buffer = None;
        self.meeting = meeting;
        self.turn();
        self.last = None;
        self.selected = None;
        self.split = false;
        self.redrawn();
        self.split_shown();
    }

    /// The screen's draws, the status line covered while it is (the chat's edit 300, the last
    /// item, drawing the line's picture over it after a whole redraw, until a hover draws items
    /// 122 and 123 again: observed, design §6.18; not in play, [`Self::cover`]), the selection's frames over it (`TradeSel.pcx`
    /// at each slot framed) and what shows over it (in the players' colours of the palette
    /// `players`).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        let [x, y] = message.dialog.place;
        if (self.covered || self.chatting().is_some())
            && let Some(Item::Picture(line)) = message.dialog.item(STATUS_BACK)
        {
            draws.push(Draw::Picture {
                picture: line.picture.clone(),
                x: x + line.at[0],
                y: y + line.at[1],
                player: None,
                size: line.size,
            });
        }
        // The line being typed, its caret in it (`edit_draw` 0x5BB400).
        if let (Some(edit), Some(Item::Label(line))) = (self.chat.open(), message.dialog.item(EDIT))
        {
            draws.push(Draw::Edit {
                item: line.clone(),
                x: x + line.at[0],
                y: y + line.at[1],
                text: String::from(edit.text()),
                caret: u32::try_from(edit.caret()).ok(),
            });
        }
        let i = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
        let picture = message.shown.pictures.get(&SELECTION);
        draws.extend(picture.into_iter().flat_map(|picture| {
            self.frames.iter().map(move |&(side, s)| Draw::Picture {
                picture: picture.clone(),
                x: x + FRAME_AT[0] + i(side) * 418 + FRAME_SIZE * i(s),
                y: y + FRAME_AT[1],
                player: None,
                size: Some([FRAME_SIZE, FRAME_SIZE]),
            })
        }));
        if let Some(child) = &self.child {
            draws.extend(child.draws(players));
        }
        draws
    }

    /// The boxes shown (`[x, y, width, height]`): the screen's, then what shows over it: what a
    /// recording compares.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.window.message.dialog.place;
        let [w, h] = SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        if let Some(child) = &self.child {
            boxes.extend(child.boxes());
        }
        boxes
    }
}
