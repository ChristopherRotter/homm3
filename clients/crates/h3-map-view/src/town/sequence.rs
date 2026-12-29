//! The town screen over time (E24 M7 T2c1; `docs/epics/E24-design-m7.md` §7.2, §7.9, §7.13,
//! §7.16): its opening, frame steps, hover and closing, millisecond by millisecond on the frozen
//! clock of the recorded sequences (`clients/map/town/sequences.toml`), from the click that opened
//! it (0). [`Screen`] holds what is on screen (the view's last draw, the status bar's text, Exit's
//! state, the cursor, the fade) and steps through the [`Timed`] inputs; [`Screen::lines`] are the
//! numbers the recorded timelines hold too (`due`, `counters`, `shown`, `hovered`, `cursor`,
//! `top`, Exit's item, since T2c2a `list`), compared by [`differences`]. Since T2c2a (design
//! §7.17) the boxes a press shows ([`Popup`]: the resource bar's OK box and its held box, the town
//! list's arrows' held box, a cell's growth box), the arrows' press and scroll, the frame steps
//! stopped while a box or a button is held; since T2c2b (§7.18) the description boxes of the
//! hall's and the fort's icons and of a building of the view ([`super::describe`]), a list slot's
//! quick view ([`super::quick`]) and a dwelling's popup ([`super::dwelling`]); since T2c3 (§7.19)
//! a stack's selection and Split's mode (the garrison logic shared with M6's army dialog,
//! [`garrison::Hints`]), Space's swap and the switches (a list slot's press, Up and Down: the busy
//! cursor, the old screen faded out and the new town's faded in, the late step), the new facts
//! of each taken from [`Opening::after`] as play takes the engine's view, and the music asked for
//! (`music` lines, with [`Opening::music`]). Since T3b (§7.22, `bars`) the bars' moves: the
//! stacks' and the heroes' (a portrait's selection and its hover, `town_hero_hover`), each asked of
//! the host first ([`Screen::ask`]: the engine's command, a window to lay out) and its facts after
//! it taken as a switch's, a refusal's box ([`Screen::refuse`]), and M6's split and creature
//! dialogs over the screen, the host's ([`Window`]).
//! *Provisional* (M7's review list): the inputs' and the lines' shapes.

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_render::Bugs;
use h3_ui::press::Samples;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Draw, Item, Shown};

use super::describe::{self, Press};
use super::growth::{self, Growth};
use super::hover::{self, ClickMap, Facts, Under};
use super::panel::{CELLS, LIST_SLOTS, id};
use super::{Buildings, STEP_MS, View, smith};
use crate::garrison::{self, Bar, Hints, Mode, Named, Place, Selection};

mod bars;
mod gate;
mod hall;
mod held;
mod market;
mod services;
mod windows;

pub use bars::{Ask, Heroes, Window};
pub use gate::NO_VISITOR as GATE_NO_VISITOR;
pub use hall::{BUILD_SAMPLE, Display, HallFacts, HallKit};
pub use held::{BoxButton, Held};
pub use services::{SmithFacts, TransformerFacts};
pub use windows::{Book, FortFacts, Given, GuildFacts, KEYS as BOOK_KEYS, WindowKit};

/// The load's first draw of the town: 150 ms after the click, the map faded out (§7.9, §7.13).
pub const LOAD: u32 = 150;
/// The fade in's second step (the screen at ½).
const HALF: u32 = 200;
/// The fade in's end and the procedure's first run: the busy cursor off, the first frame step.
pub const SHOWN: u32 = 250;
/// A switch's fade out (§7.13, T1b2b): the old screen at ½ this long after the switch's input…
const OUT_HALF: u32 = 50;
/// …and at ¼ from this, until the new town's load at [`LOAD`] after it.
const OUT_QUARTER: u32 = 100;

/// The cursor's DEF type in the timelines while a box is open (the mouse manager's type 0,
/// `crdeflt.def`: `message_box` sets its frame 0, design §7.13).
pub const DEFAULT: u32 = 0;
/// The cursor's DEF type in the timelines on the town screen (the mouse manager's type 1,
/// `cradvntr.def`).
pub const ADVENTURE: u32 = 1;

/// The string catalogue's keys the boxes show texts by (`clients/text/keys.toml`; the growth box's
/// are [`growth::KEYS`]); since E24 M7 T8b an empty Portal of Summoning's ([`PORTAL_EMPTY`]).
pub const KEYS: [&str; 3] = ["map.town.resource-help", "map.town.list-help", PORTAL_EMPTY];

/// The Marketplace's original id (E24 M8 T5b2c3b: a left click on it nothing on another's turn).
const MARKETPLACE: u8 = 14;

/// The resource bar's first amount (1001); 1008 the date, 1009 to 1015 the areas.
const AMOUNTS: u16 = 1001;
/// The resource bar's first area.
const AREAS: u16 = 1009;
/// The resource bar's last area.
const LAST_AREA: u16 = 1015;
/// The resources' contexts of `map.town.resource-help` by the bar's order, then the date's
/// (`resource_bar_hint_pairs` 0x642E70).
const RESOURCES: [&str; 8] = [
    "wood", "mercury", "ore", "sulfur", "crystal", "gems", "gold", "date",
];
/// Whether the town screen's own procedure holds a box at a right press on the panel's or the
/// resource bar's `item` (`town_screen_proc`'s right press, design §7.8; E24 M7 T8, R4-4): the
/// hall's and the fort's icons, the town list's slots and arrows, the resource bar's amounts, date
/// and areas, a cell or its text (an empty one, the eighth or the fort's icon without a Fort show
/// nothing).
const fn right_item(item: u16) -> bool {
    matches!(
        item,
        id::HALL | id::FORT | id::UP | id::DOWN | AMOUNTS..=LAST_AREA
    ) || (item >= id::SLOTS && item < id::SLOTS + LIST_SLOTS)
        || (item >= id::CELLS && item < id::GROWTHS + CELLS)
}

/// The resource bar's picture (the bar's first item).
const BAR_PICTURE: u16 = 1000;

/// Whether a left press on the panel's or the resource bar's `item` does nothing in the original
/// (E24 M7 T8b, K9: `town_screen_proc` 0x5D3240 goes straight to its end, 0x5D4217): the panel's
/// picture, the town's name and picture, the status bar (147 to 151); Split and Exit as a press
/// (their action the command at the release); the hall's and the fort's icons, the income, the
/// cells and their texts (right only, 158 to 178, the eighth past the tables); the bars' crest and
/// their slots' pictures and counts (the index table's "nothing" range); the resource bar's
/// picture (1000: `id − 1001` out of range).
const fn left_nothing_item(item: u16) -> bool {
    matches!(
        item,
        id::PANEL
            | id::NAME
            | id::PICTURE
            | id::STATUS
            | id::SPLIT
            | id::EXIT
            | id::HALL
            | id::FORT
            | id::INCOME..id::CELLS
            | BAR_PICTURE
            // The bars' crest and their slots' pictures and counts, under the selection frames:
            // the upper's, the lower's.
            | 0x64..=0x72
            | 0x7E..=0x8B
    ) || (item >= id::CELLS && item < id::GROWTHS + CELLS)
}

/// The Dungeon (the original's code) and its Portal of Summoning (E24 M7 T8b, R4).
const DUNGEON: u8 = 5;
const PORTAL: u8 = 22;
/// The Shipyard (E24 M7 T6e1: `town_screen_proc`'s case 6, every faction's).
const SHIPYARD: u8 = 6;
/// The Conflux (the original's code) and its Magic University (E24 M7 T6e1: building 21's case,
/// 0x5D3A23).
const CONFLUX: u8 = 8;
const UNIVERSITY: u8 = 21;
/// The Tavern (every faction's) and the Castle's Brotherhood of the Sword over it, both opening the
/// tavern dialog (E24 M7 T6e2: `town_screen_proc`'s building 5 case 0x5D36A3 and building 22's
/// Castle case 0x5D3B5C, `town_tavern_click` 0x5D82B0).
const TAVERN: u8 = 5;
const CASTLE: u8 = 0;
const BROTHERHOOD: u8 = 22;
/// The string catalogue's key of the box a left click on a Portal of Summoning that holds nothing
/// shows (TCOMMAND 30, `town_portal_hire` 0x5D2A0C: an OK box, style 1, no picture, centred).
pub const PORTAL_EMPTY: &str = "map.town.portal-empty";

/// Exit's state and frame in the timelines while the mouse holds it down, and up again.
const EXIT_DOWN: &str = "7 4";
const EXIT_UP: &str = "6 4";
/// Its busy frame (the opening's, `town_screen_open`).
pub const BUSY: u32 = 1;
/// Its arrow (the map's pointer).
pub const ARROW: u32 = 0;

/// A key the town screen takes (design §7.8: the list's Up and Down, Space, Exit's Enter and
/// Escape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// The list's previous town.
    Up,
    /// The list's next town.
    Down,
    /// The heroes swapped.
    Space,
    /// Enter: Exit's hotkey.
    Return,
    /// Escape: Exit's hotkey.
    Escape,
}

/// An input of a sequence (the harness's `town-frames`' inputs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The mouse moved to the point.
    Pointer([i32; 2]),
    /// The left button pressed and released at the point.
    Click([i32; 2]),
    /// The left button pressed at the point.
    Press([i32; 2]),
    /// The left button released at the point.
    Release([i32; 2]),
    /// The right button pressed at the point.
    RightPress([i32; 2]),
    /// The right button released at the point.
    RightRelease([i32; 2]),
    /// A key pressed.
    KeyDown(Key),
    /// A key released.
    KeyUp(Key),
}

/// An input at its millisecond after the opening's click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timed {
    /// Its millisecond (given after that millisecond's frame step).
    pub at: u32,
    /// The input.
    pub input: Input,
}

/// An input the model does not play yet: its millisecond and what it would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmodelled {
    /// Its millisecond.
    pub at: u32,
    /// What it would do.
    pub what: String,
    /// The building of a left click on the town's view that opens a window not built yet (its
    /// own kind of refusal: play tells its notice, `MCL-STUB-7`); none for every other refusal
    /// (a click during a build's show or a switch among them: E24 M7 T8, R2-1).
    pub window: Option<u8>,
}

impl fmt::Display for Unmodelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at {} ms: {} is not modelled yet", self.at, self.what)
    }
}

/// The cursor as drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Its DEF type: [`ADVENTURE`], or [`DEFAULT`] while a box is open.
    pub kind: u32,
    /// Its frame in `cradvntr.def` ([`BUSY`] or [`ARROW`]), or `crdeflt.def`'s 0.
    pub frame: u32,
    /// Where it is drawn: the mouse's point where the poll last read it (its x rounded down to
    /// even with the original's bugs).
    pub at: [i32; 2],
}

/// A popup over the screen from a press on the town screen (design §7.8, §7.17, §7.18): shown at
/// the press, the town's procedure held (no frame step) until it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Popup {
    /// Held while the right button is down (`popup_run_held`, `dialog_show_held`), else an OK box
    /// (style 1) its OK closes.
    pub held: bool,
    /// What it shows.
    pub shows: Shows,
    /// Its OK pressed (an OK box's, by Enter's key down).
    pub ok: bool,
}

/// What a popup shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shows {
    /// A message box (`message_box` 0x4F6570, style 4 held or 1): its text, its picture and the
    /// corner the press asks for (`message_box`'s x and y, −1 centred: [`h3_ui::message`]'s
    /// `MessageBox::place_at`).
    Message {
        /// Its text.
        text: String,
        /// Its picture.
        picture: Option<Picture>,
        /// The corner asked for.
        at: [i32; 2],
    },
    /// A question (`message_box` style 2, E24 M7 T5c2: the spell book's offer): its text and
    /// picture centred, Yes (Enter) and No (Escape); No held down.
    Ask {
        /// Its text.
        text: String,
        /// Its picture.
        picture: Option<Picture>,
        /// No pressed (by Escape's key down; Yes is the popup's `ok`).
        no: bool,
    },
    /// The quick view of the town at this place of the town list (`town_quick_view_create`
    /// 0x530120).
    Quick(usize),
    /// The popup of the dwelling of the town's creature at this index (`dwelling_popup_town`
    /// 0x551750).
    Dwelling(u8),
}

/// A step of the visit of the town's buildings the opening shows ([`Screen::visit`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visit {
    /// A box (E24 M7 T3a2): its text and picture, an OK box centred (style 1).
    Box(String, Option<Picture>),
    /// A hero's level-up's dialog after the box that gave its experience (E24 M7 T6d3, design-m7
    /// §7.53: the Academy of Battle Scholars', `hero_gain_experience` 0x5BDC63), the host's.
    LevelUp,
}

/// A message box's picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// A creature's portrait (type 21: `twcrport.def` at the creature's frame, its plural as the
    /// caption, `message_box_picture` 0x4F5529 with no count).
    Creature(u32),
    /// A building of the town (type 22 + faction: the faction's hall icons at the building's
    /// frame, its name as the caption, `message_box_picture` 0x4F4F12).
    Building(u8),
    /// Another type of `message_box_picture` 0x4F4EB0 with its subtype (`crate::finds::picture`;
    /// E24 M7 T3a2: the visit's boxes, a primary skill's or the experience, [`super::visit`]).
    Of(u32, i32),
}

impl Popup {
    /// A message box without a picture, centred on the screen.
    fn centred(held: bool, text: String) -> Self {
        Self {
            held,
            shows: Shows::Message {
                text,
                picture: None,
                at: [-1, -1],
            },
            ok: false,
        }
    }

    /// Whether it is a message box (the box's cursor, `crdeflt.def`, while it shows).
    #[must_use]
    pub fn message(&self) -> bool {
        matches!(self.shows, Shows::Message { .. } | Shows::Ask { .. })
    }
}

/// A town as the screen shows it: its view and what its panel and boxes read (E24 M7 T2c3: the
/// opening's, then each change's).
#[derive(Debug)]
pub struct Town<'a> {
    /// The town's view as loaded (its counters 0).
    pub view: View,
    /// The town's buildings.
    pub buildings: Buildings<'a>,
    /// The click map of the view.
    pub map: ClickMap,
    /// The town's place in the town list (`town_screen_list_place` 0x6AAA50), none for a town not
    /// in it.
    pub place: Option<usize>,
    /// The hover's facts (their `top` the list's at the opening; the screen's own after it).
    pub facts: Facts<'a>,
    /// Each cell's growth box (the eighth's and a hidden one's none).
    pub growths: &'a [Option<Growth>],
    /// The Mystic Pond's draw of the week ([amount, resource]: the Rampart's Mystic Pond's and
    /// Fountain of Fortune's description boxes).
    pub pond: [i32; 2],
    /// The faction's music (`town_music_names` 0x6436BC), asked for at each load.
    pub music: &'a str,
}

/// What the screen's opening gives the model.
#[derive(Debug)]
pub struct Opening<'a> {
    /// The town opened.
    pub town: Town<'a>,
    /// The facts after each change, in order (E24 M7 T2c3): a switch's new town, Space's heroes
    /// swapped (its view the screen's own, kept). The engine's view in play; the original's kept
    /// live parts in a recording.
    pub after: Vec<Town<'a>>,
    /// The option Town Outlines.
    pub outlines: bool,
    /// The mouse's point at the opening.
    pub pointer: [i32; 2],
    /// The mouse poll's period (the map's `poll_ms`).
    pub poll_ms: u32,
    /// The original's drawing bugs reproduced: the cursor's x rounded down to even (E17 design
    /// §9.9, as the map's `timeline::Rules::drawn_at`), the Mana Vortex's first nine steps with
    /// the fifth guild (MCL-Q301).
    pub bugs: Bugs,
    /// The panel's dialog (its items' areas).
    pub panel: &'a Dialog,
    /// The resource bar's dialog.
    pub bar: &'a Dialog,
    /// The screen player's towns' count.
    pub towns: usize,
    /// Whether the music asked for is told (`music` lines: a sequence recorded with it).
    pub music: bool,
    /// The string catalogue.
    pub texts: &'a Catalogue,
    /// The hall's art (E24 M7 T4c2), none where a click on the hall's building is not modelled.
    pub hall: Option<HallKit<'a>>,
    /// The fort's and the guild's art (E24 M7 T5c2), none where a click on their buildings and
    /// a dwelling's is not modelled.
    pub windows: Option<WindowKit<'a>>,
}

impl Opening<'_> {
    /// The town's view as loaded in the client's profile (MCL-Q301 (b), design-m7 §7.105): the
    /// Dungeon's Mana Vortex with the fifth guild in its loop from the first draw on; the
    /// original's counter as it is.
    fn vortex_looped(&mut self) {
        if self.bugs == Bugs::Fixed {
            let town = &mut self.town;
            town.view.enter_vortex_loop(town.buildings);
        }
    }
}

/// A switch under way (§7.9, §7.13, §7.19): its input's millisecond, and the town's place and the
/// list's top as the list's frame and its arrows show them until the new town's load; since E24 M7
/// T6e4 the place of the town shown until then too (after a Castle Gate's jump not the list's).
#[derive(Debug)]
struct Switch {
    at: u32,
    shown: (usize, Option<usize>),
    town: Option<usize>,
}

/// The town screen at a millisecond.
#[derive(Debug)]
pub struct Screen<'a> {
    opening: Opening<'a>,
    /// The facts after each change not taken yet.
    after: VecDeque<Town<'a>>,
    /// How many of them the panel shows taken (0: the opening's town).
    taken: usize,
    /// The garrison logic's texts (the town's).
    hints: Hints,
    /// Now, ms after the click.
    now: u32,
    /// The next frame step's time (`frame_deadline` 0x698998).
    deadline: u32,
    /// The view's last draw (none before the load's).
    pub drawn: Vec<Draw>,
    /// The building hovered (`town_hovered_building` 0x6AA9E8).
    pub hovered: Option<u8>,
    /// The status bar's text.
    pub status: String,
    /// Exit pressed (state 7: its pressed frame).
    pub exit_pressed: bool,
    /// The topmost's button the mouse holds (E24 M7 T9, [`held`]), none.
    pub held: Option<Held>,
    /// The box over the screen, none.
    pub popup: Option<Popup>,
    /// Its buttons' places as the host laid them out (E24 M7 T9, [`Self::give_box`]), none before.
    boxed: Option<Vec<BoxButton>>,
    /// Its picture's hidden frame on the screen (E24 L12, [`Self::give_help`]), none without one.
    pictured: Option<[i32; 4]>,
    /// The picture's text a right press holds over it (E24 L12, [`Self::described`]).
    described: Option<Popup>,
    /// The visit's boxes and level-ups not shown yet (E24 M7 T3a2, [`Self::visit`]).
    visit: VecDeque<Visit>,
    /// The window's question shows (the creature dialog's Dismiss's or Upgrade's, E24 M7 T6d3:
    /// its own loop, the dialog's tick held), [`Self::window_asks`]: the cursor before it, which
    /// its close restores (`message_box`'s).
    asking: Option<Cursor>,
    /// A window of its own loop shows over the hire (E24 M7 §7.105, [`Self::hire_covered`]): the
    /// dialog's tick held.
    over_hire: bool,
    /// The town list's top (the dialog's +0x4C).
    pub top: usize,
    /// The shown town's place in it (0x6AAA50).
    place: Option<usize>,
    /// The selected stack (the town manager's selected bar and slot), none.
    pub selected: Option<(Bar, u8)>,
    /// The selected portrait's bar (the selected slot −1, E24 M7 T3b), none; never with a stack.
    pub portrait: Option<Bar>,
    /// The boxes the next heroes' moves are refused with, given by the host ([`Self::refuse`]).
    refusals: VecDeque<String>,
    /// The window over the screen (a split or creature dialog: E24 M7 T3b), the host's.
    window: Option<Window>,
    /// The point of the click whose end waits (a window's close, a refusal's box): the hover
    /// runs again there after it (`town_screen_proc` 0x5D420F, the click's message).
    ending: Option<[i32; 2]>,
    /// Whether the last input a window over the screen took was the mouse's button (E24 M7
    /// T6e1: the Shipyard's and the University's close by a click hovers after it, by a key not;
    /// recorded, `shipyard-build`'s Cancel, `shipyard-poor`'s Escape).
    window_click: bool,
    /// Split's mode (+0x1C4).
    pub split: bool,
    /// The mode a left press on a bar's slot clicks in, as the last hover set it.
    mode: Mode,
    /// A switch under way.
    switch: Option<Switch>,
    /// The mouse's point.
    pointer: [i32; 2],
    /// The point of the town's last hover (E24 M7 T4c2: the hall's end runs it again where the
    /// mouse moved since).
    seen: [i32; 2],
    /// The item or building the mouse's last move found (E24 M7 T6e4, [`Self::mouse_over`]: the
    /// manager's +0x194), none before one and after a bar's click's end (0x5D5112).
    moved_over: Option<i32>,
    /// The cursor as drawn.
    pub cursor: Cursor,
    /// The millisecond the screen ended, if it did.
    pub closed: Option<u32>,
    /// The hall's facts the host gave for its next opening (E24 M7 T4c2).
    hall_facts: Option<HallFacts>,
    /// The hall over the screen.
    hall: Option<hall::Open<'a>>,
    /// A build's show under way.
    show: Option<hall::Show>,
    /// The steps of the visit the next build's show runs, the host's ([`Self::build_visit`]).
    build_visit: Vec<Visit>,
    /// How long the build's sample is heard, ms ([`Screen::sample_heard`]).
    build_length: Option<u32>,
    /// The window's focus's changes ([`Screen::focus`]).
    focus: Vec<(u32, bool)>,
    /// A build's show waiting for its visit's end (E24 M7 T7c1).
    built: Option<hall::Built<'a>>,
    /// The visit shown is a tavern's hire's: its end the click's ([`Self::hire_end`], T6E-8).
    hired: bool,
    /// The flash's colour (`game.pal`'s entry) of the hovered building's outline, none.
    flash: Option<u8>,
    /// The fort's or the guild's facts the host gave (E24 M7 T5c2).
    given: Option<Given>,
    /// The fort's window or the guild over the screen.
    opened: Option<windows::Opened<'a>>,
    /// The book's offer shows (the popup is its box).
    offer: bool,
    /// The box over the screen is a click's on the view or the Blacksmith's purchase's (E24 M7
    /// T6a3): at its close no hover runs.
    clicked_box: bool,
    /// That box is the market's refusal (E24 M7 T6e3): the click's end at its close.
    refusal: bool,
    /// The original's generator's state (`rand()`'s: the fort's rows' groups drawn).
    generator: u32,
    /// On another player's turn in a server's view (E24 M8 T5b2c3b, [`Self::wait`]).
    waiting: bool,
    /// The numbers the timelines hold, in order: (ms, kind, value).
    lines: Vec<(u32, String, String)>,
    /// The milliseconds at which what the screen shows changed.
    changes: Vec<u32>,
    /// The press samples its buttons started, not taken yet (E24 M7 T8b, [`Self::sounds`]).
    samples: Samples,
    /// The other samples it started, not taken yet (E24 M7 T8b: a build's show's `buildtwn`, the
    /// Transformer's conversion's death sound), by their WAVs' names.
    started: Vec<String>,
    /// The samples it cut, not taken yet (E24 M7 T9, [`Self::ended`]).
    ended: Vec<String>,
}

impl<'a> Screen<'a> {
    /// The screen as `town_screen_init` 0x5C63C0 leaves it at the click (0): the pieces loaded,
    /// the deadline 150, no building hovered, the busy cursor at the mouse; the status bar empty
    /// (the opening's "Town Screen" is gone before the load's draw: design §7.16).
    #[must_use]
    pub fn open(mut opening: Opening<'a>) -> Self {
        let pointer = opening.pointer;
        let top = opening.town.facts.top;
        let place = opening.town.place;
        let at = drawn_at(opening.bugs, pointer);
        let after = core::mem::take(&mut opening.after).into();
        opening.vortex_looped();
        let hints = Hints::town(opening.texts);
        let mut screen = Self {
            opening,
            after,
            taken: 0,
            hints,
            now: 0,
            deadline: LOAD,
            drawn: Vec::new(),
            hovered: None,
            status: String::new(),
            exit_pressed: false,
            held: None,
            popup: None,
            boxed: None,
            pictured: None,
            described: None,
            visit: VecDeque::new(),
            asking: None,
            over_hire: false,
            top,
            place,
            selected: None,
            portrait: None,
            refusals: VecDeque::new(),
            window: None,
            ending: None,
            window_click: false,
            split: false,
            mode: Mode::None,
            switch: None,
            pointer,
            seen: pointer,
            moved_over: None,
            cursor: Cursor {
                kind: ADVENTURE,
                frame: BUSY,
                at,
            },
            closed: None,
            hall_facts: None,
            hall: None,
            show: None,
            build_visit: Vec::new(),
            build_length: None,
            focus: Vec::new(),
            built: None,
            hired: false,
            flash: None,
            given: None,
            opened: None,
            offer: false,
            clicked_box: false,
            refusal: false,
            generator: 0,
            waiting: false,
            lines: Vec::new(),
            changes: Vec::new(),
            samples: Samples::default(),
            started: Vec::new(),
            ended: Vec::new(),
        };
        screen.line("due", format!("{}", LOAD));
        screen.line("counters", screen.counters());
        screen.line("shown", screen.shown());
        screen.line("hovered", String::from("-1"));
        screen.list_line();
        screen.line("split", String::from("0"));
        screen.cursor_line(0);
        screen
    }

    /// The screen opened on another player's turn in a server's view (E24 M8 T5b2c3b, design-m8
    /// §8.25: each control's own test of the turn, `player_is_human_both`): the garrison's merge,
    /// move, split and the heroes' moves (Space's too) nothing (`town_garrison_click` 0x5D4DBA and
    /// its kin: no click's end); the Marketplace nothing (0x5D388A); the hall's Build greyed
    /// (`build_dialog_owner_test` 0x5D5AE2: [`HallFacts::own`]); the guild without the book's
    /// offer (`mage_guild_open`); the Blacksmith's Buy disabled (0x5D1E04); the Skeleton
    /// Transformer's changing controls disabled (MCL-Q103 (a)). The selects, the creature
    /// dialog's view (its buttons the host's), the windows' openings, the switches and the
    /// descriptions as on the own turn. A server refuses a command off its player's turn anyway
    /// (ADR-0004).
    pub fn wait(&mut self) {
        self.waiting = true;
    }

    /// Whether the town shown is read alone: on another player's turn ([`Self::wait`]), or an
    /// ally's with no hero of the screen player's in it ([`super::hover::Facts::afar`]: E24 M8,
    /// MCL-Q195), whose services the engine refuses. The Skeleton Transformer's changing controls
    /// are disabled then, and the host's dialogs' (the Shipyard's Build, the tavern's Recruit).
    #[must_use]
    pub const fn reads(&self) -> bool {
        self.waiting || self.opening.town.facts.afar()
    }

    /// How many changes' facts ([`Opening::after`]) the panel shows taken: 0 the opening's town,
    /// n the n-th's (a switch's new town from its load on).
    #[must_use]
    pub const fn taken(&self) -> usize {
        self.taken
    }

    /// The town list as the panel shows it: its top and the shown town's place. During a switch
    /// until the new town's load the place is the old one: Up and Down move the top first and
    /// draw the slots again with the old place (its frame hidden once out of view:
    /// `list-five-keys`), the new place drawn at the load (§7.19).
    #[must_use]
    pub fn list(&self) -> (usize, Option<usize>) {
        match &self.switch {
            Some(switch) if self.now < switch.at + LOAD => (self.top, switch.shown.1),
            _ => (self.top, self.place),
        }
    }

    /// The place in the town list of the town the panel shows, none for one not in it: during a
    /// switch until the new town's load the old one's (E24 M7 T6e4: the list's own place,
    /// [`Self::list`], stays the town's a Castle Gate's jump left).
    #[must_use]
    pub fn shown_place(&self) -> Option<usize> {
        match &self.switch {
            Some(switch) if self.now < switch.at + LOAD => switch.town,
            _ => self.opening.town.place,
        }
    }

    /// The numbers recorded so far: (ms, kind, value).
    #[must_use]
    pub fn lines(&self) -> &[(u32, String, String)] {
        &self.lines
    }

    /// The milliseconds from the load on at which the screen changed, in order.
    #[must_use]
    pub fn changes(&self) -> &[u32] {
        &self.changes
    }

    /// The fade's shift at the screen's moment: 2 then 1 during the fade in (¼ and ½ of each
    /// channel), else 0; none before the load (the map's screen).
    #[must_use]
    pub fn fade(&self) -> Option<u8> {
        let since = match &self.switch {
            Some(switch) => self.now - switch.at,
            None if self.now < LOAD => return None,
            None => self.now,
        };
        Some(match since {
            t if t < LOAD => 0,
            t if t < HALF => 2,
            t if t < SHOWN => 1,
            _ => 0,
        })
    }

    /// Whether a switch is under way: the mouse hidden from its input to its end (§7.19).
    #[must_use]
    pub const fn switching(&self) -> bool {
        self.switch.is_some()
    }

    /// A switch's fade out of the old screen (as it was at the switch's input, without the
    /// cursor): its shift, 1 then 2, from [`OUT_HALF`] to the new town's load; none else.
    #[must_use]
    pub fn fading_out(&self) -> Option<u8> {
        let switch = self.switch.as_ref()?;
        match self.now - switch.at {
            t if t < OUT_HALF => None,
            t if t < OUT_QUARTER => Some(1),
            t if t < LOAD => Some(2),
            _ => None,
        }
    }

    /// What the screen's state writes over the panel as a town's facts leave it
    /// ([`super::panel::panel`] with the list as [`Self::list`] gives it), into `shown`: the status
    /// bar's text; the town list's arrow held and Exit pressed; the selection's frames of both bars
    /// (`garrison::frames` with the selected place, or in Split's mode the selected creature's) and
    /// Split enabled with a stack selected; during a switch until the load the arrows by the old
    /// top (only the slots were drawn again, §7.19).
    pub fn over(&self, shown: &mut Shown) {
        shown.texts.insert(id::STATUS, self.status.clone());
        let panel = self.popup.is_none() && self.hall.is_none() && self.opened.is_none();
        for item in self
            .pressed()
            .filter(|_| panel)
            .into_iter()
            .chain(self.exit_pressed.then_some(id::EXIT))
        {
            shown.states.entry(item).or_default().pressed = true;
        }
        let facts = &self.opening.town.facts;
        let creature = self.selected.and_then(|s| self.stack(s)).map(|[c, _]| c);
        for (bar, side) in [(Bar::Upper, facts.garrison), (Bar::Lower, facts.visitor)] {
            let place = self
                .selected
                .filter(|s| s.0 == bar)
                .map(|s| Place::Slot(u16::from(s.1)))
                .or_else(|| (self.portrait == Some(bar)).then_some(Place::Portrait));
            // The split dialog over the screen leaves the split mode's frames drawn (E24 M7 T3b:
            // the mode off in memory at its opening, the bars drawn again at the click's end).
            let split = self.split || self.window == Some(Window::Split);
            let selection = match creature.filter(|_| split) {
                Some(creature) => Selection::Split { creature, place },
                None => Selection::Place(place),
            };
            garrison::frames(bar, side.army, selection, shown);
        }
        if self.split_enabled() {
            shown.states.entry(id::SPLIT).or_default().disabled = false;
        }
        // A hire over the screen disables its Exit while it runs (E24 M7 T5c2: state 14, the
        // executive manager's start; recorded, `town-hire`'s Exit drawn disabled under it); so
        // does the Shipyard's case, until the ship's show ends after Build (E24 M7 T6e1: 0x200/5
        // with 0x4008, recorded, `shipyard-poor`, `shipyard-build`).
        if matches!(self.window, Some(Window::Hire | Window::Shipyard)) || self.ship_shows() {
            shown.states.entry(id::EXIT).or_default().disabled = true;
        }
        if let Some(switch) = self.switch.as_ref().filter(|s| self.now < s.at + LOAD) {
            let top = switch.shown.0;
            shown.states.entry(id::UP).or_default().disabled = top == 0;
            let below = top + usize::from(LIST_SLOTS) < self.opening.towns;
            shown.states.entry(id::DOWN).or_default().disabled = !below;
        }
    }

    /// Whether Split is enabled: a stack of the current player's bar selected
    /// (`town_garrison_click`'s select, 0x5D4C91: E24 M7 T4d2, an ally's upper bar's stack leaves
    /// it disabled).
    fn split_enabled(&self) -> bool {
        let facts = &self.opening.town.facts;
        self.selected.is_some_and(|(bar, _)| !facts.foreign(bar))
    }

    /// Plays every millisecond up to `until` (inclusive), the `inputs` at theirs: the mouse poll
    /// first (it reads the mouse as it was before the millisecond's inputs), then the inputs in
    /// order, each a message of the town's procedure, which runs the frame step due first
    /// (`town_screen_proc` 0x5D33B1, at its head; not while a box, a held button or a switch has
    /// the loop: §7.19), then the clock. Stops at the screen's end.
    ///
    /// # Errors
    /// An input the model does not play yet.
    pub fn play(&mut self, inputs: &[Timed], until: u32) -> Result<(), Unmodelled> {
        while self.now < until && self.closed.is_none() {
            self.now += 1;
            let t = self.now;
            let at = drawn_at(self.opening.bugs, self.pointer);
            if t.is_multiple_of(self.opening.poll_ms) && self.cursor.at != at {
                self.cursor.at = at;
                self.cursor_line(t);
            }
            // An input refused ends the millisecond's inputs; its clock still runs (E24 M7 T3a:
            // play goes on after it, its time not lost).
            let mut refused = None;
            for timed in inputs.iter().filter(|i| i.at == t) {
                if self.held.is_none()
                    && self.switch.is_none()
                    && self.window.is_none()
                    && self.show.is_none()
                {
                    self.message_steps(t);
                }
                if let Err(why) = self.input(t, timed.input) {
                    refused = Some(why);
                    break;
                }
                if self.closed.is_some() {
                    return Ok(());
                }
            }
            // A box, a button held or a window over the screen runs its own loop: the town's
            // procedure waits (design §7.17, §7.22); the creature dialog's idle tick moves the
            // frames' deadline on.
            // The hall and a build's show hold the procedure too (E24 M7 T4c2): the show runs on
            // its own clock.
            // A hire's tick moves the frames' deadline on as the creature dialog's (E24 M7 T5c2);
            // the fort's window runs its own clock, the guild none.
            if let Some(show) = self.show.take() {
                self.show_clock(t, show);
            } else if matches!(
                self.window,
                Some(Window::Creature | Window::Type | Window::Hire | Window::Shipyard)
            ) {
                // Not while its question shows (E24 M7 T6d3: the box's own loop), nor a window over
                // the hire. The Shipyard's boat dialog's procedure moves the deadline the same way
                // (E24 M7 T6e1).
                if self.asking.is_none() && !self.over_hire {
                    self.window_tick(t);
                }
            } else if self.opened.is_some() {
                if self.popup.is_none() && self.held.is_none() {
                    self.fort_due(t);
                    self.smith_due(t);
                }
            } else if self.hall.is_none()
                && self.popup.is_none()
                && self.held.is_none()
                && self.window.is_none()
            {
                self.clock(t);
            }
            self.creatures_seen();
            if let Some(why) = refused {
                return Err(why);
            }
        }
        Ok(())
    }

    /// The frame step due at a message at `t`, at the head of the topmost's procedure: the town's
    /// own, the fort's and the Blacksmith's own clocks (E24 M7 T5c2, T6a3), none of a box's, the
    /// hall's, the guild's or the Transformer's.
    fn message_steps(&mut self, t: u32) {
        if self.popup.is_some() || self.hall.is_some() {
            return;
        }
        match &self.opened {
            None => self.step_due(t),
            Some(windows::Opened::Fort(_)) => self.fort_due(t),
            Some(windows::Opened::Smith(_)) => self.smith_due(t),
            Some(windows::Opened::Guild(_) | windows::Opened::Transformer(_)) => {}
        }
    }

    /// Whether a switch or a build's show holds the town's loop (E24 M7 T9): what comes meanwhile
    /// waits in the game's input queue and is taken as it ends ([`Self::frees_at`]; the queue is
    /// emptied at a dialog's start and the opening's alone, `input_flush` 0x4EC570's callers), so
    /// the host keeps it and gives it then ([`Self::late`]).
    #[must_use]
    pub const fn holds(&self) -> bool {
        self.switch.is_some() || self.show.is_some()
    }

    /// Whether a dialog covers the town's own procedure (a box, the hall, a window of the screen's
    /// or the host's): what waited for a switch's or a show's end is dropped at its start
    /// (`modal_loop`'s `input_flush`; E24 M7 T9).
    #[must_use]
    pub const fn covered(&self) -> bool {
        self.popup.is_some()
            || self.hall.is_some()
            || self.opened.is_some()
            || self.window.is_some()
    }

    /// The millisecond the switch or the show under way ends; none else.
    #[must_use]
    pub fn frees_at(&self) -> Option<u32> {
        match &self.switch {
            Some(switch) => Some(switch.at + SHOWN),
            None => self.show_end(),
        }
    }

    /// The mouse at `point` while a switch or a show holds the loop ([`Self::holds`]): its cursor
    /// alone, the message of its move among those that wait ([`Self::late`]).
    pub const fn mouse_now(&mut self, point: [i32; 2]) {
        self.pointer = point;
    }

    /// An input that waited for the end of a switch or a show ([`Self::holds`]), the mouse's moves
    /// among them, each in its order (E24 M7 T9, design-m7 §7.97: recorded, `list-arrow-switch`,
    /// the last move over a bar without a hero, whose hover keeps the text of the one before);
    /// taken at the millisecond it ended, its clock run ([`Self::now`]), the mouse where it is by
    /// now.
    ///
    /// # Errors
    /// An input the model does not play yet.
    pub fn late(&mut self, input: Input) -> Result<(), Unmodelled> {
        let mouse = self.pointer;
        let done = self.input(self.now, input);
        self.pointer = mouse;
        done
    }

    /// The place of the town list a switch by `input` now shows (§7.13, §7.19; E24 M7 T3a: play
    /// gives that town's facts first, [`Self::give`]): a left press or click on another town's
    /// slot, Up's release above the first town, Down's release below the last; none for any other
    /// input, during a switch, under a box or a window, or with an arrow held.
    #[must_use]
    pub fn switch_place(&self, input: Input) -> Option<usize> {
        self.switch_target(input).map(|(place, _)| place)
    }

    /// The boxes of the visit of the town's buildings the opening shows (E24 M7 T3a2, design
    /// §7.21; [`super::visit`]): `town_visit_buildings` 0x5BD8E0 at `town_screen_init`'s end
    /// (0x5C65C5), after the load's fade in, one after another, each an OK box of its text and
    /// picture centred (style 1); the town's procedure runs after the last.
    /// Since E24 M7 T6d3 (design-m7 §7.53) a hero's level-ups between them ([`Visit::LevelUp`]:
    /// the host's dialog over the screen, [`Window::LevelUp`], right after the box that gave the
    /// experience, before the next).
    pub fn visit(&mut self, steps: Vec<Visit>) {
        self.visit = steps.into();
    }

    /// The steps of the visit the next build's show runs (E24 M7 T7c1, design-m7 §7.59): the
    /// host's, given with the facts after the build ([`Self::give`]) in its answer to
    /// [`Ask::Build`]. `town_screen_show_build` 0x5D6A80 runs `town_build_effects` after its first
    /// draw: the heroes in the town visit the building built (the garrison hero's boxes, then the
    /// visitor's, each hero's level-ups right after the box that gave the experience), shown over
    /// the screen as that draw left it and as the opening's visit shows them ([`Self::visit`]);
    /// the facts after the build taken and the show's dissolve begun at the last one's close.
    /// None (the default): the show at Build's millisecond.
    pub fn build_visit(&mut self, steps: Vec<Visit>) {
        self.build_visit = steps;
    }

    /// The visit's next step shown at `t`, if one is left: a box ([`Self::show`]), or a level-up's
    /// dialog (E24 M7 T6d3: `level_up_dialog` 0x4F8880, the host's window; the town's procedure
    /// held, no tick, the cursor as the box's close left it); after a build's visit's last step
    /// (E24 M7 T7c1) the build's show begun ([`Self::begin_show`]). Whether one was.
    fn visit_next(&mut self, t: u32) -> bool {
        match self.visit.pop_front() {
            Some(Visit::Box(text, picture)) => {
                let shows = Shows::Message {
                    text,
                    picture,
                    at: [-1, -1],
                };
                self.show(
                    t,
                    Popup {
                        held: false,
                        shows,
                        ok: false,
                    },
                );
                true
            }
            Some(Visit::LevelUp) => {
                self.window = Some(Window::LevelUp);
                self.line("top", String::from(Window::LevelUp.top()));
                self.changed(t);
                true
            }
            // A tavern's hire's visit's end (T6E-8): the case's refresh and the steps due.
            None if core::mem::take(&mut self.hired) => {
                self.seen = self.pointer;
                self.hire_end(t);
                true
            }
            // The visit's boxes and dialogs took the mouse's messages (recorded: `hall-build-scholars`' and `-stables`' show ends with no hover where the
            // mouse stayed or moved under them).
            None => self.built.take().is_some_and(|built| {
                self.seen = self.pointer;
                self.begin_show(t, built);
                true
            }),
        }
    }

    /// The facts of the next change given (E24 M7 T3a: play's, by [`Self::switch_place`] from
    /// the engine's view), after those not taken yet ([`Opening::after`]).
    pub fn give(&mut self, town: Town<'a>) {
        self.after.push_back(town);
    }

    /// The facts of the town shown replaced now by the host's `town` (E24 M7's T90 read-in,
    /// design-m7 §7.56, *provisional*: the town screen's answer come after the load, a server's):
    /// as after a build (`take_built`, `town_build_effects`) the view's pieces kept (their counters) with their
    /// shown flags by the new standing set (the ship's, MCL-Q300), the click map the new one's;
    /// the view drawn so at its next frame step.
    pub fn renew(&mut self, town: Town<'a>) {
        self.swap_in(town);
    }

    /// `next` the town shown, the view's pieces kept (their counters) with their shown flags by
    /// its standing set, the click map its own.
    fn swap_in(&mut self, mut next: Town<'a>) {
        let town = &mut self.opening.town;
        core::mem::swap(&mut next.view, &mut town.view);
        *town = next;
        let standing = town.buildings.standing;
        for piece in &mut town.view.pieces {
            piece.shown = standing.contains(&piece.building);
        }
        self.opening.vortex_looped();
        self.line("shown", self.shown());
    }

    /// The screen's millisecond: the last one played.
    #[must_use]
    pub const fn now(&self) -> u32 {
        self.now
    }

    /// The next millisecond after [`Self::now`] at which playing on without an input changes what
    /// the screen shows or moves a clock its host reads (E24 M7 T8b, K2: play's host waits for it,
    /// as the original's loop checks the frame deadline every millisecond; [`Self::play`]'s
    /// branches): the opening's load, fade in's step and end, then the frame steps' deadline; a
    /// switch's fade out's steps, load, fade in's step and end; a build's show's dissolve and
    /// flash steps; the fort's and the Blacksmith's own deadline; the creature dialog's and a
    /// hire's idle tick over the screen (the shared deadline). None once it ended, and while a box,
    /// a held arrow, the hall, the guild, the Transformer, a window's question, a window over the
    /// hire or a window of the host's without a tick of the screen's (the split dialog, the hero screen, a level-up) holds
    /// the procedure: only an input moves those on.
    #[must_use]
    pub fn next_due(&self) -> Option<u32> {
        if self.closed.is_some() {
            return None;
        }
        let next = self.now.saturating_add(1);
        let deadline = Some(self.deadline.max(next));
        if self.show.is_some() {
            return self.show_due(next);
        }
        if matches!(
            self.window,
            Some(Window::Creature | Window::Type | Window::Hire | Window::Shipyard)
        ) {
            return deadline.filter(|_| self.asking.is_none() && !self.over_hire);
        }
        if let Some(opened) = &self.opened {
            let ticks = matches!(opened, windows::Opened::Fort(_) | windows::Opened::Smith(_));
            return deadline.filter(|_| ticks && self.popup.is_none() && self.held.is_none());
        }
        if self.hall.is_some()
            || self.popup.is_some()
            || self.held.is_some()
            || self.window.is_some()
        {
            return None;
        }
        if let Some(switch) = &self.switch {
            return [OUT_HALF, OUT_QUARTER, LOAD, HALF, SHOWN]
                .into_iter()
                .map(|mark| switch.at + mark)
                .find(|&mark| mark >= next);
        }
        [LOAD, HALF, SHOWN]
            .into_iter()
            .find(|&mark| mark >= next)
            .or(deadline)
    }

    /// A box the host tells over the screen now (E24 M7 T3a, play's: the notice of a building's
    /// window not built yet, `MCL-STUB-7`): an OK box of `text` centred (style 1), its OK by
    /// Enter as the resource bar's; the procedure held until it goes.
    pub fn tell(&mut self, text: String) {
        let t = self.now;
        self.show(t, Popup::centred(false, text));
    }

    /// The place and the list's top a switch by `input` shows ([`Self::switch_place`]).
    fn switch_target(&self, input: Input) -> Option<(usize, usize)> {
        // The hall and a build's show take every input (E24 M7 T4d1: play asks no switch there);
        // so do a window over the screen (the fort's, the guild, the Blacksmith's, the
        // Transformer, the host's) and a held arrow's own loop (§7.19, its keys dropped): a
        // switch asked there would never be played, or never end (E24 M7 T8: R1-1, R1-2).
        if self.switch.is_some()
            || self.popup.is_some()
            || self.hall.is_some()
            || self.show.is_some()
            || self.opened.is_some()
            || self.window.is_some()
            || self.held.is_some()
        {
            return None;
        }
        let towns = self.opening.towns;
        match input {
            Input::Click(point) | Input::Press(point) => match self.under(point) {
                Under::Item(item) if (id::SLOTS..id::SLOTS + LIST_SLOTS).contains(&item) => {
                    // The slot's state 2 is taken away past the towns' count: the press finds no
                    // slot there.
                    let place = self.top + usize::from(item - id::SLOTS);
                    (Some(place) != self.place).then_some((place, self.top))
                }
                _ => None,
            },
            Input::KeyUp(Key::Up) => {
                let place = self.place.filter(|&p| p > 0)?;
                Some((place - 1, self.top.saturating_sub(1)))
            }
            // A town not in the list (an ally's, E24 M7 T4d2, design-m7 §7.30: the place −1):
            // Down shows the list's first town, the top moved down one as from any place (0x5D491F,
            // 0x5D4940); Up nothing (0x5D49D9).
            Input::KeyUp(Key::Down) => {
                let place = self.place.map_or(0, |p| p + 1);
                (place < towns).then_some(())?;
                let below = self.top + usize::from(LIST_SLOTS) < towns;
                Some((place, self.top + usize::from(below)))
            }
            _ => None,
        }
    }

    /// The load's draw at 150 (the music asked for), the fade's steps, the busy cursor's end at
    /// 250 and the frame steps from it (`town_screen_frame_step` 0x5D33B1: the deadline moved on
    /// by 150 ms, or by the lateness when that is more); during a switch (§7.13, T1b2b) its fades,
    /// the new town's load at its 150 and its end at its 250 (the busy cursor off, the hover at
    /// −1: the status bar emptied), the frame steps held until then and the late ones run there.
    fn clock(&mut self, t: u32) {
        if let Some(switch) = &self.switch {
            let since = t - switch.at;
            if since == OUT_HALF || since == OUT_QUARTER || since == HALF {
                self.changed(t);
            }
            if since == LOAD {
                self.loaded(t);
            }
            if since < SHOWN {
                return;
            }
            self.switch = None;
            self.cursor.frame = ARROW;
            self.cursor_line(t);
            self.hover_none(t);
            // The arriving visitor's boxes after a Castle Gate's jump (E24 M7 T6e4: a switch by
            // the list visits nothing, its queue empty), before the first frame step.
            if self.visit_next(t) {
                return;
            }
        }
        if t == LOAD {
            self.line("top", String::from("town"));
            self.draw_view();
            self.music_line();
        }
        if t == HALF {
            self.changed(t);
        }
        if t == SHOWN {
            self.cursor.frame = ARROW;
            self.cursor_line(t);
            // The visit's first box (E24 M7 T3a2), before the town's first frame step.
            if self.visit_next(t) {
                return;
            }
        }
        self.step_due(t);
    }

    /// The frame steps due by `t` from the busy cursor's end on (`town_screen_frame_step`
    /// 0x5D33B1: the deadline moved on by 150 ms, or by the lateness when that is more).
    fn step_due(&mut self, t: u32) {
        while t >= SHOWN && t >= self.deadline {
            self.deadline += (t - self.deadline).max(STEP_MS);
            self.line("due", format!("{}", self.deadline));
            self.draw_view();
        }
    }

    /// A switch's load at `t` (its input's 150): the new town's panel shown with nothing selected,
    /// its view drawn (its pieces stepped), its music asked for, the status bar the last hover's
    /// text (`town_screen_refresh` 0x5D549B sends +0x144 again: §7.13's slot's "View %s"; no hover
    /// runs: recorded, `gate-jump`'s 1 050, the gate's name with the mouse over the panel).
    fn loaded(&mut self, t: u32) {
        self.taken += 1;
        // The bars built again with nothing selected (E24 M7 T8, R1-3: `town_screen_load` after
        // `town_screen_bars`, 0x5C6D17 to 0x5C6D35: the selected bar +0x12C and place +0x130 and
        // the target's +0x134, +0x138 cleared; Split 0x9A disabled: [`Self::over`]). The split
        // mode +0x1C4 is written neither there nor at the switch's input: with it on the load's
        // `town_screen_refresh` reads the selected bar just cleared (0x5D54B0, the address 0 +
        // 0x6C) and the original ends there; ours clears it with the selection (E24 M7 T6e4).
        self.selected = None;
        self.portrait = None;
        if self.split {
            self.split = false;
            self.line("split", String::from("0"));
        }
        self.draw_view();
        self.music_line();
        self.changed(t);
    }

    /// The hover at no item (`town_screen_hover` with −1, a switch's end): nothing hovered, the
    /// status bar emptied.
    fn hover_none(&mut self, t: u32) {
        if self.hovered.take().is_some() {
            self.line("hovered", String::from("-1"));
        }
        if !self.status.is_empty() {
            self.status.clear();
            self.changed(t);
        }
    }

    /// The town's music asked for (`play_music` with the faction's track, looping, the effects
    /// stopped first: "<name> 0 1"), told when the opening says so.
    fn music_line(&mut self) {
        if self.opening.music {
            let value = format!("{} 0 1", self.opening.town.music);
            self.line("music", value);
        }
    }

    /// A draw of the view: its pieces stepped, the hovered building's outline with the option.
    fn draw_view(&mut self) {
        let outlined = self.hovered.filter(|_| self.opening.outlines);
        let town = &mut self.opening.town;
        self.drawn = town.view.step_flashed(town.buildings, outlined, self.flash);
        self.line("counters", self.counters());
    }

    /// An input at `t`; after a button's release the mouse's move there too (E24 M7 T9: the game
    /// releases the mouse's capture at each, `ReleaseCapture` 0x4EC359, and Windows then gives the
    /// window a move at the point; recorded, `hold-list`'s 1 450: Exit released away from it, the
    /// status bar emptied): the topmost's hover, nothing within the item it last found. A click
    /// in one millisecond gives none of its own (a dialog it opens empties the input queue as it
    /// starts, `modal_loop`'s `input_flush` 0x6025E0).
    fn input(&mut self, t: u32, input: Input) -> Result<(), Unmodelled> {
        let done = self.input_alone(t, input);
        if let Input::Release(point) | Input::RightRelease(point) = input
            && t >= SHOWN
            && self.closed.is_none()
            && self.window.is_none()
            && !self.holds()
        {
            self.mouse_at(t, point);
        }
        done
    }

    /// An input at `t` itself.
    fn input_alone(&mut self, t: u32, input: Input) -> Result<(), Unmodelled> {
        let unmodelled = |what: &str| Unmodelled {
            at: t,
            what: String::from(what),
            window: None,
        };
        // Until the opening's busy cursor ends and during a switch the mouse's moves are not
        // hovered, the point alone kept (E24 M7 T8, R1-4): `town_screen_init` flushes the load's
        // input (§7.9; the fade in's screens have an empty status bar and no outline, §7.16),
        // a switch's moves wait for its end ([`Self::late`]; its load hovers at the mouse, its cursor
        // comes back there).
        if let Input::Pointer(point) = input
            && (t < SHOWN || self.switch.is_some())
        {
            self.pointer = point;
            return Ok(());
        }
        if self.switch.is_some() {
            return Err(unmodelled("an input during a switch"));
        }
        // A build's show takes no input but the mouse's moves; the hall takes every input (E24 M7
        // T4c2).
        if self.show.is_some() {
            return match input {
                Input::Pointer(point) => {
                    self.pointer = point;
                    Ok(())
                }
                _ => Err(unmodelled("an input during a build's show")),
            };
        }
        // A window over the screen takes every input, its host's, but the mouse's point (E24 M7
        // T3b).
        if self.window.is_some() && self.hall.is_none() {
            if let Input::Pointer(point)
            | Input::Click(point)
            | Input::Press(point)
            | Input::Release(point)
            | Input::RightPress(point)
            | Input::RightRelease(point) = input
            {
                self.pointer = point;
            }
            if !matches!(input, Input::Pointer(_)) {
                self.window_click = matches!(input, Input::Click(_) | Input::Release(_));
            }
            return Ok(());
        }
        // A box's picture's text (E24 L12).
        if self.help_input(t, input) {
            return Ok(());
        }
        // The topmost's buttons the mouse presses and holds (E24 M7 T9).
        match self.hold(t, input) {
            Some(done) => done,
            None => self.take(t, input),
        }
    }

    /// An input at `t` that is no button's of the mouse's ([`held`]), or the click of one: the
    /// hall's, the fort's or another window's, a box's, else the town's procedure's.
    fn take(&mut self, t: u32, input: Input) -> Result<(), Unmodelled> {
        let unmodelled = |what: &str| Unmodelled {
            at: t,
            what: String::from(what),
            window: None,
        };
        if let Some(open) = self.hall.take() {
            return self.hall_input(t, input, open);
        }
        // The fort's window or the guild takes every input (E24 M7 T5c2).
        if let Some(opened) = self.opened.take() {
            return self.window_input(t, input, opened);
        }
        match input {
            // A box has its own loop: the town's procedure sees no move under it, nor a press
            // beside its buttons, the right button's among them (E24 L12, recorded:
            // `dungeon-box-help` at 820).
            Input::Pointer(point)
            | Input::Click(point)
            | Input::Press(point)
            | Input::Release(point)
            | Input::RightPress(point)
                if self.popup.is_some() =>
            {
                self.pointer = point;
            }
            Input::Pointer(point) => {
                self.pointer = point;
                self.mouse_over(t, point);
            }
            // What a press does at once (0x200/12, 0x5D347D), or a button's click (0x200/13, 10).
            Input::Click(point) | Input::Press(point) => {
                self.pointer = point;
                self.mouse_over(t, point);
                self.pressed_on(t);
                match self.under(point) {
                    Under::View => match self.hall_at(point) {
                        Some(kit) => self.open_hall(t, kit)?,
                        None => {
                            let building = self.opening.town.map.building(point);
                            match building.and_then(|b| self.windows_at(b)) {
                                Some(opens) => self.open_view(t, opens)?,
                                None => match building.and_then(|b| self.left_box(b)) {
                                    Some(popup) => {
                                        self.clicked_box = true;
                                        self.refusal =
                                            building.is_some_and(|b| self.market_refused(b));
                                        self.show(t, popup);
                                    }
                                    // The Marketplace on another's turn (E24 M8 T5b2c3b,
                                    // 0x5D388A: a human current player's alone) or of an ally's
                                    // town, the merchants on another's turn (E24 M7 T6e3):
                                    // nothing.
                                    None if building.is_some_and(|b| self.market_nothing(b)) => {}
                                    // No building there, or one whose left click opens nothing
                                    // (E24 M7 T8b, K9: the view's click map 0, 0x5D34CC;
                                    // [`describe::left_nothing`]): nothing, silently.
                                    None if building.is_none_or(|b| {
                                        describe::left_nothing(self.opening.town.facts.faction, b)
                                    }) => {}
                                    None => {
                                        return Err(Unmodelled {
                                            window: building,
                                            ..unmodelled("a left click there")
                                        });
                                    }
                                },
                            }
                        }
                    },
                    Under::Item(id::EXIT) => self.close(t),
                    // A disabled Split takes nothing (an ally's stack selected too: E24 M7 T8,
                    // R1-5); an enabled one's release the split mode.
                    Under::Item(id::SPLIT) => {
                        if self.split_enabled() && !self.split {
                            self.split = true;
                            self.line("split", String::from("1"));
                        }
                    }
                    Under::Item(item) if garrison::slot_of(item).is_some() => {
                        self.bar_click(t, item, point)?;
                    }
                    Under::Item(item) if bars::portrait_of(item).is_some() => {
                        self.portrait_click(t, item, point)?;
                    }
                    Under::Item(item) if (id::SLOTS..id::SLOTS + LIST_SLOTS).contains(&item) => {
                        self.slot_pressed(t, point)?;
                    }
                    // The list's arrow's click (0x5D47A9, 0x5D47DF), a disabled one's skipped.
                    Under::Item(item @ (id::UP | id::DOWN)) => {
                        if self.arrow_enabled(item) {
                            self.scroll(item);
                            self.changed(t);
                        }
                    }
                    Under::Item(item) if (AMOUNTS..=LAST_AREA).contains(&item) => {
                        let text = self.resource_help(item);
                        self.show(t, Popup::centred(false, text));
                    }
                    // What a left press does nothing on in the original (E24 M7 T8b, K9): no
                    // item (an empty list slot's place among them: `dialog_item_at` 0x5FF3E0
                    // skips it), [`left_nothing_item`]'s.
                    Under::Nothing => {}
                    Under::Item(item) if left_nothing_item(item) => {}
                    _ => return Err(unmodelled("a left click there")),
                }
            }
            // The release of a press that acted at once: nothing (the message 0x10's end, 0x5D4217).
            Input::Release(point) => self.pointer = point,
            Input::RightPress(point) => {
                self.pointer = point;
                self.mouse_over(t, point);
                let building = self.opening.town.map.building(point);
                self.pressed_on(t);
                let popup = match self.under(point) {
                    Under::View => building.and_then(|b| self.building_popup(b)),
                    Under::Item(id::HALL) => Some(self.describe(self.hall())),
                    Under::Item(id::FORT) => self.fort().map(|b| self.describe(b)),
                    Under::Item(item) if (id::SLOTS..id::SLOTS + LIST_SLOTS).contains(&item) => {
                        Some(Popup {
                            held: true,
                            shows: Shows::Quick(self.top + usize::from(item - id::SLOTS)),
                            ok: false,
                        })
                    }
                    Under::Item(item @ (id::UP | id::DOWN)) => {
                        let context = if item == id::UP { "up" } else { "down" };
                        let text = self
                            .opening
                            .texts
                            .text(KEYS[1], &Args::new().context(context));
                        Some(Popup::centred(true, text))
                    }
                    Under::Item(item) if (AMOUNTS..=LAST_AREA).contains(&item) => {
                        Some(Popup::centred(true, self.resource_help(item)))
                    }
                    Under::Item(item)
                        if (id::CELLS..id::CELLS + CELLS).contains(&item)
                            || (id::GROWTHS..id::GROWTHS + CELLS).contains(&item) =>
                    {
                        self.growth_box(item)
                    }
                    // The bars' (E24 M7 T6d3): a held window of the host's, or nothing.
                    Under::Item(item)
                        if bars::portrait_of(item).is_some()
                            || garrison::slot_of(item).is_some() =>
                    {
                        self.bar_right(t, item);
                        None
                    }
                    _ => return Err(unmodelled("a right press there")),
                };
                if let Some(popup) = popup {
                    self.show(t, popup);
                }
            }
            Input::RightRelease(point) => {
                self.pointer = point;
                if self.popup.as_ref().is_some_and(|p| p.held) {
                    self.hide(t);
                }
            }
            // The book's offer (E24 M7 T5c2): Yes (or the poor box's OK) at Enter's release, No
            // at Escape's.
            Input::KeyUp(Key::Return)
                if self.offer && self.popup.as_ref().is_some_and(|p| p.ok) =>
            {
                let yes = self
                    .popup
                    .as_ref()
                    .is_some_and(|p| matches!(p.shows, Shows::Ask { .. }));
                self.offer_gone(t, yes);
            }
            Input::KeyDown(Key::Escape) if self.offer => {
                if let Some(Popup {
                    shows: Shows::Ask { no, .. },
                    ..
                }) = &mut self.popup
                {
                    if !*no {
                        self.samples.press();
                    }
                    *no = true;
                    self.changed(t);
                }
            }
            Input::KeyUp(Key::Escape) if self.offer => {
                let no = matches!(
                    &self.popup,
                    Some(Popup {
                        shows: Shows::Ask { no: true, .. },
                        ..
                    })
                );
                if no {
                    self.offer_gone(t, false);
                }
            }
            Input::KeyDown(Key::Return) if self.popup.as_ref().is_some_and(|p| !p.held) => {
                if self.popup.as_ref().is_some_and(|p| !p.ok) {
                    self.samples.press();
                }
                self.popup = self.popup.take().map(|p| Popup { ok: true, ..p });
                self.changed(t);
            }
            Input::KeyUp(Key::Return) if self.popup.as_ref().is_some_and(|p| p.ok) => {
                self.hide(t);
            }
            Input::KeyDown(Key::Return | Key::Escape) if self.popup.is_none() => {
                if !self.exit_pressed {
                    self.samples.press();
                }
                self.exit_pressed = true;
                self.line(&format!("item {}", id::EXIT), String::from("7 4"));
                self.changed(t);
            }
            Input::KeyUp(Key::Return | Key::Escape) if self.popup.is_none() => {
                if self.exit_pressed {
                    self.close(t);
                }
            }
            Input::KeyDown(Key::Return | Key::Escape) | Input::KeyUp(Key::Return | Key::Escape) => {
                return Err(unmodelled("Enter or Escape over a box"));
            }
            Input::KeyDown(_) | Input::KeyUp(_) if self.popup.is_some() => {
                return Err(unmodelled("Up, Down or Space over a box"));
            }
            // Up, Down and Space act at the key's release (§7.13, T1b2b).
            Input::KeyDown(_) => {}
            Input::KeyUp(Key::Up | Key::Down) => {
                if let Some((place, top)) = self.switch_target(input) {
                    self.switch_to(t, place, top)?;
                }
            }
            Input::KeyUp(Key::Space) => self.swap(t)?,
        }
        Ok(())
    }

    /// A left press on a town list's slot at `point` (§7.8: at the press): the town there shown,
    /// unless it is the shown one; the list's top kept ([`Self::switch_target`]).
    fn slot_pressed(&mut self, t: u32, point: [i32; 2]) -> Result<(), Unmodelled> {
        match self.switch_target(Input::Press(point)) {
            Some((place, top)) => self.switch_to(t, place, top),
            None => Ok(()),
        }
    }

    /// A switch at `t` to the town at `place` of the list, its top `top` (§7.9, §7.13, §7.19): the
    /// next facts ([`Opening::after`]) the new town's (refused when they are another place's), its
    /// pieces loaded at once (their counters and shown flags), the list's place and top, the busy
    /// cursor (the mouse hidden from now: [`Self::switching`]); the status bar's item takes "Town
    /// Screen" (GENRLTXT 51) but is not drawn again before the load, so the screen keeps the
    /// hover's text; then the fades and the load ([`Self::clock`]).
    fn switch_to(&mut self, t: u32, place: usize, top: usize) -> Result<(), Unmodelled> {
        let next = self
            .after
            .pop_front()
            .filter(|next| next.place == Some(place))
            .ok_or_else(|| Unmodelled {
                at: t,
                what: format!("a switch to the town {place} without its facts"),
                window: None,
            })?;
        let before = (self.top, self.place);
        (self.top, self.place) = (top, Some(place));
        self.switch_begun(t, next, before);
        Ok(())
    }

    /// The switch to the town `next` begun at `t` (a list's, or since E24 M7 T6e4 a Castle Gate's
    /// jump), the list's top and place until its load `before`: the new town the screen's at once
    /// (its panel shown from the load: [`Self::taken`]; the old view's last draw stays on the
    /// screen), the busy cursor.
    fn switch_begun(&mut self, t: u32, next: Town<'a>, before: (usize, Option<usize>)) {
        let town = core::mem::replace(&mut self.opening.town, next).place;
        self.opening.vortex_looped();
        self.line("counters", self.counters());
        self.line("shown", self.shown());
        self.list_line();
        self.cursor.kind = ADVENTURE;
        self.cursor.frame = BUSY;
        self.cursor_line(t);
        self.switch = Some(Switch {
            at: t,
            shown: before,
            town,
        });
    }

    /// Space's release at `t` (`town_garrison_click` with 9, `town_swap_heroes` 0x5BE450): with
    /// both heroes standing the next facts ([`Opening::after`]) the town's with its heroes swapped
    /// (the view kept), nothing selected, the split mode off; else nothing (§7.13: a second Space
    /// did nothing in the recording, its open point T3's).
    fn swap(&mut self, t: u32) -> Result<(), Unmodelled> {
        if !self.both() || self.waiting {
            return Ok(());
        }
        self.take_after(t, "Space")?;
        self.moved_over = None;
        self.selected = None;
        self.portrait = None;
        if self.split {
            self.split = false;
            self.line("split", String::from("0"));
        }
        self.changed(t);
        Ok(())
    }

    /// A press's message at `t` (`town_screen_proc` 0x5D34B0): no building hovered, whichever the
    /// button and the item.
    fn pressed_on(&mut self, t: u32) {
        if self.hovered.take().is_some() {
            self.line("hovered", String::from("-1"));
            self.changed(t);
        }
    }

    /// The hall's icon's building: the first of the Village Hall, the Town Hall and the City Hall
    /// standing, else the Capitol (0x5D43EB).
    fn hall(&self) -> u8 {
        let standing = self.opening.town.buildings.standing;
        [10, 11, 12]
            .into_iter()
            .find(|b| standing.contains(b))
            .unwrap_or(13)
    }

    /// The fort's icon's building: the first of the Fort, the Citadel and the Castle standing,
    /// none without (0x5D44C9: nothing shows).
    fn fort(&self) -> Option<u8> {
        let standing = self.opening.town.buildings.standing;
        [7, 8, 9].into_iter().find(|b| standing.contains(b))
    }

    /// The description box of `building` (`town_building_description` with its title and extras,
    /// `message_box` style 4 centred, the building's picture).
    fn describe(&self, building: u8) -> Popup {
        let o = &self.opening;
        let faction = o.town.facts.faction;
        Popup {
            held: true,
            shows: Shows::Message {
                text: describe::text(faction, building, o.town.pond, o.texts),
                picture: Some(Picture::Building(building)),
                at: [-1, -1],
            },
            ok: false,
        }
    }

    /// The box a left click on `building` of the view shows when it opens no window (E24 M7 T6a3,
    /// design §7.37): the Blacksmith's without a visitor (GENRLTXT 274 with the Blacksmith's name,
    /// centred), a building's description as an OK box ([`describe::left`]), since E24 M7 T8b an
    /// empty Portal of Summoning's ([`PORTAL_EMPTY`]); none for any other.
    fn left_box(&self, building: u8) -> Option<Popup> {
        let o = &self.opening;
        let facts = &o.town.facts;
        // The Artifact Merchants or the Freelancer's Guild without a visitor (E24 M7 T6e3).
        if let Some(refusal) = self.market_refusal(building) {
            return Some(refusal);
        }
        // A Dungeon's Portal of Summoning that holds nothing (E24 M7 T8b, R4: `town_portal_hire`
        // 0x5D2A0C, TCOMMAND 30 in an OK box, no dialog); one that holds a creature opens its
        // hire ([`Screen::windows_at`]).
        if facts.faction == DUNGEON && building == PORTAL && facts.portal.is_none() {
            return Some(Popup::centred(
                false,
                o.texts.text(PORTAL_EMPTY, &Args::new()),
            ));
        }
        // A Conflux's Magic University without a student (E24 M7 T6e1, `town_university_open`
        // 0x5D2E47): building 21's description in an OK box, no dialog.
        if facts.faction == CONFLUX && building == UNIVERSITY && self.student().is_none() {
            return Some(Popup {
                held: false,
                ..self.describe(building)
            });
        }
        // An Inferno's Castle Gate without a visitor (E24 M7 T6e4, `town_castle_gate_click`
        // 0x5D3B73: GENRLTXT 127, no picture, centred).
        if gate::stands(facts, building) && facts.visitor.hero.is_none() {
            return Some(Popup::centred(
                false,
                o.texts.text(gate::NO_VISITOR, &Args::new()),
            ));
        }
        if smith::sells(facts.creatures, building) && facts.visitor.hero.is_none() {
            let name = describe::name(facts.faction, smith::BLACKSMITH, o.texts);
            let text = o
                .texts
                .text(smith::KEYS[0], &Args::new().text("name", &name));
            return Some(Popup::centred(false, text));
        }
        describe::left(facts.faction, building).then(|| Popup {
            held: false,
            ..self.describe(building)
        })
    }

    /// What a right press on `building` of the view shows ([`describe::press`]): its description
    /// box, a dwelling's popup of a creature the town has, or nothing.
    fn building_popup(&self, building: u8) -> Option<Popup> {
        let o = &self.opening;
        let facts = &o.town.facts;
        match describe::press(facts.faction, building, &facts.creatures.hordes)? {
            Press::Describe(b) => Some(self.describe(b)),
            Press::Dwelling(index) => facts.creatures.at(index).map(|_| Popup {
                held: true,
                shows: Shows::Dwelling(index),
                ok: false,
            }),
        }
    }

    /// Whether the town list's arrow `item` is enabled (`town_screen_list_update`: the up one
    /// above the top, the down one below the last three).
    fn arrow_enabled(&self, item: u16) -> bool {
        if item == id::UP {
            self.top > 0
        } else {
            self.top + usize::from(LIST_SLOTS) < self.opening.towns
        }
    }

    /// The command of the arrow `item` released over it (`town_screen_proc`'s 0x98 and 0x99): the
    /// list's top up or down one, the list and the screen refreshed (only an enabled arrow is
    /// pressed, and nothing moves the top while it is held).
    fn scroll(&mut self, item: u16) {
        if item == id::UP {
            self.top -= 1;
        } else {
            self.top += 1;
        }
        self.list_line();
    }

    /// The long text of the resource bar's item `item` (an amount, the date or an area).
    fn resource_help(&self, item: u16) -> String {
        let n = if item >= AREAS {
            item - AREAS
        } else {
            item - AMOUNTS
        };
        let context = RESOURCES.get(usize::from(n)).copied().unwrap_or_default();
        self.opening
            .texts
            .text(KEYS[0], &Args::new().context(context))
    }

    /// The growth box of the cell of `item` (a cell or its text: `town_screen_proc` 0x5D438B and
    /// 0x5D4652, the same cell's): its right-click text and its creature, asked at the cell's right
    /// edge and top; none for the eighth (the switch ends at the seventh) or a hidden cell.
    fn growth_box(&self, item: u16) -> Option<Popup> {
        let cell = if item >= id::GROWTHS {
            item - id::GROWTHS
        } else {
            item - id::CELLS
        };
        if cell == CELLS - 1 {
            return None;
        }
        let growth = self
            .opening
            .town
            .growths
            .get(usize::from(cell))
            .copied()
            .flatten()?;
        let panel = self.opening.panel;
        // A layout without the cell's item: centred.
        let at = panel
            .item(id::CELLS + cell)
            .and_then(Item::area)
            .map_or([-1, -1], |([x, y], [w, _])| {
                [panel.place[0] + x + w, panel.place[1] + y]
            });
        let text = growth::text(&growth, self.opening.town.facts.faction, self.opening.texts);
        Some(Popup {
            held: true,
            shows: Shows::Message {
                text,
                picture: Some(Picture::Creature(growth.creature)),
                at,
            },
            ok: false,
        })
    }

    /// The popup `popup` shown at `t`: the topmost dialog; a message box's default cursor at the
    /// mouse (`message_box` sets it; the quick view and a dwelling's popup leave the cursor's type).
    fn show(&mut self, t: u32, popup: Popup) {
        let message = popup.message();
        self.put_box(popup);
        if message {
            self.line("top", String::from("message"));
            self.cursor = Cursor {
                kind: DEFAULT,
                frame: 0,
                at: drawn_at(self.opening.bugs, self.pointer),
            };
            self.cursor_line(t);
        } else {
            self.line("top", String::from("other"));
            self.changed(t);
        }
    }

    /// The popup gone at `t`: the town the topmost again; after a message box its cursor back at
    /// the mouse, and after an OK box the hover run again there (a held popup's release runs none:
    /// the press's move ran it, design §7.18).
    fn hide(&mut self, t: u32) {
        let (message, held) = self
            .popup
            .take()
            .map_or((false, false), |p| (p.message(), p.held));
        self.line("top", String::from("town"));
        if message {
            self.cursor = Cursor {
                kind: ADVENTURE,
                frame: ARROW,
                at: drawn_at(self.opening.bugs, self.pointer),
            };
            self.cursor_line(t);
        } else {
            self.changed(t);
        }
        // The visit's next box at once (E24 M7 T3a2: `town_visit_buildings`' next call, no
        // procedure between), or a level-up's dialog (T6d3).
        if message && self.visit_next(t) {
            return;
        }
        // A refused move's box (E24 M7 T3b): the click's end, then the hover at its point.
        if let Some(point) = self.ending.take() {
            self.end_click(t);
            self.hover(t, point);
            return;
        }
        // A click's box (E24 M7 T6a3: a building's description, the Blacksmith's): no hover at its
        // close (recorded: `smith-castle`'s status bar keeps the click's text where the mouse moved
        // during the dialog).
        if core::mem::take(&mut self.clicked_box) {
            // The market's refusal (E24 M7 T6e3, 0x5D3D67): the click's end after it.
            if core::mem::take(&mut self.refusal) {
                self.end_click(t);
            }
            return;
        }
        if !held {
            self.hover(t, self.pointer);
        }
    }

    /// The screen ended by the host at the next millisecond for a message the network kept on
    /// another player's turn (E24 M8 T5b2c3c, design-m8 §8.28; MCL-Q104 (b)): every box and window
    /// over it gone with its cancel (none of them changes anything on such a turn: E24 M8
    /// T5b2c3b), a switch, a show or a held button dropped, then the screen's end as Exit's (the
    /// original's town screen ends at a held message as at Exit's command and the turn's time,
    /// 0x5D32C7). Nothing once it ended.
    pub fn cancel(&mut self) {
        if self.closed.is_some() {
            return;
        }
        self.now += 1;
        let t = self.now;
        self.popup = None;
        self.described = None;
        self.visit.clear();
        self.window = None;
        self.asking = None;
        self.over_hire = false;
        self.hall = None;
        self.show = None;
        self.built = None;
        self.hired = false;
        if let Some(windows::Opened::Transformer(open)) = &mut self.opened {
            let played = core::mem::take(&mut open.played);
            self.cut(played);
        }
        self.opened = None;
        self.offer = false;
        self.switch = None;
        self.held = None;
        self.exit_pressed = false;
        self.ending = None;
        self.clicked_box = false;
        self.refusal = false;
        self.close(t);
    }

    /// The screen ended at `t` (`town_screen_done`: the map's on top). What the closing message's
    /// frame step did at `t` is not seen: the recording reads the town manager's numbers only
    /// while it holds its dialog, gone at that millisecond (`castle-return`'s step at 450).
    fn close(&mut self, t: u32) {
        self.closed = Some(t);
        // Exit's state drawn up at its click's release neither (`hold-list`'s 1 550).
        self.lines.retain(|(at, kind, _)| {
            *at != t || !matches!(kind.as_str(), "due" | "counters" | "item 30720")
        });
        self.line("top", String::from("map"));
    }

    /// The item under `point`.
    fn under(&self, point: [i32; 2]) -> Under {
        hover::under(
            self.opening.panel,
            self.opening.bar,
            self.opening.towns,
            point,
        )
    }

    /// Whether a right press at `point` is the town screen's own held box (E24 M7 T8, R4-4: play's
    /// host passes it on, the bars' being [`Self::ask`]'s): over the view (its building's
    /// description box or dwelling's popup, nothing where none shows) or over an item of
    /// [`right_item`]'s, with nothing over the screen (no window, box, switch, build's show, hall,
    /// fort's window or guild).
    #[must_use]
    pub fn right_own(&self, point: [i32; 2]) -> bool {
        let free = self.window.is_none()
            && self.popup.is_none()
            && self.switch.is_none()
            && self.show.is_none()
            && self.hall.is_none()
            && self.opened.is_none()
            && self.held.is_none();
        free && match self.under(point) {
            Under::View => true,
            Under::Item(item) => right_item(item),
            Under::Nothing => false,
        }
    }

    /// The samples it started since they were last taken, by their WAVs' names, each played
    /// once: its buttons' press samples (E24 M7 T8b, `h3_ui::press`: a button the
    /// mouse puts down, again as it comes back onto it (E24 M7 T9, [`held`]), a button's key, a
    /// box's OK, Yes and No by their keys), then a build's show's
    /// `buildtwn` ([`BUILD_SAMPLE`]) and the Transformer's conversion's death sound
    /// ([`TransformerFacts::deaths`]); taken. A window of the host's over it keeps its own.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.samples.take();
        sounds.append(&mut self.started);
        sounds
    }

    /// The samples it cut since they were last taken, by their WAVs' names (E24 M7 T9: the
    /// Transformer's conversions' at its dialog's end; E24 M6 T9, a build's where its wait ended before
    /// it: the focus lost, or it outlasted the wait's most); taken.
    pub fn ended(&mut self) -> Vec<String> {
        core::mem::take(&mut self.ended)
    }

    /// The samples `names` cut, one not taken yet not played at all.
    fn cut(&mut self, names: Vec<String>) {
        self.started.retain(|name| !names.contains(name));
        self.ended.extend(names);
    }

    /// The mouse's move to `point` at `t` (`town_screen_proc` 0x5D4882): the hover where it is over
    /// another item, or building of the view, than the last move found (+0x194); within the same
    /// one nothing, its text and outline as they are (E24 M7 T6e4, recorded, `gate-jump`'s 1 600:
    /// the gate clicked again after the jump, whose end emptied the status bar with the hover at no
    /// item, names it no more).
    fn mouse_over(&mut self, t: u32, point: [i32; 2]) {
        let over = match self.under(point) {
            Under::View => (self.opening.town.map.building(point)).map_or(-1, i32::from),
            Under::Item(item) => i32::from(item),
            Under::Nothing => -1,
        };
        if self.moved_over == Some(over) {
            self.seen = point;
            return;
        }
        self.moved_over = Some(over);
        self.hover(t, point);
    }

    /// The hover at `point` (the move's message), the list's slots by its top now; over a bar's
    /// slot the garrison logic's text and mode ([`Self::bar_hover`]), over Split its text with the
    /// selected stack.
    fn hover(&mut self, t: u32, point: [i32; 2]) {
        self.seen = point;
        let under = self.under(point);
        let o = &self.opening;
        let facts = Facts {
            top: self.top,
            ..o.town.facts
        };
        let mut hovered = hover::hover(under, &o.town.map, &facts, point, o.texts);
        self.mode = Mode::None;
        match under {
            Under::Item(item) => {
                if let Some(target) = garrison::slot_of(item) {
                    let (status, mode) = self.bar_hover(target);
                    hovered.status = status;
                    self.mode = mode;
                } else if let Some(bar) = bars::portrait_of(item) {
                    let (status, mode) = self.portrait_hover(bar);
                    if status.is_some() {
                        hovered.status = status;
                    }
                    self.mode = mode;
                } else if item == id::SPLIT {
                    let source = self.selected.and_then(|s| self.named(s));
                    let named = source.as_ref().map(Self::lend);
                    hovered.status = Some(self.hints.split(named.as_ref()));
                }
            }
            Under::View | Under::Nothing => {}
        }
        if hovered.building != self.hovered {
            self.hovered = hovered.building;
            let value = hovered.building.map_or(-1, i32::from);
            self.line("hovered", format!("{value}"));
        }
        if let Some(status) = hovered.status
            && status != self.status
        {
            self.status = status;
            self.changed(t);
        }
    }

    /// The stack in `slot` of a bar ([creature, count]), none for an empty one or a bar without an
    /// army.
    fn stack(&self, (bar, slot): (Bar, u8)) -> Option<[i32; 2]> {
        let facts = &self.opening.town.facts;
        let side = match bar {
            Bar::Upper => facts.garrison,
            Bar::Lower => facts.visitor,
        };
        side.army?
            .get(usize::from(slot))
            .copied()
            .filter(|&[creature, _]| creature >= 0)
    }

    /// The stack in `slot` with its names (its creature's singular and plural), none as
    /// [`Self::stack`].
    fn named(&self, slot: (Bar, u8)) -> Option<(i32, i64, String, String)> {
        let [creature, count] = self.stack(slot)?;
        // A stack's creature is not below 0: it has its names.
        let (singular, plural) = hover::names(creature, self.opening.texts).unwrap_or_default();
        Some((creature, i64::from(count), singular, plural))
    }

    /// A named stack lent as the garrison logic takes it.
    fn lend((creature, count, singular, plural): &(i32, i64, String, String)) -> Named<'_> {
        Named {
            creature: *creature,
            count: *count,
            singular,
            plural,
        }
    }

    /// The garrison logic over the bar slot `target` (`town_screen_hover`: with a stack of the
    /// current player's bar selected `town_garrison_hover` 0x5C7400, else
    /// `town_garrison_hover_other` 0x5C8080): its text (none on a bar without an army with nothing
    /// selected: the text stays) and mode. The last stack (with a town, E09 T21's 0x5C7436): the
    /// selected bar's only stack with the target in the other bar, the lower bar's or the upper's
    /// with a garrison hero; the split argument the split mode. Since E24 M7 T4d2 (design-m7
    /// §7.30) the owner tests (an ally's town: its upper bar another player's): a stack of another
    /// player's bar selected (`town_screen_hover`'s own test, 0x5C7A5E and 0x5C7B53: the selected
    /// slot itself too, so an ally's stack is never viewed; E24 M7 T9, recorded, `ally-hero`), or a
    /// held target in a bar of another owner than the selected's (0x5C74EE, 0x5C7700), the hover
    /// with nothing selected: its select; the same creature there not merged but taken the
    /// empty target's way (0x5C7532); an empty target the same for any bar (a move or split into
    /// another player's empty slot).
    fn bar_hover(&self, target: (Bar, u8)) -> (Option<String>, Mode) {
        let facts = &self.opening.town.facts;
        let held = self.named(target);
        let held = held.as_ref().map(Self::lend);
        let source = self.selected.and_then(|s| self.named(s).map(|n| (s, n)));
        let foreign = |bar: Bar| facts.foreign(bar);
        let other = |held: Option<&Named<'_>>| {
            let (text, mode) = self.hints.other(target.0, held);
            (Some(text), mode)
        };
        if let Some((selected, _)) = source
            && (foreign(selected.0) || (held.is_some() && foreign(selected.0) != foreign(target.0)))
        {
            return other(held.as_ref());
        }
        let Some((selected, source)) = source else {
            let side = match target.0 {
                Bar::Upper => facts.garrison,
                Bar::Lower => facts.visitor,
            };
            if side.army.is_none() {
                return (None, Mode::None);
            }
            let (text, mode) = self.hints.other(target.0, held.as_ref());
            return (Some(text), mode);
        };
        let army = match selected.0 {
            Bar::Upper => facts.garrison.army,
            Bar::Lower => facts.visitor.army,
        };
        let stacks = army
            .unwrap_or_default()
            .iter()
            .filter(|[creature, _]| *creature >= 0)
            .count();
        let kept = selected.0 == Bar::Lower || facts.garrison.hero.is_some();
        let last = stacks == 1 && target.0 != selected.0 && kept;
        let (text, mode) = self.hints.selected(
            &Self::lend(&source),
            (selected == target, held.as_ref()),
            self.split,
            last,
        );
        (Some(text), mode)
    }

    /// A cursor line at `t` (the screen changed).
    fn cursor_line(&mut self, t: u32) {
        let [x, y] = self.cursor.at;
        let value = format!("{} {} {x} {y}", self.cursor.kind, self.cursor.frame);
        self.line("cursor", value);
        self.changed(t);
    }

    /// The list's line: its top and the shown town's place (−1 none).
    fn list_line(&mut self) {
        let place = self.place.and_then(|p| i64::try_from(p).ok()).unwrap_or(-1);
        self.line("list", format!("{} {place}", self.top));
    }

    /// The pieces' counters as the timelines list them.
    fn counters(&self) -> String {
        numbers(self.opening.town.view.pieces.iter().map(|p| p.counter))
    }

    /// The pieces' shown flags as the timelines list them.
    fn shown(&self) -> String {
        numbers(
            self.opening
                .town
                .view
                .pieces
                .iter()
                .map(|p| u32::from(p.shown)),
        )
    }

    /// A line at now; a line from the load on changes the screen but `due`'s, `top`'s and
    /// `music`'s.
    fn line(&mut self, kind: &str, value: String) {
        let t = self.now;
        if t >= LOAD && !matches!(kind, "due" | "top" | "music") {
            self.changed(t);
        }
        self.lines.push((t, String::from(kind), value));
    }

    /// The screen changed at `t`.
    fn changed(&mut self, t: u32) {
        if t >= LOAD && self.changes.last() != Some(&t) {
            self.changes.push(t);
        }
    }
}

/// Where the cursor is drawn for the mouse at `point`: there, or (the original's drawing bug)
/// its x rounded down to even.
fn drawn_at(bugs: Bugs, [x, y]: [i32; 2]) -> [i32; 2] {
    match bugs {
        Bugs::Fixed => [x, y],
        Bugs::Original => [x & !1, y],
    }
}

/// Numbers joined by spaces.
fn numbers(values: impl Iterator<Item = u32>) -> String {
    values.map(|v| format!("{v}")).collect::<Vec<_>>().join(" ")
}

/// The kinds of a timeline's lines the model gives (the rest are the harness's alone).
pub const KINDS: [&str; 12] = [
    "due",
    "counters",
    "shown",
    "hovered",
    "list",
    "split",
    "cursor",
    "top",
    "item 30720",
    "music",
    "creatures",
    "machine",
];

/// A recorded timeline's lines of the [`KINDS`]: (ms, kind, value), in order.
#[must_use]
pub fn recorded(timeline: &str) -> Vec<(u32, String, String)> {
    let mut out = Vec::new();
    for line in timeline.lines() {
        let Some((at, rest)) = line.split_once(' ') else {
            continue;
        };
        let Ok(at) = at.parse::<u32>() else {
            continue;
        };
        let kind = KINDS.iter().find(|k| {
            rest.strip_prefix(*k)
                .is_some_and(|v| v.is_empty() || v.starts_with(' '))
        });
        if let Some(kind) = kind {
            let value = rest[kind.len()..].trim_start();
            let value = match *kind {
                // The topmost dialog's kind without its vtable.
                "top" => value.split(' ').next().unwrap_or_default(),
                _ => value,
            };
            out.push((at, String::from(*kind), String::from(value)));
        }
    }
    out
}

/// The screen's recorded digests: (ms, digest), `-` where the harness left it out.
#[must_use]
pub fn screens(timeline: &str) -> Vec<(u32, String)> {
    timeline
        .lines()
        .filter_map(|line| {
            let (at, rest) = line.split_once(' ')?;
            let at = at.parse().ok()?;
            let mut parts = rest.split(' ');
            (parts.next() == Some("screen")).then_some(())?;
            Some((at, String::from(parts.nth(4)?)))
        })
        .collect()
}

/// Where `ours` differs from `recorded` (both [`recorded`]'s shape): for each kind, the values
/// in effect at 0 for the opening's memory (`due`, `counters`, `shown`, `hovered`), then at each
/// millisecond from the load (150) to `until` (the screen's end, or the sequence's) at which
/// either changes. Empty when they agree.
#[must_use]
pub fn differences(
    recorded: &[(u32, String, String)],
    ours: &[(u32, String, String)],
    until: u32,
) -> Vec<String> {
    let mut out = Vec::new();
    for kind in KINDS {
        let of = |lines: &[(u32, String, String)]| -> BTreeMap<u32, String> {
            lines
                .iter()
                .filter(|(at, k, _)| k == kind && *at <= until)
                .map(|(at, _, v)| (*at, v.clone()))
                .collect()
        };
        let (theirs, mine) = (of(recorded), of(ours));
        let at = |map: &BTreeMap<u32, String>, t: u32| -> Option<String> {
            map.range(..=t).next_back().map(|(_, v)| v.clone())
        };
        let mut times: BTreeSet<u32> = theirs
            .keys()
            .chain(mine.keys())
            .copied()
            .filter(|&t| t >= LOAD)
            .collect();
        times.insert(LOAD);
        if kind != "cursor" && kind != "top" && kind != "item 30720" {
            times.insert(0);
        }
        for t in times {
            let (a, b) = (at(&theirs, t), at(&mine, t));
            if a != b {
                out.push(format!(
                    "{t} {kind}: ours {}, recorded {}",
                    b.as_deref().unwrap_or("none"),
                    a.as_deref().unwrap_or("none")
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
