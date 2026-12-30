//! The map over time (E24 M2 T2 and T3a, *provisional*): the original's adventure loop on a clock
//! of whole milliseconds, for the map standing still, the view scrolling and the selected hero
//! walking (`docs/epics/E24-design.md` §3.1, §3.4, §3.5), from a sequence's start and the player's
//! actions at their milliseconds. Each millisecond gives a [`State`]: what the original's memory
//! holds (the view's corner, the objects' frame steps, the palette steps, the cursor, the selected
//! hero, its walk's drawing and the path's arrows; since E24 M3 T4b its movement points) and what
//! its screen shows (the view and, since E24 M3 T3b, the minimap as last drawn, since T4b the hero
//! and town lists as last shown, and the cursor); [`lines`] writes the recorded timeline's lines
//! from them (design §3.2).
//! The cursor over the view is M3's: [`Unplayable`].
//!
//! Per millisecond, as the managers' loop takes it (§3.1): the palette tick when due, the mouse
//! poll when due (the cursor's point), then the idle message (the edge scroll, then the idle
//! step's redraw when due), then each action given at that millisecond as its message (the edge
//! scroll before each, §3.4). The comparisons give the actions after the millisecond's idle turns,
//! as the harness gives its inputs (`h3map.py frames`); the window (T4) takes them the same way.
//!
//! A walk (§3.5, M2 T3a) takes time inside one action: a direction key steps the selected hero
//! (`adventure_key_down` 0x408E97), a second click on the path's destination walks the path
//! (`hero_move_loop` 0x407B80). Its frames wait for their times (`wait_until` 0x4F82F0), whose
//! turns run only the tick (the poll and the palettes): no idle redraw, no edge scroll, the actions
//! given meanwhile waiting. The hero walks given tiles (M2: the path the original showed, from the
//! recording; M4 and M5: the engine's path and move), never a path of the client's own.
//!
//! The status window (E24 M3 T5b2, design §4.9) is chosen again at the end of every view's draw
//! (`status_window_choose` 0x415DE0 from `adventure_view_draw` 0x40F861) and, forced, at a hero's
//! selection and after a key's step: a kind asked for a time ([`Start::asked`]) gives way to the
//! selection's window once its end has come; the date's window steps its picture's frame at a draw
//! at least the tables' step after the last, up to its last frame, and plays the day's sound when
//! built.
//!
//! The turn's end and the next day (E24 M4 T1a, design §5.1, *provisional*): End Turn's command
//! asks Move Reminder's question while a hero can still move (a message box, `h3_ui::message`,
//! laid out by the adapter: [`Start::question`]); the turn's change is the next of
//! [`Start::turns`] (a recording's `[[turn]]`, from Part B the engine's events), drawn in that
//! millisecond as `player_turn_start` 0x4CC7D0 draws the next day, with the week's or the month's
//! message over it at a week's start. While a box is open the map stands still (the tick runs, the
//! week's box steps the date's window behind it); its buttons take the mouse and its keys.
//!
//! A computer player's turn in the viewer's sight (E24 M4 T1b2, design §5.2, *provisional*): a turn
//! whose status window is another player's (kind 5) is a computer's, played from its facts
//! ([`NextTurn::walks`]: its heroes' steps as a recording shows them; Part B the engine's). Its
//! start disables four buttons and shows the shield in the minimap's place, the lists staying the
//! viewer's; each hero is selected (the view centred on it when the viewer sees it) and walks its
//! steps, a step the viewer sees drawn as a human's at Computer Walk Speed and one it does not see
//! taking no time; kind 5 steps its sand and glass. Its end starts the next turn. The single draws
//! of a step at speed 4 take no time either: the loop keeps them ([`Loop::take_held`]) for the
//! window, which shows each on its own clock.
//!
//! The finds told (E24 M4 T2a2, design §5.3, *provisional*): a walk's end on the entrance of a
//! find ([`Start::finds`], laid out by the adapter from `crate::finds`) opens its box in that
//! millisecond, the input queue emptied; told again, the find's later box. The scenario's test at
//! the viewer's turn's end (`scenario_condition_met` 0x4F2CE0): heroes but no town, the days
//! without a town become the tables' count with its warning ([`Start::town`]), the turn's change
//! going on at the box's close; counted down at each turn's end, they are told at each later
//! human day's start. Part B: a key's step onto a pile or an artifact visits it from beside
//! ([`Found::taken`]): a pile's kind 6 asked for the tables' time, an artifact's box; then the
//! object taken off the map, the view's middle dissolved into the view without it in eight
//! steps ([`Draw::dissolve`]), the map stopped meanwhile; an event's boxes one after another, the
//! resources shown as their box opens.
//!
//! The questions (E24 M4 T2b2 part A1, design §5.4, *provisional*): a find's [`Question`] (laid
//! out by the adapter from `crate::asks`) opens after its first boxes, on its entrance or from
//! beside ([`Found::blocks`]: a guarded pile, an artifact), the status window built again first
//! where its handler does; its Cancel ends the visit, its OK shows its [`Answer`]'s boxes and then
//! what the panels show, or is refused where the answer is not built ([`Unplayable::Answer`]).
//! Since part A2 the Cancel's [`Question::no`] is an answer too (a monster's flight asked next, the
//! monster taken), and an answer may take its object off the map with its sound
//! ([`Answer::taken`]: the dissolve), build the status window again and reveal terrains
//! ([`Draw::revealed`]: the view and the minimap drawn again).
//!
//! A level-up's choice (E24 M4 T2c, design §5.5, *provisional*): the experience a visit gives
//! ([`Gain::experience`]: the Learning Stone's, a chest's, an event's rewards) takes the selected
//! hero to the levels it reaches (the tables' thresholds, from [`Start::experience`]); each
//! level's dialog ([`Start::level_ups`], laid out by the adapter from `crate::levels`: the
//! recording's facts, Part B the engine's) opens with its sound where the visit's handler calls
//! `hero_level_up` 0x4DA720 (after the visit's boxes; a chest's after its dissolve), the next in
//! the millisecond the last closes; its keys 1 and 2 ([`Action::Offer`]) or a click on a picture
//! or its frame choose an offer, its OK (Enter and Escape) closes it; after the last the primary
//! skills raised are shown and the mouse looked at again.
//!
//! A flag raised (E24 M4 T2d1, design §5.6, *provisional*): a find's [`Found::flag`] makes its
//! object the visitor's in memory ([`Owners`]: a mine's and a Lighthouse's after their box, a
//! dwelling's before its hire), drawing nothing; the visit's end draws the minimap
//! (`visit_and_update` 0x4AAAA0) with the object's new colour ([`Minimap::owners`]), the view's
//! next draw its flag ([`Draw::owners`]: the idle step's at the box's close); since E24 M5 T8
//! (R2-2) the mouse-over's owner too (a hint or a cursor over the object after its visit). Since
//! E24 M5 T9c2 (design §5.44) the hero's slot after a find's visit too, and Move Hero and Next
//! Hero by the step's end's test (a movement object's points). *Not built:* the rest of
//! `visit_and_update`'s redraws (the lists' other items, the status window, the resource bar:
//! nothing they show changes in the recordings). On a record (E24 M4 T4b2) the flag is the
//! record's (`ObjectFlagged`, in its colour).
//!
//! The mouse-over through the view (E24 M5 T8, the reviewer's R2-2, *provisional*): the view's
//! start's ([`Start::hover`]) kept current as the view changes it: a step's or an answer's
//! revealed tiles explored, an object taken off the map off its tiles (what lies under it, as the
//! start found it), a flag raised, the map's heroes where the loop has them. In play a walk's
//! (and an answer's) reveal lays what it shows of the map's objects over the map's at its first
//! step ([`Sighted`], R2-10: the engine's, not the map file's).
//!
//! A boat boarded and left (E24 M4 T2d2, design §5.7, *provisional*): a human's step onto an
//! empty boat ([`Boats::empty`]) dissolves the hero off the land before its animation
//! (`hero_loss_effect` 0x4ACBB0: the view drawn without it, [`Draw::hidden`]), the step then
//! drawn with nothing lifted; at its end the boat is taken off the map and lifted as the hero's
//! picture ([`Boats::sailed`]: its group by the boat's facing, mirrored by the hero's, MCL-Q35). A
//! step from a boat onto land ([`Start::water`]) puts the boat back on the water first, steps with
//! nothing lifted and at its end dissolves the hero in on the land. Both visits end with
//! `visit_and_update`'s redraws (the minimap, the lists, the status window, the buttons). On a
//! record (E24 M4 T4b2, design §5.15) the record's boarding or landing ([`Move::sea`]) decides in
//! place of the boats and the water; the dissolve's view draw shows the status window it chose at
//! once (the date's step), and the points are the engine's: with the Admiral's Hat the new surface's
//! share, the hero moving on ([`Loop::moored`]; E24 M6 T9). *Not built:* a find on the tile landed on. The mouse-over's boats follow the map's since E24 M6 T8
//! ([`Hover::moor`]).
//!
//! A spell cast on the map (E24 M4 T2d3, design §5.8, *provisional*): the cast button's command
//! lifts and centres the selected hero, shows the view and opens the spell book ([`State::book`];
//! its screens are M5's), during which only the tick runs; a click closes it and casts the next of
//! [`Start::casts`] (a recording's facts, from Part B the engine's). Summon Boat: the boat moved
//! taken off its tile, its box dissolved when it lay in the view; the boat put beside the hero
//! with the spell's sound, its box dissolved in from the back buffer's picture
//! ([`Dissolve::from`]); at the end the cost spent (the hero list's slot drawn, MCL-Q14 in both
//! profiles), the status window built again and the map's redraw due since the book opened. Since
//! E24 M6 T5d1 (design-m6 §6.23) the casts without a target's other cases: the ground's refusals'
//! and Fly's and Summon Boat's boxes (`crate::casts::CastBox`, a failed draw's cost spent at its
//! close), Fly's and Water Walk's cast or nothing in the click's millisecond; since T5d2a
//! (design-m6 §6.24) Town Portal's four refusals below Advanced, boxes too; since T5d2b1
//! (design-m6 §6.25) its landing on the nearest town (`hero_relocate` 0x41D930: the hero on the
//! entrance, still lifted, the view's corner moved and the tiles revealed in the click's
//! millisecond, the view's rectangle dissolved in, the minimap and the cost at the dissolve's end).
//! Since T5e (design-m6 §6.27) Dimension Door's and Scuttle Boat's target dialogs, since T5e part
//! B (design-m6 §6.28) Town Portal's town list from Advanced (`h3_ui::town_gate`: a town chosen
//! and OK'd lands as below Advanced, the Cancel shows nothing and costs nothing).
//! Since E24 M6 T9 (design-m6 §6.58) the wait for the spell's sound (`sounding`), the key V and a
//! right press's popups (`popups`). *Not built:* the book's own screens and inputs in a recording
//! (play's book since E24 M6 T5c2).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use h3_map::model::Pos;
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_ui::edit::{Caret, Edit};
use h3_ui::message::{self as boxes, Key, MessageBox, Open, Outcome};
use h3_ui::shipyard::{Answer as ShipyardAnswer, Open as ShipyardOpen};
use h3_ui::town_gate::{Answer as TownGateAnswer, Open as TownGate};
use h3_ui::ui::Item;

use crate::asks::{Fade, Reveal};
use crate::casts::{
    CLOSED, CastBox, DIMENSION_DOOR, DISGUISE, FLY, SCUTTLE_BOAT, SUMMON_BOAT, TOWN_PORTAL,
    VIEW_AIR, VIEW_EARTH, VISIONS, WATER_WALK,
};
use crate::clock::{Chat, ChatLine, ClockArt, Line, Said};
use crate::finds::{FindArt, Gain, HeroShown, Lists, pickup};
use crate::hover::{self, Hint, Hover, PanelItems, Selection};
use crate::layout::{AdventureLayout, DIRECTIONS};
use crate::levels::{self, LevelArt};
use crate::lists::{SLOTS, top_showing};
use crate::live::{
    Arrow, Attacking, Boat, Buttons, Cast, Chosen, ChosenHero, ChosenTown, Covered, Date,
    DateStatus, Drawn, Facing, FoundStatus, HeroStatus, Kingdom, KingdomHero, KingdomStatus,
    KingdomTown, Live, LiveBoat, Selected, Stack, Status, Summoned, TownListed, Turn, TurnStatus,
};
use crate::minimap::{MinimapArt, divided};
use crate::notice::Notice;
use crate::panels;
use crate::picks::Picks;
use crate::popup::{Popup, PopupAsked};
use crate::reach::{
    AnswerAsked, AnswerKey, BattleAsked, BookAsked, Closing, Fought, HeroAsked, HiddenAsked,
    Hosted, LevelAsked, Pick, Reach, RevisitAsked, ShipyardAsked, Stand, TargetAsked, ThievesAsked,
    TownAfter, TownAsked, TownOpened, WalkAsked,
};
use crate::scene::ViewAt;
use crate::sequence::DEFAULT_COMPUTER_SPEED;
use crate::sound::{Cue, Sound, TileSounds};
use crate::status::{DateArt, OtherArt};
use crate::tables::{CastArt, Tables, WalkArt};
use crate::turn::{self, TurnArt};

use sounding::{Sample, Sounded, Sounding};

/// The mouse manager's type of the adventure cursor (`cursor_defs` 0x67FF38: 1, `cradvntr.def`),
/// the timeline's `cursor` lines' first number.
pub const CURSOR_TYPE: u32 = 1;

/// The mouse manager's type of the default cursor (0, `crdeflt.def`): a message box's (E24 M4
/// T1a, `mouse_set_cursor(0, 0)` at 0x4F74AC).
pub const DEFAULT_CURSOR: u32 = 0;

/// The mouse manager's type of the combat cursor (2, `crcombat.def`; E24 M4 T5b2, design §5.21):
/// `battle_start` 0x462A20 sets it at the black before the battle's fade in.
pub const BATTLE_CURSOR: u32 = 2;

/// The mouse manager's type of an artifact held on the cursor (4, `artifact.def`, its frame the
/// artifact's number; E24 M6 T3c2b2, design-m6 §6.14): the hero screen's pick-up sets it
/// (`mouse_set_cursor(artifact, 4)` 0x4DDF41), drawn centred on the mouse.
pub const ARTIFACT_CURSOR: u32 = 4;

/// A fade's step, ms (`screen_fade_out` 0x6030E0: each step 50 ms of the clock after the last
/// began; the fade in, `screen_fade_in` 0x6032E0 not read, observed so: E27 design §32.2).
pub const FADE_MS: u32 = 50;

/// A [`Switch`]'s shift that shows black (E24 M4 T5b2).
pub const FADE_BLACK: u8 = u8::MAX;

/// The palettes' next cycle after the map comes back from a battle, ms (E24 M4 T5b2,
/// *provisional*: as recorded, `battle-won` at 730, `battle-mine` at 1730; the harness writes the
/// pending step back across the battle, design §5.19).
const BACK_CYCLE_MS: u32 = 20;

/// The palettes' period while a hidden battle's boxes stand over the map, ms (E24 L4, *provisional*:
/// recorded, `after-hidden` 200 to 1520 and `after-hidden-whole` 200 to 1960; its writer not read).
const HIDDEN_CYCLE_MS: u32 = 110;

/// The last green arrow (1 to 25 green, a step the hero pays today; 26 to 50 red: design §2.10).
pub use crate::live::GREEN;
pub use aside::Fading;
pub use before::HostWalks;
pub use clip::{ClipFrame, ResultClip, picture as clip_picture};
pub use given::{Leap, Took};
pub use notices::{HostBox, HostClose};
pub use opened::Opens;

/// The scroll's and the hero's eight directions, clockwise from north (the original's 0 to 7,
/// `view_scroll` 0x4195C0; a hero's facing, its record's +0x47).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    /// Up: y less.
    North,
    /// x more, y less.
    NorthEast,
    /// x more.
    East,
    /// x and y more.
    SouthEast,
    /// y more.
    South,
    /// x less, y more.
    SouthWest,
    /// x less.
    West,
    /// x and y less.
    NorthWest,
}

impl Direction {
    /// The directions in the original's order.
    pub const ALL: [Self; 8] = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    /// The original's number (0 north to 7 north-west).
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Self::North => 0,
            Self::NorthEast => 1,
            Self::East => 2,
            Self::SouthEast => 3,
            Self::South => 4,
            Self::SouthWest => 5,
            Self::West => 6,
            Self::NorthWest => 7,
        }
    }

    /// The step of one tile that way: x grows east, y south.
    #[must_use]
    pub fn delta(self) -> [i32; 2] {
        match self {
            Self::North => [0, -1],
            Self::NorthEast => [1, -1],
            Self::East => [1, 0],
            Self::SouthEast => [1, 1],
            Self::South => [0, 1],
            Self::SouthWest => [-1, 1],
            Self::West => [-1, 0],
            Self::NorthWest => [-1, -1],
        }
    }

    /// The direction of a step from one tile to a neighbour on its level, if `to` is one.
    #[must_use]
    pub fn between(from: Pos, to: Pos) -> Option<Self> {
        let delta = [
            i32::from(to.x) - i32::from(from.x),
            i32::from(to.y) - i32::from(from.y),
        ];
        Self::ALL
            .into_iter()
            .find(|d| d.delta() == delta && from.z == to.z)
    }
}

/// What the player does (the window's actions: T4's key table binds the keys to them; the
/// original's defaults in design §3.4). A key's release does nothing on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Ctrl and a direction key: the view one scroll step that way (`adventure_key_down`
    /// 0x408C40), without the edge cursor.
    Scroll(Direction),
    /// A direction key alone: the selected hero one step that way (design §3.5).
    Step(Direction),
    /// A direction key's repeat, the system's while the key is held (E24 M3 T7b1, MCL-Q25): a
    /// step as [`Action::Step`], but dropped while a key's step waits, so that the hero stops at
    /// most a step after the key's release; with the original's bugs (the comparisons) queued as
    /// a step, as the original's ring keeps every WM_KEYDOWN (design §4.15). A recording has none
    /// (the harness turns the display's repeat off).
    Repeat(Direction),
    /// The pointer moved to a point of the frame.
    Pointer([i32; 2]),
    /// The left button clicked at a point (the pointer moved there): pressed and released at
    /// once ([`Action::Press`], [`Action::Release`]).
    Click([i32; 2]),
    /// The left button pressed at a point (the pointer moved there; E24 M3 T6b1, design §4.13):
    /// on the view a tile clicked shows the selected hero's path to it, its destination clicked
    /// again the hero walks it (design §3.5); on a panel's button the button held down until the
    /// release; on a list's slot its hero or town chosen.
    Press([i32; 2]),
    /// The left button pressed at a point with Ctrl held (E24 M8 T10, `tile_click_path`
    /// 0x40A98D): as [`Action::Press`], but a tile clicked shows the path there and never walks it,
    /// whatever Show Route says.
    PathPress([i32; 2]),
    /// The left button released at a point (the pointer moved there): a button held clicks when
    /// the mouse is over it.
    Release([i32; 2]),
    /// A panel button's hotkey pressed (E24 M3 T6b1): the button pressed.
    Key(Hotkey),
    /// A panel button's hotkey released: the button it pressed clicks.
    KeyUp(Hotkey),
    /// Space (E24 M3 T6b3, design §4.15): the selected hero chosen again when it stands on its
    /// tile (the view centred on it), then the object it stands on visited.
    Visit,
    /// V (E24 M6 T9, design-m6 §6.58): the plain view of the world, at its key down.
    World,
    /// S (E24 M8, design-m8 §8.63): Save's screen, at its key down.
    Save,
    /// P, I or D (E24 L8, design-last §9.80): the puzzle map, the scenario information, the dig,
    /// at its key down.
    Shortcut(screens::Shortcut),
    /// T (E24 L11, `adventure_key_down` 0x40953D): the player's next town chosen, at its key down.
    NextTown,
    /// Another key released (a direction key's, Space's; E24 M3 T6b3): a message in the input
    /// queue (`input_key_message` 0x4EC0E0, kind 2) that does nothing on the map.
    Up,
    /// The right button pressed (E24 M3 T7b1, the review's F4-5): a message in the input queue
    /// (kind 0x20) that ends a path's walk (0x407FB1); on the map the popup of what lies under the
    /// mouse, held until its release (E24 M6 T9, `popups`).
    RightPress,
    /// The right button released (kind 0x40): a message in the input queue; a button the mouse
    /// holds down takes it as the left one's release (`def_button_message` 0x456338: its command
    /// when it shows pressed, 0x456451).
    RightRelease,
    /// A message box's hotkey pressed (E24 M4 T1a: Enter the OK's, Escape the Cancel's,
    /// `message_box_build` 0x4F6990): its button pressed; on the map with no box open Enter the
    /// map's own (E24 L11: the selected hero's or town's screen), Escape nothing.
    BoxKey(Key),
    /// Its key released: the button it pressed clicks.
    BoxKeyUp(Key),
    /// The key 1 or 2 (scan codes 2 and 3; E24 M4 T2c, design §5.5): a level-up's dialog's left
    /// or right offer chosen (`level_up_dialog_proc` 0x4F9780); elsewhere nothing
    /// (*provisional*: the map's own keys, `adventure_key_down` 0x408C40, not read for them).
    /// Its release is [`Action::Up`].
    Offer(usize),
    /// Another key pressed (E24 M8 T11): a message in the input queue (kind 1) that does nothing on
    /// the map but end the others' walks shown again at the turn's start and, since L7's review
    /// (R-l7-1), the viewer's own path's walk.
    Down,
    /// The kingdom's hero `i` chosen as its hero list's slot's click chooses it (E24 M4 T4c, the
    /// record player's, `crate::director`: its slot need not show in the list); the selected one
    /// nothing.
    Choose(usize),
    /// The selected hero's path to the tile clicked, then clicked again (E24 M4 T4c, the record
    /// player's: the tile need not show on the view): the path among the ones the map knows that
    /// leads there shown, then walked; none, nothing.
    Walk(Pos),
    /// The battle's result window closed (E24 M4 T5b2, design §5.21: the battle client's element
    /// run to its OK in the window; since E24 M4 T6, R5-3, a record player's input, given where
    /// the switch shows the battle whole, `crate::director`): the battle's switch back to the map
    /// goes on; elsewhere nothing.
    BattleClosed,
    /// Tab (E24 M8 T5b2c4b, design-m8 §8.30: `chat_edit_key` 0x4021F0): the chat edit opened over
    /// the status bar; while it is open nothing.
    Tab,
    /// A character typed (the window's text input; a sequence's letter or digit key with no other
    /// meaning): the chat edit's while it is open (`edit_key` 0x5BAC50), else nothing.
    Text(char),
    /// One of an edit's own keys (Home, End, Left, Right, Delete, BackSpace): the chat edit's while
    /// it is open, else nothing.
    Caret(Caret),
    /// F1 to F8 (the colours 0 to 7): the chat edit's line whispered to that colour while it is
    /// open (`chat_edit_whisper` 0x554330), else nothing.
    Whisper(u8),
}

impl Action {
    /// The mouse's point it gives (a move's, a click's, a press's, a release's).
    #[must_use]
    pub const fn point(self) -> Option<[i32; 2]> {
        match self {
            Self::Pointer(at)
            | Self::Click(at)
            | Self::Press(at)
            | Self::PathPress(at)
            | Self::Release(at) => Some(at),
            _ => None,
        }
    }

    /// The input messages it is (`input_key_message` 0x4EC0E0, `input_mouse_message` 0x4EC290;
    /// design §4.15): a click two, a button's down and up; everything else one (*provisional*: a
    /// scroll's Control key, its own down and up, is not counted).
    #[must_use]
    pub const fn messages(self) -> usize {
        match self {
            Self::Click(_) => 2,
            _ => 1,
        }
    }

    /// Whether its message ends a path's walk after the step under way (`hero_move_loop`
    /// 0x407FA7: a key down, kind 1, whichever the key, the chat edit's too, which it is taken
    /// from; the left button's or the right one's down, 8 and 0x20; a control's, 0x200).
    #[must_use]
    pub const fn ends_walk(self) -> bool {
        matches!(
            self,
            Self::Step(_)
                | Self::Repeat(_)
                | Self::Scroll(_)
                | Self::Click(_)
                | Self::Press(_)
                | Self::PathPress(_)
                | Self::RightPress
                | Self::Key(_)
                | Self::BoxKey(_)
                | Self::Offer(_)
                | Self::Visit
                | Self::World
                | Self::Save
                | Self::Down
                | Self::Tab
                | Self::Text(_)
                | Self::Caret(_)
                | Self::Whisper(_)
                | Self::Shortcut(_)
                | Self::NextTown
        )
    }
}

/// The input manager's ring holds 64 messages, of which 63 wait: the 64th written drops the
/// oldest (`input_key_message` 0x4EC1D9, `input_mouse_message` 0x4EC3F1; design §3.4, §4.15).
pub const QUEUED: usize = 63;

/// An action given during a walk, waiting in the ring ([`keep_ring`]); a key's repeat dropped while
/// a key's step waits, the client's fix (MCL-Q25), else a step as the original's every WM_KEYDOWN.
fn wait_in(moving: &mut Moving, action: Action, bugs: Bugs) {
    let action = match action {
        Action::Repeat(_) if moving.key && bugs == Bugs::Fixed => return,
        Action::Repeat(d) if bugs == Bugs::Original => Action::Step(d),
        action => action,
    };
    moving.queued.push(action);
    keep_ring(&mut moving.queued);
}

/// The actions waiting kept to the ring's [`QUEUED`] messages, the oldest dropped (a click's down
/// before its up).
fn keep_ring(queued: &mut Vec<Action>) {
    let mut n: usize = queued.iter().map(|a| a.messages()).sum();
    while n > QUEUED {
        // More than the ring holds: never empty.
        if let Some(Action::Click(at)) = queued.first().copied() {
            queued[0] = Action::Release(at);
        } else {
            queued.remove(0);
        }
        n -= 1;
    }
}

/// A panel button's hotkey (the dialog's +0x48, scan codes `adventure_dialog_create` 0x401510
/// gives; E24 M3 T6b1, design §4.1, §4.13): its key down presses the button, its key up clicks it
/// (`def_button_message` 0x456190). Sleep's button takes Z while the selected hero is awake and W
/// while it sleeps (`sleep_button_def` 0x403CC0). The adventure map's own keys (0x408C40) take
/// none of these letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hotkey {
    /// K: the kingdom overview.
    Kingdom,
    /// U: the underground.
    Underground,
    /// Q: the quest log.
    Quests,
    /// Z: sleep.
    Sleep,
    /// W: wake (sleep's button while the hero sleeps).
    Wake,
    /// M: move hero.
    MoveHero,
    /// C: cast a spell.
    Cast,
    /// A: the adventure options.
    Adventure,
    /// O: the system options.
    System,
    /// H: next hero.
    NextHero,
    /// E: end turn.
    EndTurn,
}

impl Hotkey {
    /// Every hotkey, in the buttons' order.
    pub const ALL: [Self; 11] = [
        Self::Kingdom,
        Self::Underground,
        Self::Quests,
        Self::Sleep,
        Self::Wake,
        Self::MoveHero,
        Self::Cast,
        Self::Adventure,
        Self::System,
        Self::NextHero,
        Self::EndTurn,
    ];

    /// The button it presses (its control id).
    #[must_use]
    pub const fn button(self) -> u16 {
        match self {
            Self::Kingdom => 3,
            Self::Underground => 4,
            Self::Quests => 5,
            Self::Sleep | Self::Wake => 6,
            Self::MoveHero => 7,
            Self::Cast => 8,
            Self::Adventure => 9,
            Self::System => 10,
            Self::NextHero => 11,
            Self::EndTurn => 12,
        }
    }

    /// The original's key: the letter of its scan code (0x25, 0x16, 0x10, 0x2C, 0x11, 0x32, 0x2E,
    /// 0x1E, 0x18, 0x23, 0x12), as the adapter names it.
    #[must_use]
    pub const fn letter(self) -> &'static str {
        match self {
            Self::Kingdom => "K",
            Self::Underground => "U",
            Self::Quests => "Q",
            Self::Sleep => "Z",
            Self::Wake => "W",
            Self::MoveHero => "M",
            Self::Cast => "C",
            Self::Adventure => "A",
            Self::System => "O",
            Self::NextHero => "H",
            Self::EndTurn => "E",
        }
    }
}

/// Why the timeline cannot play an action yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unplayable {
    /// The pointer over the view: the cursor by the tile under it, M3's.
    OverView([i32; 2]),
    /// A click on a panel's item whose action is not built: the selected hero's or town's screen
    /// (M4, M5), a hero or town whose choice the live part does not give.
    Panel([i32; 2]),
    /// A click on a tile no given path leads to from the selected hero (or with none): M2 walks
    /// the paths recorded, the engine's come with M4.
    NoPath([i32; 3]),
    /// A button's command that opens a dialog or is the engine's action (M4, M5), by the
    /// button's id.
    Command(u16),
    /// Space with the selected hero on an object's entrance (E24 M3 T6b3): its visit is the
    /// engine's (M4, M5).
    Visit([i32; 3]),
    /// A question's OK whose answer is not built (E24 M4 T2b2: a battle, a level-up, the recruit
    /// dialog; the engine's, M4 T5 and M5), by its find's tile.
    Answer([i32; 3]),
    /// A level the selected hero's experience reaches whose dialog the facts lack (E24 M4 T2c: a
    /// recording's `[[level_up]]` tables; the engine's from Part B), or since E24 M4 T4b1 one
    /// closed with an offer its record's answer did not take, by the level.
    LevelUp(u8),
    /// A spell cast through the book whose facts are not given (E24 M4 T2d3: a recording's
    /// `[[cast]]` table at the book's close, its cost spent at the cast's end; the engine's from
    /// Part B), by the millisecond.
    Cast(u32),
    /// A spell's cast on the map that is not built (E24 M4 T2d3: Summon Boat's alone, with one
    /// boat moved or made), by the spell.
    Spell(u8),
    /// A walk's step the engine's record does not take (E24 M4 T4a2: a tile off the move's, or
    /// a walk past the record's last), by the tile stepped onto.
    Moved([i32; 3]),
    /// A record's landing whose boat's facing the record gives past 7 (E24 M4 T6, the reviewer's
    /// R3-6: [`Sea::Unfaced`]), by the tile stepped onto.
    Landing([i32; 3]),
    /// A record played without a recording (E24 M4 T4c, `crate::director`): a walk to the tile
    /// whose hero the kingdom's list does not hold, or (the tile `[-1, -1, -1]`) the record not
    /// at its end by the limit.
    Record([i32; 3]),
    /// A record played without a recording at its end with this many of its walks not taken
    /// (E24 M4 T4c).
    Untaken(usize),
}

impl fmt::Display for Unplayable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverView([x, y]) => write!(f, "the pointer over the view at ({x}, {y}) (M3)"),
            Self::Panel([x, y]) => write!(f, "a click on a panel at ({x}, {y}) not built"),
            Self::NoPath([x, y, z]) => {
                write!(f, "no path given from the selected hero to ({x}, {y}, {z})")
            }
            Self::Command(id) => write!(f, "button {id}'s command (a dialog or the engine's)"),
            Self::Visit([x, y, z]) => {
                write!(f, "a visit of the object at ({x}, {y}, {z}) (the engine's)")
            }
            Self::Answer([x, y, z]) => {
                write!(
                    f,
                    "the answer of the question at ({x}, {y}, {z}) (the engine's)"
                )
            }
            Self::LevelUp(level) => {
                write!(f, "the level-up to level {level}: its facts not given")
            }
            Self::Cast(t) => write!(f, "the cast at {t} ms: its facts not given"),
            Self::Spell(spell) => write!(f, "spell {spell}'s cast on the map (not built)"),
            Self::Moved([x, y, z]) => {
                write!(
                    f,
                    "a step onto ({x}, {y}, {z}) the record's walks do not take"
                )
            }
            Self::Landing([x, y, z]) => {
                write!(
                    f,
                    "a landing onto ({x}, {y}, {z}) whose boat's facing the record gives past 7"
                )
            }
            Self::Record([-1, -1, -1]) => write!(f, "the record not at its end by the limit"),
            Self::Untaken(n) => write!(f, "the record at its end with {n} walks not taken"),
            Self::Record([x, y, z]) => {
                write!(f, "a record's walk to ({x}, {y}, {z}) of a hero not listed")
            }
        }
    }
}

/// The numbers the loop runs by: the tables' (`[map]`, its heroes' standing groups, `[map.walk]`),
/// the layout's (the frame, the view's rectangle, origin and tile, `[scroll]`, `[cursor]`) and
/// whether the original's bugs are reproduced (the edge zones of MCL-Q6, the cursor's even x: E17
/// design §9.9; the mouse's tile 8 pixels off, MCL-Q18; the hint a redraw hides, MCL-Q22; a
/// hotkey's key up a hold drops, MCL-Q24 and MCL-Q28; for the comparisons only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// A palette step's time (200 ms).
    pub cycle_ms: u32,
    /// An idle redraw's (180 ms).
    pub frame_ms: u32,
    /// The edge scroll's time between steps (70 ms).
    pub scroll_ms: u32,
    /// The mouse poll's (33 ms).
    pub poll_ms: u32,
    /// A scroll step's tiles by the scroll speed.
    pub steps: Vec<i32>,
    /// The frame's width and height.
    pub frame: [i32; 2],
    /// The view's rectangle (its clip: left, top, right, bottom, the last two exclusive): the
    /// pointer over it is M3's.
    pub view: [i32; 4],
    /// A tile's side (32): a step's slide, and the mouse's tile.
    pub tile: i32,
    /// Where the view's tile (vx, vy) has its top-left corner on the screen (0, 8): the client's
    /// mouse's tile (MCL-Q18).
    pub origin: [i32; 2],
    /// The view's middle tile (9, 8): the tile the map's first and last column and row stop at,
    /// and the one a step centres the hero on (`hero_walk_animation` 0x48041D, `hero_select`
    /// 0x417E44).
    pub middle: [i32; 2],
    /// The edge zones' width.
    pub edge: i32,
    /// The arrow's frame.
    pub arrow: u32,
    /// The first edge cursor's frame.
    pub edges: u32,
    /// The hero's standing group by its facing (`hero_map_group` 0x4D9110).
    pub standing: Vec<u32>,
    /// The walk's groups, frames and times.
    pub walk: WalkArt,
    /// The date's status window's pictures and step (E24 M3 T5b2, design §4.9).
    pub date: DateArt,
    /// The original's bugs or the client's fixes.
    pub bugs: Bugs,
    /// The panels' items the mouse finds (E24 M3 T6a1, design §4.10).
    pub panels: PanelItems,
    /// The minimap's art: a click's divisor by the map's side (E24 M3 T6b2, design §4.14).
    pub minimap: MinimapArt,
    /// How long a click on the status window asks the kingdom's or the date's window for, ms
    /// (E24 M3 T6b2).
    pub asked_ms: u32,
    /// The turn's numbers and sounds (E24 M4 T1a, design §5.1).
    pub turn: TurnArt,
    /// Another player's turn's status window's step (E24 M4 T1b2, design §5.2).
    pub other: OtherArt,
    /// The default cursor's frame a computer player's turn sets (E24 M4 T1b2).
    pub busy: u32,
    /// The finds' numbers (E24 M4 T2a2 part B): kind 6's time, the dissolve's rectangle and step,
    /// the pickup's sounds.
    pub finds: FindArt,
    /// A level-up's numbers (E24 M4 T2c): the experience each level starts at, the dialog's
    /// sound.
    pub level_up: LevelArt,
    /// A cast's numbers (E24 M4 T2d3): Summon Boat's dissolves and sound.
    pub cast: CastArt,
    /// The default cursor's frame the spell book leaves (E24 M4 T2d3: 1, over its place).
    pub book: u32,
    /// The combat cursor's frame a battle's switch sets (E24 M4 T5b2, design §5.21: 6).
    pub battle_cursor: u32,
    /// The turn's clock's numbers and sound (E24 M5 T5 part five, design §5.32).
    pub clock: ClockArt,
    /// The ping's word a typed line is compared with (E24 M8 T5b2c4b: GENRLTXT 73, `chat_send`
    /// 0x5547C0, ASCII's case ignored).
    pub ping: String,
    /// The puzzle map's sound (E24 L8, design-last §9.82).
    pub puzzle: String,
    /// The digging's sound and the Grail's found one's (E24 L8, design-last §9.81).
    pub dig: [String; 2],
}

impl Rules {
    /// The rules of these tables and layout.
    #[must_use]
    pub fn new(tables: &Tables, layout: &AdventureLayout, bugs: Bugs) -> Self {
        let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
        Self {
            cycle_ms: tables.map.cycle_ms,
            frame_ms: tables.map.frame_ms,
            scroll_ms: tables.map.scroll_ms,
            poll_ms: tables.map.poll_ms,
            steps: tables.map.scroll_steps.clone(),
            frame: layout.frame.map(side),
            view: layout.view.clip,
            tile: layout.view.tile,
            origin: layout.view.origin,
            middle: layout.scroll.middle,
            edge: layout.scroll.edge,
            arrow: layout.cursor.arrow,
            edges: layout.cursor.edges,
            standing: tables.map.heroes.groups.clone(),
            walk: tables.map.walk.clone(),
            date: tables.map.status.date.clone(),
            bugs,
            panels: PanelItems::new(layout),
            minimap: tables.map.minimap.clone(),
            asked_ms: tables.map.status.asked,
            turn: tables.map.turn.clone(),
            other: tables.map.status.other,
            busy: layout.cursor.busy,
            finds: tables.map.finds.clone(),
            level_up: tables.map.level_up.clone(),
            cast: tables.map.cast.clone(),
            book: layout.cursor.book,
            battle_cursor: layout.cursor.battle_frame,
            clock: tables.map.clock.clone(),
            ping: tables
                .texts
                .text("map.chat.ping-word", &h3_ui::text::Args::new()),
            puzzle: layout.puzzle.sound.clone(),
            dig: [&layout.dig.sound, &layout.dig.found].map(String::clone),
        }
    }

    /// Whether an edge cursor stays with the mouse at a point outside the view
    /// (`adventure_mouse_move` 0x40EB7D): on the frame and within the edge zones' width of a side
    /// (the original's test of the mouse's x as it is, x < 16 or x > 784, y < 16 or y > 584; the
    /// client's: its zones, [`Rules::edge_at`]).
    #[must_use]
    pub fn keeps_edge(&self, point: [i32; 2]) -> bool {
        let [x, y] = point;
        let [width, height] = self.frame;
        match self.bugs {
            Bugs::Fixed => self.edge_at(point).is_some(),
            Bugs::Original => {
                (0..width).contains(&x)
                    && (0..height).contains(&y)
                    && (x < self.edge
                        || x > width - self.edge
                        || y < self.edge
                        || y > height - self.edge)
            }
        }
    }

    /// The edge zone a point lies in (`edge_scroll` 0x419820): none off the frame. The client's
    /// zones are `edge` pixels wide on every side; the original's test the mouse's x rounded down
    /// to even against x < 16 and x > 784, y against y < 16 and y > 584, so its zones are 16, 14,
    /// 16 and 15 pixels wide (MCL-Q6).
    #[must_use]
    pub fn edge_at(&self, [x, y]: [i32; 2]) -> Option<Direction> {
        let [width, height] = self.frame;
        if !self.on_frame([x, y]) {
            return None;
        }
        let (west, east, north, south) = match self.bugs {
            Bugs::Fixed => (
                x < self.edge,
                x >= width - self.edge,
                y < self.edge,
                y >= height - self.edge,
            ),
            Bugs::Original => {
                let x = x & !1;
                (
                    x < self.edge,
                    x > width - self.edge,
                    y < self.edge,
                    y > height - self.edge,
                )
            }
        };
        match (north, east, south, west) {
            (true, true, _, _) => Some(Direction::NorthEast),
            (_, true, true, _) => Some(Direction::SouthEast),
            (_, _, true, true) => Some(Direction::SouthWest),
            (true, _, _, true) => Some(Direction::NorthWest),
            (true, ..) => Some(Direction::North),
            (_, true, ..) => Some(Direction::East),
            (_, _, true, _) => Some(Direction::South),
            (.., true) => Some(Direction::West),
            _ => None,
        }
    }

    /// Where the cursor is drawn for the mouse at `at`: there, or (the original's drawing bug,
    /// E17 design §9.9) its x rounded down to even.
    #[must_use]
    pub fn drawn_at(&self, [x, y]: [i32; 2]) -> [i32; 2] {
        match self.bugs {
            Bugs::Fixed => [x, y],
            Bugs::Original => [x & !1, y],
        }
    }

    /// Whether a point lies on the frame: the window's points always do but the one it gives at
    /// the focus's loss, which stops the edge scroll ([`Rules::edge_at`]: none off the frame).
    #[must_use]
    pub fn on_frame(&self, [x, y]: [i32; 2]) -> bool {
        let [width, height] = self.frame;
        (0..width).contains(&x) && (0..height).contains(&y)
    }

    /// Whether a point lies over the view.
    #[must_use]
    pub fn over_view(&self, [x, y]: [i32; 2]) -> bool {
        let [left, top, right, bottom] = self.view;
        (left..right).contains(&x) && (top..bottom).contains(&y)
    }

    /// The tile under a point of the view: the view's corner plus the view's column and row under
    /// it ([`Rules::column_at`]).
    #[must_use]
    pub fn tile_at(&self, view: ViewAt, point: [i32; 2]) -> [i32; 3] {
        let [column, row] = self.column_at(point);
        [
            view.x.saturating_add(column),
            view.y.saturating_add(row),
            i32::from(view.z),
        ]
    }

    /// The view's column and row under a point (the manager's +0xEC, +0xF0): the drawn tile's,
    /// the point less the view's origin divided by a tile's side. The original's (`view_mouse_tile`
    /// 0x40DEB0, `adventure_mouse_move` 0x40E3D2) divide the screen's point itself, though the
    /// tiles are drawn 8 pixels lower (§1.2; E24 M3 T6a1, observed: design §4.10), so a drawn
    /// row's last 8 pixels give the tile below: the client's fix, the original's under
    /// [`Bugs::Original`] (MCL-Q18).
    #[must_use]
    pub fn column_at(&self, [x, y]: [i32; 2]) -> [i32; 2] {
        let side = self.tile.max(1);
        match self.bugs {
            Bugs::Fixed => {
                let [ox, oy] = self.origin;
                [
                    x.saturating_sub(ox).div_euclid(side),
                    y.saturating_sub(oy).div_euclid(side),
                ]
            }
            Bugs::Original => [x / side, y / side],
        }
    }
}

/// The selected hero: its tile and facing (the timeline's `hero` lines).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hero {
    /// The tile it stands on.
    pub at: Pos,
    /// Where it faces (its record's +0x47).
    pub facing: Direction,
}

/// The boats on the map (E24 M4 T2d2, design §5.7, *provisional*: the live part's at 0, from Part
/// B the engine's): the empty ones on their tiles and the one each of the map's heroes sails.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Boats {
    /// The boats without a hero, in order: one boarded taken off its tile (`hero_hide`), one left
    /// put back last (`hero_show`).
    pub empty: Vec<LiveBoat>,
    /// The boat each of the map's heroes sails ([`Start::heroes`]' order), none on land: a boarded
    /// one's type and its captain's colour.
    pub sailed: Vec<Option<Boat>>,
}

impl Boats {
    /// A live part's boats: its empty ones and its heroes' (E24 M4 T2d2).
    #[must_use]
    pub fn of(live: &Live) -> Self {
        Self {
            empty: live.boats.clone(),
            sailed: live.heroes.iter().map(|h| h.boat).collect(),
        }
    }
}

/// The destination's arrow of a path the hero pays today (`path_arrows` frame 0, design §2.10).
pub const DESTINATION: u16 = 1;

/// Where a sequence starts (its 0: the palette tick, the redraw, the mouse poll and the scroll's
/// last time all at 0, as the harness sets them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    /// The view's corner.
    pub view: ViewAt,
    /// The map's tiles a side.
    pub size: i32,
    /// The scroll speed (0 to 2).
    pub scroll_speed: usize,
    /// The hero speed (1 to 4).
    pub hero_speed: usize,
    /// The pointer's point.
    pub pointer: [i32; 2],
    /// The current player's selected hero, standing on its tile (the harness sets a sequence's
    /// view through the minimap, which puts back the hero a turn's start lifted: design §3.5);
    /// without one the direction keys do nothing.
    pub hero: Option<Hero>,
    /// The paths a click on a tile can show, each its arrows in any order (M2: the original's,
    /// recorded; the engine's from M4): the one leading from the hero, neighbour by neighbour, to
    /// the tile clicked.
    pub paths: Vec<Vec<Arrow>>,
    /// The path shown at 0, its arrows in any order (a situation's kept still: the selected
    /// hero's; E24 M2 T4b): shown when it leads from the hero, one of the paths a click shows then.
    pub path: Vec<Arrow>,
    /// The window's live input (E24 M2 T4b, *provisional*): the pointer over the view shows the
    /// arrow (M3: the cursor by the tile under it), and a click off the view or on a tile no path
    /// leads to only moves the pointer (M3: the panels; M4: the engine's paths). A recorded
    /// sequence refuses them ([`Unplayable`]), so that its frames never show what M3 draws.
    pub live: bool,
    /// The map's sound (E24 M2 T5, design §3.11): the original's sound state before the map's
    /// screen starts, which the loop starts at 0 and drives; none for a map without the tables'
    /// sounds, which gives no cues.
    pub sound: Option<Sound>,
    /// The viewer's kingdom at 0 as the panels show it (E24 M3 T2a, design §4.1; since T4b its
    /// heroes' points as the hero list last drew them, which a recording's write of the selected
    /// hero's points leaves: `points`).
    pub kingdom: Kingdom,
    /// The selected hero's movement points memory holds, each from its millisecond on (E24 M3
    /// T4b, design §4.5; *provisional*): M3's walks are scripted, so a recording gives them (its
    /// `points` lines, `Sequence::points`): the first at 0, the rest what the steps left (a step's
    /// cost is the engine's, M4). A step's end takes the one at its millisecond. Empty: the
    /// kingdom's, which a walk leaves.
    pub points: Vec<(u32, i32)>,
    /// The cursor's frames over the view after the selected hero walked, each with its
    /// millisecond (E24 M4 T2b2 part B, *provisional*): the reach there is the engine's pathfinder's
    /// (the mouse-over's facts are the hero's where it stood at 0), so a recording gives them (its
    /// `cursor` lines of the adventure cursor, `Sequence::reached`: `choose-arena`'s at 1460,
    /// `choose-chest`'s at 2380), as [`Start::points`] the points. Empty: the arrow (M3's).
    pub reached: Vec<(u32, u32)>,
    /// Move hero's and next hero's states at 0 as the original last set them (a recording's, read
    /// from its memory); none: as the kingdom and the path give them ([`Buttons::of`]).
    pub buttons: Option<Buttons>,
    /// The status window's kind asked for a time at 0 (E24 M3 T5b2, design §4.9; a recording's
    /// `status`: the harness asks it so that 0's redraw builds it, the kingdom's window at 0 the
    /// window it built). None: the kingdom's date's or kingdom's window at 0 asked until no end
    /// (a situation's still), another the selection's (kind 0).
    pub asked: Option<Asked>,
    /// The mouse-over (E24 M3 T6a1, design §4.10): the map's tiles and the game's facts; none
    /// (a recording without them) refuses the pointer over the view but live, where it keeps the
    /// arrow.
    pub hover: Option<Arc<Hover>>,
    /// The map's levels (the underground's button: a panel's item taking the mouse).
    pub levels: usize,
    /// The map's heroes on their tiles and facings at 0, in the live part's order (E24 M3 T6b1:
    /// a hero chosen is one of them, [`Chosen`]'s index).
    pub heroes: Vec<Hero>,
    /// The selected hero's index among them ([`Start::hero`] its tile and facing).
    pub index: Option<usize>,
    /// What choosing each hero and town of the kingdom's shows (E24 M3 T6b1).
    pub chosen: Chosen,
    /// The current player's colour (E24 M4 T1a: the viewer's at 0; the timeline's `player`
    /// lines).
    pub player: u8,
    /// Move Reminder's setting (E24 M4 T1a, design §5.1): End Turn asks its question while a hero
    /// can still move.
    pub move_reminder: bool,
    /// End Turn's question laid out (GENRLTXT 56, style 2; the adapter's, with the fonts); none:
    /// End Turn with a hero to go to is not built (refused in a recording).
    pub question: Option<Arc<MessageBox>>,
    /// The turns' starts End Turn plays, in order (E24 M4 T1a: a recording's `[[turn]]`; Part B
    /// the engine's events); past the last End Turn's change is not built.
    pub turns: Vec<NextTurn>,
    /// A computer player's turn's options (E24 M4 T1b2).
    pub computer: Computer,
    /// The finds a walk's end tells (E24 M4 T2a2, design §5.3; the adapter's, laid out), by
    /// their entrance tiles.
    pub finds: Vec<Found>,
    /// The viewer's boxes of a turn without a town (E24 M4 T2a2); none: the scenario's test is
    /// not played.
    pub town: Option<TownBoxes>,
    /// The selected hero's experience at 0 (E24 M4 T2c, design §5.5, *provisional*: a
    /// situation's, which the map gives it): the levels a visit's experience reaches from it.
    /// None: not known (a new game's draw; since E24 M4 T6, R2-3, a record's, whose finds carry
    /// their own level-ups, [`Found::levels`]), and no level is reached.
    pub experience: Option<u32>,
    /// The selected hero's level-ups' dialogs, by their level (E24 M4 T2c: the adapter's, laid
    /// out from a recording's facts; none for a record's, R2-3).
    pub level_ups: Vec<LevelBox>,
    /// The boats at 0 (E24 M4 T2d2, design §5.7: the live part's, [`Boats::of`]).
    pub boats: Boats,
    /// The map's water (E24 M4 T2d2: a hero in a boat lands on a tile that is not), each tile's by
    /// level, row and column (`(z × size + y) × size + x`, the map art's order); a tile past its
    /// end is water, so that none known lands nowhere.
    pub water: Arc<Vec<bool>>,
    /// The spells cast through the spell book, in order (E24 M4 T2d3, design §5.8,
    /// *provisional*: a recording's `[[cast]]` tables; the engine's from Part B): the book's
    /// clicks cast them one after another; past the last the cast button's command is not built.
    pub casts: Vec<Cast>,
    /// Each of [`Start::casts`]' box, in their order (E24 M6 T5d1, design-m6 §6.23,
    /// *provisional*): its `told` record's text in an OK box with no picture, framed in the
    /// viewer's colours, laid out by the adapter (`crate::casts::CastBox::text`); none for a cast
    /// that shows none.
    pub cast_boxes: Vec<Option<Arc<MessageBox>>>,
    /// The popups its right presses on the map show laid out (E24 M6 T9, design-m6 §6.58,
    /// [`crate::popup`]), each by its press's millisecond.
    pub popups: Vec<Popup>,
    /// Each of [`Start::casts`]' Town Portal's town list from Advanced, in their order (E24 M6
    /// T5e part B, design-m6 §6.28, *provisional*): the dialog open on its `gate`'s towns, their
    /// names, Town Portal's title and line, laid out by the adapter (`h3_ui::town_gate`); none for
    /// a cast that opens none.
    pub cast_gates: Vec<Option<Arc<TownGate>>>,
    /// The engine's walks of the viewer's heroes, in order (E24 M4 T4a2, design §5.13,
    /// *provisional*: a whole game's record's, `crate::engine::played`): each walk the selected
    /// hero starts takes the next one's facts, its steps checked against the move's tiles
    /// ([`Unplayable::Moved`]), its points ([`Start::points`] not read) and the tiles each step
    /// reveals. None: a recording's walks (the points from [`Start::points`], nothing revealed).
    pub moves: Option<Vec<Move>>,
    /// The towns the viewer's visits took (E24 M8 T10, design-m8 §8.57), each by its find's walk
    /// ([`Found::walk`]): in the town list and chosen by its slot from its taking on. None for a
    /// recording's: the slot of a town it takes shows nothing. Since E24 L1 (design §9.16) with
    /// the heroes its visits freed.
    pub took: Arc<Took>,
    /// The hot seat's host (E24 M5 T4a, design §5.26, *provisional*): live, a walk past the
    /// engine's known ones and the selected hero's reach at a stand not given are asked of it
    /// ([`Loop::walk_asked`], [`Loop::reach_asked`]), and what it gave so far. None: neither is
    /// asked (a recording's, a record's walks).
    pub host: Option<Hosted>,
    /// A hot seat's hand-overs (E24 M5 T5, design §5.31): each human's turn of [`Start::turns`]
    /// with a [`Cover`] shown covered first. None: a single human's game, never covered.
    pub seat: Option<HandOver>,
    /// A timed turn's clock (E24 M5 T5 part five, design §5.32): the warnings in the chat, the
    /// expiry's box. None: an unlimited turn's game.
    pub clock: Option<TurnClock>,
    /// The screen chat at the loop's 0 (E24 M8 T5b2c4b, design-m8 §8.30; before it a timed
    /// turn's): its lines, its sounds' lengths, the human players.
    pub chat: ChatStart,
    /// The game's first day's boxes in a single human's game (E24 M7 T8b, `MCL-STUB-8` lifted,
    /// *provisional*: no recording of a single game's first day): the map's timed events' and
    /// the town events' the game's start fired (`game_main` 0x4EFE70, 0x4EFE7B after the first
    /// `newday.wav`), opened at 0 after the start's redraw as a hot seat's opening opens its
    /// cover's ([`Told::Started`], recorded: `seat-town-start`), each adding its resources as it
    /// opens. Where computers play before the first human (E24 L6) they are its first turn's
    /// ([`Before::opening`]). Empty: none (a hot seat's go to its opening's [`Cover::events`]).
    pub opening: Events,
}

/// What play's view was told since its start was set up (E24 M8 T2b3b2, *provisional*): the
/// start's mouse-over, tiles' ambient sounds and water built again on the live part at 0 with the
/// objects and tiles told since (the painter's: `h3_map_client`'s `Painter::grown`), which a start
/// and each loop kept from it graft on ([`Start::tell`], [`Loop::tell`]).
#[derive(Debug, Clone)]
pub struct Grown {
    /// The mouse-over at 0; none without its facts.
    pub hover: Option<Arc<Hover>>,
    /// The tiles' ambient sounds at 0; none without the sounds' tables.
    pub tiles: Option<Arc<TileSounds>>,
    /// Whether each tile is water, by the tiles told.
    pub water: Arc<Vec<bool>>,
    /// What the visits took by now ([`Start::took`]; E24 M8 T10).
    pub took: Arc<Took>,
}

impl Start {
    /// What `grown` tells grafted on (E24 M8 T2b3b2): the mouse-over's untold tiles and new
    /// objects ([`Hover::graft`]), the ambient sounds, the water.
    pub fn tell(&mut self, grown: &Grown) {
        if let (Some(hover), Some(theirs)) = (&mut self.hover, &grown.hover) {
            Arc::make_mut(hover).graft(theirs);
        }
        if let (Some(sound), Some(tiles)) = (&mut self.sound, &grown.tiles) {
            sound.retile(Arc::clone(tiles));
        }
        self.water = Arc::clone(&grown.water);
        self.took = Arc::clone(&grown.took);
    }
}

impl Start {
    /// The battles its switches hand over, by their record's numbers (E24 M4 T5b2: the finds'
    /// fights and their answers'; since E24 M5 T6c the computers' attacks on a hot seat's human).
    #[must_use]
    pub fn fights(&self) -> Vec<u32> {
        let defended = self
            .turns
            .iter()
            .flat_map(|t| &t.walks)
            .flat_map(|w| w.defends.iter().map(|d| d.battle));
        self.finds
            .iter()
            .flat_map(Found::battles)
            .chain(defended)
            .collect()
    }

    /// The colour whose view a battle `battle` it hands over shows (E24 M5 T6c, MCL-Q79 (a)): a
    /// computer's attack on a hot seat's human, the highest human's (`viewing_player` 0x4CEA20 in
    /// a computer's turn); none: the battle's own (its record's player's side).
    #[must_use]
    pub fn viewing(&self, battle: u32) -> Option<u8> {
        let defended = self
            .turns
            .iter()
            .flat_map(|t| &t.walks)
            .any(|w| w.defends.iter().any(|d| d.battle == battle));
        let seat = self.seat.as_ref().filter(|_| defended)?;
        seat.boxes.iter().map(|&(colour, _)| colour).max()
    }

    /// The result of the battle `battle` the host gave (E24 M5 T6a, design §5.33), kept with the
    /// host's facts as the loop keeps it ([`Loop::add_battle`]): the window's headless check plays
    /// the start with it as the loop played the battle's return.
    pub fn add_battle(
        &mut self,
        battle: u32,
        fought: Option<&Fought>,
        army: Option<[Option<Stack>; 7]>,
    ) {
        let host = self.host.get_or_insert_default();
        fought_in(&mut self.finds, Some(host), battle, (fought, army));
    }

    /// The rest of the answer whose battle is `battle` laid out again after the winner's level-ups
    /// (E24 M5 T6e2, design §5.37; [`Loop::add_rest`]): the host's answer whose fight it is takes
    /// `answer`, its fight kept.
    pub fn add_rest(&mut self, battle: u32, answer: &Answer) {
        rest_in(self.host.as_mut(), battle, answer);
        aftermath::rest_in_finds(&mut self.finds, battle, answer);
    }

    /// The end of a battle the viewer defended as the host gave it (E24 M8 T6b1, design-m8
    /// §8.36), kept with the host's facts as the loop keeps it ([`Loop::add_defended`]).
    pub fn add_defended(&mut self, end: &Defend) {
        self.host.get_or_insert_default().defends.push(end.clone());
    }
}

/// A timed turn's clock (E24 M5 T5 part five, design §5.32, *provisional*): what the loop needs
/// of the turn timer (`turn_timer` 0x69D630), the screen chat and the expiry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnClock {
    /// The turn's limit, ms (the timer's +8: the duration's minutes × 60 000).
    pub limit: u32,
    /// The timer runs at the loop's 0, started then (a sequence's: the harness restarts it at its
    /// 0); else started at the next human's start (a cover's, `turn_timer_start` 0x4C78F0).
    pub running: bool,
    /// The tick's next 60-ms call at the loop's 0 (`tick_60ms_time` 0x6989AC: the recordings'
    /// 59, the staging's last millisecond's call; play's 0).
    pub tick: u32,
    /// The time the host's session gives the view's first turn at its start, ms (play: its
    /// `GameClock`); none: the limit (the original's timer started afresh).
    pub left: Option<u32>,
    /// The warning's sound's length, ms (`timeover.wav`: a warning while the chat's last sample
    /// still plays sounds none); none: no sound.
    pub sample: Option<u32>,
    /// The expiry's box by each human's colour (GENRLTXT 202, style 1, centred, no picture,
    /// framed in the expired player's colours: laid out by the adapter; E24 M5 T8, F4, R4-9: a
    /// recording's every human's, play's the viewer's): the current player's shown, else the
    /// first; none laid out, none shown.
    pub expired: Boxes,
    /// The host's session ends the turn ([`Loop::expire`]: play's system actor): the loop's own
    /// test of the time since the start off, and no box's deadline but the expiry's own (the
    /// session's model, design §5.32's "Built").
    pub hosted: bool,
    /// The host's expiries known from the start (the window's headless check of its own run, each
    /// as a [`Loop::expire`] at that millisecond; E24 M8 T5c1, design-m8 §8.31: a server's view
    /// lives through many turns, an expiry each).
    pub expiries: Vec<u32>,
    /// The host's time left at a timer's start known from the start, by the start's millisecond
    /// (the window's headless check, each as a [`Loop::timer_left`]; E24 M8 T5c1).
    pub lefts: Vec<(u32, u32)>,
    /// The host's turn's time each battle it hosted took, by the battle's number (the window's
    /// headless check, each as a [`Loop::timer_ran`]; E24 M8 T6a, design-m8 §8.35).
    pub ran: Vec<(u32, u32)>,
    /// The host's holds of the turn's timer known from the start, in order, each at its
    /// millisecond: a hold (none) or a resume with the time left then (the window's headless
    /// check, each as a [`Loop::timer_hold`] or [`Loop::timer_resume`]; E24 M8 T6b3, design-m8
    /// §8.38).
    pub holds: Vec<(u32, Option<u32>)>,
}

/// The screen chat at the loop's 0 (E24 M8 T5b2c4b, design-m8 §8.30, *provisional*).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatStart {
    /// Its lines (play: the view before's, carried over, MCL-Q70).
    pub lines: Vec<ChatLine>,
    /// A player's line's sound's length, a system line's and (E24 M8 T8b) a player's leaving's, ms
    /// (`chat.wav`, `sysmsg.wav`, `playexit.wav`: a line while the chat's last sample still plays
    /// sounds none, `chat_add_line` 0x55391D, `chat_message` 0x553AA0); none: no sound.
    pub samples: [Option<u32>; 3],
    /// The colours of the players human (a whisper's addressee named, else `???`: `chat_send`
    /// 0x5548CB, `player_is_human`).
    pub humans: Vec<u8>,
    /// The lines from outside known from the start, each at its millisecond (the window's
    /// headless check of its own run, each as a [`Loop::hear`]; E24 M8 T5c1).
    pub heard: Vec<(u32, Said)>,
    /// The chat as each battle handed over left it, known from the start (each as a
    /// [`Loop::chat_left`]; E24 M8).
    pub left: Vec<(u32, Vec<ChatLine>)>,
}

/// A line the viewer typed and sent (E24 M8 T5b2c4b, design-m8 §8.30: `typed_text_command`
/// 0x4022E0, `chat_send` 0x5547C0), shown in its own chat at once; the window sends it in a game
/// over a server ([`Loop::take_typed`]), a hot seat only shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typed {
    /// A line to everyone, or whispered to a colour (F1 to F8).
    Line {
        /// The colour whispered to.
        to: Option<u8>,
        /// The line.
        text: String,
    },
    /// The ping's word (GENRLTXT 73), to everyone or a colour.
    Ping(Option<u8>),
}

/// The chat edit's room with its terminator (`chat_edit_create` 0x5541A0 at 0x401FD8: 127, so
/// 126 characters; the server's `LINE_CHARS`).
pub const CHAT_ROOM: usize = 127;

/// One of the engine's walks (E24 M4 T4a2, design §5.13, *provisional*): a `MoveHero`'s tiles
/// in order, without the hero's own, and per step the points memory holds after it (none: as
/// they were) and the tiles it reveals at its start, before its animation (`hero_move_step`
/// 0x4805E0: `reveal_disk` at 0x48106B; design §5.12). A record's are step by step since E24 M8
/// (MCL-Q39 (a), design-m8 §8.62: `crate::engine::played`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Move {
    /// The path's tiles, in order: those stepped onto (up to [`Move::stops`]).
    pub tiles: Vec<Pos>,
    /// The points after each step (none: unchanged); one more, past the tiles, what the visit at
    /// its end leaves of them, shown once its box closed ([`Loop::settle`]).
    pub points: Vec<Option<i32>>,
    /// Whether the hero can still move after them as the engine tells it (E24 M6 T9, ADV-MOV-018:
    /// `MovementChanged::can_move`, the original's `hero_can_move` 0x4E5F30): none, by the points
    /// alone; a step's before the last of them by its points.
    pub can_move: Option<bool>,
    /// The tiles each step reveals at its start; one more, past the tiles, the visit's own.
    pub revealed: Vec<Vec<Pos>>,
    /// What its last step does with a boat (E24 M4 T4b2, design §5.15): the record's boarding or
    /// landing; none, nothing (on a record the boats' rules of Part A are not asked).
    pub sea: Option<Sea>,
    /// The battle the walk began (E24 M4 T5b1, design §5.20, *provisional*): the record's number
    /// of the `GameEvents` whose `BattleStarted` began it; at the walk's end the map hands the
    /// battle over ([`Loop::battles`]). None: no battle.
    pub battle: Option<u32>,
    /// The empty boats the viewer is told of since the walk before (E24 M4 T6, the reviewer's
    /// R3-3, *provisional*: a record's `GameReveal`'s boats, its walk's own, and a `BoatBuilt`'s),
    /// put on the map at its first step with its reveal, before a boarding there; one on a tile
    /// with an empty boat replaces it.
    pub boats: Vec<LiveBoat>,
    /// The steps the record's walk takes when fewer than its tiles (E24 M4 T6, *provisional*: the
    /// record's `HeroStepped`): all but the last, a visit from beside (a find's, else one the map
    /// does not show: [`Loop::pass_by`]); fewer, a walk stopped on the way (an event, a guard's
    /// battle) after that many, the rest of its path left shown. None: every tile stepped onto.
    pub stops: Option<usize>,
    /// Why it ends on the tile before its path's last though nothing there is visited from beside
    /// (E24 M8, MCL-Q189 (a)); none: it did not, or that visit ([`Move::beside`]).
    pub halt: Option<Halt>,
    /// What its reveal shows of the map's objects (E24 M5 T8, R2-10: in play the engine's, not
    /// the map file's), laid over the map's at its first step with its reveal.
    pub sighted: Sighted,
    /// Its hero flies (E24 M6 T8, R4-5, design-m6 §6.51: Fly cast or Angel Wings worn, on land):
    /// the flying step sound ([`Sound::fly`]).
    pub flying: bool,
    /// Its host takes it step by step (E24's last task, L7): what it told so far; none, the whole
    /// walk at once.
    pub stream: Option<Streamed>,
}

impl Move {
    /// Whether its last tile is visited from beside, not stepped onto.
    #[must_use]
    pub fn beside(&self) -> bool {
        let ended = self.halt.is_some() || self.halted().is_some();
        !ended && self.stops.is_some_and(|n| n + 1 == self.tiles.len())
    }
}

/// What ends a walk on the tile before its path's last ([`Move::halt`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Halt {
    /// An event there, its guards' battle too (`move_interrupted`, 0x407F15): its points stay.
    Event,
    /// The points left do not pay the last step (`hero_move_step` 0x480864 to 0x48087A, ADV-MOV-006):
    /// tried, not made, the points gone.
    Unpaid,
}

/// What a reveal shows of the map's objects (E24 M5 T8, the reviewer's R2-10, *provisional*;
/// `crate::engine`'s `sighted`): the objects on the tiles it explored, which the view drew as the
/// map file has them, as the engine's view tells them (`GameReveal`), laid over the map's when
/// the reveal shows: those another player took or beat off the map, and the owners another
/// player's flag gave. Since E24 M5 T9a (`MCL-STUB-18` lifted) what a random object became (its
/// picture, class and subclass, as a start's) and a monster's word (the mouse-over's hint).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sighted {
    /// The objects gone, by their places in the map's order.
    pub gone: Vec<usize>,
    /// The objects whose owner the engine names, not the map's, each with its colour (since E24
    /// M8 T9, R3-2, none: freed, its owner beaten).
    pub owners: Vec<(usize, Option<u8>)>,
    /// The random objects shown, each with what it became (E24 M5 T9a: a random monster its
    /// creature's picture, a random resource its pile's).
    pub pictures: Vec<(usize, Drawn)>,
    /// The monsters shown, each with its word as the game holds it (E24 M5 T9a: the first count
    /// of the view's size word, [`hover::Facts::words`]).
    pub words: Vec<(usize, u32)>,
    /// The mines and creature banks whose guards changed (E24 L1, `MCL-STUB-25` lifted), each with
    /// what they are now as the mouse-over holds them ([`hover::Hover::guards`]), none beaten.
    pub guards: Vec<(usize, Option<(u32, u32)>)>,
    /// The heroes it brings into sight that the view did not show (E24 M5 T12a, MCL-Q94 (a): a
    /// hero the viewer's own walk reveals), each drawn from the reveal on, after the view's own.
    pub heroes: Vec<SeenHero>,
    /// The tiles explored (E24 M8 T9, R3-1: those of a reveal no walk, answer or cast has: an
    /// ally's walk, a battle's end's capture, a Lookout Tower).
    pub explored: Vec<Pos>,
    /// The tiles hidden again (E24 M8 T9: a Cover of Darkness's).
    pub hidden: Vec<Pos>,
    /// The objects come onto the map (E24 M8 T9, R3-7: a creature month's monster, a dug Hole).
    pub added: Vec<Added>,
    /// The heroes off the map, by their records' indexes (their types; E24 M8 T9).
    pub lost: Vec<u8>,
    /// The empty boats put on the map (E24 M8 T9).
    pub boats: Vec<LiveBoat>,
    /// The tiles of the empty boats gone from it.
    pub sunk: Vec<Pos>,
}

/// An object come onto the map after the view's start (E24 M8 T9, R3-7, [`Sighted::added`]): its
/// index among the map's objects and what its one tile records of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Added {
    /// Its index.
    pub object: usize,
    /// Its anchor, the tile it lies on.
    pub at: Pos,
    /// Its class.
    pub class: u32,
    /// Its subclass.
    pub subclass: u32,
}

impl Sighted {
    /// `other`'s facts added after these (a later reveal's): of a tile or an object told twice the
    /// later.
    pub fn add(&mut self, other: Self) {
        let Self {
            gone,
            owners,
            pictures,
            words,
            guards,
            heroes,
            explored,
            hidden,
            added,
            lost,
            boats,
            sunk,
        } = other;
        self.explored.retain(|t| !hidden.contains(t));
        self.hidden.retain(|t| !explored.contains(t));
        self.lost.retain(|id| !heroes.iter().any(|h| h.id == *id));
        self.heroes.retain(|h| !lost.contains(&h.id));
        self.boats.retain(|b| !sunk.contains(&b.at));
        self.sunk.retain(|at| !boats.iter().any(|b| b.at == *at));
        self.gone.extend(gone);
        self.owners.extend(owners);
        self.pictures.extend(pictures);
        self.words.extend(words);
        self.guards.extend(guards);
        self.heroes.extend(heroes);
        self.explored.extend(explored);
        self.hidden.extend(hidden);
        self.added.extend(added);
        self.lost.extend(lost);
        self.boats.extend(boats);
        self.sunk.extend(sunk);
    }

    /// Whether nothing is told.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// What a cast's reveal told of the map beside its tiles (E24 M6 T8, R4-3, design-m6 §6.51,
/// *provisional*): in play what `crate::engine::played` reads of the record after the cast's
/// command, laid over the map's as a walk's first step's ([`Move::boats`], [`Move::sighted`]); the
/// next walk's no longer. None in a recording (its map file's objects are the game's).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CastSeen {
    /// The empty boats it shows.
    pub boats: Vec<LiveBoat>,
    /// What it shows of the map's objects and heroes.
    pub sighted: Sighted,
}

/// A hero a reveal brings into sight (E24 M5 T12a, [`Sighted::heroes`]): how it is drawn (its
/// tile, class, owner, facing and boat), and the mouse-over's facts of it (its record's index and
/// whether its name is the map's own, [`hover::Facts::heroes`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeenHero {
    /// How it is drawn.
    pub hero: crate::live::LiveHero,
    /// Its record's index (its type).
    pub id: u8,
    /// Its name is the map's own.
    pub own_name: bool,
}

/// A record's walk's last step with a boat (E24 M4 T4b2, design §5.15, *provisional*): the
/// record's `Boarded` or `Landed`, in place of Part A's empty boats and water ([`Boats`],
/// [`Start::water`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sea {
    /// The empty boat of this type on the step's tile boarded (`Boarded`).
    Board(u8),
    /// The hero's boat left on its water tile, of its type and facing the record's way
    /// (`Landed`).
    Land(LiveBoat),
    /// The boat the hero is in as it comes into sight, or none (E24 M8 T9, R3-6: its
    /// `HeroSighted`'s, told again at each of its steps into sight: one that boarded or landed
    /// out of sight is drawn so from there on).
    Seen(Option<u8>),
    /// A `Landed` whose facing the record gives past 7 (E24 M4 T6, the reviewer's R3-6): no boat
    /// the map can leave, so the step is refused where it is played ([`Unplayable::Landing`]), as
    /// a boarding with no boat is.
    Unfaced(u8),
}

/// The tiles the viewer's walks explored since the sequence's 0 (E24 M4 T4a2, design §5.13: a
/// record's [`Move::revealed`]), in the order revealed: the live part at 0's explored tiles with
/// these (each level's index built again).
pub type Walked = Arc<Vec<Pos>>;

/// A level-up's dialog (E24 M4 T2c, design §5.5, *provisional*: laid out by the adapter,
/// `crate::levels::dialog`, from the facts `crate::levels::LevelUp`): the level it shows, the
/// dialog, its offers and the primary skill it raises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelBox {
    /// The new level.
    pub level: u8,
    /// The dialog.
    pub dialog: Arc<MessageBox>,
    /// Its offers, the left first (none to two).
    pub offers: Vec<levels::Offer>,
    /// The primary skill raised (0 Attack to 3 Knowledge).
    pub primary: u8,
    /// The offer a record's answer took (E24 M4 T4b1, design §5.14): the OK closing it with
    /// another is refused ([`Unplayable::LevelUp`]); none: any (a recording's).
    pub chosen: Option<usize>,
    /// The offer is the host's to answer (E24 M5 T4b, design §5.27: live, the engine's level-up
    /// open): its OK with an offer chosen is asked of the host ([`Loop::level_asked`]), which
    /// gives the levels the engine opens after it.
    pub hosted: bool,
}

/// A find's boxes (E24 M4 T2a2, design §5.3, *provisional*: the viewer's facts at 0,
/// `crate::finds::Find`): its entrance tile, the first visit's boxes and every later one's (the
/// find as the visit leaves it, [`crate::finds::Find::visited`]), what the panels show, and for
/// part B a pile's kind 6, the object taken and the scenario's test after an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The entrance tile a walk ends on, or a key's step visits from beside ([`Found::taken`]).
    pub at: Pos,
    /// The first visit's boxes, one after another, each with what the panels show as it opens
    /// (an event's resources); none: a pile's.
    pub first: Vec<(Arc<MessageBox>, Gain)>,
    /// A later visit's; none: nothing told again (an object taken, an event removed).
    pub again: Option<Arc<MessageBox>>,
    /// What the first visit gives that the panels show, at its last box's close (a pile's at
    /// once).
    pub gain: Gain,
    /// Kind 6 the visit asks (a pile's, `status_resource_set` 0x416060).
    pub found: Option<FoundStatus>,
    /// The object the visit takes off the map (its index in the map's order): a pile's, an
    /// artifact's, which block their tile; a key's step onto it leaves the hero beside it.
    pub taken: Option<usize>,
    /// An event (`event_fire` 0x4A0ED0, fired inside the step onto its tile): its boxes before
    /// the step's end draws the hero's slot (recorded, `find-event`: the movement bar's points at
    /// 2260), the scenario's test after them (*provisional*: its place not read).
    pub event: bool,
    /// Where the first visit's handler shows both lists and the whole screen (E24 M5's
    /// follow-up, design §5.55: [`crate::finds::Find::lists`]).
    pub lists: Lists,
    /// The object whose entrance blocks its tile (E24 M4 T2b2: its index in the map's order): a
    /// key's step onto it visits it from beside ([`Loop::visit_beside`]) until it is taken; a
    /// pile's and an artifact's, [`Found::taken`] too when the visit takes it.
    pub blocks: Option<usize>,
    /// The question the visit asks after its first boxes (E24 M4 T2b2 part A1, design §5.4): asked
    /// at every visit until its OK is taken; after that the find tells nothing (*provisional*: the
    /// find as its answer leaves it is the engine's facts).
    pub ask: Option<Question>,
    /// The flag the visit raises (E24 M4 T2d1, design §5.6): the object (its index in the map's
    /// order) and the visitor's colour, its owner after its first boxes and before its question
    /// (a mine's and a Lighthouse's after their box, `set_mine_owner` 0x4C66E0; a dwelling's
    /// before its hire, `set_dwelling_owner` 0x4C67B0). Nothing is drawn by it: the visit's end
    /// draws the minimap with it, the view's next draw its flag.
    pub flag: Option<(usize, u8)>,
    /// What the visit tells the mouse-over of its object (E24 M5 T10d, `MCL-STUB-23` narrowed:
    /// its index in the map's order and its marks, [`crate::hover::Hover::mark`]), with its flag;
    /// none: a recording's (the facts at 0 its visit's).
    pub marked: Option<(usize, hover::Marks)>,
    /// The battle the visit begins at once (E24 M4 T5b2, design §5.21: a savage monster's from
    /// beside): the attack drawn, the battle's switch, then its result on the map.
    pub fight: Option<Fight>,
    /// A record's visit (E24 M4 T6, the reviewer's R2-1): the record's walk (its place among
    /// [`Start::moves`]) whose end visits it, told at that visit alone (each of a record's visits
    /// to a tile is a find of its own, with its own boxes, gain, flag and level-ups); none: a
    /// recording's, told at every visit to its tile (its first boxes, then [`Found::again`]).
    pub walk: Option<usize>,
    /// A record's visit's level-ups (E24 M4 T6, the reviewer's R2-3: the record's own, any
    /// hero's), in order: due once the visit's experience is shown ([`Loop::gain`]), opened where
    /// the visit's handler calls `hero_level_up` as [`Start::level_ups`]' are; none for a
    /// recording's (the tables' thresholds).
    pub levels: Vec<LevelBox>,
    /// Live, a hero's entry into a town of the viewer's (E24 M7 T3a2, design §7.21: its object,
    /// the map's order): with a host that takes the town screen ([`Hosted::towns`]) the screen
    /// asked of it at the walk's end ([`TownOpened::Entered`]) in place of [`Found::first`]'s
    /// notice, the visit's end after its close.
    pub town: Option<usize>,
    /// A Den of Thieves' guild as its visit told it (E24 M7 T6b4, design-m7 §7.44): with a host
    /// that takes its window ([`Hosted::thieves`]) the window asked of it at its box's close
    /// ([`Loop::thieves_asked`]), the visit's end after the window's close.
    pub thieves: Option<Arc<h3_protocol::wire::game::ThievesGuild>>,
    /// Whether its visit shows the puzzle map after its box (E24 L8, design-last §9.82: an
    /// Obelisk's first, `visit_object` 0x4A9911): with a host that takes it
    /// ([`screens::ScreensHost::puzzles`]) asked at the box's close, the visit's end after it.
    pub puzzle: bool,
}

impl Found {
    /// The battles its visit may begin (E24 M4 T5b2): its own fight's and its question's
    /// answers', by their record's numbers.
    #[must_use]
    pub fn battles(&self) -> Vec<u32> {
        let answers = self
            .ask
            .iter()
            .flat_map(|q| [&q.yes, &q.second, &q.no])
            .flatten()
            .filter_map(|a| a.fight.as_ref());
        self.fight.iter().chain(answers).map(|f| f.battle).collect()
    }
}

/// A battle a visit begins (E24 M4 T5b2, design §5.21, *provisional*: a record's): a monster's
/// attack drawn, the battle's winner and what the map shows after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fight {
    /// The monster's picture's frame in the attack DEF (as [`Question::attacker`]: twice its
    /// creature; plus 1 with the hero left of it, added at the visit; since E24 M5 T6a a fight
    /// told where the walk stopped has it added already, [`Fight::object`]).
    pub attacker: Option<u32>,
    /// The battle: the record's number of the `GameEvents` whose `BattleStarted` began it.
    pub battle: u32,
    /// The winner: 0 the attacker, 1 the defender (an attacker's retreat too).
    pub winner: i32,
    /// What follows the map's fade in.
    pub after: AfterBattle,
    /// The experience the hero gains (the record's), which nothing shows (its levels).
    pub experience: i32,
    /// The monster drawn attacking and taken off the map after a win where the find's object
    /// does not block its tile (E24 M5 T6a, design §5.33, *provisional*: live, a savage monster's
    /// zone entered, its fight told where the walk stopped as an offer there is; an answer's
    /// battle): its index in the map's order. None: the find's [`Found::blocks`] (a record's).
    pub object: Option<usize>,
    /// The hero's army after the battle as the engine projects it, by slot (an emptied slot
    /// empty), shown at the map's return (E24 M5 T6a, design §5.33, *provisional*: live, the
    /// host's; a record's since E24 M8 T3d its `GameArmies` after the battle, `SRV-STUB-9`
    /// lifted). None: as it was (no army told: unchanged, or a record before protocol v129).
    pub army: Option<[Option<Stack>; 7]>,
    /// The hero's spell points after it, shown with its army (E24 L4: play's, the engine's view after
    /// the battle). None: as they were (a record's).
    pub mana: Option<i32>,
    /// Another player's side the battle is fought against (E24 M5 T6c, design §5.34): no attack
    /// drawn before it, [`AfterBattle::Beaten`] and [`AfterBattle::Captured`] after it. None: a
    /// monster's, a guards'.
    pub defender: Option<Defender>,
    /// The defending hero's level-ups after it where another human here owns it (E24 M5 T9b,
    /// design §5.42, `MCL-STUB-19` lifted: a hot seat's two humans' battle won by the defender,
    /// GAM-BAT-008; `adventure_battle` 0x4AE42C after the attacker's 0x4AE324, before the loser's
    /// leave): shown at the map's return in its owner's colours, none of the viewer's panels'
    /// (as a defended battle's, `seat-defend-level`). Live, the host's to answer: the first the
    /// engine holds, those after it given as each is answered ([`Loop::add_level`]). None in a
    /// record's (its viewer's own are [`Found::levels`]).
    pub defender_levels: Vec<LevelBox>,
    /// A network game's wait for the defending human's level-up after it (E24 M8 T6b3, design-m8
    /// §8.38: the defender's won, its level-up at its owner's machine, `adventure_battle`
    /// 0x4AE3DA): its box shown at the map's return before the loser's leave, until the host ends
    /// the wait ([`Loop::wait_end`]). None elsewhere.
    pub defender_wait: Option<WaitBox>,
    /// Hidden (E24 M8 T6c, design-m8 §8.39: Quick Combat, GAM-BAT-017): its boxes over the map in
    /// place of the battle's switch ([`Hidden`]). None: shown.
    pub hidden: Option<Hidden>,
    /// What it tells before its handler goes on, and that handler's rest (E24 L4, [`Wake`]).
    pub wake: Wake,
}

/// A hidden battle's boxes over the map (E24 M8 T6c, design-m8 §8.39, *provisional*: Quick
/// Combat; `battle_start` 0x462A78 to 0x46308C plays no battle sound, no fade and no combat music,
/// `battle_end` 0x47780F skips only the darkening): no switch, the map as the walk left it, the
/// mouse not looked at; Auto Combat's questions one after another over the map (each the host's
/// box: GENRLTXT 414 with the hero's name, or 130 with the price and its gold, style 2), then the
/// result window over the map with its tune, its OK the map's return as after a shown battle's
/// fade in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hidden {
    /// The questions asked, in order (live, the host's as it tells them: [`Loop::hidden_ask`]).
    pub asks: Vec<HiddenAsk>,
    /// The result window; none until the host gives it (live: [`Loop::add_battle`]).
    pub result: Option<HiddenResult>,
    /// The boxes after its close, one after another, each with a pickup's sound as it opens (E24
    /// L4; `battle_end` 0x477951, 0x47795D: Eagle Eye's message, the captured artifacts').
    pub after: Vec<Arc<MessageBox>>,
    /// When its end came with no window to show (live, the host's millisecond; E24 L2, R-l2-2): it
    /// ends then, once the last question closed, as the window's OK ends it. None else.
    pub over: Option<u32>,
}

/// A hidden battle's question over the map (E24 M8 T6c, [`Hidden`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenAsk {
    /// When it was asked (live, the host's millisecond; a record's 0: at once): its box opens
    /// then, once the one before it closed.
    pub at: u32,
    /// The box (OK and Cancel).
    pub dialog: Arc<MessageBox>,
    /// The record's answer (its OK, else its Cancel) the record player gives
    /// ([`Loop::hidden_key`]); none live (the human's).
    pub answer: Option<bool>,
}

/// A hidden battle's result window over the map (E24 M8 T6c, [`Hidden`]: `battle_result_dialog`
/// 0x4702D0 not darkened).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenResult {
    /// When the battle's end came (live, the host's millisecond; a record's 0): the window opens
    /// then, once the last question closed.
    pub at: u32,
    /// The window (its OK).
    pub dialog: Arc<MessageBox>,
    /// Its tune's track (`Cue::Music`).
    pub track: String,
    /// The clip in its slot (E24 M8, design-m8 §8.54); none where the viewer has none (the slot
    /// bare, as the original's without its video archives).
    pub clip: Option<Arc<ResultClip>>,
}

/// The box of a network game's wait for another player's level-up (E24 M8 T6b3, design-m8
/// §8.38, *provisional*: `network_wait_dialog` 0x556AB0 run by `network_wait_run` 0x556BA0, laid
/// out by the host): GENRLTXT 472 over a creature's DEF, which steps through its group 0's frames
/// every [`WAIT_STEP`] ms (`network_wait_step` 0x554E10), the first step as it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitBox {
    /// The box (a framed dialog with no button).
    pub dialog: Arc<MessageBox>,
    /// The creature's DEF item's id.
    pub creature: u16,
    /// Its group 0's frames.
    pub frames: u32,
}

/// The time between the wait's creature's frames (E24 M8 T6b3: 0x554E26's 200 ms).
pub const WAIT_STEP: u32 = 200;

/// Another player's side a walk's battle is fought against from beside (E24 M5 T6c, design
/// §5.34, *provisional*: a human's attack in a hot seat, read and recorded; `adventure_battle`
/// 0x4AD470 with the defending hero or the town): nothing drawn attacking, the map's fades as a
/// monster's battle has them (`seat-human-hero`, `seat-human-town`: no box and no cover).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defender {
    /// Its hero, the one standing on the find's tile ([`Found::at`]): since E24 M5 T8 (F5, R5-1)
    /// on whatever object it stands, or a town's visitor fought alone (the town not taken).
    Hero,
    /// Its town, the find's object ([`Found::blocks`]): as the viewer's town list shows it once
    /// taken, and the colour its flag takes then (the viewer's). Since E24 M5 T8 (F5, R5-1) a
    /// town taken alone: a beaten visitor in its gate leaves first (`Loop::won`).
    Town(KingdomTown, u8),
    /// Its map garrison, a neutral one's too (E24 M7's review, item 3, design-m7 §7.106): the
    /// object, on its entrance or from beside it, and the colour its flag takes once it is won (the
    /// viewer's).
    Garrison(usize, u8),
}

impl Defender {
    /// The other player's side a find's fight is against (E24 M5 T8, F5, R5-1: by the battle, not
    /// the tile's object): a town's (`town`: the find's object a town) once the battle's end took
    /// it (`captured`, as the viewer's town list shows it), its flag the viewer's (`viewer`); else
    /// its hero where the battle names one (`hero`: the find placed on it, on whatever object it
    /// stands) or the town's (its visitor fought alone, or the town not taken); none for a
    /// monster's, a guards'.
    #[must_use]
    pub const fn of(
        town: bool,
        hero: bool,
        captured: Option<KingdomTown>,
        viewer: u8,
    ) -> Option<Self> {
        match captured {
            Some(taken) if town => Some(Self::Town(taken, viewer)),
            _ if town || hero => Some(Self::Hero),
            _ => None,
        }
    }

    /// What the map shows after a fight against it (E24 M5 T6c, design §5.34; E24 M5 T8, F5,
    /// R5-1): its town taken; its hero beaten (another hero `beaten` off the map, the visitor not
    /// `lost`: a draw takes both, E24 L4); its garrison the viewer's (the visitor `won`); else the
    /// visitor gone where it is `lost`, or nothing.
    #[must_use]
    pub const fn after(self, won: bool, beaten: bool, lost: bool) -> AfterBattle {
        match self {
            Self::Town(..) => AfterBattle::Captured,
            Self::Garrison(..) if won => AfterBattle::Captured,
            Self::Hero if beaten && !lost => AfterBattle::Beaten,
            Self::Hero if beaten => AfterBattle::Draw,
            Self::Hero | Self::Garrison(..) => AfterBattle::of_fight(false, lost),
        }
    }
}

/// What the map shows after a battle's switch (E24 M4 T5b2, design §5.19's rest).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterBattle {
    /// The monster beaten and taken off the map (`monster_fight` 0x4A6C60's removal:
    /// `killfade.82M`, the view's middle dissolved).
    Taken,
    /// The hero beaten or retreated: it leaves the map (`adventure_battle`'s `hero_loss_effect`
    /// with 0, after `battle_aftermath` 0x4AC930's way: the hero gone first, then dissolved), then
    /// the player's next hero or town selected (`mobilize_hero(0, 0, 1)`). A draw's hero the same
    /// (E24 M5 T1b, design §5.23: the draw's `battle_aftermath` with 0, 0x4AE868, runs the
    /// beaten one's steps, 0x4AE6B4 to 0x4AE6FD, one for one).
    Lost,
    /// A draw (E24 M4 T6, the reviewer's R5-4: the record takes both off the map): the hero
    /// leaves as [`AfterBattle::Lost`]'s (`battle_aftermath`'s way, the hero's leaving first:
    /// read, E24 M5 T1b), then the monster is taken off as [`AfterBattle::Taken`]'s
    /// (`monster_fight`'s rest: none left), *provisional*: not recorded.
    Both,
    /// A draw against another player's hero (E24 L4, `adventure_battle` 0x4AE860): the selected
    /// hero leaves as [`AfterBattle::Lost`]'s, then the defending one as [`AfterBattle::Beaten`]'s
    /// (a town's garrison hero, not on the map, with nothing shown), then the next choice.
    Draw,
    /// Nothing more (the monster stands: a defender beaten elsewhere, not built; since E24 M4 T6,
    /// R5-4, a mine's guards' battle lost by a hero the record keeps).
    Stays,
    /// The answer's boxes that began it, one after another (`visit_mine` 0x4A39A0: ADVEVENT 85,
    /// then MINEEVNT's), and its flag.
    Boxes,
    /// The defending hero beaten (E24 M5 T6c, design §5.34, [`Defender::Hero`]): after the
    /// winner's level-ups it leaves the map (`adventure_battle`'s beaten defender, 0x4AE80F:
    /// the view drawn and shown with the objects' step, `hero_leave_game`, `hero_loss_effect`
    /// with 0, its `killfade.82M` and the palettes cycling on, then `minimap_redraw` and
    /// `hero_list_update`; recorded, `seat-human-hero` from 1 310), then the visit's end.
    Beaten,
    /// The town taken (E24 M5 T6c, design §5.34, [`Defender::Town`]): after the winner's
    /// level-ups the town the viewer's (`town_visit` after the battle's return, 0x4AB35C: its
    /// flag, the town list and the minimap; recorded, `seat-human-town` at 1 310, the fade in's
    /// end; no town screen), then the visit's end.
    Captured,
    /// A computer's attack on a hot seat's human (E24 M5 T6c, design §5.34, [`Defend`]): the
    /// computer's screen, the defender's level-ups, then what the battle's end changes.
    Defended,
}

impl AfterBattle {
    /// What a wandering monster's battle leaves by what the record's end of it took off the map
    /// (E24 M4 T5b2; since E24 M4 T6, the reviewer's R5-4, a draw's both): the monster `taken`,
    /// the hero `lost`.
    #[must_use]
    pub const fn of_fight(taken: bool, lost: bool) -> Self {
        match (taken, lost) {
            (true, true) => Self::Both,
            (true, false) => Self::Taken,
            (false, true) => Self::Lost,
            (false, false) => Self::Stays,
        }
    }

    /// What a mine's guards' battle leaves (E24 M4 T6, the reviewers' R5-4 and R3-2): the
    /// answer's boxes after the hero's win (`winner` 0); else the hero gone where the record
    /// takes it off the map (`lost`: beaten, retreated or a draw), or nothing. No box and no flag
    /// either way (E24 M5 T1b, MCL-Q51, design §5.23: `visit_mine` 0x4A39A0 ends the visit at a
    /// winner not the hero, `monster_battle`'s at 0x4A3AE5, `adventure_battle`'s at 0x4A3B59;
    /// recorded, `battle-mine-retreat`).
    #[must_use]
    pub const fn of_guards(winner: i32, lost: bool) -> Self {
        match (winner, lost) {
            (0, _) => Self::Boxes,
            (_, true) => Self::Lost,
            (_, false) => Self::Stays,
        }
    }
}

/// The battle `asked` of `host` (E24 M5 T6a, design §5.33: [`Loop::battle_asked`]): live, while
/// its result is not given; the first asked kept.
fn ask_battle(host: Option<&Hosted>, battle_asked: &mut Option<BattleAsked>, asked: BattleAsked) {
    if host.is_some_and(|h| !h.fought(asked.battle)) {
        battle_asked.get_or_insert(asked);
    }
}

/// Each of `host`'s answers whose fight is the battle `battle` given `answer` (E24 M5 T6e2:
/// [`Loop::add_rest`], [`Start::add_rest`]), its fight kept.
fn rest_in(host: Option<&mut Hosted>, battle: u32, answer: &Answer) {
    for (_, given) in host.into_iter().flat_map(|h| h.answers.iter_mut()) {
        if given.fight.as_ref().is_some_and(|f| f.battle == battle) {
            let fight = given.fight.take();
            *given = Answer {
                fight,
                ..answer.clone()
            };
        }
    }
}

/// The result of the battle `battle` the host gave (E24 M5 T6a, design §5.33; [`Loop::add_battle`],
/// [`Start::add_battle`]): each of `finds` whose own fight it is takes the given fight and the
/// visit's level-ups; each of `host`'s answers whose fight it is the given answer (its fight
/// the given one) and its find the level-ups; the battle listed as given, since E24 M5 T8 (F5,
/// R5-2) with the walked hero's `army` as the engine projects it ([`Hosted::armies`]).
fn fought_in(
    finds: &mut [Found],
    host: Option<&mut Hosted>,
    battle: u32,
    (fought, army): (Option<&Fought>, Option<[Option<Stack>; 7]>),
) {
    let of = |fight: Option<&Fight>| fight.is_some_and(|f| f.battle == battle);
    let mut leveled = Vec::new();
    if let Some(host) = host {
        host.battles.push(battle);
        host.armies.extend(army.map(|army| (battle, army)));
        if let Some(fought) = fought {
            for (key, answer) in &mut host.answers {
                if of(answer.fight.as_ref()) {
                    let mut given = fought.answer.clone().unwrap_or_default();
                    given.fight = Some(fought.fight.clone());
                    *answer = given;
                    leveled.push(key.find);
                }
            }
        }
    }
    let Some(fought) = fought else {
        return;
    };
    for (i, found) in finds.iter_mut().enumerate() {
        if of(found.fight.as_ref()) {
            found.fight = Some(fought.fight.clone());
        } else if !leveled.contains(&i) {
            continue;
        }
        found.levels.clone_from(&fought.levels);
    }
}

/// A visit's question (E24 M4 T2b2 part A1, design §5.4, *provisional*: the viewer's facts at 0,
/// `crate::asks::Ask`): its box of style 2, whether the status window is built again before it
/// (`status_window_choose` 0x415DE0 with 0, 1, 1) and what its OK and its Cancel show (none: not
/// built, refused in a recording; A1's every Cancel the default answer, the visit ended).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The question's box.
    pub asked: Arc<MessageBox>,
    /// The status window chosen again before it.
    pub chooses: bool,
    /// What its OK shows.
    pub yes: Option<Answer>,
    /// What its Cancel shows (E24 M4 T2b2 part A2).
    pub no: Option<Answer>,
    /// A monster's question (E24 M4 T2b2 part A2): twice its creature, its picture's frame in the
    /// attack DEF from the visit's start ([`crate::live::Attacking`]; plus 1 with the hero left
    /// of it), none else.
    pub attacker: Option<u32>,
    /// A choice's (E24 M4 T2b2 part B: style 7 or 10, its OK closing with the picture chosen):
    /// what its second picture shows (0x780A); its first's is [`Question::yes`], its Cancel's
    /// [`Question::no`].
    pub second: Option<Answer>,
    /// Its answers are the host's (E24 M5 T4b, design §5.27: live, the engine's decision open):
    /// its place among its visit's questions (0 the first). A button whose answer is not built
    /// asks the host ([`Loop::answer_asked`]); none: a record's or a recording's.
    pub hosted: Option<u8>,
    /// The host's window in place of its box (E24 M6 T1c2, *provisional*: the army dialog, which
    /// play hosts over the map, `crate::army`): live and hosted it opens no box, its OK's answer
    /// asked of the host at once ([`Loop::answer_asked`]), the map standing still under the
    /// host's window until the answer ([`Loop::close_dialog`] then, as a hosted dialog's close);
    /// its box where the host could not open the window ([`Loop::window_failed`]).
    pub window: bool,
    /// A Shipyard's boat dialog in place of its box (E24 M6 T6a, design-m6 §6.31: laid out and
    /// open as its run starts, `h3_ui::shipyard`): its Build the question's OK, its Cancel its
    /// Cancel; the map standing still under it, its boat stepped at the frame deadline.
    pub shipyard: Option<Arc<ShipyardOpen>>,
}

/// What a question's answer shows (E24 M4 T2b2 part A1): its boxes one after another, each with
/// what the panels show as it opens, and what they show at the last one's close (recorded:
/// `ask-tomb`'s morale, `ask-hire`'s army at 1660); since part A2 (*provisional*, `crate::asks::Reply`)
/// then the status window built again (a monster's join: `ask-join`'s army at 1060), the question
/// asked next (`ask-join-no`'s flight at 1060), the object taken off the map (its index in the
/// map's order) with its sound ([`Loop::take`]: `ask-join`, `ask-guard`, `ask-pandora`) or the
/// terrains revealed with the view and the minimap drawn again (`ask-cartographer` at 1060); the
/// default ends the visit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    /// The boxes.
    pub boxes: Vec<(Arc<MessageBox>, Gain)>,
    /// What the panels show at the end.
    pub gain: Gain,
    /// The status window built again after the gain (`status_window_choose` 0x415DE0 with 1, 1, 1).
    pub chooses: bool,
    /// The question asked next.
    pub then: Option<Box<Question>>,
    /// The object taken off the map, and its sound.
    pub taken: Option<(usize, Fade)>,
    /// The level-ups its experience reaches (E24 L4: a won battle's reward's, after the winner's own),
    /// due after its gain.
    pub levels: Vec<LevelBox>,
    /// What the panels show at the taken object's dissolve's end (E24 M4 T2c: a chest's
    /// experience, its levels after the chest's removal).
    pub after: Gain,
    /// What it reveals (a recording's terrains, `reveal_terrain_mask` 0x4CA240; since E24 M5 T4c
    /// play's tiles, the record's: [`Reveal`]).
    pub reveal: Reveal,
    /// A Cancel's answer marks the find answered as an OK's does (E24 M4 T2b2 part B: the
    /// Arena's, MCL-Q33).
    pub marks: bool,
    /// The battle the answer begins (E24 M4 T5b2, design §5.21: a mine's guards'): at its box's
    /// close the battle's switch, the answer's boxes after it.
    pub fight: Option<Fight>,
    /// The flag raised past the answer's last box (E24 M4 T5b2: a guarded mine's, after
    /// MINEEVNT's box: the object and the colour).
    pub flag: Option<(usize, u8)>,
    /// Kind 6 asked at its end, before its object is taken (E24 M5 T6e2, design §5.37: a guarded
    /// pile's take after its guards' battle, as its plain visit's [`Found::found`]).
    pub found: Option<FoundStatus>,
    /// The boat it puts on the map (E24 M6 T6a, design-m6 §6.31: a Shipyard's Build), drawn at the
    /// view's next draw.
    pub boat: Option<LiveBoat>,
    /// The artifact of a won battle's prize or treasure (E24 L4), which play's status before it lacks.
    pub prize: Option<u16>,
}

/// The viewer's boxes of a turn without a town (E24 M4 T2a2, design §5.3): the warning at its
/// turn's end (GENRLTXT 7, [`crate::finds::town_lost`]) and the days left at each later day's
/// start ([`crate::finds::days_left`]), `left[d - 1]` the box of `d` days, as many as the tables'
/// `[map.turn]` `town_days`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownBoxes {
    /// The warning.
    pub lost: Arc<MessageBox>,
    /// The days left's.
    pub left: Vec<Arc<MessageBox>>,
}

/// A computer player's turn's options (E24 M4 T1b2, design §5.2): Computer Walk Speed
/// (`option_computer_walk_speed` 0x698758: a step's frames as the hero speed's of that number,
/// 3 the harness's settings') and Blackout Computer (0x698790: no step seen).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Computer {
    /// Computer Walk Speed (2 to 4 drawn; 5, which the system options set with Blackout, lies
    /// past the tables: one draw as 4's).
    pub speed: usize,
    /// Blackout Computer.
    pub blackout: bool,
}

impl Default for Computer {
    fn default() -> Self {
        Self {
            speed: DEFAULT_COMPUTER_SPEED,
            blackout: false,
        }
    }
}

/// A turn's start End Turn plays (E24 M4 T1a, design §5.1, *provisional*): the live part's facts
/// and, at a week's start, the week's or the month's message laid out (the adapter's: the text,
/// [`turn::message`], in a box of style 1); since E24 M4 T1b2 the map's heroes where the turn's
/// start finds them and, for a computer player's turn in sight, its heroes' walks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextTurn {
    /// The facts.
    pub turn: Turn,
    /// The week's or the month's message; none on another day.
    pub message: Option<Arc<MessageBox>>,
    /// The map's heroes the facts hold standing ([`Turn::heroes`], [`turn::placed`]), each by
    /// its index among [`Start::heroes`] with its tile and facing: placed there as the turn
    /// starts (a computer's moves out of sight).
    pub heroes: Vec<(usize, Hero)>,
    /// A computer player's turn's heroes' walks, in order (E24 M4 T1b2: [`turn::walks`]); none
    /// for a human's.
    pub walks: Vec<Steps>,
    /// The map's objects (their indexes among the map's objects) taken off as the turn starts
    /// (E24 M4 T4c2: a record's other player's pickups without a step, MCL-Q46 (c); since E24 M4
    /// T6, R1-5, any object a stepless command removed).
    pub taken: Vec<usize>,
    /// The objects flagged as the turn starts, each by its index and its owner's colour (E24 M4
    /// T6, the reviewer's R1-5: a record's other player's stepless command's, *provisional*:
    /// nothing shown).
    pub flags: Vec<(usize, u8)>,
    /// The map's heroes taken off the map as the turn starts, by their indexes (as
    /// [`NextTurn::flags`]).
    pub lost: Vec<usize>,
    /// The heroes come into sight since the start taken off the map as the turn starts (E24 M8
    /// T5b3, as [`End::gone`]), by their record indexes (their types).
    pub gone: Vec<u8>,
    /// The empty boats put on the map as the turn starts (E24 M4 T6, the reviewer's R3-3,
    /// *provisional*: a record's boats told since the table before and before any walk of the
    /// viewer's, a boat built; as [`NextTurn::flags`], nothing shown).
    pub boats: Vec<LiveBoat>,
    /// What else the record told of the map since the table before (E24 M8 T9: tiles explored
    /// with no walk of the viewer's, a week's growth, a creature month's monsters, flags freed).
    pub told: Sighted,
    /// The map's hero of each of the kingdom's heroes, slot by slot, none for one no map hero is
    /// (E24 M4 T6, the reviewer's R1-4: a record's, its list at the turn's start, a hero lost or
    /// hired since); none: the start's choices by their slots (a recording's).
    pub list: Option<Vec<Option<usize>>>,
    /// The viewer's towns' choices then, by its town list's order (E24 M8 T9, R4-3: a record's, a
    /// town lost or taken since); none: the start's (a recording's).
    pub towns: Option<Vec<Option<ChosenTown>>>,
    /// Played at the loop's start in place of after End Turn (E24 M4 T6, the reviewer's R1-1: a
    /// record whose viewer does not act first starts in another player's turn): the first of
    /// [`Start::turns`] only.
    pub first: bool,
    /// A computer's turn the record ends in (E24 M4 T6, R1-1, *provisional*): played to its last
    /// walk, the map then left in its screen (its end is not in the record).
    pub open: bool,
    /// A hot seat's human's turn (E24 M5 T5, design §5.31): its start comes after its cover, its
    /// box and the wait ([`Start::seat`]); none: at once (a single human's, a computer's).
    pub cover: Option<Cover>,
    /// An uncovered human's turn whose start opens boxes before its redraw (E24 M7 T6c3b,
    /// design-m7 §7.48: [`Before`]); none: its start at once.
    pub before: Option<Before>,
    /// The days left to take a town the viewer is told at its turn's start in play (E24 M8 T8b:
    /// the engine's `DaysLeft`, ArrayTxt 128 or 129), before the week's message; each with its
    /// box; since E24 L12 (`MCL-STUB-4` lifted) in a record played alone too. None on another turn and
    /// on a recording's ([`Start::town`]).
    pub days: Option<(u8, Arc<MessageBox>)>,
    /// In a record played alone (E24 L12, `MCL-STUB-4` lifted), the last town's warning its frames told
    /// the viewer since the table before (the engine's `LastTownLost`, GENRLTXT 7), with how many of
    /// its walks came before it: shown at the original's next test of the scenario after them, an
    /// event's end or this turn's change ([`Loop::town_test`]). None in play (its host's,
    /// [`Loop::warn_turns`]) and on a recording's.
    pub warning: Option<(usize, Arc<MessageBox>)>,
}

/// What an uncovered human's turn shows before its start's redraw (E24 M7 T6c3b, design-m7 §7.48,
/// *provisional*: recorded, `turn-town-visit`): `player_turn_start` 0x4CC7D0's timed events
/// (0x4CC838) and town events (0x4CC83F) open their boxes before its full redraw
/// (`adventure_full_update` 0x417420), over the screen the turns before it left: the computer's
/// four buttons drawn disabled, no selection, no hint, the minimap drawn over the shield at the
/// human's start (0x413790, 0x4C786C), the last computer's window, the resource bar the day's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Before {
    /// The window the turns before it left shown (the last computer's kind 5, as the facts read
    /// it under the boxes: [`crate::turn::before`]); none: [`Before::last`]'s.
    pub status: Option<TurnStatus>,
    /// In play the window of the player whose turn began last before it, as its panel is built
    /// (design-m7 §7.107: [`crate::turn::window`], most turns out of sight and none of the
    /// record's), shown as [`crate::turn::left`] has it; none (a recording's, a game without
    /// another player's turn before it): the one shown stays.
    pub last: Option<TurnStatus>,
    /// The facing of the last computer's hero its turn left standing (its first map hero of the
    /// window's colour, *provisional*): the walk's group its standing one, frame 0 (recorded,
    /// `turn-town-visit`: the manager's group the computer's hero's); none: the walk as it was.
    pub facing: Option<Facing>,
    /// The boxes, each with the resources it gives (added, and the bar drawn with them, as it
    /// opens).
    pub events: Events,
    /// The boxes open over the start redrawn, not before it (E24 L6): the first turn of the game's
    /// first human where computers played before it (`MCL-QUIRK-126`), at which the original's game
    /// begins (`game_main` 0x4EFE70, 0x4EFE7B after the first `newday.wav`; recorded, `opt-blue`).
    pub opening: bool,
}

impl Before {
    /// Whether its boxes open before its start's redraw.
    fn redraws(&self) -> bool {
        !(self.events.is_empty() || self.opening)
    }
}

/// What a hot seat's human's turn shows before its start (E24 M5 T5, design §5.31,
/// *provisional*): the cover's facts and the start's that the turn's facts lack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cover {
    /// The view it is shown in from its cover on (the adapter's [`Draw::seat`]: a recording's
    /// hand-over's `[[seat]]`, its explored tiles); none: the live part's own.
    pub seat: Option<usize>,
    /// A computer's turn came since the last human's (`covered_view_redraw` 0x4CA5B0): the
    /// cover's sleep, move hero, cast and End Turn drawn disabled.
    pub computers: bool,
    /// The selection's window its start shows once the date's gives way (a recording's seat's
    /// `selection`); none: the one its turn's end left, else what choosing its hero shows.
    pub selection: Option<Status>,
    /// The map's timed events' boxes at its start (`map_timed_events` 0x4CD910, MCL-Q71), each
    /// with the resources it gives (the original's seven, added as its box opens).
    pub events: Events,
    /// The game's start (`adventure_manager_start` 0x406FD0, a [`NextTurn::first`] made of the
    /// live part): the start's kingdom and selection kept under the cover, as the first human's
    /// uncovered map drew them.
    pub opening: bool,
    /// The viewer's cover before the turns its view missed (MCL-Q97 (b), the user 2026-12-05;
    /// design §5.50, *provisional*: the original replays nothing at a hand-over): a
    /// [`NextTurn::first`] made of the live part as the opening is, its box the viewer's; after
    /// its box and the wait, the turns after it play (another human's walks in sight, as a
    /// computer's turn), then the viewer's own turn starts uncovered, its clock only then.
    pub replay: bool,
}

/// Boxes by colour (E24 M5 T5: [`HandOver::boxes`]).
pub type Boxes = Vec<(u8, Arc<MessageBox>)>;

/// Boxes each with the resources they give (E24 M5 T5: [`Cover::events`]); one of an OK and a
/// Cancel a question of the host's ([`Loop::start_answers`]; E24 M6).
pub type Events = Vec<(Arc<MessageBox>, [i32; 7])>;

/// A hot seat's hand-overs (E24 M5 T5, design §5.31, *provisional*): the game begun with more
/// than one human (`begin_humans` 0x699274 above 1: every later human's turn covered, MCL-Q73).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandOver {
    /// Each human's cover's box by its colour (GENRLTXT 14 with its hot seat's name, its crest
    /// captioned with its colour's name, framed in its colours: laid out by the adapter).
    pub boxes: Boxes,
    /// The cover's sound's length, ms ([`TurnArt::cover`]): the start waits for its end after
    /// the box's OK, at most [`TurnArt::wait`]; none, no wait (a run without sound: the
    /// original's `wait_for_sample` waits for nothing without its driver). A recording's; play's
    /// host tells its own as the sound is heard or not ([`Loop::cover_heard`], E24 M6 T9, MCL-Q89).
    pub sample: Option<u32>,
    /// The turns are timed: the turn's clock runs from each human's start to its turn's end
    /// (`turn_timer_start` 0x4C78F0; the timeline's `timer` lines, the clock itself §5.32's).
    pub timed: bool,
    /// The colour the frame's picture was last drawn in before the loop's start (play: the human
    /// before's, whose view's start drew it whole; the cover draws no frame); none: the
    /// viewer's.
    pub framed: Option<u8>,
}

/// A computer player's hero's walk in its turn (E24 M4 T1b2, *provisional*): the hero (its index
/// among [`Start::heroes`]), its place in the computer's kingdom's list, and its steps as a
/// recording shows them (the timeline's `hero` lines in the turn: each step's destination and the
/// way it faces; the steps it does not show, unseen ones, lie between two of them); Part B the
/// engine's moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steps {
    /// The map's hero (none of them where [`Steps::came`] names one).
    pub hero: usize,
    /// A hero come into sight since the start (E24 M8 T5b3, design-m8 §8.21: a record's walk of
    /// a hero its start does not show, MCL-Q53 (a)): its look as it came; its map hero the one of
    /// its type standing on the map as the walk begins, else this one added there as a reveal's
    /// ([`Loop::came`]). None: [`Steps::hero`].
    pub came: Option<SeenHero>,
    /// Its place in the computer's kingdom's hero list.
    pub slot: usize,
    /// Its steps' destinations and facings, in order.
    pub steps: Vec<Hero>,
    /// The steps taken unseen whatever the viewer sees (E24 M4 T4c; since E24 L6 a record's hero
    /// out of a garrison alone, whose step has no start), by their places among [`Steps::steps`].
    pub unseen: Vec<usize>,
    /// Those of its steps whose end the viewer does not see (E24 L6, MCL-Q44 (a): a hero stepping
    /// into the fog, drawn on his way there), by their places among [`Steps::steps`].
    pub out: Vec<usize>,
    /// The steps that board an empty boat or land from one (E24 M4 T4c2: a record's `Boarded`,
    /// `Landed`), each by its place among [`Steps::steps`].
    pub sea: Vec<(usize, Sea)>,
    /// Its moves' ends, in order (E24 M4 T6, the reviewer's R1-3: a record's, each command's
    /// steps a move; since T4c the objects a record's hero picks up from beside at its end); none:
    /// one move to its last step, nothing taken (a recording's).
    pub ends: Vec<End>,
    /// The record's judgement of whether the viewer sees the hero's tile as it is chosen (E24 M4
    /// T6, the reviewer's R1-2: the walk's first step's start told), each step seen but the
    /// [`Steps::unseen`] ones (Blackout apart) and each end by its [`End::seen`]; none: the
    /// viewer's explored tiles decide ([`Loop::sees`], a recording's).
    pub seen: Option<bool>,
    /// The battles it begins against a hot seat's human (E24 M5 T6c, design §5.34), in order:
    /// a recording's one its last step begins, handed over at the walk's end
    /// ([`Loop::defend_start`]); none: no battle. Since E24 M8 T6b1 (design-m8 §8.36) a server's
    /// attacks on the waiting viewer too, their boxes none; since E24 M8 T9 (R6-2) each of them,
    /// by its moves: a hero that won walks on and attacks again in the same walk.
    pub defends: Vec<Defend>,
    /// The hourglass's levels told in it (E24 L6, MCL-Q43 (a), design-last §9.61), each with the
    /// steps before it: what kind 5's glass rises to from there on. None told (a recording's, a
    /// server's, a record's): by the kingdom's points ([`OtherArt::stepped`]).
    pub glass: Vec<(usize, u8)>,
}

impl Steps {
    /// Whether it is no hero's walk but what a turn told before its first hero's step in sight (E24
    /// M8 T9, *provisional*: a record's commands without a step, [`Steps::ends`] alone): played as
    /// a walk is, no hero chosen.
    #[must_use]
    pub fn bare(&self) -> bool {
        self.steps.is_empty() && self.hero == usize::MAX && self.came.is_none()
    }
}

/// A computer's attack on a hot seat's human (E24 M5 T6c, design §5.34, *provisional*: a record's
/// battle at a recording's computer's walk's end, its box laid out by the adapter): the cover and
/// its box, the battle's switch, then on the computer's screen the defender's level-ups and what
/// the battle's end changes on the map, the computer's turn going on after it. Since E24 M8 T6b1
/// (design-m8 §8.36, *provisional*) a network game's without its box ([`Defend::told`] none: the
/// original shows neither box nor cover there, `covered_view_new_week` 0x4CA840 doing nothing),
/// the switch at the walk's end at once; live (a server's view waiting through the computer's
/// turn) its end the host's, given after the battle ([`Loop::add_defended`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defend {
    /// The battle: the record's number of the `GameEvents` whose `BattleStarted` began it.
    pub battle: u32,
    /// The winner: 0 the attacker, 1 the defender, −1 none (live, before the host gave its end).
    pub winner: i32,
    /// The cover's box (GENRLTXT 48 with the defender's owner's name and the defender's word, the
    /// defender's crest, framed in the shown human's colours); none in a network game (E24 M8
    /// T6b1): no cover, no box.
    pub told: Option<Arc<MessageBox>>,
    /// The defending hero's level-ups after it (the record's, in its owner's colours).
    pub levels: Vec<LevelBox>,
    /// The heroes off the map at its end by their tiles (the beaten side's, the attacker's the
    /// walking one): each dissolved (`killfade.82M`) where it stood.
    pub lost: Vec<Pos>,
    /// The objects that changed owner at its end (a town, a garrison taken), each by its index
    /// and its new owner's colour.
    pub flags: Vec<(usize, u8)>,
    /// Its walk's moves before it (E24 M8 T6b1: live, the record's, its hero walking on after
    /// it; [`Steps::ends`]): begun once that many of them ended. None: at the walk's end (a
    /// recording's).
    pub moves: Option<usize>,
    /// Hidden (E24 M8 T6c, design-m8 §8.39: the waiting human's Quick Combat): its boxes over
    /// the waiting view in place of the switch ([`Hidden`]: live, its result the host's end's).
    pub hidden: Option<Hidden>,
    /// What a network game's attack is on, selected before the switch (E24 M8 T8a, design-m8
    /// §8.50 step 5; since E24 M8 T10, §8.57, of every attack, not only one with no walk of its
    /// hero's in sight: [`Loop::attacked_selected`]); none: a hot seat's, the view as the attacker's
    /// walk left it.
    pub at: Option<Attacked>,
}

/// What an attack on the waiting viewer is on (E24 M8 T10, design-m8 §8.57).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attacked {
    /// The tile attacked: the hero's, or the town's entrance.
    pub at: Pos,
    /// A hero of the viewer's defends there (on the tile, or in its town's garrison).
    pub hero: bool,
}

/// A computer's move's end (E24 M4 T6, the reviewer's R1-3, R1-5, *provisional*: a record's, one
/// command's steps): the hero standing, the view drawn at its last step (`hero_move_step`'s fifth
/// argument 1, design §5.18), then what the command changes on the map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct End {
    /// The walk's steps up to it.
    pub after: usize,
    /// The number of the record's message that told it ([`Loop::behind`]); none for a recording's.
    pub message: Option<u32>,
    /// The objects its hero takes off the map (a pickup, a monster beaten: E24 L6), each by its
    /// anchor and its index among the map's objects: the hero turned to it, its dissolve with its
    /// sound where the viewer sees it ([`Loop::ai_take`]), one after another.
    pub taken: Vec<(Pos, usize, Fade)>,
    /// The objects off the map at once, nothing dissolved (their taker not told), by their indexes.
    pub removed: Vec<usize>,
    /// The objects flagged, each by its index and its owner's colour ([`Loop::raise`]).
    pub flags: Vec<(usize, u8)>,
    /// The map's heroes off the map, drawn nowhere from then on (a hero lost in sight: since E24 L6
    /// dissolved where the viewer sees it, [`Loop::ai_lost`]), by their indexes.
    pub lost: Vec<usize>,
    /// The heroes come into sight since the start off the map (E24 M8 T5b3, as
    /// [`End::lost`]), by their record indexes (their types): each the one standing as the end
    /// comes ([`Loop::standing_hero`]).
    pub gone: Vec<u8>,
    /// The empty boats put on the map (E24 M4 T6, the reviewer's R3-3: a boat the command built
    /// in sight, `BoatBuilt`).
    pub boats: Vec<LiveBoat>,
    /// What else the command told of the map (E24 M8 T9: a town taken, a hero hired in sight, an
    /// ally's tiles explored).
    pub told: Sighted,
    /// Whether the viewer sees the hero's tile there, by the record's judgement ([`Steps::seen`]:
    /// the move's last step's end told).
    pub seen: bool,
}

impl End {
    /// Whether the move only ended there: nothing taken, changed or told after its steps.
    fn quiet(&self) -> bool {
        let bare = Self {
            after: self.after,
            seen: self.seen,
            ..Self::default()
        };
        *self == bare
    }
}

/// A status window's kind asked for a time (`status_window_set_kind` 0x415D60: the manager's
/// +0x398 and +0x39C; E24 M3 T5b2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    /// The kind: 1 the date's, 2 the kingdom's.
    pub kind: u8,
    /// The millisecond from which a view's draw shows the selection's window again.
    pub end: u32,
}

/// The cursor drawn: a frame of the layout's cursor and the point its hot spot is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// The mouse manager's type (E24 M4 T1a): [`CURSOR_TYPE`] the adventure cursor's,
    /// [`DEFAULT_CURSOR`] the default one's (a message box's).
    pub kind: u32,
    /// The frame.
    pub frame: u32,
    /// The point.
    pub at: [i32; 2],
    /// Shown: a walk hides it from its first step to its end (`mouse_hide` 0x50D540: a key's
    /// 0x409013, the path's 0x407E7C).
    pub shown: bool,
}

/// The walk's drawing in memory (the timeline's `walk` lines): the lifted hero's group (the
/// adventure manager's +0x1FC), the frame pass 9 draws next (+0x200) and the view's pixel offset
/// (+0xF4, +0xF8), which every pass adds to every tile's place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Walk {
    /// The group.
    pub group: u32,
    /// The frame.
    pub frame: u32,
    /// The view's offset, x and y.
    pub offset: [i32; 2],
}

/// The minimap's last draw (`minimap_draw` 0x412C40; E24 M3 T3b, design §4.4): the view's corner
/// its box shows and the selected hero's tile, as they were then. A scroll that moves the view
/// draws it again (`view_scroll` 0x41973E), so does a hero's selection that centres the view
/// (`hero_select` 0x418046: a step lifting a hero not lifted) and each step's end
/// (`after_step_guard_check` 0x4800A5); through a step's frames its box and hero stay where they
/// were. Since E24 M4 T2d1 the objects' owners changed as they were then (a visit's end draws it,
/// `visit_and_update` 0x4AAAA0: a flag raised shows on it before the view's next draw).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Minimap {
    /// The view's corner.
    pub view: ViewAt,
    /// The selected hero's tile.
    pub hero: Option<Pos>,
    /// The selected hero's index among the map's heroes ([`Start::heroes`]).
    pub index: Option<usize>,
    /// The objects' owners changed since 0 (E24 M4 T2d1).
    pub owners: Owners,
    /// The tiles the walks explored since 0 (E24 M4 T4a2): a step's reveal shows on the minimap
    /// at its next draw, the step's end (`reveal_disk` 0x49D160 draws it at once only in a network
    /// game; design §5.12).
    pub walked: Walked,
    /// The tiles hidden again since 0 as the minimap was last drawn (E24 M8 T9).
    pub fogged: Walked,
}

/// The objects whose owner changed since the sequence's 0 (E24 M4 T2d1, design §5.6: a flag
/// raised), each by its index in the map's order with its owner's colour now, in the order first
/// changed: the live part at 0's owners with these over them (each level's index built again).
pub type Owners = Arc<Vec<(usize, Option<u8>)>>;

/// The random objects a reveal showed since the sequence's 0 (E24 M5 T9a, `MCL-STUB-18` lifted:
/// [`Sighted::pictures`]) and since E24 M7 T4d2 the towns a town screen's build gave a new
/// picture ([`TownAfter::pictures`]), each by its index in the map's order with what it is drawn
/// as, in the order shown (a town's later picture after its earlier): the live part at 0's
/// pictures with these over them (each new picture loaded, each level's index built again).
pub type Pictures = Arc<Vec<(usize, Drawn)>>;

/// A draw of the view: its corner, the objects' frame steps and the palette steps since the
/// sequence's 0 (the draw at 0 shows 0 of each: the still the live part at 0 gives), and the walk's
/// part: the view's offset, the selected hero, its lifted picture and the path's arrows; the
/// minimap as last drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draw {
    /// The view's corner.
    pub view: ViewAt,
    /// The objects' frame steps (the manager's +0x100 less its value at 0's draw).
    pub frames: u32,
    /// The palette steps (both kinds').
    pub cycles: u32,
    /// The view's pixel offset (a walk's frames slide the map under the lifted hero).
    pub offset: [i32; 2],
    /// The lifted hero on its own tile of a view that stands, the offset its own
    /// ([`crate::live::Walking::aside`]; E24 M8, design-m8 §8.69).
    pub aside: bool,
    /// The selected hero.
    pub hero: Option<Hero>,
    /// The lifted hero's group and frame (drawn at the view's middle by passes 5, 7 and 9, not on
    /// its tile; design §3.5); none while it stands on its tile.
    pub lifted: Option<[u32; 2]>,
    /// The path's arrows shown (memory's order).
    pub path: Vec<Arrow>,
    /// The minimap (E24 M3 T3b).
    pub minimap: Minimap,
    /// The kingdom as the panels last showed it (E24 M3 T4b, design §4.5): the hero and town
    /// lists' slots as last drawn and shown (a step's end shows its hero's movement bar, a lift
    /// that centres the view and a walk's end that leaves the hero unable to move every slot).
    pub kingdom: Arc<Kingdom>,
    /// The status bar's hint as last shown (E24 M3 T6a1, design §4.10: each change drawn and
    /// shown at once).
    pub hint: Hint,
    /// The selected hero's index among the map's heroes ([`Start::heroes`]; E24 M3 T6b1: a
    /// hero chosen is another), none without one.
    pub selected: Option<usize>,
    /// The panels' buttons shown pressed, by id in order (E24 M3 T6b1: each press and release
    /// drawn and shown at once).
    pub pressed: Vec<u16>,
    /// The message box over the map, its buttons' states (E24 M4 T1a); none without one.
    pub message: Option<Arc<MessageBox>>,
    /// A description held over the box by a right press (E24 L3: a level-up's offer's, `popups`).
    pub described: Option<Arc<MessageBox>>,
    /// A computer player's turn shown (E24 M4 T1b2, design §5.2: four buttons disabled, the
    /// minimap's place the shield; [`crate::live::Live::computer`]).
    pub computer: bool,
    /// Another player's turn taking the map's input (E24 M8 T5b2c1, a server's view,
    /// [`Hosted::others`]): the four buttons disabled as a computer's, no shield
    /// ([`crate::live::Live::waiting`]). Since E24 M8 T11 through the others' walks shown again at
    /// the viewer's own turn's start too, a hot seat's among them.
    pub waiting: bool,
    /// The others' walks shown again before the viewer's own turn (E24 M8 T11, `missed`): a key or a
    /// button down ends them.
    pub replaying: bool,
    /// An uncovered human's start shown before its redraw (E24 M7 T6c3b, [`Before`]): the
    /// computer's buttons still drawn disabled, the minimap over the shield
    /// ([`crate::live::Live::started`]).
    pub started: bool,
    /// The map's heroes on their tiles and facings ([`Start::heroes`]; the selected one's as it
    /// stood when last chosen away from: [`Draw::hero`] gives it): E24 M4 T1b2, a computer's moves.
    pub heroes: Arc<Vec<Hero>>,
    /// How the heroes a reveal brought into sight since the view's start are drawn (E24 M5 T12a,
    /// MCL-Q94 (a): [`Sighted::heroes`]), in order: [`Draw::heroes`] past the live part's own.
    pub seen: Arc<Vec<crate::live::LiveHero>>,
    /// The objects taken off the map (E24 M4 T2a2 part B: a pile, an artifact), by their index in
    /// the map's order, in order: the view draws without them (the level's index built again).
    pub gone: Arc<Vec<usize>>,
    /// A dissolve's step shown (E24 M4 T2a2 part B, design §5.3): over this draw, its rectangle
    /// the picture before blended towards this one.
    pub dissolve: Option<Dissolve>,
    /// What fades out where it lies on another player's turn (E24 M8, design-m8 §8.69).
    pub fading: Option<Fading>,
    /// The terrains a Cartographer revealed to the viewer since 0 (E24 M4 T2b2 part A2: a bit per
    /// terrain, `reveal_terrain_mask` 0x4CA240): every tile of them on both levels explored (each
    /// level's index built again).
    pub revealed: u32,
    /// The monster a hero visits, drawn as its attack (E24 M4 T2b2 part A2).
    pub attacking: Option<Attacking>,
    /// The objects' owners changed since 0 as the view was last drawn (E24 M4 T2d1, design §5.6:
    /// the flags' colours; the minimap's are [`Minimap::owners`]).
    pub owners: Owners,
    /// The random objects' pictures a reveal named since 0 (E24 M5 T9a: shown from the reveal's
    /// draw, as the objects it shows gone); since E24 M7 T4d2 a town's after a build, from the
    /// town screen's close.
    pub pictures: Pictures,
    /// The selected hero off its tile and not lifted (E24 M4 T2d2, design §5.7: +0x1EC 0 after
    /// `hero_select` took it off its tile, +0x20C; a boarding's dissolve and step, a landing's
    /// step): drawn nowhere.
    pub hidden: bool,
    /// The boats as the view was last drawn (E24 M4 T2d2).
    pub boats: Arc<Boats>,
    /// The tiles the walks explored since 0 as the view was last drawn (E24 M4 T4a2, design
    /// §5.13: a step's reveal shows from its first frame; the minimap's are
    /// [`Minimap::walked`]).
    pub walked: Walked,
    /// The tiles hidden again since 0 and not explored after it, as the view was last drawn (E24
    /// M8 T9, R3-1: a Cover of Darkness's).
    pub fogged: Walked,
    /// The objects come onto the map since 0 (E24 M8 T9, R3-7, [`Sighted::added`]), by their
    /// index: the view draws them from here on.
    pub added: Arc<Vec<usize>>,
    /// A battle's switch shown instead of this draw as it is (E24 M4 T5b2, design §5.21): the
    /// map's fade out and in, the battle's fade in and out.
    pub switch: Option<Switch>,
    /// The heroes gone off the map (E24 M4 T5b2: a battle lost; since E24 M4 T6, R1-5, another
    /// player's hero lost in sight), by their indexes among the map's heroes: drawn nowhere.
    pub left: Vec<usize>,
    /// A hot seat's cover shown (E24 M5 T5, design §5.31): the view drawn from the map's corner,
    /// every tile unexplored ([`Covered`]).
    pub cover: Option<Covered>,
    /// The hot seat's view shown since a hand-over ([`Cover::seat`]: the colour and the explored
    /// tiles drawn); none: the live part's own.
    pub seat: Option<usize>,
    /// The screen chat's lines the view's draw showed over it, oldest first (E24 M5 T5 part five,
    /// design §5.32: the adventure dialog's text 37, `chat_item_draw` 0x403F20).
    pub chat: Arc<Vec<Said>>,
    /// The chat edit over the status bar while a line is typed (E24 M8 T5b2c4b, design-m8 §8.30:
    /// item 38, drawn and shown at each key, `chat_edit_show` 0x554200).
    pub edit: Option<Edit>,
    /// Town Portal's town list over the map (E24 M6 T5e part B, design-m6 §6.28: its rows, its
    /// bar and its buttons as last drawn); none without one.
    pub gate: Option<Arc<TownGate>>,
    /// A Shipyard's boat dialog over the map (E24 M6 T6a, design-m6 §6.31: its status line, its
    /// boat's frame and its buttons as last drawn); none without one.
    pub shipyard: Option<Arc<ShipyardOpen>>,
    /// The clip over a hidden battle's result window (E24 M8, design-m8 §8.54); none without one.
    pub clip: Option<ClipFrame>,
    /// A hidden battle's result window standing under a box after it, its clip still (E24 L4: recorded,
    /// `after-hidden` at 860); none else.
    pub under: Option<Arc<MessageBox>>,
}

/// What a battle's switch shows (E24 M4 T5b2, design §5.21, *provisional*: the host draws it,
/// the battle's frames the battle client's): the draw it belongs to faded, or the battle's frame
/// faded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switch {
    /// The battle's frame instead of the map's (the record's number of the `GameEvents` whose
    /// `BattleStarted` began it: its first frame, or with [`Switch::ended`] its last).
    pub battle: Option<u32>,
    /// The fade's step: each channel shifted down so many bits (0 to 2); [`FADE_BLACK`] black.
    pub shift: u8,
    /// The battle's last frame under its result window, from its result's OK (its fade out):
    /// the harness's battle step keeps no screen there (`clients/capture/README.md`, "A battle in
    /// a sequence"), so a sequence's run draws nothing of it.
    pub ended: bool,
}

/// A dissolve's step (`screen_dissolve` 0x602DC0; E17 design §7.25, E24 design §5.3): the
/// screen as the draw before showed it, its rectangle (left, top, right, bottom) `step` eighths
/// of the way to the draw's (`h3_render::Screen::dissolve_rect`); the rest of the screen the one
/// before's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dissolve {
    /// What the screen showed before: outside the rectangle, and in it the picture blended from
    /// unless [`Dissolve::from`] gives another. Since E24 M4 T2d3 it may show a dissolve of its
    /// own, an earlier one ended (its step 8: the screen as that one left it, Summon Boat's
    /// first box).
    pub before: Arc<Draw>,
    /// The picture the rectangle blends from when not the screen's (E24 M4 T2d3: the back
    /// buffer's rectangle `screen_save_rect` 0x602CC0 saved, the view a first dissolve drew
    /// without the boat; its rest never shown); none: [`Dissolve::before`]'s.
    pub from: Option<Arc<Draw>>,
    /// The rectangle (left, top, right, bottom, the last two exclusive).
    pub rect: [i64; 4],
    /// The step, 0 (the picture before) to 7; 8 the dissolve ended, its rectangle the draw's.
    pub step: u8,
}

impl Dissolve {
    /// A dissolve of `rect` ended: its box alone shows the draw, the rest of the screen the one
    /// before's until something else is drawn (E24 M6 T9, recorded with the sound on, whose end the
    /// cast waits for: the lake about the sunk boat at `cast-scuttle-sound`'s 864, the minimap at
    /// `cast-portal-sound`'s 564).
    const fn ended(before: Arc<Draw>, from: Option<Arc<Draw>>, rect: [i64; 4]) -> Self {
        Self {
            before,
            from,
            rect,
            step: DISSOLVED,
        }
    }
}

/// The state after a millisecond.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// The millisecond.
    pub t: u32,
    /// The view's corner in memory.
    pub view: ViewAt,
    /// The objects' frame steps since 0's redraw stepped them (the timeline's `objects`).
    pub objects: u32,
    /// The palette steps since 0's (the timeline's `cycles`, both kinds').
    pub cycles: u32,
    /// The cursor.
    pub cursor: Cursor,
    /// What the screen's view shows: its last draw.
    pub drawn: Draw,
    /// The selected hero.
    pub hero: Option<Hero>,
    /// The walk's drawing in memory.
    pub walk: Walk,
    /// The path's arrows left, in memory's order (level, row, column: `Mem.path_arrows`).
    pub arrows: Vec<Arrow>,
    /// Move hero's and next hero's states as the screen shows them (E24 M3 T2a, design §4.1:
    /// each change drawn and shown at once).
    pub buttons: Buttons,
    /// The selected hero's movement points (its +0x4D; E24 M3 T4b): the timeline's `points`.
    pub points: Option<i32>,
    /// The game's date (E24 M4 T1a): the timeline's `date`.
    pub date: Date,
    /// The current player's colour: the timeline's `player`.
    pub player: u8,
    /// Another player's turn's status window shown (E24 M4 T1b2): its crest's, sand's and glass's
    /// frames, the timeline's `other`; none under another kind.
    pub other: Option<[u32; 3]>,
    /// The spell book open over the map (E24 M4 T2d3, design §5.8): the timeline's `book`; its
    /// screens are M5's.
    pub book: bool,
    /// The battle shown whole at this millisecond (E24 M4 T5b2, design §5.21): its winner, the
    /// timeline's `battle` (the harness's `<ms> battle <winner>`).
    pub battle: Option<i32>,
    /// A hot seat's colour shown (E24 M5 T5, design §5.31: `shown_player` 0x69778C), the
    /// timeline's `shown`; none in a single human's game.
    pub shown: Option<u8>,
    /// A hot seat's turn's clock running (the turn timer's start set and not paused), the
    /// timeline's `timer`; none in a single human's game.
    pub timer: Option<bool>,
    /// A hot seat's screen chat (E24 M5 T5 part five, design §5.32), the timeline's `chat`: each
    /// line's first draw, oldest first, −1 not drawn yet; none in a single human's game.
    pub chat: Option<Vec<i64>>,
    /// The turn's warning given in this millisecond, with the next one's interval (0 none): the
    /// timeline's `warning`.
    pub warning: Option<u32>,
}

/// A walk under way: inside a key's step or the path's walk, which wait for their frames' times.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Moving {
    /// A key's step (`adventure_key_down`: the messages given meanwhile wait for the loop), or the
    /// path's walk (`hero_move_loop`: it drains them after each step, 0x407FA7).
    key: bool,
    /// The step under way.
    direction: Direction,
    /// Whether it is the walk's last.
    last: bool,
    /// The steps after it.
    rest: VecDeque<(Direction, Pos)>,
    /// Its next frame.
    frame: usize,
    /// When the wait before that frame, or the step's end, ends.
    until: u32,
    /// The step over, its end drawn: the next one waited for (L7, [`Streamed`]).
    ended: bool,
    /// The wait of a step's one draw at Walk Speed 4 given ([`streamed::DRAW_MS`]).
    drawn: bool,
    /// The actions given meanwhile.
    queued: Vec<Action>,
}

impl Moving {
    /// Whether an action given meanwhile ends the path's walk ([`Action::ends_walk`]).
    fn ends(&self) -> bool {
        !self.key && self.queued.iter().any(|a| a.ends_walk())
    }
}

/// The original's adventure loop (§3.1, §3.4, §3.5), one millisecond at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop {
    rules: Rules,
    /// The map's last column and row the view's middle may show.
    last: i32,
    /// The scroll step's tiles.
    step: i32,
    /// The hero speed's frames: the pixels each slides the view by (none: one draw).
    pixels: Vec<i32>,
    /// The palette tick's next time (0x6989B4) and the steps since before 0's.
    palette_at: u32,
    ticks: u32,
    /// The idle redraw's next time (`frame_deadline` 0x698998) and the steps since before 0's
    /// redraw (+0x100 less its value then).
    frame_at: u32,
    steps: u32,
    /// The mouse poll's next time (0x69CA18).
    poll_at: u32,
    /// The scroll's last time (`scroll_time` 0x691674).
    scroll_at: u32,
    view: ViewAt,
    pointer: [i32; 2],
    cursor: Cursor,
    drawn: Draw,
    hero: Option<Hero>,
    /// The selected hero lifted off its tile (the manager's +0x1EC, +0x20C).
    lifted: bool,
    /// The selected hero off its tile and not lifted (E24 M4 T2d2: [`Draw::hidden`]).
    hidden: bool,
    walk: Walk,
    /// The path shown, in its order from the hero (its last arrow the destination), each arrow with
    /// the step onto it.
    path: Vec<(Direction, Arrow)>,
    paths: Vec<Vec<Arrow>>,
    moving: Option<Moving>,
    /// A path's walk started since the flag was last taken: it empties the input queue at its
    /// start (0x407E87), the messages behind its click gone ([`Loop::resume`]).
    flushed: bool,
    /// The window's live input ([`Start::live`]).
    live: bool,
    /// The map's sound and its cues not taken yet ([`Start::sound`]).
    sound: Option<Sound>,
    /// The viewer's kingdom in memory ([`Start::kingdom`], its selected hero's points
    /// [`Start::points`]'): a walk the points end leaves its hero unable to move.
    kingdom: Kingdom,
    /// The selected hero's points by millisecond ([`Start::points`]).
    points: Vec<(u32, i32)>,
    /// The cursor's frames after a walk by millisecond ([`Start::reached`]) and the millisecond
    /// run now.
    reached: Vec<(u32, u32)>,
    now: u32,
    /// Move hero's and next hero's states.
    buttons: Buttons,
    /// The status window's kind asked (the manager's +0x398; 0 the selection's) and its end
    /// (+0x39C; E24 M3 T5b2).
    asked: u8,
    end: u32,
    /// When the date's window stepped its frame last, or was built (its panel's +0x44).
    stepped: u32,
    /// The kingdom's window, as the live part at 0 shows it.
    realm: Option<KingdomStatus>,
    /// The mouse-over ([`Start::hover`]) and the map's levels.
    hover: Option<Arc<Hover>>,
    levels: usize,
    /// The selected hero's record index (the mouse-over's).
    selected_id: Option<u8>,
    /// The selected hero walked since 0: the facts' reach is no longer its.
    walked: bool,
    /// The view's column and row the mouse was over at the last look (the manager's +0xEC,
    /// +0xF0); none after a walk's end or a key's step, and at 0.
    column: Option<[i32; 2]>,
    /// The panel's item the hint looked at last (0x65F228; none: -1).
    last_item: Option<u16>,
    /// A redraw of every dialog item hid the status bar's hint this turn: the client's fix draws
    /// the hint of the mouse's item again at the turn's end (MCL-Q22, [`Loop::hint_again`]).
    rehint: bool,
    /// What a click on the view would do (the manager's +0x40; T6b's).
    action: hover::Action,
    /// The map's heroes on their tiles and facings: the selected one's as it stood when last
    /// chosen away from (E24 M3 T6b1).
    heroes: Vec<Hero>,
    /// The selected hero's index among them.
    index: Option<usize>,
    /// What choosing each hero and town shows: a hero's path as it was when chosen away from.
    chosen: Chosen,
    /// The button the mouse holds down (`def_button_message`'s loop, 0x45641C: only the tick
    /// runs, the messages go to the button): its id and whether the mouse is over it.
    held: Option<(u16, bool)>,
    /// The buttons a hotkey holds pressed, with the key.
    keyed: Vec<(Hotkey, u16)>,
    /// The mouse holds the minimap down (`minimap_click`'s own loop from 0x40A344: the tick by
    /// each message's wait, every message but the mouse's moves and its release dropped; E24 M3
    /// T6b2), with the point of the last message its loop took (the press's, then each move's).
    dragging: Option<[i32; 2]>,
    /// A click's divisor on this map's minimap (the f32's bits: [`MinimapArt::click`]).
    scale: u32,
    /// An item of the status window holds the press (its state's bit 1, `sub_44FF60` 0x450030):
    /// the left button's next release, wherever, is its command (0x409FD8); a window built again
    /// meanwhile takes it with its items.
    status_held: bool,
    /// The current player ([`Start::player`]).
    player: u8,
    /// Move Reminder's setting and End Turn's question ([`Start::move_reminder`],
    /// [`Start::question`]).
    move_reminder: bool,
    question: Option<Arc<MessageBox>>,
    /// The turns' starts ([`Start::turns`]) and the next one's place among them.
    turns: Arc<Vec<NextTurn>>,
    next_turn: usize,
    /// The turn whose record's warning was shown ([`NextTurn::warning`]).
    town_warned: Option<usize>,
    /// The millisecond End Turn's change found no next turn while live (E24 M5 T3b): the host's
    /// session plays the End Turn and gives the turns after it ([`Loop::add_turns`]).
    turns_asked: Option<u32>,
    /// What a server's host grafted onto the turns later (E24 M8 T5b1, [`Loop::grow_turns`]); a
    /// start's own since E24 M8 T5c's check ([`Hosted::grafts`]).
    grafts: Grafts,
    /// The millisecond the System Options button's command asked the host for its dialog (E27 M5
    /// T1b, decision 79: [`Hosted::dialogs`]); none since [`Loop::close_dialog`].
    dialog_asked: Option<u32>,
    /// Whether the dialog asked is Save's screen, by its key (E24 M8, [`Loop::save_asked`]).
    save_asked: bool,
    /// The town screen asked of the host (E24 M7 T3a: [`Hosted::towns`]); none since
    /// [`Loop::close_town`].
    town_asked: Option<TownAsked>,
    /// The hero screen asked of the host (E24 M6 T3c1b: [`Hosted::heroes`]); none since
    /// [`Loop::close_hero`].
    hero_asked: Option<HeroAsked>,
    /// The spell book asked of the host (E24 M6 T5c2: [`Hosted::books`]); none since
    /// [`Loop::close_book`].
    book_asked: Option<BookAsked>,
    /// The plain view of the world asked of the host, by its millisecond (E24 M6 T9).
    world_asked: Option<u32>,
    /// The quest log asked of the host, by its millisecond (E24 L9).
    quests_asked: Option<u32>,
    /// The Kingdom Overview asked of the host (E24 L10: [`Hosted::kingdoms`]); none since
    /// [`Loop::close_kingdom`].
    kingdom_asked: Option<KingdomAsked>,
    /// The Thieves' Guild's window asked of the host (E24 M7 T6b4: [`Hosted::thieves`]); none
    /// since [`Loop::close_thieves`].
    thieves_asked: Option<ThievesAsked>,
    /// An ally's town asked of the host ([`Loop::ally_asked`]; E24 M8 T10).
    ally_asked: Option<(u32, Pos)>,
    /// A hero's entry's town screen (E24 M7 T3a2), since E24 M7 T6b4 a Den of Thieves' window: its
    /// ask's millisecond and the find whose visit ends at its close ([`Loop::dialog_gone`]).
    entered: Option<(u32, usize)>,
    /// The message box open over the map (E24 M4 T1a), and the boxes waiting to open as it closes
    /// (E24 M4 T2a2: the days left's, then the week's).
    boxed: Option<Boxed>,
    waiting: VecDeque<(Arc<MessageBox>, Told)>,
    /// The finds ([`Start::finds`]) and those told once, by their place among them; those whose
    /// question's OK was taken (E24 M4 T2b2).
    finds: Arc<Vec<Found>>,
    /// What the viewer's visits took ([`Start::took`]; E24 M8 T10).
    took: Arc<Took>,
    told: Vec<usize>,
    answered: Vec<usize>,
    /// The objects' owners changed since 0 in memory (E24 M4 T2d1: the flags raised), which the
    /// view and the minimap take at their draws.
    owners: Owners,
    /// The viewer's boxes of a turn without a town ([`Start::town`]) and its days without a town
    /// (the player's +0x3D: −1 not counting, *provisional*: a new game's at 0).
    town: Option<Arc<TownBoxes>>,
    days: i32,
    /// Kind 6's window a pile's visit asked (E24 M4 T2a2 part B: the chooser's kind 6 builds it).
    found: Option<FoundStatus>,
    /// An object's dissolve under way (E24 M4 T2a2 part B): the map stopped until its end.
    dissolving: Option<Dissolving>,
    /// The last cast's spell's sound where its length is known, and the wait for it under way
    /// (E24 M6 T9, `sounding`).
    sample: Option<Sample>,
    sounding: Option<Sounding>,
    /// A battle's switch under way (E24 M4 T5b2, design §5.21): the map stopped until its end.
    switching: Option<Switching>,
    /// The millisecond the last battle showed whole and its winner (the timeline's `battle`).
    whole: Option<(u32, i32)>,
    /// The battles a switch handed over (their record's numbers): a walk's end lists none of
    /// them again ([`Loop::battles`]).
    switched: Vec<u32>,
    /// How the hero's move under way began, and the walk's end's request of the terrain's music
    /// still to come once its visit is over (E24 M5 T6a, design §5.33, MCL-Q47: after its battle;
    /// since E24 M7 T9 after every visit: [`Loop::walk_end_music`]).
    by: By,
    due: Due,
    /// The heroes off the map (E24 M4 T5b2: a battle lost; since E24 M4 T6, R1-5, another
    /// player's hero lost in sight), by their indexes among the map's heroes.
    left: Vec<usize>,
    /// The other players' heroes standing where their last step went out of the viewer's sight (E24
    /// L6, MCL-Q44 (a)), by the same indexes ([`Loop::found`]).
    strayed: Vec<usize>,
    /// The heroes of [`Loop::left`] that went into a garrison asleep (E24 M7 T8b: the hero's
    /// +0x11C, which no garrison move writes; [`Loop::town_after`]), by the same indexes.
    slept: Vec<usize>,
    /// The kingdom's slots of the heroes battles took off the map, in order (E24 M4 T6:
    /// [`Loop::slots_left`]).
    slots_left: Vec<usize>,
    /// The input queue emptied (`input_flush` 0x4EC570: a box's opening, a human's turn's
    /// start): the actions after this one in its millisecond are dropped.
    flush: bool,
    /// Computer Walk Speed's frames: the pixels each slides the view by (none: one draw); Blackout
    /// Computer (E24 M4 T1b2, [`Start::computer`]).
    computer_pixels: Vec<i32>,
    /// Computer Walk Speed, read at each step ([`Start::computer`], [`Options::computer`]).
    computer_speed: usize,
    blackout: bool,
    /// Show Route and what its walks left (E24 M8 T10, [`Options::show_route`]).
    route: options::Route,
    /// A computer player's turn under way (E24 M4 T1b2), and its step under way: its direction,
    /// its next frame and when that frame, or its end, comes.
    ai: Option<AiTurn>,
    ai_step: Option<(Direction, usize, u32)>,
    /// The single draws of a computer's step at speed 4 in this millisecond, each as the screen
    /// showed it ([`Loop::take_held`]).
    within: Vec<State>,
    /// The selected hero's experience ([`Start::experience`]) and level (E24 M4 T2c), the map's
    /// hero they are of (the selected one at 0) and its level-ups' dialogs
    /// ([`Start::level_ups`]).
    experience: Option<u32>,
    hero_level: u8,
    experienced: Option<usize>,
    level_ups: Arc<Vec<LevelBox>>,
    /// A record's find whose visit is under way and whose level-ups wait for its experience, and
    /// the level-ups due (E24 M4 T6, the reviewer's R2-3: [`Found::levels`]).
    leveling: Option<usize>,
    due_levels: VecDeque<LevelBox>,
    /// Play's status after a reply whose level-ups follow its gain (E24 M6 T3a, [`Gain::shown`]):
    /// taken at the last level-up's close, not before their dialogs.
    shown_due: Option<HeroShown>,
    /// A guards' battle's rest waiting for the winner's level-ups (E24 M5 T6e2, design §5.37,
    /// [`Loop::rest_after`]): the battle and the answer that began it, its fight taken.
    rest: Option<(u32, Box<Answer>)>,
    /// The sound of the raised creatures' box while it is open (E24 L4, [`Told::Raised`]).
    raised_sound: Option<String>,
    /// The hero that came back from a battle not chosen again yet (E24 L4, [`Loop::choose_again`]):
    /// what its level-ups raised.
    chosen_again: Option<Vec<Gain>>,
    /// The boats in memory and the map's water ([`Start::boats`], [`Start::water`]), and the boat's
    /// visit the step under way ends with (E24 M4 T2d2).
    boats: Boats,
    water: Arc<Vec<bool>>,
    aboard: Option<Aboard>,
    /// The spells cast through the book ([`Start::casts`]) and the next one's place among them,
    /// and the book open (E24 M4 T2d3).
    casts: Arc<Vec<Cast>>,
    cast_boxes: Arc<Vec<Option<Arc<MessageBox>>>>,
    /// The popups known ([`Start::popups`], play's [`Loop::give_popup`]), by their right press's
    /// millisecond, and the one asked of the host ([`Loop::popup_asked`]).
    popups: Arc<Vec<Popup>>,
    popup_asked: Option<PopupAsked>,
    /// The right press's millisecond of the text held over a box, and the cursor's type and frame
    /// before it (E24 L3).
    describing: Option<(u32, [u32; 2])>,
    next_cast: usize,
    book: bool,
    /// The hosted book closed by the host at this millisecond with its cast given (E24 M6 T5f1,
    /// design-m6 §6.29: [`Loop::dialog_gone`]): closed after the loop's turn, as a recording's
    /// click on its place ([`Loop::book_close`]).
    book_closing: bool,
    /// A cast's target dialog open over the map (E24 M6 T5e, design-m6 §6.27: Dimension Door's,
    /// Scuttle Boat's).
    targeting: Option<Targeting>,
    /// [`Start::cast_gates`], and Town Portal's town list open over the map with its cast (E24 M6
    /// T5e part B, design-m6 §6.28).
    cast_gates: Arc<Vec<Option<Arc<TownGate>>>>,
    gating: Option<Gating>,
    /// A Shipyard's boat dialog open over the map with its question (E24 M6 T6a, design-m6
    /// §6.31).
    shipyarding: Option<Shipyarding>,
    /// Play's cast at the target chosen asked of the host (E24 M6 T5f2, [`Loop::target_asked`]).
    target_asked: Option<TargetAsked>,
    /// The engine's walks ([`Start::moves`]), the next one's place among them, the one under way
    /// and its step, the tiles the walks explored and the step off the record found in this
    /// millisecond (E24 M4 T4a2).
    moves: Option<Arc<Vec<Move>>>,
    /// The hot seat's host's facts ([`Start::host`]), the walk asked of it and the stand whose
    /// reach is asked (E24 M5 T4a): each kept until the host answers.
    host: Option<Arc<Hosted>>,
    walk_asked: Option<WalkAsked>,
    /// The streamed walk's next step, or its stop, asked of the host (E24's last task, L7).
    step_asked: Option<StepAsked>,
    /// The question's answer asked of the host (E24 M5 T4b, [`Loop::answer_asked`]).
    answer_asked: Option<AnswerAsked>,
    /// The host's window asked in place of a question's box shows over the map (E24 M6 T1c2,
    /// [`Question::window`]) until its answer.
    window_open: bool,
    /// The level-up's offer asked of the host (E24 M5 T4b, [`Loop::level_asked`]).
    level_asked: Option<LevelAsked>,
    /// Space's revisit asked of the host (E24 M5 T4b, [`Loop::revisit_asked`]).
    revisit_asked: Option<RevisitAsked>,
    /// The close of a start's box that told experience, whose level-up is asked of the host
    /// ([`Loop::learnt_asked`]).
    learnt_asked: Option<u32>,
    /// The visits by Space of a record shown without a host taken so far ([`Loop::visit`]).
    revisits: usize,
    /// A Shipyard's click asked of the host (E24 M6 T9, [`Loop::shipyard_asked`]), and the find of
    /// the one under way ([`Loop::shipyard_used`]).
    shipyard_asked: Option<ShipyardAsked>,
    shipyard: Option<usize>,
    /// The battle asked of the host where the map hands it over (E24 M5 T6a,
    /// [`Loop::battle_asked`]).
    battle_asked: Option<BattleAsked>,
    /// A hidden battle's answer the host is to play (E24 M8 T6c, [`Loop::hidden_asked`]).
    hidden_asked: Option<HiddenAsked>,
    /// The client's own picks in play (E24 M5 T4b, [`Hosted::picks`]); none: in turn.
    picks: Option<Picks>,
    /// The host's answers and level-ups' offers taken so far (E24 M5 T4b: a stand's), since E24
    /// M6 T8 (R4-1) the hosted windows' closes among them.
    answers_taken: usize,
    reach_asked: Option<(u32, Stand)>,
    /// The marks the mouse-over holds, by the reach that brought them (E24 L1,
    /// [`Loop::learn_marks`]).
    hints: Option<Arc<hover::Learnt>>,
    /// The heroes' destinations and the host's ways to them (E24 M8, `goals`).
    goals: Goals,
    next_move: usize,
    walking: Option<(usize, usize)>,
    /// The engine's walk taken last (E24 M4 T6, R2-1: a record's find is its end's,
    /// [`Found::walk`]); none before the first or past the last.
    last_move: Option<usize>,
    walked_tiles: Walked,
    /// The tiles hidden again (E24 M8 T9, [`Draw::fogged`]).
    fogged: Walked,
    /// How many of the host's facts of the map ([`Hosted::learnt`]) the map took or left (E24 M8
    /// T9, [`Loop::learn`]).
    learnt: usize,
    off_record: Option<Unplayable>,
    /// The battles handed over so far (E24 M4 T5b1): each walk's end that began one, its
    /// millisecond and [`Move::battle`]; since E24 M4 T5b2 each switch's where it shows the
    /// battle whole ([`Loop::battles`]).
    battles: Vec<(u32, u32)>,
    /// A hot seat's hand-overs ([`Start::seat`]; E24 M5 T5, design §5.31): the colour shown, the
    /// turn's clock running, the colour the frame's picture was last drawn in, the view shown
    /// ([`Draw::seat`]), the cover drawn, the hand-over under way, each human's turn's end left
    /// for its next start and the live part's viewer (whose choices [`Start::chosen`] are).
    seat: Option<Arc<HandOver>>,
    shown: u8,
    timer: bool,
    framed: u8,
    seat_shown: Option<usize>,
    covered: Option<Covered>,
    handing: Option<Handing>,
    /// An uncovered human's turn whose start waits for its boxes' close (E24 M7 T6c3b:
    /// [`Before`]).
    starting: Option<Starting>,
    /// A computer's attack on a hot seat's human under way (E24 M5 T6c, design §5.34), and
    /// whether one came in the computer's turn under way.
    defending: Option<Box<defend::Defending>>,
    attacked: bool,
    /// The millisecond kind 5's window last stepped or was built (the panel's +0x40), through the
    /// computers' turns.
    other_stepped: u32,
    /// The viewer saw a step of the computer's turn under way ([`Loop::ai_end`]).
    ai_walked: bool,
    /// The last network game's attack that began ([`Loop::called`]; E24 M8 T10).
    called: Option<(u32, u32)>,
    /// The last turn begun in a server's view ([`Loop::turned`]; E24 M8, MCL-Q186).
    turned: Option<(u32, bool)>,
    ends: BTreeMap<u8, Ended>,
    /// The others' turns the viewer waits through and what shows again of them (E24 M8 T11).
    missed: Option<Box<missed::Missed>>,
    /// What fades out of the map in them (E24 M8, design-m8 §8.69).
    fading: Option<aside::Fade>,
    /// The adventure options, the puzzle map, the scenario information and the dig (E24 L8).
    screens: screens::Screens,
    viewer: u8,
    /// A timed turn's clock (E24 M5 T5 part five, design §5.32: [`Start::clock`]): the turn timer
    /// as it runs, the tick's next 60-ms call, the screen chat, the last warning given (its
    /// millisecond and next interval), the chat's last sample's end (none: none played), the
    /// host's expiry and whether the view's first start took the host's time left.
    clock: Option<Arc<TurnClock>>,
    turn_timer: Option<TurnTimer>,
    tick_at: u32,
    chat: Chat,
    warned: Option<(u32, u32)>,
    chat_sample: Option<u32>,
    /// The chat's sounds' lengths and the human players ([`Start::chat`]; E24 M8 T5b2c4b), the
    /// chat edit while a line is typed (none: closed) and the lines typed not taken yet.
    chat_samples: [Option<u32>; 3],
    chat_humans: Vec<u8>,
    edit: Option<Edit>,
    typed: Vec<(u32, Typed)>,
    /// The questions among a turn's start's boxes answered ([`Loop::start_answers`]; E24 M6).
    start_answers: Vec<(u32, bool)>,
    /// The lines from outside the loop at their milliseconds ([`Loop::hear`]) and how many of them
    /// it added.
    heard: Vec<(u32, Said)>,
    heard_next: usize,
    /// The chat as each battle handed over at its millisecond left it ([`Loop::chat_left`]; E24
    /// M8), and whether it took the chat's place since the last draw.
    chat_lefts: Vec<(u32, Vec<ChatLine>)>,
    chat_anew: bool,
    /// How many of the host's boxes opened ([`Loop::say_box`]; E24 M8 T8b) and those closed.
    boxes_next: usize,
    /// How many of the host's words to show the walks missed were taken ([`Hosted::walks`]).
    walks_next: usize,
    /// The clip of the result window open and when it opened (E24 M8: [`Loop::clip_open`]).
    clip: Option<(u32, Arc<ResultClip>)>,
    boxes_closed: Vec<HostClose>,
    /// How many of the host's finds opened ([`Loop::open_find`]; E24 M8 T10).
    opens_next: usize,
    /// The host's expiries ([`Loop::expire`]), each the end of the timer running then.
    expired_at: Vec<u32>,
    left_taken: bool,
    /// The host's time left at a timer's start, by its millisecond ([`Loop::timer_left`]).
    lefts: Vec<(u32, u32)>,
    /// The host's turn's time each battle took, by the battle's number ([`Loop::timer_ran`]).
    ran: Vec<(u32, u32)>,
    /// The host's holds and resumes of the turn's timer, in order ([`Loop::timer_hold`],
    /// [`Loop::timer_resume`]).
    holds: Vec<(u32, Option<u32>)>,
}

/// The turn timer running (E24 M5 T5 part five: `turn_timer` 0x69D630's +4, +0 and +0xC, in the
/// loop's milliseconds, a start before its 0 negative), and the millisecond it was started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TurnTimer {
    start: i64,
    last: i64,
    next: u32,
    at: u32,
    /// Held by the host (E24 M8 T6b3, design-m8 §8.38: a level-up holds the game): no warning.
    held: bool,
}

/// An uncovered human's turn whose start waits for the boxes before its redraw (E24 M7 T6c3b,
/// [`Before`]): the turn, its selection and what the turn before it left.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Starting {
    next: NextTurn,
    choice: Choice,
    ended: Ended,
}

/// A hot seat's hand-over under way (E24 M5 T5, design §5.31): the turn it starts and its
/// selection, the cover's sample's end, the start's millisecond once the box's OK came (the
/// wait), the actions given meanwhile and the timed events' boxes left.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Handing {
    next: NextTurn,
    choice: Choice,
    /// The millisecond the cover's sound began.
    covered: u32,
    /// The wait after its box's OK: its beginning and its end at most.
    wait: Option<(u32, u32)>,
    queued: Vec<Action>,
    events: VecDeque<(Arc<MessageBox>, [i32; 7])>,
}

/// A computer player's turn under way (E24 M4 T1b2, design §5.2, *provisional*): its facts, kind
/// 5's window, its heroes' walks left and the step under way, and what the viewer's turn's end
/// left for its next day.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AiTurn {
    /// The computer's kingdom (the turn's facts): its heroes' points, its selection.
    kingdom: Kingdom,
    /// Kind 5's window.
    status: TurnStatus,
    /// The heroes' walks left.
    walks: VecDeque<Steps>,
    /// The walking hero's place in the computer's kingdom (the current player's selected hero:
    /// the timeline's `points`) and its steps left, each with whether it is taken unseen and
    /// what it does with a boat (E24 M4 T4c2).
    slot: usize,
    steps: VecDeque<AiStep>,
    /// The steps of the walk under way taken so far, its moves' ends left (E24 M4 T6, R1-3: each
    /// command's move; since T4c the objects it takes at its end) and the record's judgement of
    /// what the viewer sees of it (R1-2, [`Steps::seen`]).
    done: usize,
    ends: VecDeque<End>,
    judged: Option<bool>,
    /// Whether a hero of the turn was chosen (E24 M4 T4c2: the next one's choice puts it back).
    chosen: bool,
    /// The record ends in this turn (E24 M4 T6, R1-1, [`NextTurn::open`]).
    open: bool,
    /// The viewer's turn's end.
    ended: Ended,
    /// The battles left of the walk under way (E24 M5 T6c, [`Steps::defends`]).
    defends: VecDeque<Defend>,
    /// What the move's end under way still takes off the map or changes (E24 L6, [`Leaving`]).
    leaving: VecDeque<Leaving>,
    /// The hourglass's levels left of the walk under way ([`Steps::glass`]) and the last one told.
    glass: VecDeque<(usize, u8)>,
    level: Option<u8>,
    /// The walks begun and the moves' ends of the one under way taken (E24 M8 T5b1, with
    /// [`AiTurn::done`]: how far the turn went, [`Mark`]); since E24 M8 T6b1 its battles begun.
    begun: usize,
    taken: usize,
    defended: usize,
    /// What a server's host grafted on since the turn's start (E24 M8 T5b1), each graft's
    /// millisecond and how far its known walks went before it: nothing past that before the
    /// millisecond.
    grafts: VecDeque<(u32, Mark)>,
}

/// What a computer's move's end does on the map, one after another (E24 L6, design-last §9.60:
/// a battle's beaten hero leaves first, `battle_aftermath` 0x4AC930; then what the command changed;
/// then what its hero took).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Leaving {
    /// A hero off the map, by its index, dissolved where it shows ([`Loop::ai_lost`]).
    Hero(usize, Option<bool>),
    /// The rest of the end's changes, at once.
    Rest(Box<End>),
    /// An object its hero took ([`Loop::ai_take`]), with the record's judgement of its sight.
    Object((Pos, usize, Fade), Option<bool>),
}

impl AiTurn {
    /// The level the hourglass rises to from here on ([`Steps::glass`]), the walk's steps so far
    /// done.
    fn fill(&mut self) {
        while let Some((_, level)) = self.glass.pop_front_if(|(after, _)| *after <= self.done) {
            self.level = Some(level);
        }
    }

    /// How far the turn went.
    fn at(&self) -> Mark {
        Mark {
            walks: self.begun,
            steps: self.done,
            ends: self.taken,
            defended: self.defended,
        }
    }

    /// Whether what comes next of it was grafted on later than `t` (E24 M8 T5b1): not known yet.
    fn held(&self, t: u32) -> bool {
        let next = self.grafts.front();
        next.is_some_and(|&(g, mark)| t < g && self.at() >= mark)
    }

    /// The turn grown at `g` by a server's host (E24 M8 T5b1, [`Loop::grow_turns`]): `known` its
    /// walks before, `grown` the turn grown ([`grows`]). The walks not begun the grown ones; the
    /// last known one's new steps and moves' ends after its known ones when it is under way or
    /// done (the same hero walking on), the new walks after it; then whether it is still open,
    /// none of it taken before `g`.
    fn grow(&mut self, known: &[Steps], grown: &NextTurn, g: u32) {
        let k = known.len();
        if self.begun < k {
            self.walks = grown.walks.iter().skip(self.begun).cloned().collect();
        } else {
            let new = k.checked_sub(1).and_then(|i| grown.walks.get(i));
            if let (Some(old), Some(new)) = (known.last(), new) {
                self.steps.extend(steps_from(new, old.steps.len()));
                self.ends
                    .extend(new.ends.iter().skip(old.ends.len()).cloned());
                // A battle told with its last steps, or after them (E24 M8 T6b1: an attack
                // without a step of its own).
                self.defends
                    .extend(new.defends.iter().skip(old.defends.len()).cloned());
                self.glass
                    .extend(new.glass.iter().skip(old.glass.len()).copied());
            }
            self.walks.extend(grown.walks.iter().skip(k).cloned());
        }
        self.open = grown.open;
        self.grafts.push_back((g, Mark::of(known)));
    }
}

/// What a server's host grafted onto a view's turns (E24 M8 T5b1, [`Loop::grow_turns`]): by the
/// turn's place among the view's turns, each graft's millisecond and how far the turn's known walks
/// went before it ([`Mark`]: nothing past that before the millisecond). A view's loops know them
/// from 0 on (the replay runs again from before each graft); a start's ([`Hosted::grafts`], E24 M8
/// T5c's check, design-m8 §8.33) give them to a loop started afresh, the window's headless check:
/// the turns its start holds are the ones grown since, closed where they closed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grafts(Arc<BTreeMap<usize, Vec<(u32, Mark)>>>);

impl Grafts {
    /// Whether no turn was grafted on.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// How far into another player's turn a graft's parts begin (E24 M8 T5b1, design-m8 §8.20,
/// *provisional*): the walks begun, then the steps and the moves' ends taken of the last, then
/// (E24 M8 T6b1) its battles against the viewer begun; ordered as a computer's turn takes them
/// (each walk's ends taken as its steps reach them, its battles after them).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Mark {
    walks: usize,
    steps: usize,
    ends: usize,
    defended: usize,
}

impl Mark {
    /// The end of the walks `walks`: all of them begun, the last one's steps and ends taken and
    /// its battles begun.
    fn of(walks: &[Steps]) -> Self {
        walks.last().map_or(Self::default(), |w| Self {
            walks: walks.len(),
            steps: w.steps.len(),
            ends: w.ends.len(),
            defended: w.defends.len(),
        })
    }
}

/// A step of a computer's walk as its turn takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AiStep {
    to: Hero,
    /// Taken unseen ([`Steps::unseen`]).
    unseen: bool,
    /// Its end out of the viewer's sight ([`Steps::out`]).
    out: bool,
    /// What it does with a boat.
    sea: Option<Sea>,
}

/// The steps of `walk` from its `from`th on as a computer's turn takes them.
fn steps_from(walk: &Steps, from: usize) -> impl Iterator<Item = AiStep> + '_ {
    walk.steps
        .iter()
        .enumerate()
        .skip(from)
        .map(|(i, &to)| AiStep {
            to,
            unseen: walk.unseen.contains(&i),
            out: walk.out.contains(&i),
            sea: walk.sea.iter().find(|(s, _)| *s == i).map(|&(_, sea)| sea),
        })
}

/// Whether `grown` is the open turn `known` grown (E24 M8 T5b1, design-m8 §8.20: a server's
/// record read again): the same player's, the known walks but the last the same, the last one's
/// steps and moves' ends extended (the same hero walking on), new walks after it. The rest of its
/// facts are the known turn's ([`Loop::grow_turns`] keeps them).
#[must_use]
pub fn grows(known: &NextTurn, grown: &NextTurn) -> bool {
    if known.turn.player != grown.turn.player {
        return false;
    }
    let k = known.walks.len();
    let Some(rest) = k.checked_sub(1) else {
        return true;
    };
    let (Some(old), Some(new)) = (known.walks.get(rest), grown.walks.get(rest)) else {
        return false;
    };
    let n = old.steps.len();
    let cut = Steps {
        steps: new.steps.iter().take(n).copied().collect(),
        unseen: new.unseen.iter().filter(|&&i| i < n).copied().collect(),
        out: new.out.iter().filter(|&&i| i < n).copied().collect(),
        sea: new.sea.iter().filter(|(i, _)| *i < n).copied().collect(),
        ends: new.ends.iter().take(old.ends.len()).cloned().collect(),
        glass: new.glass.iter().take(old.glass.len()).copied().collect(),
        // A battle told since (E24 M8 T6b1).
        defends: new
            .defends
            .iter()
            .take(old.defends.len())
            .cloned()
            .collect(),
        ..new.clone()
    };
    known.walks.get(..rest) == grown.walks.get(..rest) && cut == *old
}

/// What the viewer's turn's end leaves for its next day (E24 M4 T1a's turn's change): its
/// selection, the selection's window memory kept and the path shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Ended {
    before: Selected,
    window: Option<Status>,
    path: Vec<(Direction, Arrow)>,
}

/// The next day's selection as the turn's facts give it (E24 M4 T1a): the kingdom's hero `i` and
/// its map hero, or the town `i` and what choosing it shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Choice {
    hero: Option<(usize, usize)>,
    town: Option<(usize, ChosenTown)>,
}

/// A message box open over the map (E24 M4 T1a, design §5.1): what its OK does, the box and the
/// button it holds, the cursor before it (restored at its end).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Boxed {
    /// What the box is.
    told: Told,
    open: Open,
    /// The cursor's type and frame before the box.
    cursor: [u32; 2],
    /// Its deadline (E24 M5 T5 part five, design §5.32: opened with less than the clock's
    /// deadline left in a timed turn, `message_box_build` 0x4F6990; the expiry's own), at which
    /// it closes by itself (9999: its caller's else).
    deadline: Option<u32>,
    /// Whether the level-ups the game holds open open after its close ([`Loop::learnt`]).
    learns: bool,
}

/// A wait's box under way (E24 M8 T6b3, [`Told::Wait`]): its battle's end, which goes on after it,
/// the creature's item, its frames, the one shown and when the next is due.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Waiting {
    battle: Box<Aftermath>,
    creature: u16,
    frames: u32,
    frame: u32,
    next: u32,
}

/// Level-ups under way (E24 M4 T2c, design §5.5): the dialog open, those after it, what they
/// raised so far (shown at the last's close: the primary skills, a Leadership's morale, a Luck's
/// luck) and what follows the last.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Leveling {
    open: LevelBox,
    rest: VecDeque<LevelBox>,
    raised: Gain,
    after: After,
    /// The hero when it is not the selected one (E24 M5 T9b: a two humans' battle's defender,
    /// [`Fight::defender_levels`]), its place among the map's heroes.
    hero: Option<usize>,
}

/// What follows a visit's level-ups (E24 M4 T2c): where its handler called `hero_level_up`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum After {
    /// A find's first visit's end (its place among [`Start::finds`]): an event's slot and the
    /// scenario's test, then the idle step ([`Loop::found_end`]).
    Found(usize),
    /// An answer's end (its find's place): the status window, its next question, its object
    /// taken or its terrains revealed ([`Loop::answer_end`]).
    Answer(usize, Box<Answer>),
    /// A dissolve's end: the step's end, then the actions given meanwhile.
    Step(Vec<Action>),
    /// A visit's end with nothing more to show (E24 M4 T6, the reviewer's R2-3: a battle whose
    /// monster stands, [`Loop::visited`]).
    Visited(usize),
    /// A battle's end after its winner's or its defender's level-ups (E24 L4, [`Loop::aftermath`]).
    Battle(Box<Aftermath>),
    /// A computer's attack on a hot seat's human (E24 M5 T6c, design §5.34): what its end
    /// changes on the map, then the computer's turn ([`Loop::defended_end`]).
    Defended,
    /// A box of a turn's start that told experience (E24 L11, [`Loop::learnt`]): what follows its
    /// close, the next box or the start ([`Loop::start_boxed`]).
    Start(Box<Told>),
}

/// An object's dissolve under way (E24 M4 T2a2 part B, design §5.3): its start, the draw before
/// it and the actions given meanwhile (taken after it as a walk's are).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Dissolving {
    start: u32,
    before: Arc<Draw>,
    /// Whether the mouse was shown before it (E24 M8, design-m8 §8.54): as after a computer's.
    shown: bool,
    /// The picture its rectangle blends from when not the screen's ([`Dissolve::from`]), the
    /// rectangle and its steps' time (E24 M4 T2d3: an object's and a boat's the tables' middle
    /// at 65 ms, Summon Boat's a boat's box at 33 ms).
    from: Option<Arc<Draw>>,
    rect: [i64; 4],
    step_ms: u32,
    queued: Vec<Action>,
    /// What the panels show at its end (an artifact's primary skills: `find-artifact`'s Attack at
    /// 1580, the hero's window built again by the step's end).
    gain: Gain,
    /// The palettes' cycling held meanwhile: an object's removal's (`visit_resource_pile`, the
    /// pickups' and the monsters' handlers), not a boat's (E24 M4 T2d2: `hero_loss_effect`
    /// 0x4ACBB0 alone, `board`'s cycles at 200, 400 and 600).
    holds: bool,
    /// What follows its end.
    then: Then,
}

/// A battle's switch under way (E24 M4 T5b2, design §5.21): its phase and when it began, the
/// screen as the map last showed it, the find whose visit began it and its battle.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Switching {
    phase: Phase,
    start: u32,
    before: Arc<Draw>,
    find: usize,
    fight: Fight,
    /// The answer that began it, its boxes shown after it (E24 M4 T5b2: a mine's guards').
    rest: Option<Box<Answer>>,
    /// A hidden battle's boxes (E24 M8 T6c, [`Phase::Hidden`]: the fight's, the host's questions
    /// told added) and its questions answered so far; a shown battle's none.
    hidden: Hidden,
    answered: usize,
}

/// A battle's switch's phases (E24 M4 T5b2, design §5.19, §5.21).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The map's fade out (`battle_start` 0x462A20: `screen_fade_out` 0x6030E0's shifts 0, 1, 2
    /// of the screen as it showed, then black).
    Out,
    /// The battle's fade in at the black (three steps, the last the battle whole).
    In,
    /// The battle under way: its result window's OK (Enter's release, the result's command
    /// 0x200/0xD; the host's [`Action::BattleClosed`]) ends it.
    Battle,
    /// The battle's fade out with its result window (`battle_manager_exit` 0x463260).
    Back,
    /// The map back (`manager_run` 0x4B0C70: the whole screen drawn, the mouse-over again) and
    /// faded in from the black.
    Map,
    /// A hidden battle (E24 M8 T6c, design-m8 §8.39, [`Hidden`]): no fade; its boxes over the map,
    /// the last the result window, whose OK returns to the map.
    Hidden,
}

/// What follows a dissolve's end (E24 M4 T2d2).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Then {
    /// An object taken (E24 M4 T2a2 part B): the gain shown, the levels reached, the key's step's
    /// end.
    Taken,
    /// A Prison taken with its prisoner freed (E24 L1, design §9.16; [`Loop::let_out`]): as
    /// [`Then::Taken`], the hero list drawn first.
    Freed(Arc<TownAfter>),
    /// A boarding's dissolve: the step's animation onto the boat, the walk going on.
    Board(Box<Boarding>),
    /// A landing's: `visit_and_update`'s redraws, then the walk's end (a key's or not).
    Landed(bool),
    /// Summon Boat's boat taken off its tile in sight (E24 M4 T2d3): its arrival dissolved next.
    Summoned(Box<Cast>, Summoned),
    /// Its arrival: the cost spent, the cast's end.
    Cast(Box<Cast>),
    /// Scuttle Boat's boat dissolved off the view (E24 M6 T5e, design-m6 §6.27): the cost
    /// spent, the cast's end, the dialog's last cursor kept.
    Scuttled(Box<Cast>),
    /// A teleporter's jump dissolved in (E24 L1, design §9.17; [`Loop::leapt`]): the landing's tail,
    /// then the visit's end of the find.
    Leapt(usize),
    /// Town Portal's landing dissolved in (E24 M6 T5d2b1, design-m6 §6.25): the minimap, the
    /// mouse-over, the cost spent, the cast's end.
    Relocated(Box<Cast>),
    /// A computer's pickup (E24 M4 T4c): its turn going on.
    Ai,
    /// A computer's hero's landing (E24 M4 T4c2): its turn going on.
    AiLanded,
    /// A computer's boarding (E24 M4 T4c2): the step onto the boat and whether it is one draw,
    /// its animation next, then its turn going on.
    AiBoard(Hero, bool),
    /// A hero a battle took off the map (E24 M4 T5b2): its slot left out of the kingdom's list,
    /// then the player's next hero or town; since E24 M4 T6 (R5-4, a draw) what leaves with it.
    Lost(Fallen),
    /// The actions given meanwhile, then the idle step (E24 M4 T6: a draw's monster taken).
    Resume,
    /// A monster a battle took off the map from a find told where the walk stopped (E24 M5 T6a,
    /// [`Fight::object`]): the gain shown, the levels reached, the visit's end (the walk ended
    /// before it), the actions given meanwhile.
    Visited(usize),
    /// A defending hero a battle took off the map (E24 M5 T6c, [`AfterBattle::Beaten`]): the
    /// minimap and the lists drawn, the visit's end (the find's place), the actions given
    /// meanwhile; since E24 M5 T8 (F5, R5-1) a town's visitor the same, then its town taken
    /// first where the defender is the town ([`Loop::captured`]).
    Beaten(usize, Defender),
    /// A hero a computer's attack on a hot seat's human took off the map (E24 M5 T6c): the
    /// minimap and the lists drawn, the computer's turn going on ([`Loop::defended_left`]).
    Defended,
    /// A hero the hero screen dismissed (E24 M6 T3c1b, [`Loop::dismissed`]): the minimap and the
    /// lists drawn, then the screen's other moves and the close's whole update.
    Dismissed(Arc<TownAfter>),
}

/// A cast's target dialog over the map (E24 M6 T5e, design-m6 §6.27: `door_target_proc`
/// 0x491900, `scuttle_target_proc` 0x491D00): the cast's place among the loop's casts (since E24
/// M6 T5f2: play's answer given there, [`Loop::add_target`]), the cast, the recording's facts,
/// and whether the cell the mouse last moved to takes it (the window manager's +0x38: −1 as it
/// opens).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Targeting {
    index: usize,
    cast: Box<Cast>,
    accept: bool,
}

/// Town Portal's town list open over the map (E24 M6 T5e part B, design-m6 §6.28): the cast's
/// place among the loop's casts (E24 M6 T5f2), the cast, the recording's facts, and the dialog as
/// last drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Gating {
    index: usize,
    cast: Box<Cast>,
    open: Arc<TownGate>,
}

/// A Shipyard's boat dialog open over the map (E24 M6 T6a, design-m6 §6.31): the find whose
/// question it is, the question, and the dialog as last drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shipyarding {
    find: usize,
    question: Box<Question>,
    open: Arc<ShipyardOpen>,
}

/// A step onto a boat held by its dissolve (E24 M4 T2d2): the walk, the boat's tile and whether
/// the step is one draw.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Boarding {
    moving: Moving,
    next: Pos,
    single: bool,
}

/// The visit a step ends with by its tile's class (`visit_object`'s cases 8 and 3, E24 M4 T2d2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Aboard {
    /// The empty boat boarded, as it lay.
    Board(LiveBoat),
    /// The land stepped onto from the boat.
    Land,
}

/// How the hero's move under way began (E24 M5 T6a, design §5.33, MCL-Q47): whether the walk's
/// end asks for the terrain's music again after a battle of its visit ([`Loop::asks_again`]), and
/// since E24 M7 T9 before or after its visit ([`Loop::before_visit`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum By {
    /// A click's walk (`hero_move_loop` 0x407B80): its end's request after the visit (0x408141
    /// to 0x408153; a guarded object's or a monster's visit at 0x4080E9).
    Walk,
    /// A key's step (`adventure_key_down` 0x408C40): its request after the step (0x40908D), its
    /// visit after that (0x4090A9).
    Key,
    /// Space's visit (0x408E65): no request.
    Space,
}

/// The walk's end's request of the terrain's music still to come after its visit
/// ([`Loop::walk_end_music`]; E24 M7 T9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Due {
    /// None: asked already, or never.
    #[default]
    None,
    /// After a visit: heard where a window's track plays since ([`Sound::walk_music`]), a repeat
    /// anywhere else.
    Visit,
    /// After a battle, whose result's tune plays ([`Sound::again`]).
    Battle,
}

/// Whether a visit runs inside the step onto its tile (E24 M7 T9), so before a key's step's
/// request (0x40908D, after `hero_move_step`): an event (`event_fire`, 0x481741), a monster's zone
/// entered (`after_step_guard_check`, 0x48169D: its fight or its offer told where the walk
/// stopped); every other visit comes after the step.
fn in_step(found: &Found) -> bool {
    found.blocks.is_none() && (found.event || found.guards())
}

/// What a path's last node takes in place of a step (E24 M4 T6, [`Loop::last_node`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Beside {
    /// The find's visit from beside, by its place among the finds.
    Find(usize),
    /// A record's visit from beside the map does not show ([`Loop::pass_by`]).
    Unshown,
}

/// The selected hero's reach in play (E24 M5 T4a, [`Loop::hosted_reach`]).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reached {
    /// No host, or no hero selected: the start's facts.
    Unhosted,
    /// The host's for the stand.
    Given(Arc<Reach>),
    /// Asked of the host: the action waits.
    Asked,
}

/// What a click on the view takes with no hero of the viewer's selected on the tile's level
/// (`tile_click_path` 0x40A5D0 from 0x40AA25, both turns: [`Loop::unselected_at`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Taken {
    /// The viewer's hero at this place of its list standing on the tile (class 34 on top).
    Hero(usize),
    /// The viewer's town at this place of its list, not the selected one (class 98).
    Town(usize),
    /// An ally's town by its entrance, not the selected one (E24 M8 T10).
    Ally(Pos),
    /// The selected town's own cell: its object (the map's order), its screen.
    Screen(usize),
}

/// A town's body cell clicked with a hero selected on its level (`hero_move_loop`'s mode 5,
/// [`Hover::cursor`]'s action there): the town selected (0x4084DB).
const TOWN_BODY: hover::Action = 5;
/// The mouse's move's mode over a Shipyard of the player's team (E24 M6 T9, `shipyard_cursor`
/// 0x40E7D0): its click uses it without a walk ([`Loop::shipyard_click`]).
const USE_SHIPYARD: hover::Action = 8;

/// A dissolve's steps (`screen_dissolve` 0x602DC0: eight, the blend's eighths).
const DISSOLVE_STEPS: u32 = 8;
/// A dissolve's step once it ended ([`Dissolve::step`]).
const DISSOLVED: u8 = 8;

/// A dissolve's step once it ended: its rectangle the new picture (E24 M4 T2d3).
const DISSOLVE_DONE: u8 = 8;

/// Kind 6, a resource found (the status window's kind a pile's visit asks).
const KIND_FOUND: u8 = 6;

/// The buttons disabled on a turn not the viewer's (`covered_view_redraw` 0x4CA5B0's items 6, 7,
/// 8 and 12: sleep, move hero, cast a spell, End Turn; the layout's `[panels]` `computer` draws
/// them): on another player's turn that takes the input (E24 M8 T5b2c1) neither their clicks nor
/// their hotkeys press them.
const WAITING_OFF: [u16; 4] = [
    panels::id::SLEEP,
    panels::id::MOVE_HERO,
    panels::id::CAST,
    panels::id::END_TURN,
];

/// Whether the panels' item `item` takes the mouse ([`hover::takes`]), on another player's turn
/// that takes the input (`waiting`, E24 M8 T5b2c1) not one of [`WAITING_OFF`].
fn takes(item: u16, kingdom: &Kingdom, buttons: Buttons, levels: usize, waiting: bool) -> bool {
    hover::takes(item, kingdom, buttons, levels) && !(waiting && WAITING_OFF.contains(&item))
}

/// A creature `stack` joining `army`: the slot of its kind, else the first empty one; none with
/// no room (*provisional*: `army_dialog_with` not built).
fn joined(army: &mut [Option<Stack>; 7], stack: Stack) {
    let slot = army
        .iter()
        .position(|s| s.is_some_and(|s| s.creature == stack.creature))
        .or_else(|| army.iter().position(Option::is_none));
    if let Some(slot) = slot.and_then(|i| army.get_mut(i)) {
        match slot {
            Some(have) => have.count = have.count.saturating_add(stack.count),
            None => *slot = Some(stack),
        }
    }
}

/// What an open box is, which says what its close does (E24 M4 T2a2).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Told {
    /// End Turn's question: its OK ends the turn.
    Question,
    /// N's or L's question (E24 L11): its OK leaves the game ([`Loop::left_for`]).
    Leave(screens::Leave),
    /// The week's or the month's message: the date's window steps behind it (the dialog's +0x6C).
    Week,
    /// The scenario's warning at the turn's end (GENRLTXT 7): its close goes on with the turn's
    /// change.
    Warning,
    /// A find's first visit's box (the find's place among [`Start::finds`], the box's among its
    /// first ones): its close opens the next with what it shows, after the last shows the gain,
    /// takes the object or tests the scenario, then the idle step.
    Found(usize, usize),
    /// A find's question (E24 M4 T2b2 part A1; the find's place among [`Start::finds`], since
    /// part A2 the question itself: a first one or an answer's next): its OK and its Cancel show
    /// their answers.
    Asked(usize, Box<Question>),
    /// A question's answer's box (its find's place, the box's among the answer's, the answer):
    /// its close opens the next, after the last the answer's end ([`Loop::answered`]).
    Answer(usize, usize, Box<Answer>),
    /// A level-up's dialog (E24 M4 T2c): its close raises its primary skill and opens the next
    /// level's, after the last [`Loop::leveled`].
    Level(Box<Leveling>),
    /// The days left to take a town: at its close the turn's selection's window built again
    /// (*provisional*: `turn-no-town` at 2060 shows the date's window unstepped, as `hero_select`
    /// after the box would build it; not read), then the idle step.
    DaysLeft,
    /// A hot seat's cover's box (E24 M5 T5, design §5.31): its OK starts the wait for the
    /// cover's sound, then the turn's start ([`Loop::covered_ok`]).
    Cover,
    /// A timed event's box at a covered turn's start (E24 M5 T5, MCL-Q71): its close opens the
    /// next, after the last the turn's start.
    Event,
    /// A timed or town event's box on the game's first day, after the start's redraw (E24 M7
    /// T6c3, design-m7 §7.47: `game_main` 0x4EFE70, 0x4EFE7B after the first `newday.wav`): the
    /// resources it adds, added and the bar drawn with them as it opens; its close opens the next.
    Started([i32; 7]),
    /// A timed or town event's box before an uncovered human's start's redraw (E24 M7 T6c3b,
    /// design-m7 §7.48: [`Before`]): the resources it adds, added and the bar drawn with them as
    /// it opens; its close opens the next, after the last the turn's start
    /// ([`Loop::before_end`]).
    Before([i32; 7]),
    /// A computer's attack's box over its cover (E24 M5 T6c, design §5.34): its OK starts the
    /// wait for the cover's sound, then the battle's switch ([`Loop::defend_ok`]).
    Defend,
    /// The turn's time expired (E24 M5 T5 part five, design §5.32: GENRLTXT 202 at the adventure
    /// manager's first message once `turn_timer_expired`): its OK or its own close 15 s on stops
    /// the timer and ends the turn, End Turn's question never asked.
    Expired,
    /// A cast's box after the book's close (E24 M6 T5d1, design-m6 §6.23): a refusal's or a
    /// failure's; its close spends a failed draw's cost, then the cast's end
    /// ([`Loop::cast_closed`]).
    Cast(Box<Cast>),
    /// A network game's wait for another player's level-up after the viewer's battle (E24 M8
    /// T6b3, design-m8 §8.38: [`WaitBox`]): no input closes it; the host's end of the wait does
    /// ([`Loop::wait_end`]), the loser's leave after it.
    Wait(Box<Waiting>),
    /// Any other (a find told again): its close goes to the idle step.
    Plain,
    /// A hosted dialog's box after its close (E27 M5 T7, decision 116, B2: Save's GENRLTXT 351,
    /// [`Closing::told`]): its close the mouse looked at again where it is (*provisional*:
    /// recorded, `scn-save`'s `map-2` shows the tile's hint with no move; the code not read), then
    /// the idle step.
    Hosted,
    /// A hidden battle's question `k` (E24 M8 T6c, [`HiddenAsk`]): its close the answer, the host's
    /// to play ([`Loop::hidden_asked`]), then the next box.
    Hidden(usize),
    /// A hidden battle's result window (E24 M8 T6c, [`HiddenResult`]): its close the map's return
    /// ([`Loop::after_battle`]), since E24 L4 after [`Hidden::after`]'s boxes.
    HiddenResult,
    /// One of a hidden battle's boxes after its result window (E24 L4, [`Hidden::after`]).
    HiddenBox(usize),
    /// Necromancy's raised creatures' box after a won battle (E24 L4, [`Wake::raised`]): its close
    /// goes on with the battle's end.
    Raised(Box<Aftermath>),
    /// A dig's box `k` (E24 L8, [`screens::Dig::boxes`]): its close the next, after the last the
    /// dig's end.
    Dig(usize),
    /// The box `k` the host told over the map (E24 M8 T8b, [`HostBox`]): its close told the host
    /// ([`Loop::boxes_closed`]), then the idle step.
    Host(usize),
    /// What a right press on the map shows until the button's release (E24 M6 T9, `popups`), of
    /// the press at this millisecond; nothing drawn until the host gave it.
    Popup(u32),
}

impl Loop {
    /// The loop after the sequence's 0: the tick, the poll and the redraw there.
    ///
    /// # Errors
    /// [`Unplayable::OverView`] for a pointer over the view (but live).
    pub fn start(rules: Rules, start: &Start) -> Result<Self, Unplayable> {
        let step = rules.scroll_step(start.scroll_speed);
        let pixels = rules.walk_pixels(start.hero_speed);
        let computer_pixels = rules.computer_pixels(start.computer.speed);
        let cursor = Cursor {
            kind: CURSOR_TYPE,
            frame: rules.arrow,
            at: rules.drawn_at(start.pointer),
            shown: true,
        };
        // The minimap at 0 as the still shows it (the harness set the view through it).
        let minimap = Minimap {
            view: start.view,
            hero: start.hero.map(|h| h.at),
            index: start.index,
            owners: Arc::new(Vec::new()),
            walked: Arc::new(Vec::new()),
            fogged: Arc::default(),
        };
        let mut l = Self {
            last: start.size.saturating_sub(1),
            step,
            pixels,
            palette_at: 0,
            ticks: 0,
            frame_at: 0,
            steps: 0,
            poll_at: 0,
            scroll_at: 0,
            view: start.view,
            pointer: start.pointer,
            cursor,
            drawn: Draw {
                view: start.view,
                frames: 0,
                cycles: 0,
                offset: [0, 0],
                aside: false,
                hero: start.hero,
                lifted: None,
                path: Vec::new(),
                minimap,
                kingdom: Arc::new(start.kingdom.clone()),
                hint: Hint::Empty,
                selected: start.index,
                pressed: Vec::new(),
                message: None,
                described: None,
                computer: false,
                waiting: false,
                replaying: false,
                started: false,
                heroes: Arc::new(start.heroes.clone()),
                seen: Arc::new(Vec::new()),
                gone: Arc::new(Vec::new()),
                dissolve: None,
                fading: None,
                revealed: 0,
                attacking: None,
                owners: Arc::new(Vec::new()),
                pictures: Arc::new(Vec::new()),
                hidden: false,
                boats: Arc::new(start.boats.clone()),
                walked: Arc::new(Vec::new()),
                fogged: Arc::default(),
                added: Arc::default(),
                switch: None,
                left: Vec::new(),
                cover: None,
                seat: None,
                chat: Arc::new(
                    start
                        .chat
                        .lines
                        .iter()
                        .filter(|l| l.drawn.is_some())
                        .map(|l| l.said.clone())
                        .collect(),
                ),
                edit: None,
                gate: None,
                shipyard: None,
                clip: None,
                under: None,
            },
            hero: start.hero,
            lifted: false,
            hidden: false,
            walk: Walk {
                group: 0,
                frame: 0,
                offset: [0, 0],
            },
            path: start
                .hero
                .and_then(|h| chain(h.at, &start.path))
                .unwrap_or_default(),
            paths: start.paths.clone(),
            moving: None,
            flushed: false,
            live: start.live,
            sound: start.sound.clone(),
            kingdom: start.kingdom.clone(),
            points: start.points.clone(),
            reached: start.reached.clone(),
            now: 0,
            buttons: start
                .buttons
                .unwrap_or_else(|| Buttons::of(&start.kingdom, &start.path)),
            asked: 0,
            end: 0,
            stepped: 0,
            realm: None,
            selected_id: start
                .hero
                .zip(start.hover.as_ref())
                .and_then(|(h, hover)| hover.hero_at(h.at)),
            hover: start.hover.clone(),
            levels: start.levels,
            walked: false,
            column: None,
            last_item: None,
            rehint: false,
            action: -1,
            heroes: start.heroes.clone(),
            index: start.index,
            chosen: start.chosen.clone(),
            held: None,
            keyed: Vec::new(),
            dragging: None,
            scale: rules
                .minimap
                .click(usize::try_from(start.size).unwrap_or(usize::MAX)),
            status_held: false,
            player: start.player,
            move_reminder: start.move_reminder,
            question: start.question.clone(),
            turns: Arc::new(start.turns.clone()),
            next_turn: 0,
            town_warned: None,
            turns_asked: None,
            grafts: start
                .host
                .as_ref()
                .map(|h| h.grafts.clone())
                .unwrap_or_default(),
            dialog_asked: None,
            save_asked: false,
            town_asked: None,
            hero_asked: None,
            book_asked: None,
            world_asked: None,
            quests_asked: None,
            kingdom_asked: None,
            thieves_asked: None,
            ally_asked: None,
            entered: None,
            boxed: None,
            waiting: VecDeque::new(),
            finds: Arc::new(start.finds.clone()),
            took: Arc::clone(&start.took),
            told: Vec::new(),
            answered: Vec::new(),
            owners: Arc::new(Vec::new()),
            town: start.town.clone().map(Arc::new),
            days: -1,
            found: None,
            dissolving: None,
            sample: None,
            sounding: None,
            switching: None,
            whole: None,
            switched: Vec::new(),
            by: By::Walk,
            due: Due::None,
            left: Vec::new(),
            strayed: Vec::new(),
            slept: Vec::new(),
            slots_left: Vec::new(),
            flush: false,
            computer_pixels,
            computer_speed: start.computer.speed,
            blackout: start.computer.blackout,
            route: options::Route::default(),
            ai: None,
            ai_step: None,
            within: Vec::new(),
            experience: start.experience,
            hero_level: start.experience.map_or(1, |e| rules.level_up.level_of(e)),
            experienced: start.index,
            level_ups: Arc::new(start.level_ups.clone()),
            leveling: None,
            due_levels: VecDeque::new(),
            shown_due: None,
            rest: None,
            raised_sound: None,
            chosen_again: None,
            boats: start.boats.clone(),
            water: Arc::clone(&start.water),
            aboard: None,
            casts: Arc::new(start.casts.clone()),
            cast_boxes: Arc::new(start.cast_boxes.clone()),
            popups: Arc::new(start.popups.clone()),
            popup_asked: None,
            describing: None,
            next_cast: 0,
            book: false,
            book_closing: false,
            targeting: None,
            cast_gates: Arc::new(start.cast_gates.clone()),
            target_asked: None,
            gating: None,
            shipyarding: None,
            moves: start.moves.clone().map(Arc::new),
            host: start.host.clone().map(Arc::new),
            walk_asked: None,
            step_asked: None,
            answer_asked: None,
            window_open: false,
            level_asked: None,
            revisit_asked: None,
            learnt_asked: None,
            revisits: 0,
            shipyard_asked: None,
            shipyard: None,
            battle_asked: None,
            hidden_asked: None,
            picks: start.host.as_ref().and_then(|h| h.picks).map(Picks::new),
            answers_taken: 0,
            reach_asked: None,
            hints: None,
            goals: start.host.as_ref().map(Goals::new).unwrap_or_default(),
            next_move: 0,
            walking: None,
            last_move: None,
            battles: Vec::new(),
            walked_tiles: Arc::new(Vec::new()),
            fogged: Arc::default(),
            learnt: 0,
            off_record: None,
            seat: start.seat.clone().map(Arc::new),
            shown: start.player,
            timer: start.seat.as_ref().is_some_and(|s| s.timed),
            framed: start
                .seat
                .as_ref()
                .and_then(|s| s.framed)
                .unwrap_or(start.player),
            seat_shown: None,
            covered: None,
            handing: None,
            starting: None,
            defending: None,
            attacked: false,
            other_stepped: 0,
            ai_walked: false,
            called: None,
            turned: (start.host.as_ref())
                .is_some_and(|h| h.others)
                .then_some((0, true)),
            ends: BTreeMap::new(),
            missed: None,
            fading: None,
            screens: screens::Screens::default(),
            viewer: start.player,
            clock: start.clock.clone().map(Arc::new),
            turn_timer: None,
            tick_at: start.clock.as_ref().map_or(0, |c| c.tick),
            chat: Chat::of(&start.chat.lines),
            warned: None,
            chat_sample: None,
            chat_samples: start.chat.samples,
            chat_humans: start.chat.humans.clone(),
            edit: None,
            typed: Vec::new(),
            start_answers: Vec::new(),
            heard: start.chat.heard.clone(),
            heard_next: 0,
            chat_lefts: start.chat.left.clone(),
            chat_anew: false,
            boxes_next: 0,
            walks_next: 0,
            clip: None,
            boxes_closed: Vec::new(),
            opens_next: 0,
            expired_at: start
                .clock
                .as_ref()
                .map_or_else(Vec::new, |c| c.expiries.clone()),
            left_taken: false,
            lefts: start
                .clock
                .as_ref()
                .map_or_else(Vec::new, |c| c.lefts.clone()),
            ran: start
                .clock
                .as_ref()
                .map_or_else(Vec::new, |c| c.ran.clone()),
            holds: start
                .clock
                .as_ref()
                .map_or_else(Vec::new, |c| c.holds.clone()),
            rules,
        };
        // The system options the host starts it with (E24 M8 T10).
        l.options_due(0);
        // A timed turn running at 0 (E24 M5 T5 part five: a sequence's, restarted then).
        if start.clock.as_ref().is_some_and(|c| c.running) {
            l.timer_start(0);
        }
        // The status window at 0 (E24 M3 T5b2): the kind asked, else the date's or the kingdom's
        // shown asked until no end; the date's at its first frame built at 0, with its sound.
        let shown = start.kingdom.status.as_ref();
        (l.asked, l.end) = match (start.asked, shown.map(Status::kind)) {
            (Some(asked), _) => (asked.kind, asked.end),
            (None, Some(kind @ (1 | 2))) => (kind, u32::MAX),
            _ => (0, 0),
        };
        // The kingdom's window: as memory would build it (E24 M3 T6b2: a click's), else the one
        // shown.
        l.realm = start.kingdom.realm.clone().or_else(|| match shown {
            Some(Status::Kingdom(realm)) => Some(realm.clone()),
            _ => None,
        });
        // Memory's points at 0: a recording's write, which the hero list does not show yet.
        l.spend(0);
        if !l.path.is_empty() {
            l.paths.push(start.path.clone());
            l.drawn.path = l.arrows();
        }
        // The turn's start left the standing group by the facing and frame 0 (`hero_select`), in
        // play the hero lifted ([`Hosted::lifted`]).
        l.stand();
        if l.hero.is_some() && start.host.as_ref().is_some_and(|h| h.lifted) {
            l.lifted = true;
            l.drawn.lifted = Some([l.walk.group, l.walk.frame]);
        }
        // The map's screen started before 0: its music and ambient sounds (0x419B3F), the hero
        // on its tile.
        let (middle, standing) = (l.middle(), l.standing());
        if let Some(sound) = &mut l.sound {
            // (Over a view's own sounds: E24 L8b.)
            if start.host.as_ref().is_some_and(|h| h.again) {
                sound.handed(0);
            }
            sound.start(0, middle, standing);
            let built = matches!(shown, Some(Status::Date(DateStatus { frame: 0 })));
            if built && !l.rules.date.shows(start.kingdom.date).week {
                sound.effect(0, &l.rules.date.sound);
            }
        }
        if !l.live && l.hover.is_none() && l.rules.over_view(start.pointer) {
            return Err(Unplayable::OverView(start.pointer));
        }
        // The status bar at 0 (E24 M3 T6a1): the hint of the pointer's place, as the staging's
        // parking left it (the panel's item looked at last its item).
        l.moved();
        l.tick(0);
        l.idle_message(0);
        // A single game's first day's boxes after the start's redraw (E24 M7 T8b, *provisional*).
        l.first_boxes(start.opening.clone());
        // A record that starts in another player's turn (E24 M4 T6, the reviewer's R1-1): its
        // first turn played at once, as after End Turn.
        let begun = if start.host.as_ref().is_some_and(|h| h.again) {
            l.again_alone()
        } else if start.turns.first().is_some_and(|n| n.first) {
            l.turn_proceed(0)
        } else {
            Ok(())
        };
        begun.map(|()| l)
    }

    /// The questions among the turns' starts' boxes answered so far (E24 M6, design-m6 §6.70: a
    /// start's bonus's combination, [`Events`]), oldest first: each one's millisecond and whether
    /// its OK closed it. The host plays those past the ones it played; the loop run again gives the
    /// same ones.
    #[must_use]
    pub fn start_answers(&self) -> &[(u32, bool)] {
        &self.start_answers
    }

    /// The state memory holds and the screen shows now.
    #[must_use]
    pub fn state(&self, t: u32) -> State {
        State {
            t,
            view: self.view,
            objects: self.steps.saturating_sub(1),
            cycles: self.ticks.saturating_sub(1),
            cursor: self.cursor,
            drawn: self.drawn.clone(),
            hero: self.hero,
            walk: self.walk,
            arrows: self.arrows(),
            buttons: self.buttons,
            // The current player's selected hero's (a computer's during its turn).
            points: match &self.ai {
                Some(ai) => ai.kingdom.heroes.get(ai.slot).map(|h| h.points),
                None => self
                    .selected_hero()
                    .and_then(|i| self.kingdom.heroes.get(i))
                    .map(|h| h.points),
            },
            date: self.kingdom.date,
            player: self.player,
            other: match &self.kingdom.status {
                Some(Status::Turn(s)) => Some([s.crest, s.sand, s.glass]),
                _ => None,
            },
            book: self.book,
            battle: self
                .whole
                .filter(|(at, _)| *at == t)
                .map(|(_, winner)| winner),
            shown: self.seat.as_ref().map(|_| self.shown),
            timer: self.seat.as_ref().map(|_| self.timer),
            chat: self.seat.as_ref().map(|_| self.chat_drawn()),
            warning: self.warned.filter(|(at, _)| *at == t).map(|(_, next)| next),
        }
    }

    /// The states the screen showed inside the last millisecond run before its last (E24 M4
    /// T1b2: a computer's steps at speed 4 seen, each drawn once with no wait), in order; taken.
    pub fn take_held(&mut self) -> Vec<State> {
        core::mem::take(&mut self.within)
    }

    /// The millisecond End Turn's change asked the host for the turns after it (E24 M5 T3b): live,
    /// with no next turn known; none since [`Loop::add_turns`] gave them.
    #[must_use]
    pub fn turns_asked(&self) -> Option<u32> {
        self.turns_asked
    }

    /// What a server's host grafted onto the turns so far (E24 M8 T5b1, [`Loop::grow_turns`]; the
    /// start's [`Hosted::grafts`] among them): a window keeps them in its start for its headless
    /// check (E24 M8 T5c's check, design-m8 §8.33).
    #[must_use]
    pub fn grafts(&self) -> &Grafts {
        &self.grafts
    }

    /// When what the host grafts on at `g` is told: nothing of it before what the host opens after the
    /// walks told until now (E24 M8, `before`).
    fn graft_at(&self, g: u32) -> u32 {
        let asked = (self.host.as_ref()).and_then(|h| h.walks.last());
        asked.map_or(g, |w| g.max(w.at.saturating_add(1)))
    }

    /// The millisecond of the last graft ([`Loop::grow_turns`]; 0 without one): what the host tells
    /// after it is no earlier.
    pub(crate) fn grafted_at(&self) -> u32 {
        let last = self.grafts.0.values().flatten().map(|&(g, _)| g);
        last.max().unwrap_or(0)
    }

    /// The turns' starts after the known ones, given by the host (E24 M5 T3b: the hot seat's
    /// session played End Turn); the question cleared.
    pub fn add_turns(&mut self, turns: &[NextTurn]) {
        Arc::make_mut(&mut self.turns).extend_from_slice(turns);
        self.turns_asked = None;
    }

    /// The turns grown since the known ones, given by a server's host at `g` (E24 M8 T5b1,
    /// design-m8 §8.20): when the last known turn is open (another player's under way), `turns`'
    /// first is it grown ([`grows`]): its walks and whether it is still open taken from it (the
    /// rest of its facts the known ones), its new walks and its close taken by a computer's turn
    /// no earlier than `g`, the turn under way grown too. The turns after it follow the known
    /// ones (each reached only after the open one closed).
    pub fn grow_turns(&mut self, g: u32, turns: &[NextTurn]) {
        let g = self.graft_at(g);
        let all = Arc::make_mut(&mut self.turns);
        let open = all.len().checked_sub(1).filter(|&i| all[i].open);
        // The turn under way (its place the last begun).
        let mut under_way = None;
        let rest = match (open, turns.split_first()) {
            (Some(i), Some((grown, rest))) => {
                let known = &mut all[i];
                let mark = Mark::of(&known.walks);
                Arc::make_mut(&mut self.grafts.0)
                    .entry(i)
                    .or_default()
                    .push((g, mark));
                let before = core::mem::replace(&mut known.walks, grown.walks.clone());
                known.open = grown.open;
                under_way = (self.next_turn == i + 1).then_some((before, grown));
                rest
            }
            _ => turns,
        };
        all.extend_from_slice(rest);
        if let Some((known, grown)) = under_way
            && let Some(ai) = &mut self.ai
        {
            ai.grow(&known, grown, g);
        }
    }

    /// The End Turn whose turn's change asked the host at `t` refused by the engine (E24 M5 T8,
    /// F3, R3-1: a decision of the viewer's open): played again it asks nothing and changes
    /// nothing; the question cleared.
    pub fn refuse_turns(&mut self, t: u32) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).ends.push(t);
        self.turns_asked = None;
    }

    /// The millisecond the System Options button's command asked the host for its dialog (E27 M5
    /// T1b, decision 79): in play, with [`Hosted::dialogs`]; the map under the dialog runs the
    /// tick alone, its objects too with the host's graphics option (E27 M5 T7, decision 116:
    /// [`Loop::under_dialog`]), the host giving it no input until the dialog closed. None since
    /// [`Loop::close_dialog`].
    #[must_use]
    pub fn dialog_asked(&self) -> Option<u32> {
        self.dialog_asked
    }

    /// A dialog that no input of the map's asked opened over it by the host at `t` (E24 M8: an ally's
    /// exchange screen on its player's turn), as one asked there: the map under it runs the tick alone
    /// until [`Loop::close_dialog`].
    pub fn open_dialog(&mut self, t: u32) {
        self.dialog_asked = Some(t);
    }

    /// Whether what [`Loop::dialog_asked`] tells of is Save's screen, asked by the key S without the
    /// system options (`adventure_key_down` 0x4094A3; E24 M8, design-m8 §8.63).
    #[must_use]
    pub const fn save_asked(&self) -> bool {
        self.save_asked
    }

    /// The dialog asked at `t` closed by the host (E27 M5 T1b): listed as closed
    /// ([`Hosted::closed`], so that a run from before `t` does not ask it again), the question
    /// cleared; `closing`, when it opened (E27 M5 T2b1, CLT-Q182 (b)): the map's millisecond it
    /// closed at, the mouse's point then and the box shown after it (E27 M5 T7), kept by `t`
    /// ([`Hosted::closes`]) for the loop's run at that millisecond ([`Loop::dialog_gone`]) and
    /// the map's stillness from `t` to it ([`Loop::under_dialog`]).
    pub fn close_dialog(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.dialog_asked == Some(t) {
            self.dialog_asked = None;
            self.save_asked = false;
        }
    }

    /// The town screen asked of the host (E24 M7 T3a, design §7.20): in play with
    /// [`Hosted::towns`], by the selected town's slot or a town of the viewer's clicked on the map;
    /// the map under it runs the tick alone until [`Loop::close_town`].
    #[must_use]
    pub fn town_asked(&self) -> Option<TownAsked> {
        self.town_asked
    }

    /// The town screen asked at `t` closed by the host (E24 M7 T3a): as a hosted dialog's close
    /// ([`Loop::close_dialog`]: listed as closed, the screen drawn whole at the close, its
    /// [`Closing::select`]'s hero chosen there), the question cleared.
    pub fn close_town(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.town_asked.is_some_and(|a| a.at == t) {
            self.town_asked = None;
        }
    }

    /// The hero screen asked of the host (E24 M6 T3c1b, design-m6 §6.11): in play with
    /// [`Hosted::heroes`], by the selected hero's slot or the selected hero clicked on the map;
    /// the map under it runs the tick alone until [`Loop::close_hero`].
    #[must_use]
    pub fn hero_asked(&self) -> Option<HeroAsked> {
        self.hero_asked
    }

    /// The hero screen asked at `t` closed by the host (E24 M6 T3c1b): as the town screen's
    /// ([`Loop::close_town`]); its [`Closing::after`] the screen's moves and its dismissal.
    pub fn close_hero(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.hero_asked.is_some_and(|a| a.at == t) {
            self.hero_asked = None;
        }
    }

    /// The spell book asked of the host (E24 M6 T5c2, design-m6 §6.22): in play with
    /// [`Hosted::books`], by the cast button or its hotkey C with a hero selected; the map under it
    /// runs the tick alone until [`Loop::close_book`].
    #[must_use]
    pub fn book_asked(&self) -> Option<BookAsked> {
        self.book_asked
    }

    /// The spell book asked at `t` closed by the host (E24 M6 T5c2): as the hero screen's
    /// ([`Loop::close_hero`]).
    pub fn close_book(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.book_asked.is_some_and(|a| a.at == t) {
            self.book_asked = None;
        }
    }

    /// The plain view of the world asked of the host (E24 M6 T9, design-m6 §6.58), by the
    /// millisecond of V's key down: in play with [`Hosted::worlds`]; the map under it runs the tick
    /// alone until [`Loop::close_world`].
    #[must_use]
    pub const fn world_asked(&self) -> Option<u32> {
        self.world_asked
    }

    /// The plain view of the world asked at `t` closed by the host (E24 M6 T9): as the spell
    /// book's ([`Loop::close_book`]), its close given before it as a cast's ([`Cast::world`],
    /// [`Loop::add_cast`]).
    pub fn close_world(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.world_asked == Some(t) {
            self.world_asked = None;
        }
    }

    /// The quest log asked of the host (E24 L9, `docs/epics/E24-design-last.md` §9.93), by the
    /// millisecond of its button's command: in play with [`Hosted::quests`]; the map under it runs
    /// the tick alone until [`Loop::close_quests`].
    #[must_use]
    pub const fn quests_asked(&self) -> Option<u32> {
        self.quests_asked
    }

    /// The quest log asked at `t` closed by the host (E24 L9): as the system options' dialog's
    /// ([`Loop::close_dialog`]).
    pub fn close_quests(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.quests_asked == Some(t) {
            self.quests_asked = None;
        }
    }

    /// The host's cast at the hosted book's close (E24 M6 T5f1, design-m6 §6.29): the engine's
    /// answer turned into a cast as a recording's table gives it (`crate::casts::played`; its
    /// `at` the close's millisecond, [`crate::casts::CLOSED`] for a close with no spell) and its
    /// box laid out (none for a cast that shows none), since E24 M6 T5f2 (design-m6 §6.30) a cast
    /// with a target's (`crate::casts::targeting`: the dialog's cancel's 732) and Town Portal's
    /// list laid out (`gate`), after the known ones; given before the close's
    /// [`Loop::close_book`], whose millisecond plays it ([`Loop::dialog_gone`]).
    pub fn add_cast(
        &mut self,
        cast: Cast,
        laid: Option<Arc<MessageBox>>,
        gate: Option<Arc<TownGate>>,
    ) {
        Arc::make_mut(&mut self.casts).push(cast);
        Arc::make_mut(&mut self.cast_boxes).push(laid);
        Arc::make_mut(&mut self.cast_gates).push(gate);
    }

    /// Play's cast at the target chosen in its dialog or Town Portal's list asked of the host (E24
    /// M6 T5f2, design-m6 §6.30): a click on a tile the dialog takes, the list's OK, for a cast
    /// the host gave with no answer (`crate::casts::targeting`); the dialog stays, the click
    /// changes nothing, until [`Loop::add_target`].
    #[must_use]
    pub const fn target_asked(&self) -> Option<TargetAsked> {
        self.target_asked
    }

    /// The host's answer to the target `asked` (E24 M6 T5f2: `crate::casts::answered`, the
    /// engine's facts of the cast at that target) and its box laid out (71, 338; none for a
    /// landing or a sunk boat), in the cast's place; the question cleared.
    pub fn add_target(&mut self, asked: &TargetAsked, cast: Cast, laid: Option<Arc<MessageBox>>) {
        if let Some(at) = Arc::make_mut(&mut self.casts).get_mut(asked.cast) {
            *at = cast;
        }
        if let Some(at) = Arc::make_mut(&mut self.cast_boxes).get_mut(asked.cast) {
            *at = laid;
        }
        self.target_asked = None;
    }

    /// The Thieves' Guild's window asked of the host (E24 M7 T6b4, design-m7 §7.44): in play with
    /// [`Hosted::thieves`], at a Den of Thieves' box's close; the map under it runs the tick alone
    /// until [`Loop::close_thieves`].
    #[must_use]
    pub const fn thieves_asked(&self) -> Option<&ThievesAsked> {
        self.thieves_asked.as_ref()
    }

    /// The Thieves' Guild's window asked at `t` closed by the host (E24 M7 T6b4): as the town
    /// screen's ([`Loop::close_town`]), the Den's visit ending at its close.
    pub fn close_thieves(&mut self, t: u32, closing: Option<Closing>) {
        self.hosted_closed(t, closing);
        if self.thieves_asked.as_ref().is_some_and(|a| a.at == t) {
            self.thieves_asked = None;
        }
    }

    /// A hosted dialog or screen asked at `t` listed as closed by the host, with its close.
    fn hosted_closed(&mut self, t: u32, closing: Option<Closing>) {
        if let Some(host) = &mut self.host {
            let host = Arc::make_mut(host);
            host.closed.push(t);
            host.closes.extend(closing.map(|c| (t, c)));
        }
    }

    /// Whether a hosted dialog shows over the map at `t` (E27 M5 T7, decision 116, CLT-Q184): one
    /// asked and not closed yet, or (a run again) `t` after a closed one's ask and before its
    /// close ([`Hosted::closes`]). The original's `system_options_proc` (and Save's screen's
    /// procedure, its boxes' loops) runs `adventure_tick` alone: no idle message
    /// ([`Loop::idle_message`]).
    fn under_dialog(&self, t: u32) -> bool {
        // From the millisecond after its ask, as a run again's close (E24 M7 T3a2: a hero's entry
        // asks it inside its walk's end, whose idle step at that millisecond runs; E24 M8: a
        // button's release that asks a dialog, the redraw its hold kept).
        self.dialog_asked.is_some_and(|at| at < t)
            || self.town_asked.is_some_and(|a| a.at < t)
            || self.hero_asked.is_some_and(|a| a.at < t)
            || self.book_asked.is_some_and(|a| a.at < t)
            || self.thieves_asked.as_ref().is_some_and(|a| a.at < t)
            || self.world_asked.is_some_and(|at| at < t)
            || self.screens.over(t)
            || self.quests_asked.is_some_and(|at| at < t)
            || self.kingdom_asked.is_some_and(|a| a.at < t)
            || self.window_open
            || self.host.as_ref().is_some_and(|h| {
                h.closes
                    .iter()
                    .any(|(asked, closing)| *asked < t && t < closing.at)
            })
    }

    /// What a window the host runs over the map changed at `t` while it stays open (E24 M6 T9,
    /// design-m6 §6.57): a hire's purchase that leaves its dialog open, after which the original
    /// draws the status window alone (`recruit_dialog_proc` 0x550CDE: `status_window_choose` with
    /// 1, 1, 1; the resource bar only at the visit's end, `visit_and_update` 0x4AAAA0). `gain` the
    /// visitor's army by slot and its status after it. Since E24 M6 T9 a gift told over a window
    /// (design-m6 §6.60): its resources, the resource bar alone. Kept with the host's facts for the
    /// run at that millisecond.
    pub fn enlist(&mut self, t: u32, gain: Gain) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).enlisted.push((t, gain));
    }

    /// The host's [`Loop::enlist`]ed changes of `t`: the status window built again with each but a
    /// gift's.
    fn enlisted(&mut self, t: u32) {
        let told = self.host.iter().flat_map(|h| &h.enlisted);
        let due: Vec<Gain> = told.filter(|(at, _)| *at == t).map(|&(_, g)| g).collect();
        for gain in due {
            self.gain(gain);
            if gain.resources == [0; 7] {
                self.choose(t, true);
            }
        }
    }

    /// The hero of the type `hero.0` shown with the status `hero.1` from `t` on (E24 M6, design-m6
    /// §6.70): what the assembly the viewer said yes to at its turn's start made of it (the Angelic
    /// Alliance joins the alignments: its army's morale). Kept with the host's facts for the run at
    /// that millisecond.
    pub fn equipped(&mut self, t: u32, hero: (u8, HeroShown)) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).equipped.push((t, hero));
    }

    /// The viewer's treasury `have` as the engine tells it from `t` on (E24 L1, design §9.10: after
    /// every reply of the host's that changed it), kept with the host's facts: every visit's end shows
    /// it on the resource bar ([`Loop::purse`]).
    pub fn treasury(&mut self, t: u32, have: [i32; 7]) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).treasury.push((t, have));
    }

    /// Whether the viewer's quest log lists a quest, `lit`, as the engine tells it from `t` on (E24
    /// L9, design-last §9.93), kept with the host's facts: every visit's end sets the Quest Log
    /// button by it (`quest_log_state` 0x4039B0, [`Loop::log_button`]).
    pub fn log_lit(&mut self, t: u32, lit: bool) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).log_lit.push((t, lit));
    }

    /// The millisecond of the earliest question the host is asked that may change the treasury (E24
    /// L1: every one but the reach's and the popups'), none without one.
    #[must_use]
    pub fn asked_at(&self) -> Option<u32> {
        [
            self.turns_asked,
            self.dialog_asked,
            self.world_asked,
            self.town_asked.map(|a| a.at),
            self.hero_asked.map(|a| a.at),
            self.book_asked.map(|a| a.at),
            self.thieves_asked.as_ref().map(|a| a.at),
            self.target_asked.map(|a| a.at),
            self.walk_asked.as_ref().map(|a| a.at),
            self.answer_asked.map(|a| a.at),
            self.level_asked.map(|a| a.at),
            self.revisit_asked.map(|a| a.at),
            self.shipyard_asked.map(|a| a.at),
            self.battle_asked.map(|a| a.at),
            self.hidden_asked.map(|a| a.at),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// The Quest Log button at a visit's end (`visit_and_update` 0x4AAAA0's `quest_log_state` with
    /// 1): in play by the engine's log after it (E24 L9, design-last §9.93), without a host as a
    /// record's or a recording's visit left it (E24 L9b: [`Loop::logged`]), else as the view
    /// started.
    fn log_button(&mut self, t: u32) {
        let hosted = self.host.as_ref().and_then(|h| h.log_lit_at(t));
        if let Some(lit) = hosted.or_else(|| self.logged(t)) {
            self.kingdom.quests = lit;
        }
        if self.drawn.kingdom.quests != self.kingdom.quests {
            Arc::make_mut(&mut self.drawn.kingdom).quests = self.kingdom.quests;
        }
    }

    /// The kingdom's resources as the engine told them last ([`Loop::treasury`]), what the visits
    /// gave shown or not, on the resource bar; whether it told any (E24 L1, design §9.10).
    fn purse(&mut self, t: u32) -> bool {
        let Some(have) = self.host.as_ref().and_then(|h| h.treasury_at(t)) else {
            return false;
        };
        self.kingdom.resources = have;
        self.draw_bar();
        true
    }

    /// The resource bar drawn as memory holds the kingdom's resources (`resource_bar_update`
    /// 0x403F00).
    fn draw_bar(&mut self) {
        if self.drawn.kingdom.resources != self.kingdom.resources {
            Arc::make_mut(&mut self.drawn.kingdom).resources = self.kingdom.resources;
        }
    }

    /// The host's [`Loop::equipped`] heroes of `t`: their windows and their choices, the window the
    /// start still to come after its boxes shows too.
    fn equip(&mut self, t: u32) {
        let told = self.host.iter().flat_map(|h| &h.equipped);
        let due: Vec<_> = told.filter(|(at, _)| *at == t).map(|&(_, e)| e).collect();
        for (hero, shown) in due {
            self.show_hero(hero, shown);
        }
    }

    /// The hero of the type `hero` shown with the status `shown` ([`Loop::equip`]) from now on.
    fn show_hero(&mut self, hero: u8, shown: HeroShown) {
        let left = self.starting.iter_mut().map(|s| &mut s.ended.window);
        let windows = [&mut self.kingdom, Arc::make_mut(&mut self.drawn.kingdom)]
            .into_iter()
            .flat_map(|kingdom| [&mut kingdom.status, &mut kingdom.selection])
            .chain(left)
            .flatten()
            .filter_map(|status| match status {
                Status::Hero(status) => Some(status),
                _ => None,
            });
        let chosen = self.chosen.heroes.iter_mut().flatten();
        for status in windows.chain(chosen.map(|chosen| &mut chosen.status)) {
            if status.hero == hero {
                status.skills = shown.skills;
                status.morale = shown.morale;
                status.luck = shown.luck;
            }
        }
    }

    /// A hosted dialog's close at `t` (E27 M5 T2b1, CLT-Q182 (b), *provisional*: recorded,
    /// `opt-rows`' and `opt-bars`' `returned`; the redraw not read): the adventure screen drawn
    /// whole after the dialog (every item drawn, so the status bar's hint hidden,
    /// [`Loop::draw_lists`]), the arrow the dialog set (`system_options_open`'s
    /// `mouse_set_cursor(0, 1)` 0x41AC38: the adventure cursor's frame 0) shown at the mouse's
    /// point, no mouse-over until the mouse moves. Since E27 M5 T7 (decision 116, B2) the close's
    /// box then opens over it (Save's GENRLTXT 351, `game_save_dialog` 0x41835A after the screen's
    /// close: [`Told::Hosted`]). Since E24 M6 T8 (R4-1, design-m6 §6.51) a new stand of the
    /// selected hero ([`Stand::answers`]): its reach asked again after every hosted window.
    fn dialog_gone(&mut self, t: u32) -> Result<(), Unplayable> {
        let closes = self.host.as_ref().map_or(&[][..], |h| h.closes.as_slice());
        let Some((asked, closing)) = closes.iter().find(|(_, c)| c.at == t).cloned() else {
            return Ok(());
        };
        let Closing {
            point,
            told,
            select,
            after,
            music,
            ..
        } = closing;
        // What the window changed (a cast, worn artifacts, an army's moves) changes the reach.
        self.answers_taken += 1;
        // The adventure options, the puzzle map, the scenario information (E24 L8).
        if self.screen_gone(t, asked, point)? {
            return Ok(());
        }
        // The track the dialog asked for (E24 M7 T8b: the town screen's): the map's requests
        // compare with it from now. The close asks none of its own: the town's track plays on
        // over the map (`town_screen_done`, `manager_run`) until the visitor's selection on
        // another terrain or the walk's end asks for the terrain's ([`Sound::window_music`]).
        if let (Some(track), Some(sound)) = (&music, &mut self.sound) {
            sound.window_music(track);
        }
        self.pointer = point;
        self.set_cursor(CURSOR_TYPE, 0);
        self.cursor.shown = true;
        // The hosted book's close with its cast given (E24 M6 T5f1, design-m6 §6.29: a spell
        // cast through the session, or the close with none): the book open until the loop's turn
        // has run, then closed as a recording's click closes it ([`Loop::book_close`]), its
        // drawing the recording's in place of the hosted dialogs' whole redraw.
        if self.casts.get(self.next_cast).is_some_and(|c| c.at == t) {
            self.book = true;
            self.book_closing = true;
            return Ok(());
        }
        // A hero screen's dismissal (E24 M6 T3c1b): the hero dissolved off the map first, the rest
        // at the dissolve's end (a hero screen's close tells no box, chooses no hero, ends no
        // entry).
        if let Some(after) = after.as_ref().filter(|a| a.dismissed.is_some()) {
            self.dismissed(t, Arc::clone(after));
            return Ok(());
        }
        // A town screen's moves (E24 M7 T3b2a), its close's whole update with them. A hero its
        // Castle Gate sent keeps its destination (E24 M7 T9: +0x35), from which its choice lays
        // the path again ([`Loop::make_path`]).
        self.path_due();
        if after.is_some() {
            self.owe_nothing();
        }
        let unshown = after.as_ref().is_some_and(|a| a.unshown);
        let off = !(matches!(self.kingdom.selected, Selected::Hero(_)) || self.buttons.left);
        if let Some(after) = after {
            self.town_after(t, &after);
        }
        self.draw_lists();
        // On another's turn in a server's view the minimap with it (E24 M8 T10).
        if self.drawn.waiting {
            self.draw_minimap();
        }
        self.draw(t);
        // The town screen's visitor chosen (E24 M7 T3a, `town_screen_open`'s `hero_select`): the one
        // selected, on the tile the map keeps of him, as he faces now (E24's soak: one back in the town
        // he had set out from faced as he had there).
        if let (Some(index), Some(hero)) = (self.index, self.hero)
            && let Some(kept) = self.heroes.get_mut(index).filter(|h| h.at == hero.at)
        {
            *kept = hero;
        }
        let standing = select.and_then(|tile| {
            (0..self.chosen.heroes.len()).find(|&i| {
                self.chosen_hero(i)
                    .and_then(|c| self.heroes.get(c.hero))
                    .is_some_and(|h| {
                        [i32::from(h.at.x), i32::from(h.at.y), i32::from(h.at.z)] == tile
                    })
            })
        });
        if let Some(i) = standing
            && let Some(chosen) = self.chosen_hero(i).cloned()
        {
            if unshown {
                self.choose_unshown(t, i, chosen);
                self.buttons.off = off;
            } else {
                self.choose_hero(t, i, chosen);
            }
        }
        if let Some(told) = told {
            self.open_box(told, Told::Hosted);
        }
        // A hero's entry's visit ended after its town screen (E24 M7 T3a2): its rest, as after a
        // find's last box ([`Loop::found_done`]).
        self.entry_over(t, asked)
    }

    /// The visit that asked for the hosted window of `asked`, if one did, ended after its close.
    fn entry_over(&mut self, t: u32, asked: u32) -> Result<(), Unplayable> {
        if let Some((_, i)) = self.entered.filter(|(at, _)| *at == asked) {
            self.entered = None;
            let finds = Arc::clone(&self.finds);
            return finds
                .get(i)
                .map_or(Ok(()), |found| self.found_done(t, i, found));
        }
        self.opened_from_kingdom(t)
    }

    /// The walk asked of the host (E24 M5 T4a, [`Start::host`]): a path's walk or a key's step
    /// past the engine's known walks; none since [`Loop::add_walks`] or [`Loop::refuse_walk`].
    #[must_use]
    pub fn walk_asked(&self) -> Option<&WalkAsked> {
        self.walk_asked.as_ref()
    }

    /// What `grown` tells grafted on (E24 M8 T2b3b2), as [`Start::tell`] grafts it.
    pub fn tell(&mut self, grown: &Grown) {
        if let (Some(hover), Some(theirs)) = (&mut self.hover, &grown.hover) {
            Arc::make_mut(hover).graft(theirs);
            if let Some(missed) = &mut self.missed {
                missed.graft(theirs);
            }
            if let Some(others) = &mut self.screens.others {
                others.graft(theirs);
            }
        }
        if let (Some(sound), Some(tiles)) = (&mut self.sound, &grown.tiles) {
            sound.retile(Arc::clone(tiles));
        }
        self.water = Arc::clone(&grown.water);
        self.took = Arc::clone(&grown.took);
    }

    /// The engine's walks after the known ones and the finds their ends tell, given by the host
    /// (E24 M5 T4a: it played the walk asked); the question cleared.
    pub fn add_walks(&mut self, moves: &[Move], finds: &[Found]) {
        if let Some(known) = &mut self.moves {
            Arc::make_mut(known).extend_from_slice(moves);
        }
        Arc::make_mut(&mut self.finds).extend_from_slice(finds);
        self.walk_asked = None;
    }

    /// The finds of the visits that go on after their guard's (E24 L4, [`Loop::go_on`]), given by the
    /// host with what ended it.
    pub fn add_finds(&mut self, finds: &[Found]) {
        Arc::make_mut(&mut self.finds).extend_from_slice(finds);
    }

    /// The walk `asked` refused by the engine (E24 M5 T4a): played again from its stand it changes
    /// nothing; the question cleared.
    pub fn refuse_walk(&mut self, asked: &WalkAsked) {
        if let Some(host) = &mut self.host {
            let refused = (asked.stand, asked.tiles.clone());
            Arc::make_mut(host).refused.push(refused);
        }
        self.walk_asked = None;
    }

    /// The millisecond and the stand whose reach is asked of the host (E24 M5 T4a): the selected
    /// hero's where it stands, at a click on the view or the mouse over it; none since
    /// [`Loop::add_reach`].
    #[must_use]
    pub fn reach_asked(&self) -> Option<(u32, Stand)> {
        self.reach_asked
    }

    /// What the hints read with the hero of `stand` given by the host with its reach (E24 L1,
    /// [`Hosted::hints`]).
    pub fn add_hints(&mut self, stand: Stand, learnt: &Arc<hover::Learnt>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).hints.push((stand, Arc::clone(learnt)));
    }

    /// The reach of `stand` given by the host (E24 M5 T4a); the question cleared.
    pub fn add_reach(&mut self, stand: Stand, reach: &Arc<Reach>) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).reaches.push((stand, Arc::clone(reach)));
        }
        self.reach_asked = None;
    }

    /// Whether the dialog over the map takes Enter and Escape as its buttons' keys (E24 M6 T6b's
    /// side check): Town Portal's town list (its OK and Cancel) and a cast's target dialog
    /// (Escape its cancel), whose keys the window would else take as the map's (Escape quits).
    #[must_use]
    pub const fn box_keys(&self) -> bool {
        self.gating.is_some() || self.targeting.is_some()
    }

    /// The question's answer asked of the host (E24 M5 T4b, design §5.27): a hosted question
    /// ([`Question::hosted`]) closed by a button whose answer is not given yet; the click changes
    /// nothing until the host answers. None since [`Loop::add_answer`].
    #[must_use]
    pub fn answer_asked(&self) -> Option<AnswerAsked> {
        self.answer_asked
    }

    /// What the answer `asked` shows, given by the host (E24 M5 T4b: it played the session's
    /// `Answer`), with the levels its find's visit opens as far as the engine told them (its
    /// [`Found::levels`], due with the answer's experience); the question cleared.
    pub fn add_answer(&mut self, asked: AnswerKey, answer: &Answer, levels: &[LevelBox]) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).answers.push((asked, answer.clone()));
        }
        if let Some(found) = Arc::make_mut(&mut self.finds).get_mut(asked.find) {
            found.levels = levels.to_vec();
        }
        self.answer_asked = None;
        self.window_open = false;
    }

    /// The window of the question `asked` could not be opened by the host (E24 M6 T8, design-m6
    /// §6.50): run again from before it, the question opens its box, the window's notice
    /// ([`crate::notice`]), whose button then asks the answer; the question cleared.
    pub fn window_failed(&mut self, asked: AnswerKey) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).unopened.push((asked.find, asked.nth));
        }
        self.answer_asked = None;
        self.window_open = false;
    }

    /// The level-up's offer asked of the host (E24 M5 T4b, design §5.27): a hosted level-up's
    /// dialog ([`LevelBox::hosted`]) closed by its OK with an offer chosen; the click changes
    /// nothing until the host answers. None since [`Loop::add_level`].
    #[must_use]
    pub fn level_asked(&self) -> Option<LevelAsked> {
        self.level_asked
    }

    /// The levels the engine opened after the level-up `asked` (E24 M5 T4b: the host played its
    /// offer), shown after it, and since E24 M6 T3a the hero's status after it as the engine's
    /// facts give it (`shown`, [`Hosted::shown`]); the question cleared.
    pub fn add_level(&mut self, asked: &LevelAsked, next: &[LevelBox], shown: Option<HeroShown>) {
        if let Some(host) = &mut self.host {
            let key = (asked.hero, asked.level);
            let host = Arc::make_mut(host);
            host.levels.push((key, next.to_vec()));
            host.shown.extend(shown.map(|shown| (key, shown)));
        }
        self.level_asked = None;
    }

    /// Space's revisit asked of the host (E24 M5 T4b, design §5.27): the selected hero on an
    /// object's entrance, with no revisit given for its stand; Space changes nothing until the host
    /// answers. None since [`Loop::add_revisit`].
    #[must_use]
    pub fn revisit_asked(&self) -> Option<RevisitAsked> {
        self.revisit_asked
    }

    /// The revisit `asked` given by the host (E24 M5 T4b: it played the engine's `Revisit`): the
    /// find its visit tells (added to the known ones), none where the engine refused it or it
    /// tells nothing; the question cleared.
    pub fn add_revisit(&mut self, asked: &RevisitAsked, found: Option<&Found>) {
        let told = found.map(|f| {
            Arc::make_mut(&mut self.finds).push(f.clone());
            self.finds.len() - 1
        });
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).revisits.push((asked.stand, told));
        }
        self.revisit_asked = None;
    }

    /// The battle asked of the host (E24 M5 T6a, design §5.33): live, one of the viewer's battles
    /// handed over (a walk's end's plain cut, a switch's battle whole) whose result the host has
    /// not given ([`Hosted::fought`]); the map goes on unchanged meanwhile (a switch waits for
    /// its close). None since [`Loop::add_battle`].
    #[must_use]
    pub fn battle_asked(&self) -> Option<BattleAsked> {
        self.battle_asked
    }

    /// The result of the battle `battle` given by the host (E24 M5 T6a: it hosted the battle and
    /// laid the record out again, [`Fought`]; none where the record tells no find of it): the
    /// finds and the host's answers whose fight it is brought up to it (their level-ups the
    /// visit's), the switch under way for it too; the battle listed as given; the question
    /// cleared. Since E24 M5 T8 (F5, R5-2) the walked hero's `army` as the engine projects it,
    /// which a plain cut's return shows (a battle no find tells, `Loop::finish`).
    pub fn add_battle(
        &mut self,
        battle: u32,
        fought: Option<&Fought>,
        army: Option<[Option<Stack>; 7]>,
    ) {
        let host = self.host.as_mut().map(Arc::make_mut);
        fought_in(
            Arc::make_mut(&mut self.finds).as_mut_slice(),
            host,
            battle,
            (fought, army),
        );
        if let (Some(switching), Some(fought)) = (&mut self.switching, fought)
            && switching.fight.battle == battle
        {
            switching.fight = fought.fight.clone();
            // A hidden one's result window (E24 M8 T6c), its questions told so far kept.
            if let Some(given) = switching.fight.hidden.take() {
                switching.hidden.asks.extend(given.asks);
                (switching.hidden.result, switching.hidden.over) = (given.result, given.over);
                switching.hidden.after = given.after;
            }
            if let (Some(rest), Some(answer)) = (&mut switching.rest, &fought.answer) {
                **rest = answer.clone();
            }
        }
        self.battle_asked = None;
    }

    /// The end of a battle the viewer defended as the host gave it after the battle (E24 M8 T6b1,
    /// design-m8 §8.36, *provisional*: live, a server's computer's attack on the waiting viewer,
    /// its walk told while the battle was open): its winner, the defender's level-ups (the host's
    /// to answer), the heroes lost and the objects flagged, kept with the host's facts
    /// ([`Hosted::defends`]: an attack begun later takes them, [`Loop::defend_start`]) and given
    /// to the attack under way and its switch. Given before [`Loop::add_battle`], which the replay
    /// runs again from before the hand-over.
    pub fn add_defended(&mut self, end: &Defend) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).defends.push(end.clone());
        }
        if let Some(defending) = &mut self.defending {
            defending.ended(end);
        }
        if let Some(switching) = &mut self.switching
            && switching.fight.battle == end.battle
        {
            switching.fight.winner = end.winner;
            // A hidden one's result window (E24 M8 T6c).
            if let Some(given) = &end.hidden {
                switching.hidden.asks.extend(given.asks.iter().cloned());
                switching.hidden.result.clone_from(&given.result);
                switching.hidden.after.clone_from(&given.after);
                switching.hidden.over = given.over;
            }
        }
    }

    /// The rest of the answer whose battle is `battle` laid out again once the winner's level-ups
    /// were answered (E24 M5 T6e2, design §5.37: live, the engine gives a won guards' battle's
    /// reward, a mine's flag, a dwelling's hire after them, GAM-DEC-007): the host's answer and
    /// the rest waiting for them ([`Loop::rest_after`]) take `answer`, their fight kept; since E24 L4
    /// a walk's fight's own rest too ([`Wake::rest`]).
    pub fn add_rest(&mut self, battle: u32, answer: &Answer) {
        rest_in(self.host.as_mut().map(Arc::make_mut), battle, answer);
        aftermath::rest_in_finds(
            Arc::make_mut(&mut self.finds).as_mut_slice(),
            battle,
            answer,
        );
        if let Some((_, waiting)) = self.rest.as_mut().filter(|(b, _)| *b == battle) {
            **waiting = answer.clone();
        }
        if let Some(switching) = self.switching.as_mut()
            && switching.fight.battle == battle
        {
            let rest = (switching.rest.as_mut()).or(switching.fight.wake.rest.as_mut());
            rest.into_iter().for_each(|rest| **rest = answer.clone());
        }
    }

    /// The map's heroes ([`Start::heroes`]' order) where they stand and face now, the selected
    /// one's where its walk left it (E24 M5 T3b: what the host keeps of a view it leaves).
    #[must_use]
    pub fn heroes(&self) -> Vec<Hero> {
        let mut heroes = self.heroes.clone();
        if let (Some(index), Some(hero)) = (self.index, self.hero)
            && let Some(h) = heroes.get_mut(index)
        {
            *h = hero;
        }
        heroes
    }

    /// What the screen's view shows: its last draw.
    #[must_use]
    pub fn drawn(&self) -> &Draw {
        &self.drawn
    }

    /// The cursor.
    #[must_use]
    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    /// Move hero's and next hero's states (E24 M3 T2a).
    #[must_use]
    pub fn buttons(&self) -> Buttons {
        self.buttons
    }

    /// The mouse-over as the loop holds it (E24 M8 T9, R3-9: the running map compared with its
    /// view); none without the live part's facts.
    #[must_use]
    pub fn hover(&self) -> Option<&Hover> {
        self.hover.as_deref()
    }

    /// Whether the map's sounds are heard now ([`Sound::heard`]: not on another player's turn, nor
    /// without the sounds' tables).
    #[must_use]
    pub fn hears(&self) -> bool {
        self.sound.as_ref().is_some_and(Sound::heard)
    }

    /// The sound's cues given since the last take (E24 M2 T5), with their milliseconds.
    pub fn take_cues(&mut self) -> Vec<(u32, Cue)> {
        self.sound.as_mut().map(Sound::take).unwrap_or_default()
    }

    /// The millisecond `t` (after the last one run) with the actions given at it, one after
    /// another, each handled before the next is given (the harness's way: a click's walk at hero
    /// speed 4 ends before the next input, a later one waits behind a walk under way).
    ///
    /// # Errors
    /// An action the loop cannot play yet ([`Unplayable`]).
    pub fn run(&mut self, t: u32, actions: &[Action]) -> Result<(), Unplayable> {
        self.now = t;
        self.within.clear();
        // The chat's lines from outside the loop due now (E24 M8 T5b2c4b).
        self.heard_now(t);
        // The host's holds of the turn's timer due now (E24 M8 T6b3).
        self.timer_holds(t);
        // The loop's turn and a walk's wait alike run the tick (0x4ED490: the poll, the palettes).
        self.tick(t);
        // The system options a hosted dialog set by its close at `t` (E24 M8 T10).
        self.options_due(t);
        self.ways_came(t);
        // A hosted dialog closed at `t` (E27 M5 T2b1): the screen drawn whole, the arrow.
        self.dialog_gone(t)?;
        self.enlisted(t);
        self.equip(t);
        self.world_puzzles(t);
        // The text held over a box, once the host laid it out, whatever opened the box (R-join-4: a
        // hidden battle's and a defended attack's, which the loop's turn below does not reach).
        if self.describing.is_some() {
            self.popup_step(t);
        }
        // A battle's switch (E24 M4 T5b2): the map stopped until its end, then the battle's
        // result on the map.
        if self.switching.is_some() {
            self.switch_step(t)?;
        } else if self.dissolving.is_some() {
            // An object's dissolve (E24 M4 T2a2 part B): the map stopped until its end, then the
            // step's end, the actions given meanwhile and the idle step.
            if self.dissolve_step(t)
                && let Some(dissolving) = self.dissolving.take()
            {
                self.dissolved(t, dissolving)?;
            }
        } else if !self.sounding(t)? && !self.resting(t)? && !self.waiting(t)? {
            // (A cast's wait for its spell's sound, E24 M6 T9, and a hot seat's after its cover's
            // OK, E24 M5 T5, or what is left of it after the others' walks shown again, E24 M8
            // T11, hold the loop.)
            self.turn_of_loop(t)?;
        }
        // The hosted book closed with its cast (E24 M6 T5f1, design-m6 §6.29): after the loop's
        // turn, as a recording's click on its place.
        if core::mem::take(&mut self.book_closing) {
            self.book_close(t)?;
        }
        // A box opened by the loop's turn (a walk's end) emptied the queue then: the actions given
        // after it are not behind it (E24 M4 T4b1: `game-asks`' click and pointer at 1000 after
        // the Arena's box at 250).
        self.flush = false;
        for (k, &action) in actions.iter().enumerate() {
            // During a battle's switch only its result's OK counts (*provisional*: the fades'
            // and the battle's own input the battle manager's); the mouse's point is read.
            // A hidden battle's box over the map takes the input as any box (E24 M8 T6c).
            if let Some(switching) = &self.switching
                && !(switching.phase == Phase::Hidden && self.boxed.is_some())
            {
                self.pointer = action.point().unwrap_or(self.pointer);
                if switching.phase == Phase::Battle
                    && matches!(action, Action::BoxKeyUp(Key::Ok) | Action::BattleClosed)
                {
                    self.switch_back(t);
                }
                continue;
            }
            if let Some(dissolving) = &mut self.dissolving {
                // The mouse's point is read at once; the message waits as during a walk.
                self.pointer = action.point().unwrap_or(self.pointer);
                dissolving.queued.push(action);
                continue;
            }
            // The others' walks shown again before the viewer's turn (E24 M8 T11) or leading to what
            // opens on its screen: a key or a button ends them.
            if self.again_input(t, action)? {
                if core::mem::take(&mut self.flush) {
                    break;
                }
                continue;
            }
            // A cast's wait for its spell's sound (E24 M6 T9): the messages stay queued for its
            // end; a hot seat's wait (E24 M5 T5): for the start.
            if self.sounding_input(action) || self.wait_input(action) {
                continue;
            }
            // Another player's turn that takes the input (E24 M8 T5b2c1, design-m8 §8.24): each
            // message handled at once, between its walks' steps as during them.
            if self.ai.is_some() && self.boxed.is_none() && self.drawn.waiting {
                self.wait_act(t, action)?;
                if core::mem::take(&mut self.flush) {
                    break;
                }
                continue;
            }
            if self.ai.is_some() && self.boxed.is_none() {
                // During a computer's turn the messages wait in the queue, which the next human's
                // start empties (*provisional*); the mouse's point is read at once. A box open in
                // it takes them (E24 M5 T6c: a computer's attack's, a defender's level-up).
                if let Action::Pointer(at)
                | Action::Click(at)
                | Action::Press(at)
                | Action::PathPress(at)
                | Action::Release(at) = action
                {
                    self.pointer = at;
                }
                continue;
            }
            match &mut self.moving {
                Some(moving) => {
                    // During a walk the mouse's point is read at once (GetCursorPos); the message
                    // waits in the input ring, the oldest dropped past its 63 (design §4.15).
                    if let Action::Pointer(at)
                    | Action::Click(at)
                    | Action::Press(at)
                    | Action::PathPress(at)
                    | Action::Release(at) = action
                    {
                        self.pointer = at;
                    }
                    wait_in(moving, action, self.rules.bugs);
                }
                None => {
                    self.act(t, action, true)?;
                    // Given after the click was handled: behind the walk's emptying of the queue.
                    self.flushed = false;
                }
            }
            // A box opened or a turn started: the queue emptied, the rest of the millisecond's
            // input with it (E24 M4 T1a, *provisional*: the window's pass's); the mouse's point
            // the latest given all the same, which the next poll reads (E24 M6 T5d1: a cast's
            // box at the click, the pointer parked after it, `cast-boat-none`'s cursor at 330).
            if core::mem::take(&mut self.flush) {
                let rest = actions.get(k + 1..).unwrap_or_default();
                self.pointer = rest
                    .iter()
                    .rev()
                    .find_map(|a| a.point())
                    .unwrap_or(self.pointer);
                break;
            }
        }
        self.learn_now(t);
        self.goals_due(t);
        self.ways_due(t);
        self.hint_again();
        #[cfg(test)]
        self.mouse_held(t);
        match self.off_record.take() {
            Some(why) => Err(why),
            None => Ok(()),
        }
    }

    /// The loop's turn at `t` outside a dissolve: a computer player's turn (E24 M4 T1b2: its walk's
    /// waits; at its end the next turn, then the manager's next message, the redraws due since run
    /// then), a walk's wait or its end, else the idle message.
    fn turn_of_loop(&mut self, t: u32) -> Result<(), Unplayable> {
        // A box the host closes (E24 M8 T6b3, design-m8 §8.38): a hosted level-up the server
        // answered at its time's run-out, a wait for another's level-up ended.
        if self.host_closes(t) {
            return self.close_box(t, boxes::OK);
        }
        // A box the host told closes by its own time (E24 M8 T8b).
        if self.host_box_out(t) {
            return self.close_box(t, boxes::OK);
        }
        // A box timed out by the turn's clock (E24 M5 T5 part five, design §5.32).
        match self.box_timeout(t) {
            Ok(false) => {}
            done => return done.map(|_| ()),
        }
        // One of the loop's own dialogs closed by it (E24 M6 T8, design-m6 §6.50).
        match self.dialog_timeout(t) {
            Ok(false) => {}
            done => return done.map(|_| ()),
        }
        // A computer's attack on a hot seat's human (E24 M5 T6c): its boxes, its wait.
        if self.defend_on(t) {
            self.laid_until(t);
            return Ok(());
        }
        // A message the host's session kept there (E24 M8 T5b2c3c, design-m8 §8.28; MCL-Q104
        // (b)): the box closed with its cancel, as a timed-out one (`dialog_end_on_time_expired`:
        // its +0x58), the turn going on after it.
        if self.drawn.waiting
            && let Some(boxed) = &self.boxed
            && !self.box_told()
            && self.host.as_ref().is_some_and(|h| h.kept.contains(&t))
        {
            let id = clock::timed_out(&boxed.open);
            return self.close_box(t, id);
        }
        // A held popup a server's answer laid out (E24 M6 T9).
        if self.popup_step(t) {
            return self.close_box(t, 0);
        }
        // The map as it stands before what the host is about to open (E24 M8, MCL-Q193).
        if self.host_walks(t) {
            return Ok(());
        }
        // A decision open as the view opened (E24 M8 T10), then a box the host tells over the map,
        // once nothing holds it (E24 M8 T8b).
        if self.find_opens(t) || self.host_box(t) {
            return Ok(());
        }
        // On another player's turn that takes the input (E24 M8 T5b2c1, *provisional*: the
        // original keeps the network's messages aside while something else runs, design-m8
        // §8.22) a box or a hosted dialog the viewer opened holds the turn: its own loop.
        if self.box_told() || self.drawn.waiting && (self.boxed.is_some() || self.under_dialog(t)) {
            // No time passes for the others' walks meanwhile (E24 M8, design-m8 §8.69).
            self.laid_until(t);
            self.idle_message(t);
            return Ok(());
        }
        match self.ai_on(t)? {
            Some(true) => self.idle_message(t),
            Some(false) => self.wait_idle(t),
            None => match self.moving.take() {
                Some(moving) => {
                    if let Some(queued) = self.carry_on(t, moving) {
                        self.resume(t, queued)?;
                    }
                }
                None => self.idle_message(t),
            },
        }
        Ok(())
    }

    /// The client's fix of MCL-Q22 (the user, 2026-10-31; [`Bugs::Fixed`]): after a redraw of
    /// every dialog item ([`Loop::draw_lists`]) the status bar shows the hint of the mouse's item
    /// again, where the original's chat edit leaves it empty until another item's hint. Off the
    /// view the panel's item under the mouse now and its hint now (a list's slot names the hero or
    /// town it holds now), looked at as the last; over the view the tile's hint memory holds (the
    /// mouse-over gives a new one only when the mouse's column or row changes, as after a
    /// scroll). Once per turn, after its actions: what the screen shows then (*provisional*).
    fn hint_again(&mut self) {
        if !core::mem::take(&mut self.rehint) || self.rules.over_view(self.pointer) {
            return;
        }
        let (kingdom, buttons, levels) = (&self.kingdom, self.buttons, self.levels);
        let item = self
            .rules
            .panels
            .at(self.pointer, |i| hover::takes(i, kingdom, buttons, levels));
        self.last_item = item;
        let facts = self.hover.as_ref().map(|h| h.facts());
        self.drawn.hint = hover::panel_hint(item, &self.kingdom, facts);
    }

    /// The tick (0x4ED490), each turn of the loop and of a walk's wait: the mouse poll when due
    /// (0x50D680: the cursor drawn where it reads the mouse), the palettes' step when due.
    fn tick(&mut self, t: u32) {
        if t >= self.palette_at {
            // An object's dissolve holds the cycling: the deadline moves on, the palettes stay
            // (E24 M4 T2a2 part B: `find-pile`'s due 200 at 165, 400 at 230, its cycles 0 to
            // 800); a boat's does not (E24 M4 T2d2).
            // So does a battle from its fade in's end until the map is back (E24 M4 T5b2, design
            // §5.21: recorded, `battle-won` none from 350 to 710; since E24 M5 T6c the fade in
            // not, `seat-human-town`'s step at 600 between its black at 550 and the battle at 650).
            let battle = self
                .switching
                .as_ref()
                .is_some_and(|s| matches!(s.phase, Phase::Battle | Phase::Back));
            if !self.dissolving.as_ref().is_some_and(|d| d.holds) && !battle {
                self.ticks = self.ticks.saturating_add(1);
            }
            // Over a hidden battle's boxes sooner (E24 L4, [`HIDDEN_CYCLE_MS`]).
            let hidden = self.switching.as_ref().map(|s| s.phase) == Some(Phase::Hidden);
            let cycle = if hidden {
                HIDDEN_CYCLE_MS
            } else {
                self.rules.cycle_ms
            };
            self.palette_at = t.saturating_add(cycle);
        }
        if t >= self.poll_at {
            self.cursor.at = self.rules.drawn_at(self.pointer);
            self.poll_at = self
                .poll_at
                .saturating_add(self.rules.poll_ms.max(t - self.poll_at));
        }
        // Every 60 ms the turn's warnings (E24 M5 T5 part five, design §5.32: `turn_timer_poll`
        // 0x557AF0, the next call now + 60).
        if self.clock.is_some() && t >= self.tick_at {
            self.tick_at = t.saturating_add(self.rules.clock.tick);
            self.poll_timer(t);
        }
    }

    /// The idle message: the edge scroll before it, then the idle step (0x408A88).
    fn idle_message(&mut self, t: u32) {
        // A message box's own loop (E24 M4 T1a): the map stands still.
        if self.boxed.is_some() {
            self.box_step(t);
            return;
        }
        // The spell book's (E24 M4 T2d3): the map stands still, the tick runs.
        if self.book {
            return;
        }
        // A cast's target dialog's (E24 M6 T5e): its own redraw of the view.
        if self.targeting.is_some() {
            self.target_step(t);
            return;
        }
        // Town Portal's town list's (E24 M6 T5e part B, design-m6 §6.28): the map stands still
        // (recorded: the objects' step due since the list opened runs at its close).
        if self.gating.is_some() {
            return;
        }
        // A Shipyard's boat dialog's (E24 M6 T6a, design-m6 §6.31): the map stands still, the
        // boat steps at the frame deadline.
        if let Some(shipyarding) = self.shipyarding.take() {
            self.shipyard_step(t, shipyarding);
            return;
        }
        // The mouse holding a button down runs the button's loop: the tick only (0x45641C); so
        // does the minimap's (0x40A344, E24 M3 T6b2).
        if self.held.is_some() || self.dragging.is_some() {
            return;
        }
        // A hosted dialog over the map (E27 M5 T7, decision 116, CLT-Q184): the tick alone, no
        // expiry and no edge scroll; the objects' step and the idle redraws only with the host's
        // graphics option (`Hosted::animated_under_dialogs`).
        if self.under_dialog(t) {
            if self.host.as_ref().is_some_and(|h| h.animated_under_dialogs) {
                self.idle_step(t);
            }
            return;
        }
        // The turn's time out (E24 M5 T5 part five): the expiry's box, the message not handled.
        if self.expires(t) {
            return;
        }
        self.edge(t);
        self.idle_step(t);
    }

    /// The idle step's redraws (0x408A88 on): each redraw steps the objects once.
    fn idle_step(&mut self, t: u32) {
        // Each redraw steps the objects once (0x408B26); one later than a step leaves the deadline
        // at the clock, so the loop's next turn, in the same millisecond, redraws again: after a
        // walk the screen shows the last of them (M2 T3b, design §3.8).
        while t >= self.frame_at {
            self.draw(t);
            self.step_objects(t);
        }
    }

    /// One action's message at `t`, the edge scroll before it: `fresh`, given now; else given
    /// during a walk and taken after it, whose point the mouse has left (the edge scroll and the
    /// cursor read the mouse's point now, GetCursorPos: the latest given, M2 T6a, the reviewer's
    /// R1-3; a click's tile is its message's).
    fn act(&mut self, t: u32, action: Action, fresh: bool) -> Result<(), Unplayable> {
        let action = self.aimed(action);
        if self.boxed.is_some() {
            return self.box_act(t, action, fresh);
        }
        if self.book {
            return self.book_act(t, action, fresh);
        }
        if let Some(targeting) = self.targeting.take() {
            return self.target_act(t, targeting, action, fresh);
        }
        if let Some(gating) = self.gating.take() {
            return self.gate_act(t, gating, action, fresh);
        }
        if let Some(shipyarding) = self.shipyarding.take() {
            return self.shipyard_act(t, shipyarding, action, fresh);
        }
        if self.held.is_some() || self.dragging.is_some() {
            return self.holding(t, action, fresh);
        }
        // The turn's time out (E24 M5 T5 part five): the expiry's box, the message not handled (a
        // message a walk kept, taken at its end: a fresh one finds the box the idle message
        // opened first).
        if self.expires(t) {
            return Ok(());
        }
        // The chat edit's keys before the map's (E24 M8 T5b2c4b, design-m8 §8.30).
        if self.chat_act(t, action) {
            return Ok(());
        }
        if fresh
            && let Action::Pointer(at) | Action::Click(at) | Action::Press(at) | Action::Release(at) =
                action
        {
            // The move's message: GetCursorPos (the edge's) already reads the new point.
            self.pointer = at;
        }
        self.edge(t);
        match action {
            Action::Scroll(direction) => {
                self.scroll(t, direction, false);
            }
            Action::Pointer(at) => {
                if !self.live && self.hover.is_none() && self.rules.over_view(at) {
                    return Err(Unplayable::OverView(at));
                }
                self.moved();
            }
            Action::Step(direction) | Action::Repeat(direction) => self.key_step(t, direction),
            Action::Click(at) | Action::Press(at) | Action::Release(at) => {
                // The move's message comes first (E24 M3 T6a1): with the mouse-over, the tile's
                // cursor and hint; off the view the panel's hint.
                if self.hover.is_some() || !self.rules.over_view(at) {
                    self.moved();
                }
                match action {
                    Action::Release(_) => self.release(t),
                    Action::Press(_) => self.press(t, at)?,
                    _ => {
                        self.press(t, at)?;
                        if self.held.is_some() || self.dragging.is_some() {
                            self.holding(t, Action::Release(at), fresh)?;
                        } else {
                            self.release(t);
                        }
                    }
                }
            }
            Action::Key(key) => self.key(t, key),
            Action::KeyUp(key) => self.key_up(t, key)?,
            Action::Visit => self.visit(t)?,
            Action::World => self.world(t)?,
            Action::Save => self.save(t)?,
            Action::Shortcut(key) => self.shortcut(t, key)?,
            Action::NextTown => self.next_town(t)?,
            Action::RightPress => self.popup(t)?,
            // Enter with no box open is the map's own (E24 L11); a box's other keys nothing (Escape
            // the window's quit question's, `adventure_key_down` 0x40943A).
            Action::BoxKey(Key::Ok) => self.enter(t)?,
            Action::Up
            | Action::PathPress(_)
            | Action::RightRelease
            | Action::BoxKey(Key::Cancel)
            | Action::BoxKeyUp(_)
            | Action::Offer(_)
            | Action::Down
            | Action::BattleClosed
            | Action::Tab
            | Action::Text(_)
            | Action::Caret(_)
            | Action::Whisper(_) => {}
            Action::Choose(i) => self.choose_slot(t, i)?,
            Action::Walk(to) => self.walk_to(t, to)?,
        }
        Ok(())
    }

    /// One action's message on another player's turn that takes the input (E24 M8 T5b2c1,
    /// design-m8 §8.22, §8.24: the original's network game on a machine that does not play the
    /// turn, `adventure_input_gate` 0x408860, each handler's own test of the turn): the edge scroll
    /// before it; Ctrl and a direction key, the minimap and the lists' arrows scroll as on the
    /// viewer's own turn; the mouse's move the hint and the cursor alone
    /// ([`Loop::over_map_waiting`]); a click on the view or a list's slot selects for the viewer
    /// alone ([`Loop::wait_click`], [`Loop::wait_hero_slot`], [`Loop::wait_town_slot`]); the
    /// buttons and their hotkeys as on the viewer's own turn but sleep, move hero, cast a spell
    /// and End Turn ([`WAITING_OFF`]), Next Hero the viewer's own next hero (MCL-Q101 (b),
    /// [`Loop::wait_next_hero`]); a direction key alone and Space nothing. A click that opens the
    /// selected hero's or town's screen asks it of the host, its changes disabled
    /// ([`Loop::hero_screen`], [`Loop::town_screen`]; E24 M8 T5b2c3).
    fn wait_act(&mut self, t: u32, action: Action) -> Result<(), Unplayable> {
        let action = self.aimed(action);
        if self.held.is_some() || self.dragging.is_some() {
            return self.holding(t, action, true);
        }
        // The chat edit's keys on another player's turn too (E24 M8 T5b2c4b).
        if self.chat_act(t, action) {
            return Ok(());
        }
        if let Action::Pointer(at) | Action::Click(at) | Action::Press(at) | Action::Release(at) =
            action
        {
            self.pointer = at;
        }
        self.edge(t);
        match action {
            Action::Scroll(direction) => {
                self.scroll(t, direction, false);
                Ok(())
            }
            Action::Pointer(_) => {
                self.moved();
                Ok(())
            }
            Action::Click(at) | Action::Press(at) => {
                self.moved();
                let click = matches!(action, Action::Click(_));
                self.press(t, at)
                    .and_then(|()| self.wait_clicked(t, at, click))
            }
            Action::Release(_) => {
                self.moved();
                self.release(t);
                Ok(())
            }
            Action::Key(key) => {
                self.key(t, key);
                Ok(())
            }
            Action::KeyUp(key) => self.key_up(t, key),
            // V tests no turn (0x409340), nor do S (0x4094A3), P and I.
            Action::World => self.world(t),
            Action::Save => self.save(t),
            Action::Shortcut(key) => self.shortcut(t, key),
            Action::NextTown => self.next_town(t),
            // A right press on the map tests none either (0x40A703).
            Action::RightPress => self.popup(t),
            // Nor does Enter but for its choice of the hero (0x409606; E24 L11).
            Action::BoxKey(Key::Ok) => self.enter(t),
            // A direction key alone and Space step and visit with the current player's hero alone
            // (0x408C40's own test); a box's keys with none open and the record player's nothing.
            Action::Step(_)
            | Action::Repeat(_)
            | Action::Visit
            | Action::Up
            | Action::PathPress(_)
            | Action::RightRelease
            | Action::BoxKey(Key::Cancel)
            | Action::BoxKeyUp(_)
            | Action::Offer(_)
            | Action::Down
            | Action::BattleClosed
            | Action::Choose(_)
            | Action::Walk(_)
            | Action::Tab
            | Action::Text(_)
            | Action::Caret(_)
            | Action::Whisper(_) => Ok(()),
        }
    }

    /// A click's release after its press on another player's turn (`clicked`, the press's
    /// action a click): to the button or the minimap the press holds, else as a release.
    fn wait_clicked(&mut self, t: u32, at: [i32; 2], clicked: bool) -> Result<(), Unplayable> {
        if !clicked {
            return Ok(());
        }
        if self.held.is_some() || self.dragging.is_some() {
            return self.holding(t, Action::Release(at), true);
        }
        self.release(t);
        Ok(())
    }

    /// A pass of another player's turn that takes the input (E24 M8 T5b2c1) between its walks'
    /// steps: the edge scroll, as before every message on the viewer's own turn (`edge_scroll`
    /// 0x419820); none while the mouse holds a button or the minimap down (a box or a hosted
    /// dialog holds the turn before: [`Loop::turn_of_loop`]; no spell book opens, cast a spell
    /// being disabled); a walk aside (E24 M8, design-m8 §8.69) holds none of it. Since E24 M8 T5b2c4b (design-m8 §8.30, *provisional*) the idle step's
    /// redraws too, as on the viewer's own turn (§8.22: the adventure manager's procedure runs on
    /// another's turn): the objects stepped, the screen chat drawn and aged (a line another player
    /// said shows at the next).
    fn wait_idle(&mut self, t: u32) {
        if self.drawn.waiting
            && (self.ai_step.is_none() || self.told().is_some())
            && self.held.is_none()
            && self.dragging.is_none()
        {
            self.edge(t);
            self.idle_step(t);
        }
    }

    /// The mouse over the view on another player's turn (`view_mouse_tile` 0x40DEB0, read whole;
    /// E24 M8 T5b2c1, design-m8 §8.24): every move (its column and row kept, never compared), the
    /// action none; on a tile the viewer explored, on its selected hero's level when one is
    /// selected, the tile's hint ([`Hover::hint`], the walker as the current player's selection)
    /// and the cursor of a town of the viewer's ([`Hover::waiting_cursor`]); else the arrow alone.
    /// No reach is asked.
    fn over_map_waiting(&mut self, hover: &Hover) {
        let column = self.rules.column_at(self.pointer);
        self.column = Some(column);
        self.action = -1;
        let tile = self.rules.tile_at(self.view, self.pointer);
        let level = self.own_hero_at().map(|at| i32::from(at.z));
        if !hover.explored(tile) || level.is_some_and(|z| z != tile[2]) {
            self.map_cursor(self.rules.arrow);
            return;
        }
        let middle = column == self.rules.middle;
        self.show_hint(hover.hint(tile, middle, self.selection()));
        let town = matches!(
            self.kingdom.selected,
            Selected::Town(_) | Selected::Ally(..)
        );
        let cursor = hover.waiting_cursor(tile, town);
        self.map_cursor(cursor.frame);
        self.action = cursor.action;
    }

    /// Where the viewer's selected hero stands (the kingdom's selection's map hero), if it does.
    fn own_hero_at(&self) -> Option<Pos> {
        let i = self.selected_hero()?;
        self.map_hero(i)
            .and_then(|j| self.heroes.get(j))
            .map(|h| h.at)
    }

    /// A click on the view on another player's turn (`tile_click_path` 0x40A5D0's branches by
    /// its not-here flag, E24 M8 T5b2b; E24 M8 T5b2c1): a tile the viewer explored alone; the
    /// viewer's selected hero's own tile its hero screen (E24 M8 T5b2c3a: [`Loop::hero_screen`],
    /// its changes disabled); with a hero selected on the tile's level nothing else (no path but
    /// on the viewer's own turn); without one, or on another level, as [`Loop::unselected_at`]
    /// gives it: a hero of the viewer's selected ([`Loop::wait_choose_hero`]), the selected town
    /// its town screen (E24 M8 T5b2c3b: [`Loop::town_screen`], its changes disabled), another
    /// town of the viewer's selected ([`Loop::wait_choose_town`]).
    fn wait_click(&mut self, t: u32, at: [i32; 2]) -> Result<(), Unplayable> {
        let tile = self.rules.tile_at(self.view, at);
        if !self.hover.as_ref().is_some_and(|h| h.explored(tile)) {
            return Ok(());
        }
        let here = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)] == tile;
        let own = self.selected_hero().zip(self.own_hero_at());
        if let Some((place, _)) = own.filter(|&(_, at)| here(at)) {
            return self.hero_screen(t, place, Unplayable::OverView(at));
        }
        if own.is_some_and(|(_, at)| i32::from(at.z) == tile[2]) {
            return Ok(());
        }
        match self.unselected_at(tile, self.viewer) {
            Some(Taken::Hero(i)) => self.wait_choose_hero(t, i),
            Some(Taken::Town(i)) => self.wait_choose_town(t, i),
            Some(Taken::Ally(door)) => return self.choose_ally(t, door),
            // The selected town's own screen (E24 M8 T5b2c3b), its changes disabled.
            Some(Taken::Screen(object)) => {
                return self.town_screen(t, TownOpened::Map(object), Unplayable::OverView(at));
            }
            None => {}
        }
        Ok(())
    }

    /// What a click on `tile` takes with no hero of the viewer's selected on its level
    /// (`tile_click_path` 0x40AA25 on, both turns: E24 M8 T5b2c1, E24 M7 T8b), on a tile the
    /// viewer explored. A hero on top (class 34; a lifted hero records none): one of the viewer's
    /// list (`owner`'s) its selection (0x40AA9A), any other nothing. Else any recorded cell of a
    /// town of the viewer's (class 98: its entrance or its body) the selected town's screen
    /// (0x40AAC4), another town's selection (0x40AB53; *provisional*: a town whose place the
    /// choices do not give is none); since E24 M8 T10 (design-m8 §8.57) an ally's town's the same
    /// ([`Loop::choose_ally`]). Nothing else.
    fn unselected_at(&self, tile: [i32; 3], owner: u8) -> Option<Taken> {
        let hover = self.hover.as_ref().filter(|h| h.explored(tile))?;
        let here = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)] == tile;
        // Where the loop has the map's heroes (the selected one's walk too).
        let heroes = self.heroes();
        let standing = |i: usize| {
            self.map_hero(i)
                .and_then(|j| heroes.get(j))
                .is_some_and(|h| here(h.at))
        };
        if let Some(i) = (0..self.kingdom.heroes.len()).find(|&i| standing(i)) {
            return Some(Taken::Hero(i));
        }
        let on_top = hover.current(tile, self.selection());
        if on_top.is_some_and(|c| c.class == crate::live::HERO_CLASS) {
            return None;
        }
        let selected = self.kingdom.selected;
        if let Some(door) = hover.ally_door(tile, owner) {
            if !matches!(selected, Selected::Ally(_, at) if at == door) {
                return Some(Taken::Ally(door));
            }
        } else {
            let town = self.town_place(hover.town_door(tile, owner)?)?;
            if selected != Selected::Town(town) {
                return Some(Taken::Town(town));
            }
        }
        hover.base(tile).and_then(|b| b.object).map(Taken::Screen)
    }

    /// The place in the viewer's town list of its town whose entrance is `door`, by the place its
    /// choice gives ([`Chosen::towns`]); none for a town whose choice is not known.
    fn town_place(&self, door: [i32; 3]) -> Option<usize> {
        self.chosen.towns.iter().position(|c| {
            c.as_ref()
                .is_some_and(|c| [i32::from(c.at.x), i32::from(c.at.y), i32::from(c.at.z)] == door)
        })
    }

    /// A hero list's slot clicked on another player's turn (`adventure_click` 0x409829 by its
    /// not-here flag; E24 M8 T5b2c1): the slot past the list nothing, the selected hero's its
    /// screen (E24 M8 T5b2c3a: [`Loop::hero_screen`], its changes disabled), another hero
    /// selected for the viewer ([`Loop::wait_choose_hero`]).
    fn wait_hero_slot(&mut self, t: u32, slot: usize, at: [i32; 2]) -> Result<(), Unplayable> {
        let i = self.kingdom.tops[0].saturating_add(slot);
        if slot >= self.kingdom.heroes.len() || i >= self.kingdom.heroes.len() {
            return Ok(());
        }
        if self.kingdom.selected == Selected::Hero(i) {
            return self.hero_screen(t, i, Unplayable::Panel(at));
        }
        self.wait_choose_hero(t, i);
        Ok(())
    }

    /// A town list's slot clicked on another player's turn (`adventure_click` 0x40987D by its
    /// not-here flag, the own turn's move hero and path step skipped; E24 M8 T5b2c1): the
    /// selected town's its screen (E24 M8 T5b2c3b: [`Loop::town_screen`], its changes disabled),
    /// another town selected for the viewer ([`Loop::wait_choose_town`]). The panel takes no slot
    /// past the list (`hover::takes`), so `slot` names a town.
    fn wait_town_slot(&mut self, t: u32, slot: usize, at: [i32; 2]) -> Result<(), Unplayable> {
        let i = self.kingdom.tops[1].saturating_add(slot);
        if self.kingdom.selected == Selected::Town(i) {
            return self.town_screen(t, TownOpened::Listed(i), Unplayable::Panel(at));
        }
        self.wait_choose_town(t, i);
        Ok(())
    }

    /// Next Hero on another player's turn (E24 M8 T5b2c1, MCL-Q101 (b), the user 2026-12-10): the
    /// viewer's own next hero as on its own turn (`next_hero_find` 0x4BAA40's order: after the
    /// selected, awake and able to move) selected for the viewer ([`Loop::wait_choose_hero`]);
    /// none found nothing. The original's takes the current player's next hero into the viewer's
    /// selection (0x409E03: another player's hero screen one Enter away).
    fn wait_next_hero(&mut self, t: u32) {
        let heroes = &self.kingdom.heroes;
        let from = self.selected_hero().map_or(0, |i| i.saturating_add(1));
        let next = (from..heroes.len())
            .chain(0..from.min(heroes.len()))
            .find(|&i| heroes.get(i).is_some_and(|h| h.movable && !h.asleep));
        if let Some(i) = next {
            self.wait_choose_hero(t, i);
        }
    }

    /// The viewer's hero `i` selected on another player's turn (`hero_select` 0x417B20 with its
    /// not-here flag b and c, E24 M8 T5b2b; E24 M8 T5b2c1): the screen player's selected hero
    /// written and its town cleared, the hero not lifted (the current player's walker keeps
    /// its own, [`Loop::index`], on its tile: [`Loop::put_back`]); the hero list updated to show it
    /// and the town list, the view's corner its tile less the middle when the viewer sees it (never
    /// clamped), the minimap and the view drawn and shown; the mouse's move posted. *Provisional*:
    /// the status window keeps the turn's panel and the turn's music plays on (`hero_select` builds
    /// the window and plays the terrain's music; neither read on such a turn).
    fn wait_choose_hero(&mut self, t: u32, i: usize) {
        let hero = self.map_hero(i).and_then(|j| self.heroes.get(j));
        let seen = hero.map(|h| h.at).filter(|&at| self.sees(at));
        self.wait_choose(t, Selected::Hero(i), (0, i), seen);
    }

    /// The viewer's town `i` selected on another player's turn (`town_select` 0x417830 with its
    /// not-here flag, E24 M8 T5b2b; E24 M8 T5b2c1): the screen player's selected hero cleared and
    /// its town written, the view centred on the town's place (never clamped), the lists
    /// updated, the minimap and the view drawn and shown; the mouse's move posted
    /// (*provisional* as [`Loop::wait_choose_hero`]: the status window and the music kept).
    fn wait_choose_town(&mut self, t: u32, i: usize) {
        let chosen = self.chosen.towns.get(i).and_then(Option::as_ref);
        let at = chosen.map(|c| c.at);
        self.wait_choose(t, Selected::Town(i), (1, i), at);
    }

    /// `selected` selected on another player's turn ([`Loop::wait_choose_hero`],
    /// [`Loop::wait_choose_town`]), its list (0 the heroes', 1 the towns') showing its place (the
    /// first for one the list does not hold: `hero_select`'s 0x417ED3, `town_select`'s 0x41791B),
    /// the view centred on `at`.
    fn wait_choose(
        &mut self,
        t: u32,
        selected: Selected,
        (list, place): (usize, usize),
        at: Option<Pos>,
    ) {
        self.put_back();
        self.kingdom.selected = selected;
        let listed = [self.kingdom.heroes.len(), self.kingdom.towns.len()][list];
        let top = &mut self.kingdom.tops[list];
        *top = top_showing(*top, place, listed);
        self.view = at.map_or(self.view, |at| self.centred(at));
        self.draw_lists();
        self.draw_minimap();
        self.draw(t);
        self.look_again();
    }

    /// The kingdom's hero `i` chosen (E24 M4 T4c, [`Action::Choose`]): as its list's slot's click;
    /// the selected one nothing, one not known refused ([`Unplayable::Record`]).
    fn choose_slot(&mut self, t: u32, i: usize) -> Result<(), Unplayable> {
        if self.kingdom.selected == Selected::Hero(i) {
            return Ok(());
        }
        let Some(chosen) = self.chosen_hero(i).cloned() else {
            return self.unbuilt(Unplayable::Record([-1, -1, -1]));
        };
        self.keep_path();
        self.choose_hero(t, i, chosen);
        Ok(())
    }

    /// The selected hero's path to `to` shown and walked (E24 M4 T4c, [`Action::Walk`]): as its
    /// destination's two clicks, the path's arrows taken in their order (a record's walk may
    /// pass a tile beside its last: [`chain`] would find two ways on); no such path refused
    /// ([`Unplayable::NoPath`]).
    fn walk_to(&mut self, t: u32, to: Pos) -> Result<(), Unplayable> {
        // The record's next walk's path first (E24 M4 T6: an earlier walk's to the same tile may
        // start beside the hero too).
        let (earlier, later) = self.paths.split_at(self.next_move.min(self.paths.len()));
        let path = self.hero.and_then(|hero| {
            later
                .iter()
                .chain(earlier)
                .filter_map(|p| in_order(hero.at, p))
                .find(|c| c.last().is_some_and(|(_, a)| a.at == to))
        });
        let Some(path) = path else {
            let tile = [i32::from(to.x), i32::from(to.y), i32::from(to.z)];
            return self.refused(Unplayable::NoPath(tile));
        };
        self.path = path;
        self.draw(t);
        self.buttons.move_hero = self.green();
        self.walk_path(t);
        Ok(())
    }

    /// Whether the map waits for input (E24 M4 T4c: the record player's, `crate::director`): no
    /// walk, computer's turn, dissolve, battle's switch (E24 M4 T6, the reviewer's R5-3), box,
    /// spell book or held button under way; a computer's turn the record ends in once its walks
    /// are played (E24 M4 T6, R1-1) waits for nothing more.
    #[must_use]
    pub fn idle(&self) -> bool {
        self.moving.is_none()
            // (With no turn under way and the others' still held: a hot seat's cover's sound's
            // rest after their walks, E24 M8 T11.)
            && (self.ai.is_none() && self.missed.is_none() || self.ai_waits())
            && self.dissolving.is_none()
            && self.sounding.is_none()
            && self.switching.is_none()
            && self.boxed.is_none()
            && self.waiting.is_empty()
            && !self.book
            && self.held.is_none()
            && self.dragging.is_none()
    }

    /// How many of a record's walks are not taken yet (E24 M4 T4c: the record player's); none
    /// without a record.
    #[must_use]
    pub fn walks_left(&self) -> usize {
        self.moves
            .as_ref()
            .map_or(0, |m| m.len().saturating_sub(self.next_move))
    }

    /// The battles the map handed over so far (E24 M4 T5b1, design §5.20, *provisional*), in
    /// order: each at the millisecond its walk ended (a plain cut) or, since E24 M4 T5b2, its
    /// switch showed it whole (a visit's fight, an answer's), with the record's number of the
    /// `GameEvents` that began it. The battle takes none of the map's time: a host shows it before
    /// that millisecond's frame and goes on from there.
    #[must_use]
    pub fn battles(&self) -> &[(u32, u32)] {
        &self.battles
    }

    /// Whether the battle `battle` (its record's number) was handed over by a switch (E24 M5
    /// T6a): its return the map's fade in and lift; else by a plain cut, whose return a host
    /// makes (the loops and the music again: design §5.24, §5.33).
    #[must_use]
    pub fn switched(&self, battle: u32) -> bool {
        self.switched.contains(&battle)
    }

    /// The millisecond the battle's switch under way shows the battle whole and hands it over
    /// (E24 M4 T6, the reviewer's R5-3 and R5-7: the record player closes it there, so that the
    /// battle takes none of the map's time and that millisecond's change is its fade out's
    /// first), once the battle's fade in has begun; none otherwise.
    #[must_use]
    pub fn battle_whole_at(&self) -> Option<u32> {
        self.switching
            .as_ref()
            .filter(|s| s.phase == Phase::In)
            .map(|s| s.start.saturating_add(2 * FADE_MS))
    }

    /// The kingdom's slots the heroes a battle took off the map left, in order (E24 M4 T6, the
    /// reviewer's R5-6: each later slot one less from then on).
    #[must_use]
    pub fn slots_left(&self) -> &[usize] {
        &self.slots_left
    }

    /// The slot of the map's hero `index` in the kingdom's list as the map holds it now (E24 M4
    /// T6, the reviewer's R1-4: the record player's choice; a hero a battle took off the map gone
    /// from it, each day's list the record's): its choice's; on a map that knows no choices the
    /// selected hero's own (unless it is another map hero); none for a hero the list does not
    /// hold.
    #[must_use]
    pub fn slot_of(&self, index: usize) -> Option<usize> {
        let bare = self.chosen.heroes.is_empty() && self.index.is_none_or(|i| i == index);
        self.chosen
            .heroes
            .iter()
            .position(|c| c.as_ref().is_some_and(|c| c.hero == index))
            .or(match self.kingdom.selected {
                Selected::Hero(i) if bare => Some(i),
                _ => None,
            })
    }

    /// How far the map is behind what its host told, on another player's turn (E24 L3, R-l3-5): the
    /// number of the first message whose changes it does not show yet, held by a popup or a box of the
    /// viewer's, a walk shown or a battle to come; none where it shows all of it, or a walk again
    /// (`Draw::replaying`). The original has one state, which another machine's messages change one
    /// after another as it shows them (`network_map_message` 0x482010: a hero's step walked, then
    /// `town_change_owner`), so a popup never tells more than the map under it.
    #[must_use]
    pub fn behind(&self) -> Option<u32> {
        let told = |walk: &Steps| {
            let ends = walk.ends.iter().filter_map(|end| end.message);
            ends.chain(walk.defends.iter().map(|d| d.battle)).min()
        };
        let under_way = self.ai.iter().flat_map(|ai| {
            let ends = ai.ends.iter().filter_map(|end| end.message);
            ends.chain(ai.defends.iter().map(|d| d.battle))
                .chain(ai.walks.iter().filter_map(told))
        });
        let later = self.turns.iter().skip(self.next_turn);
        let later = later.flat_map(|turn| turn.walks.iter().filter_map(told));
        let first = under_way.chain(later).min();
        first.filter(|_| !self.drawn.replaying)
    }

    /// Whether a computer's turn the record ends in has played its walks (E24 M4 T6, R1-1): the
    /// map left in its screen.
    fn ai_waits(&self) -> bool {
        self.ai_step.is_none()
            && self.ai.as_ref().is_some_and(|ai| {
                ai.open
                    && ai.walks.is_empty()
                    && ai.steps.is_empty()
                    && ai.ends.is_empty()
                    && ai.leaving.is_empty()
            })
    }

    /// Whether a box is open (E24 M4 T4c: the record player's): a message box, a question or a
    /// level-up's dialog.
    #[must_use]
    pub fn boxed(&self) -> bool {
        self.boxed.is_some()
    }

    /// Whether the open box takes an answer (E24 M4 T6, the reviewer's R2-2: the record player's):
    /// a question or a choice, a level-up's dialog, End Turn's question; not a find's box, an
    /// answer's, the week's message (each closed by Enter, the record's next answer kept for the
    /// box it answers: Pandora's Box's map text before its question).
    #[must_use]
    pub fn asks(&self) -> bool {
        self.boxed
            .as_ref()
            .is_some_and(|b| matches!(b.told, Told::Asked(..) | Told::Level(_) | Told::Question))
    }

    /// The middle of the open box's choice frame `n` (E24 M4 T6, the reviewer's R2-2: where the
    /// record player clicks the picture its answer chose, as a player's mouse would; a chest's,
    /// the Arena's, a School's, `CHOICE + n`); none without a choice's box open.
    #[must_use]
    pub fn choice_at(&self, n: usize) -> Option<[i32; 2]> {
        let dialog = &self.boxed.as_ref()?.open.message.dialog;
        let id = boxes::CHOICE.checked_add(u16::try_from(n).ok()?)?;
        dialog.items.iter().find_map(|item| match item {
            Item::Area(a) if a.id == id => Some([
                dialog.place[0] + a.at[0] + a.size[0] / 2,
                dialog.place[1] + a.at[1] + a.size[1] / 2,
            ]),
            _ => None,
        })
    }

    /// An action while the mouse holds a button down (`def_button_message`'s own loop from
    /// 0x456338: the tick only, every message the button's): a move over it presses it again,
    /// with its sound (0x4563A2), one off it releases it (0x4563B5), each drawn and shown at once;
    /// the left button's release ends the hold (0x10), so does the right one's (0x40, 0x456338),
    /// a click when the button shows pressed (0x456451: its command, `adventure_command`
    /// 0x409A70); every other message is taken and dropped. A message's own point decides (0x456359: `[esi + 4]`, `[esi + 8]`); the pointer
    /// (GetCursorPos) is set only by a `fresh` one, never by one taken from the queue after a
    /// step, which the mouse has left (E24 M3 T7's review, F4-3). The window's point off the
    /// frame (its focus lost: no mouse message in the original, WM_ACTIVATEAPP) leaves the hold
    /// as it is (F4-2). A hotkey's key up is dropped by both loops (a button's: its message to
    /// the mouse manager, 0x456341, then the next, 0x456350; the minimap's, design §4.14), so
    /// the button its key pressed stays drawn pressed with its command lost; the client's fix
    /// releases it without its command ([`Loop::key_released`]; MCL-Q24, MCL-Q28).
    fn holding(&mut self, t: u32, action: Action, fresh: bool) -> Result<(), Unplayable> {
        if let Action::Pointer(at) = action
            && !self.rules.on_frame(at)
        {
            return Ok(());
        }
        if let Action::KeyUp(key) = action {
            if self.rules.bugs == Bugs::Fixed {
                self.key_released(key);
            }
            return Ok(());
        }
        if self.dragging.is_some() {
            self.drag(t, action, fresh);
            return Ok(());
        }
        let (Some((id, over)), Action::Pointer(_) | Action::Release(_) | Action::RightRelease) =
            (self.held, action)
        else {
            return Ok(());
        };
        let inside = match action {
            Action::Pointer(at) | Action::Release(at) => {
                if fresh {
                    self.pointer = at;
                }
                let inside = self.rules.panels.holds(id, at);
                if inside != over {
                    self.held = Some((id, inside));
                    self.show_pressed(id, inside);
                    if inside {
                        self.press_sound(t);
                    }
                }
                inside
            }
            // The right button's up ends the hold where the last move left it (F4-5).
            _ => over,
        };
        if matches!(action, Action::Release(_) | Action::RightRelease) {
            self.held = None;
            // The mouse looked at again where the hold left it (recorded: released off a
            // button, the hint the point's, `press-buttons`; *provisional*, not read).
            self.moved();
            if inside {
                self.show_pressed(id, false);
                self.command(t, id)?;
            }
            // The loop's next turn in the same millisecond: the redraw the hold kept from its
            // deadline.
            self.idle_message(t);
        }
        Ok(())
    }

    /// The left button pressed at `at` (`adventure_click` 0x4097E0 for the item's message, E24
    /// M3 T6b1, design §4.13): the item under the mouse that takes it ([`hover::takes`]); a
    /// button held down (`def_button_message` 0x456328; not the quest log without a quest, whose
    /// state 0x20 the button skips: 0x456287), the view's area and the text over it a tile's
    /// click, a hero list's slot its hero chosen, a town list's its town, the minimap its own
    /// loop ([`Loop::minimap_press`]); every other item nothing (the bars, the status bar). The
    /// status window's items, the dialog's newest (`dialog_send_to_items` 0x5FEDE0 from the
    /// list's head), take the press first: the item holds it (E24 M3 T6b2, design §4.14).
    fn press(&mut self, t: u32, at: [i32; 2]) -> Result<(), Unplayable> {
        if self.kingdom.status.is_some() && self.rules.panels.in_status(at) {
            self.status_held = true;
            return Ok(());
        }
        let (kingdom, buttons, levels) = (&self.kingdom, self.buttons, self.levels);
        let waiting = self.drawn.waiting;
        let item = self
            .rules
            .panels
            .at(at, |i| takes(i, kingdom, buttons, levels, waiting));
        match item {
            Some(id) if is_button(id) => {
                if id != panels::id::QUESTS || self.kingdom.quests {
                    self.held = Some((id, true));
                    self.show_pressed(id, true);
                    self.press_sound(t);
                }
                Ok(())
            }
            // On another player's turn (E24 M8 T5b2c1) the view's and the lists' clicks select for
            // the viewer alone.
            Some(panels::id::VIEW | panels::id::TEXT) if waiting => self.wait_click(t, at),
            Some(panels::id::VIEW | panels::id::TEXT) => self.click(t, at),
            Some(panels::id::MINIMAP) => {
                self.minimap_press(t, at);
                Ok(())
            }
            Some(id) if waiting => match list_slot(id) {
                Some((false, slot)) => self.wait_hero_slot(t, slot, at),
                Some((true, slot)) => self.wait_town_slot(t, slot, at),
                None => Ok(()),
            },
            Some(id) => match list_slot(id) {
                Some((false, slot)) => self.hero_slot(t, slot, at),
                Some((true, slot)) => self.town_slot(t, slot, at),
                None => Ok(()),
            },
            None => Ok(()),
        }
    }

    /// A hotkey's key down (`def_button_message` 0x45659F): the button it names presses when it
    /// takes the key (shown, not disabled, not skipped as the quest log without a quest; sleep's
    /// by the selected hero's sleep), with its sound; else the key goes on to the map's keys,
    /// which take none of the letters (0x408C40).
    fn key(&mut self, t: u32, key: Hotkey) {
        let id = key.button();
        let asleep = self
            .selected_hero()
            .and_then(|i| self.kingdom.heroes.get(i))
            .is_some_and(|h| h.asleep);
        let (wake, sleep) = (key == Hotkey::Wake, key == Hotkey::Sleep);
        let takes = !panels::disabled(&self.kingdom, self.buttons, self.levels)
            .iter()
            .any(|&(d, off)| d == id && off)
            && (id != panels::id::QUESTS || self.kingdom.quests)
            && !(self.drawn.waiting && WAITING_OFF.contains(&id))
            && !(wake && !asleep)
            && !(sleep && asleep);
        if takes {
            if !self.keyed.contains(&(key, id)) {
                self.keyed.push((key, id));
            }
            self.show_pressed(id, true);
            self.press_sound(t);
        }
    }

    /// A hotkey's key up (0x4564D6): the button its key pressed released, drawn and shown, and
    /// its command; nothing for a key that pressed none, nor when the button no longer shows
    /// pressed (design §4.15: a mouse's hold released it meanwhile, its click given or not; E24
    /// M3 T7's review, F4-4).
    fn key_up(&mut self, t: u32, key: Hotkey) -> Result<(), Unplayable> {
        let Some(at) = self.keyed.iter().position(|&(k, _)| k == key) else {
            return Ok(());
        };
        let (_, id) = self.keyed.remove(at);
        if self.drawn.pressed.binary_search(&id).is_err() {
            return Ok(());
        }
        self.show_pressed(id, false);
        self.command(t, id)
    }

    /// The client's fix of MCL-Q24 and MCL-Q28 (the user, 2026-10-31; [`Bugs::Fixed`]): a
    /// hotkey's key up while the mouse holds the minimap or a button down releases the button its
    /// key pressed, drawn and shown, without its command and without a sound (as a release off a
    /// button); the button the mouse holds stays pressed, its hold deciding (its key's later up
    /// would find it released: F4-4).
    fn key_released(&mut self, key: Hotkey) {
        let Some(at) = self.keyed.iter().position(|&(k, _)| k == key) else {
            return;
        };
        let (_, id) = self.keyed.remove(at);
        if self.held.is_none_or(|(held, _)| held != id) {
            self.show_pressed(id, false);
        }
    }

    /// A button pressed or released, drawn and shown at once.
    fn show_pressed(&mut self, id: u16, pressed: bool) {
        let shown = &mut self.drawn.pressed;
        match (shown.binary_search(&id), pressed) {
            (Err(at), true) => shown.insert(at, id),
            (Ok(at), false) => {
                shown.remove(at);
            }
            _ => {}
        }
    }

    /// A press's sound (`button.wav`, 0x4568B8).
    fn press_sound(&mut self, t: u32) {
        if let Some(sound) = &mut self.sound {
            sound.press(t);
        }
    }

    /// A button's command (`adventure_command` 0x409A70, its switch 0x409AB4): the
    /// underground's (0x409F6B), next hero's (0x409D89), end turn's (0x409D12, E24 M4 T1a), cast a
    /// spell's (E24 M4 T2d3), the hero list's arrows (0x403220) and the town list's (0x403280); the
    /// rest a dialog's or the engine's (M4, M5). Since E24 M5 T4c the kingdom overview's, the quest
    /// log's and the adventure options' a notice in play ([`Loop::screen`]).
    fn command(&mut self, t: u32, id: u16) -> Result<(), Unplayable> {
        match id {
            // The four buttons disabled on another player's turn, whatever pressed one before it
            // (E24 M8 T9, R4-7): End Turn's would ask the host for a turn after the open one.
            id if self.drawn.waiting && WAITING_OFF.contains(&id) => Ok(()),
            panels::id::UNDERGROUND => {
                self.underground(t);
                Ok(())
            }
            // On another player's turn the viewer's own next hero (E24 M8 T5b2c1, MCL-Q101 (b)).
            panels::id::NEXT_HERO if self.drawn.waiting => {
                self.wait_next_hero(t);
                Ok(())
            }
            panels::id::NEXT_HERO => self.next_hero(t),
            panels::id::END_TURN => self.end_turn(t),
            panels::id::CAST => self.cast_open(t),
            // Move Hero (0x409C80, `hero_move_loop`'s mode 7): the hero along its path, as its
            // destination's second click.
            panels::id::MOVE_HERO => {
                if self.strayed() {
                    self.move_strayed(t);
                } else {
                    self.walk_path(t);
                }
                Ok(())
            }
            panels::id::KINGDOM => self.kingdom_screen(t),
            // stub: MCL-STUB-7 (the screens of M6 and M7 a notice in play)
            panels::id::QUESTS => self.quest_log(t),
            panels::id::ADVENTURE => self.options_open(t),
            panels::id::SYSTEM => self.system_options(t),
            id if panels::id::HEROES.contains(&id) || panels::id::TOWNS.contains(&id) => {
                let towns = panels::id::TOWNS.contains(&id);
                let up = id == panels::id::HEROES[0] || id == panels::id::TOWNS[0];
                self.scroll_list(towns, up);
                Ok(())
            }
            id => self.unbuilt(Unplayable::Command(id)),
        }
    }

    /// The Quest Log's command (`adventure_command`'s id 5, 0x409AC8: `quest_log_open` 0x52E430 for
    /// the viewing player, whoever's turn it is; E24 L9): in play with a host that takes it
    /// ([`Hosted::quests`]) asked of it unless the host closed the one asked at `t` already; else its
    /// notice, as before.
    fn quest_log(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(host) = self.host.as_ref().filter(|h| h.quests) else {
            return self.screen(Unplayable::Command(panels::id::QUESTS), Notice::Quests);
        };
        if !host.closed.contains(&t) {
            self.quests_asked.get_or_insert(t);
        }
        Ok(())
    }

    /// The key V (`adventure_key_down` 0x409340: `view_world_run` 0x5FBF90 with no spell; E24 M6
    /// T9, design-m6 §6.58): the plain view of the world, the viewer's own explored map, with a
    /// hero selected or none, no sound; in play with a host that takes it ([`Hosted::worlds`]) asked
    /// of it unless the host closed the one asked at `t` already; else not built.
    fn world(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(host) = self.host.as_ref().filter(|h| h.worlds) else {
            return self.unbuilt(Unplayable::Spell(VIEW_EARTH));
        };
        if !host.closed.contains(&t) {
            self.world_asked.get_or_insert(t);
        }
        Ok(())
    }

    /// The System Options button's command (`adventure_command`'s item 10, 0x409D03; E27 design
    /// §4.1; E27 M5 T1b, decision 79): in play with a host that takes it ([`Hosted::dialogs`]) its
    /// dialog asked of the host ([`Loop::dialog_asked`]) unless the host closed the one asked at
    /// `t` already ([`Hosted::closed`]); else not built, as before.
    fn system_options(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(host) = self.host.as_ref().filter(|h| h.dialogs) else {
            return self.unbuilt(Unplayable::Command(panels::id::SYSTEM));
        };
        if !host.closed.contains(&t) {
            self.dialog_asked.get_or_insert(t);
        }
        Ok(())
    }

    /// The key S (`adventure_key_down` 0x4094A3: `game_save_dialog` 0x418160; E24 M8, design-m8
    /// §8.63), whosever turn it is: Save's screen asked of a host that takes its dialogs as the
    /// System Options' is ([`Loop::save_asked`]), unless another is; else not built.
    fn save(&mut self, t: u32) -> Result<(), Unplayable> {
        let before = self.dialog_asked;
        self.system_options(t)?;
        self.save_asked |= before.is_none() && self.dialog_asked.is_some();
        Ok(())
    }

    /// What is not built yet: refused in a recording (its frames would show what M3 does not
    /// draw), nothing live.
    fn unbuilt(&self, why: Unplayable) -> Result<(), Unplayable> {
        if self.live { Ok(()) } else { Err(why) }
    }

    /// A screen of M6 or M7 not built (E24 M5 T4c, design §5.28): in play its notice
    /// ([`Loop::notice`]), else as [`Loop::unbuilt`].
    fn screen(&mut self, why: Unplayable, notice: Notice) -> Result<(), Unplayable> {
        if self.notice(notice) {
            return Ok(());
        }
        self.unbuilt(why)
    }

    /// The notice of a screen without a decision opened (E24 M5 T4c, design §5.28, `MCL-STUB-7`):
    /// its box from the host's facts (in play alone, [`Hosted::notices`]), its OK closing it as a
    /// plain box's; whether it opened.
    fn notice(&mut self, notice: Notice) -> bool {
        let Some(laid) = self.host.as_ref().and_then(|h| h.notice(notice)).cloned() else {
            return false;
        };
        self.open_box(laid, Told::Plain);
        true
    }

    /// End Turn's command (`adventure_command` 0x409D12 to 0x409D84; E24 M4 T1a, design §5.1):
    /// outside the tutorial (game +0x1F69D: the viewer plays none), with Move Reminder set and a
    /// hero to go to (`next_hero_exists` 0x4BAB90: one awake that can move) the question first
    /// (style 2, [`Loop::open_box`]: its OK goes on to the turn's change, anything else ends the
    /// command there); else the turn's change at once ([`Loop::turn_change`]).
    fn end_turn(&mut self, t: u32) -> Result<(), Unplayable> {
        if self.move_reminder && self.kingdom.next_hero() {
            let Some(question) = self.question.clone() else {
                return self.unbuilt(Unplayable::Command(panels::id::END_TURN));
            };
            self.open_box(question, Told::Question);
            return Ok(());
        }
        self.turn_change(t)
    }

    /// The scenario's test of the viewer's turn's end (`scenario_condition_met` 0x4F2CE0 from
    /// `next_player_turn`; E24 M4 T2a2, design §5.3): with heroes but no town, the days without a
    /// town not counting become the tables' count and the warning's box is given; none without
    /// [`Start::town`]. The engine counts them where it plays the game: play's are the host's (E24 M8
    /// T8b, [`Loop::warn_turns`] and [`NextTurn::days`]), a record's told by its frames (E24 L12,
    /// [`NextTurn::warning`]).
    ///
    /// # Errors
    /// The days down to their last (their end at the next day's start: the player's elimination,
    /// not built).
    fn town_test(&mut self) -> Result<Option<Arc<MessageBox>>, Unplayable> {
        if self.moves.is_some() {
            return Ok(self.told_warning());
        }
        let Some(town) = &self.town else {
            return Ok(None);
        };
        if !self.kingdom.towns.is_empty() || self.kingdom.heroes.is_empty() {
            return Ok(None);
        }
        match self.days {
            -1 => {
                self.days = i32::from(self.rules.turn.town_days);
                Ok(Some(town.lost.clone()))
            }
            ..=1 => Err(Unplayable::Command(panels::id::END_TURN)),
            _ => Ok(None),
        }
    }

    /// A record's warning due now ([`NextTurn::warning`]): the next turn's, once its walks are done.
    fn told_warning(&mut self) -> Option<Arc<MessageBox>> {
        let walks = (self.walking).map_or(self.next_move, |(walk, _)| walk.saturating_add(1));
        let next = self.next_turn;
        let (after, warning) = self.turns.get(next)?.warning.as_ref()?;
        if *after > walks || self.town_warned == Some(next) {
            return None;
        }
        self.town_warned = Some(next);
        Some(Arc::clone(warning))
    }

    /// The turn's change (`next_player_turn` 0x4C6FE0, `player_turn_start` 0x4CC7D0; design
    /// §5.1), all in End Turn's millisecond (a computer's turn out of sight takes no virtual time):
    /// the next of [`Start::turns`] (none: not built, refused in a recording). The viewer's turn's
    /// end ([`Loop::turn_end`]), then a computer player's turn in sight when the facts give one
    /// (E24 M4 T1b2: [`Loop::computer_start`]), else the next day ([`Loop::day_start`]).
    fn turn_change(&mut self, t: u32) -> Result<(), Unplayable> {
        // The scenario's tests first (E24 M4 T2a2): a warning's box, the change at its close; the
        // host's in play (E24 M8 T8b).
        if let Some(warning) = self.town_test()? {
            self.open_box(warning, Told::Warning);
            return Ok(());
        }
        if self.host_warning(t) {
            return Ok(());
        }
        self.turn_proceed(t)
    }

    /// The turn's change after the scenario's tests ([`Loop::turn_change`]).
    fn turn_proceed(&mut self, t: u32) -> Result<(), Unplayable> {
        let refused = Unplayable::Command(panels::id::END_TURN);
        let Some(mut next) = self.turns.get(self.next_turn).cloned() else {
            // Live, the host's session is asked (E24 M5 T3b): the change waits for its turns; an
            // End Turn the engine refused changes nothing (E24 M5 T8, F3, R3-1).
            if self.live && !self.host.as_ref().is_some_and(|h| h.ends.contains(&t)) {
                self.turns_asked.get_or_insert(t);
            }
            return self.unbuilt(refused);
        };
        if let Status::Turn(status) = next.turn.status {
            if !self.computer_playable(&next) {
                return self.unbuilt(refused);
            }
            let ended = self.turn_end(t);
            return self.computer_start(t, next, status, ended);
        }
        // The selection's map hero or town, known before anything changes.
        let Some(choice) = self.day_choice(&mut next) else {
            return self.unbuilt(refused);
        };
        let ended = self.turn_end(t);
        self.next_turn += 1;
        // A hot seat's human's turn (E24 M5 T5, design §5.31): its cover first.
        if self.covers(&next) {
            self.ends.insert(self.player, ended);
            self.hand_over(t, next, choice);
            return Ok(());
        }
        // A human's turn timed from its start (E24 M5 T5 part five: `turn_timer_start` 0x4C78F0).
        self.timer_start(t);
        // Boxes before its redraw (E24 M7 T6c3b, design-m7 §7.48).
        if next.before.as_ref().is_some_and(Before::redraws) {
            self.before_open(t, next, choice, ended);
            return Ok(());
        }
        self.day_start(t, next, choice, ended);
        Ok(())
    }

    /// An uncovered human's turn's boxes before its start's redraw (E24 M7 T6c3b, design-m7
    /// §7.48, [`Before`]): the turn's kingdom with no selection and its player shown, the
    /// computer's four buttons left drawn disabled but the minimap drawn over the shield, the hint
    /// gone, the last computer's window ([`Before::status`], [`Before::last`]), the lists and the resource bar drawn
    /// (the day's); then its first box ([`Told::Before`]), the others waiting, the start kept for
    /// the last one's close ([`Loop::before_end`]).
    fn before_open(&mut self, t: u32, next: NextTurn, choice: Choice, ended: Ended) {
        // The turn begun before its boxes in a server's view too (`turn_start_screen` 0x419F48
        // before `player_turn_start` 0x419FCD, which opens them).
        if self.drawn.waiting {
            self.own_begins(t);
        }
        let before = next.before.clone().unwrap_or_default();
        let shown = self.kingdom.status.take();
        let last = (before.last).map(|w| turn::left(w, shown.as_ref(), self.drawn.waiting));
        let status = (before.status.or(last)).map(Status::Turn).or(shown);
        let mut kingdom = next.turn.kingdom.clone();
        kingdom.selected = Selected::None;
        kingdom.selection = None;
        kingdom.status.clone_from(&status);
        kingdom.realm = self.kingdom.realm.take();
        // The lists as the computer's start drew them (`covered_view_redraw` 0x4CA5B0: the
        // viewer's heroes' points before the new day's), no selection; the resource bar the
        // day's (`resource_bar_update` at the first box, 0x4CD710).
        let mut drawn = (*self.drawn.kingdom).clone();
        drawn.selected = Selected::None;
        drawn.selection = None;
        drawn.status = status;
        drawn.resources = kingdom.resources;
        drawn.date = kingdom.date;
        self.drawn.kingdom = Arc::new(drawn);
        self.kingdom = kingdom;
        self.player = next.turn.player;
        self.shown = next.turn.player;
        (self.hero, self.index, self.selected_id) = (None, None, None);
        self.buttons.move_hero = false;
        self.drawn.computer = true;
        // The viewer's own turn (E24 M8 T8b): its box is none it opened on another's, which a
        // message kept closes ([`Hosted::kept`](crate::reach::Hosted::kept)).
        self.drawn.waiting = false;
        self.drawn.started = true;
        self.cover_started();
        self.drawn.hint = Hint::Empty;
        if let Some(facing) = before.facing {
            self.walk.group = self.group(u32::from(facing.number()));
            self.walk.frame = 0;
        }
        self.draw_minimap();
        // Facts read under the first box hold what it adds (`apply_timed_event` 0x4CD710 adds its
        // resources before its box: *provisional*, `turn-town-visit`'s adds none).
        let read_under = before.status.is_some();
        let boxes = (before.events.into_iter().enumerate()).map(|(k, (message, resources))| {
            let resources = if k == 0 && read_under {
                [0; 7]
            } else {
                resources
            };
            (message, Told::Before(resources))
        });
        self.waiting.extend(boxes);
        let first = self.waiting.pop_front();
        (first.into_iter()).for_each(|(message, told)| self.open_box(message, told));
        self.starting = Some(Starting {
            next,
            choice,
            ended,
        });
    }

    /// The last box before an uncovered human's start's redraw closed at `t` (E24 M7 T6c3b,
    /// [`Before`]): the turn `starting` its resources the boxes', the adventure's cursor again,
    /// the start ([`Loop::day_start`]).
    fn before_end(&mut self, t: u32, starting: Starting) {
        let Starting {
            mut next,
            choice,
            ended,
        } = starting;
        next.turn.kingdom.resources = self.kingdom.resources;
        self.drawn.started = false;
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        self.day_start(t, next, choice, ended);
    }

    /// The viewer's turn's end (E24 M4 T1a, design §5.1): the selected hero put back, its path
    /// kept for its choice; the selection's window memory kept (none under a kind asked: the
    /// selection's next). A redraw's deadline already passed moves to the tables' step from now
    /// without a step (*provisional*: recorded, `turn-question` at 1060, not read; E24 M4 T1b2:
    /// here, before a computer's turn in sight too, whose end then steps the objects once,
    /// [`Loop::ai_end`]).
    fn turn_end(&mut self, t: u32) -> Ended {
        // The days without a town counted down (`next_player_turn`: +0x3D above 0; E24 M4 T2a2).
        if self.days > 0 {
            self.days -= 1;
        }
        self.keep_path();
        let shown = |s: &Status| matches!(s, Status::Hero(_) | Status::Town(_));
        let window = self
            .kingdom
            .selection
            .take()
            .or_else(|| self.kingdom.status.clone().filter(shown));
        self.lifted = false;
        if self.frame_at <= t {
            self.frame_at = t.saturating_add(self.rules.frame_ms);
        }
        // A hotkey held down as a box took its release (the expiry's: E24 M8 T9, R4-7) lets its
        // button up: its next release is none of the turn's after it.
        for (_, id) in core::mem::take(&mut self.keyed) {
            self.show_pressed(id, false);
        }
        // The turn's clock stopped (E24 M5 T5 part five: `turn_timer_stop` at the next player's
        // turn, 0x4C708B).
        self.timer_stop();
        let path = self.route_again();
        self.path.clear();
        Ended {
            before: self.kingdom.selected,
            window,
            path,
        }
    }

    /// The selection the day `next` starts with ([`Loop::turn_choice`]). In play one the view does
    /// not know is none, the day starting with nothing selected (E24 M8 T9, R4-3): the turn
    /// refused, as a recording's is, would never start, the view waiting for ever.
    fn day_choice(&self, next: &mut NextTurn) -> Option<Choice> {
        let known = self.turn_choice(next);
        if known.is_none() && self.live {
            next.turn.kingdom.selected = Selected::None;
            return Some(Choice::default());
        }
        known
    }

    /// The next day's selection as `next` gives it: a hero's map hero (by the turn's list, E24 M4
    /// T6, R1-4; else by the mouse-over's facts, else its choice's) or a town's choice (by the
    /// turn's, E24 M8 T9, R4-3, else the start's), none when neither is known.
    fn turn_choice(&self, next: &NextTurn) -> Option<Choice> {
        let selected = next.turn.kingdom.selected;
        let towns = next.towns.as_ref().unwrap_or(&self.chosen.towns);
        let town = match selected {
            Selected::Town(i) => Some((i, towns.get(i).cloned().flatten()?)),
            _ => None,
        };
        let hero = match (selected, &next.list) {
            (Selected::Hero(i), Some(list)) => Some((i, (*list.get(i)?)?)),
            (Selected::Hero(i), None) => Some((i, self.map_hero(i)?)),
            _ => None,
        };
        Some(Choice { hero, town })
    }

    /// A human player's turn's start (`player_turn_start` 0x4CC7D0; design §5.1): the map's heroes
    /// where the facts have them (E24 M4 T1b2); the current player and the kingdom the turn's (the
    /// date, the resources, the heroes' rows and points, the towns, the selection, the lists'
    /// first slots), the status window shown kept until it is built again, the selection's window
    /// the one before for the same hero or town, else its choice's (*provisional*: the engine's
    /// from Part B); the input queue emptied (`input_flush` 0x4EC570); a computer's screen undone
    /// (the buttons enabled, the minimap drawn again: `adventure_full_update` 0x417478), its sounds
    /// before (E24 M8: [`Loop::own_sound`]). The screen
    /// redrawn whole (`adventure_full_update` 0x417420) with the date's window asked for the
    /// tables' time and built, its sound with it; then the turn's hero chosen (`hero_select` with
    /// 0, 0, 1: lifted, the view centred on it, the date's window built again, its path made again
    /// from its destination), else its town (`town_select`); next hero's state (0x419450). At a
    /// week's start but the game's first its sound (0x4CCAE5) and its message
    /// ([`Loop::open_box`]).
    fn day_start(&mut self, t: u32, next: NextTurn, choice: Choice, ended: Ended) {
        let NextTurn {
            turn,
            message,
            heroes,
            taken,
            flags,
            lost,
            gone,
            boats,
            told,
            list,
            towns,
            cover,
            days,
            before: first_day,
            ..
        } = next;
        let Ended {
            before,
            window,
            path,
        } = ended;
        // A computer's turn's cover gone (E24 M8 T10: `adventure_full_update` draws the whole).
        self.covered = None;
        self.place(&heroes);
        self.changed(&taken, &flags, (&lost, &gone), &boats);
        self.sight(&told);
        self.learnt_since();
        // The choices by the day's list (E24 M4 T6, R1-4): each hero's as it was, a hired one's
        // none; the live part's viewer's only (E24 M5 T5: a hot seat's other human's list maps
        // its own heroes, not the viewer's choices).
        if let Some(list) = list.filter(|_| turn.player == self.viewer) {
            let before = core::mem::take(&mut self.chosen.heroes);
            self.chosen.heroes = list
                .iter()
                .map(|index| {
                    let index = (*index)?;
                    before.iter().flatten().find(|c| c.hero == index).cloned()
                })
                .collect();
        }
        // Its towns' choices the day's (E24 M8 T9, R4-3), whose windows its selection shows.
        if let Some(towns) = towns.filter(|_| turn.player == self.viewer) {
            self.chosen.towns = towns;
        }
        self.player = turn.player;
        let selected = turn.kingdom.selected;
        let mut kingdom = turn.kingdom;
        kingdom.status = self.kingdom.status.take();
        kingdom.realm = self.kingdom.realm.take();
        // What choosing a hero or town shows is the live part's viewer's (E24 M5 T5: another
        // human of a hot seat has its seat's selection's window, `Cover::selection`).
        let own = self.player == self.viewer;
        let seated = cover.and_then(|c| c.selection);
        // The window memory built for the same hero or town first: a map's start's choices
        // (`Live::at_start`) are the map's, not the game's.
        kingdom.selection = window
            .filter(|_| selected == before)
            .or(seated)
            .or_else(|| match selected {
                Selected::Hero(i) => self
                    .chosen_hero(i)
                    .filter(|_| own)
                    .map(|c| Status::Hero(c.status.clone())),
                Selected::Town(_) => choice
                    .town
                    .as_ref()
                    .map(|(_, c)| Status::Town(c.status.clone())),
                Selected::None | Selected::Ally(..) => None,
            });
        self.kingdom = kingdom;
        self.flush = true;
        if self.drawn.waiting {
            self.own_begins(t);
        }
        self.own_sound(t);
        self.drawn.computer = false;
        self.drawn.waiting = false;
        // The screen redrawn whole (its frame's picture in the colours shown: E24 M5 T5), the
        // date's window asked and built.
        self.framed = self.shown;
        self.asked = 1;
        self.end = t.saturating_add(self.rules.turn.asked);
        self.draw_lists();
        self.choose(t, true);
        self.draw_minimap();
        self.draw(t);
        // The turn's selection.
        match (choice.hero, choice.town) {
            (Some((i, index)), _) => {
                self.buttons.move_hero = false;
                self.hero = self.heroes.get(index).copied();
                self.index = Some(index);
                self.selected_id = self.record_index(index);
                self.walked = true;
                self.path = if before == Selected::Hero(i) {
                    path
                } else {
                    let arrows = self.chosen_hero(i).filter(|_| own).map(|c| c.path.clone());
                    self.hero
                        .zip(arrows)
                        .and_then(|(h, a)| remade(h.at, &a))
                        .unwrap_or_default()
                };
                self.lift(t, true);
                self.buttons.move_hero = self.green();
                self.make_path(t);
                self.draw(t);
                self.look_again();
            }
            (None, Some((i, chosen))) => self.choose_town(t, i, chosen),
            (None, None) => {
                (self.hero, self.index, self.selected_id) = (None, None, None);
                self.buttons.move_hero = false;
            }
        }
        self.buttons.next_hero = self.kingdom.next_hero();
        // The days left to take a town (E24 M4 T2a2, design §5.3: the player's +0x3D at 0 or more;
        // recorded over the day's whole redraw, `turn-no-town` at 1060), then the week's message.
        let mut boxes = Vec::new();
        if let Some(town) = &self.town
            && let Some(left) = usize::try_from(self.days - 1)
                .ok()
                .and_then(|d| town.left.get(d))
        {
            boxes.push((left.clone(), Told::DaysLeft));
        }
        // In play as the engine tells them (E24 M8 T8b).
        boxes.extend(days.map(|(_, left)| (left, Told::DaysLeft)));
        let date = self.kingdom.date;
        if turn::starts_week(date) {
            if let Some(sound) = &mut self.sound {
                sound.effect(t, turn::sound(&self.rules.turn, date));
            }
            if let Some(message) = message {
                boxes.push((message, Told::Week));
            }
        }
        let mut boxes = boxes.into_iter();
        if let Some((first, told)) = boxes.next() {
            self.open_box(first, told);
            self.waiting.extend(boxes);
        }
        // The game's first day's, where computers played before it (E24 L6).
        let first = first_day.filter(|before| before.opening);
        self.first_boxes(first.unwrap_or_default().events);
    }

    /// The boxes of the game's first day's `events` over a start redrawn (E24 M7 T6c3, design-m7
    /// §7.47: `game_main` 0x4EFE70, 0x4EFE7B after the first `newday.wav`, before the turn's clock):
    /// the first opened unless the start opened one, each other as the one before it closes.
    fn first_boxes(&mut self, events: Events) {
        let mut started =
            (events.into_iter()).map(|(message, resources)| (message, Told::Started(resources)));
        if self.boxed.is_none()
            && let Some((message, told)) = started.next()
        {
            self.open_box(message, told);
        }
        self.waiting.extend(started);
    }

    /// The map's heroes the facts give, each on its tile and facing (E24 M4 T1b2).
    fn place(&mut self, heroes: &[(usize, Hero)]) {
        for &(index, hero) in heroes {
            if let Some(h) = self.heroes.get_mut(index) {
                *h = hero;
            }
        }
    }

    /// What a turn's start changes at once ([`NextTurn::taken`], [`NextTurn::flags`],
    /// [`NextTurn::lost`]; E24 M4 T4c2, MCL-Q46 (c); E24 M4 T6, R1-5), also a computer's move's
    /// end's ([`End`]): the objects taken off, the flags raised, the heroes off the map (since E24
    /// M8 T5b3 those come into sight since the start by their types, `gone`) and (E24 M4 T6,
    /// R3-3) the boats told put on it; the next draw shows them.
    fn changed(
        &mut self,
        taken: &[usize],
        flags: &[(usize, u8)],
        (lost, gone): (&[usize], &[u8]),
        boats: &[LiveBoat],
    ) {
        self.take_off(taken);
        self.put_boats(boats);
        for &flag in flags {
            self.raise(Some(flag));
        }
        let gone: Vec<usize> = gone
            .iter()
            .filter_map(|&id| self.standing_hero(id))
            .collect();
        for &index in lost.iter().chain(&gone) {
            self.gone_hero(index);
        }
    }

    /// The map's hero `index`'s record index by the mouse-over's facts (E24 M4 T6, R1-4: by the map
    /// hero, not by a list's slot that a hero lost or hired moves).
    fn record_index(&self, index: usize) -> Option<u8> {
        self.hover
            .as_ref()
            .and_then(|h| h.facts().heroes.get(index))
            .map(|h| h.0)
    }

    /// The map's objects `taken` off the map at once as a turn starts ([`NextTurn::taken`]: E24
    /// M4 T4c2, MCL-Q46 (c)): the next draw shows them gone.
    fn take_off(&mut self, taken: &[usize]) {
        if !taken.is_empty() {
            let gone = Arc::make_mut(&mut self.drawn.gone);
            gone.extend(taken);
            gone.sort_unstable();
            gone.dedup();
            self.hover_off(taken);
        }
    }

    /// The objects `taken` off the map for the mouse-over too (E24 M5 T8, R2-2: their tiles as
    /// they lie without them, [`Hover::take`]).
    fn hover_off(&mut self, taken: &[usize]) {
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).take(taken);
        }
    }

    /// Whether the loop plays a computer's turn in sight from `next` (E24 M4 T1b2): the viewer's
    /// explored tiles known (the mouse-over's facts) and each walk's hero on the map (since E24
    /// M8 T5b3 or come into sight as it begins, [`Steps::came`]).
    fn computer_playable(&self, next: &NextTurn) -> bool {
        let on_map = |w: &Steps| w.came.is_some() || w.hero < self.heroes.len() || w.bare();
        self.hover.is_some() && next.walks.iter().all(on_map)
    }

    /// A computer player's turn's start (E24 M4 T1b2, design §5.1, §5.2): the map's heroes where
    /// the facts have them; the computer the current player; the busy cursor (`mouse_set_cursor`
    /// 0x4C74FE), a shown path cleared and move hero disabled (`path_cancel` 0x419300), the
    /// viewer's selection cleared at its turn's end (0x4175A0: the lists show none);
    /// `covered_view_redraw` 0x4CA5B0: four buttons disabled and the lists, the quest log, the
    /// resource bar and every item drawn for the viewer (its kingdom, not the computer's), the
    /// shield in the minimap's place (every minimap draw returning at once until the next human's
    /// start); under Blackout Computer the view drawn covered ([`Loop::black_out`], E24 M8 T10).
    /// Then `ai_player_turn` 0x525E80: kind 5 built (its value the facts')
    /// and its heroes' turns ([`Loop::ai_on`]).
    fn computer_start(
        &mut self,
        t: u32,
        next: NextTurn,
        status: TurnStatus,
        ended: Ended,
    ) -> Result<(), Unplayable> {
        // What a server's host grafted onto it later (E24 M8 T5b1).
        let grafts = self
            .grafts
            .0
            .get(&self.next_turn)
            .cloned()
            .unwrap_or_default();
        // The viewer waits through it (E24 M8 T11): its walks aside as they happen, shown again at
        // the viewer's own turn's start.
        let server = self.host.as_ref().is_some_and(|h| h.others);
        if server {
            self.misses(t, None);
        }
        self.others_begin();
        let waiting = self.at_once();
        self.next_turn += 1;
        let NextTurn {
            turn,
            heroes,
            walks,
            taken,
            flags,
            lost,
            gone,
            boats,
            told,
            open,
            ..
        } = next;
        self.place(&heroes);
        self.changed(&taken, &flags, (&lost, &gone), &boats);
        self.sight(&told);
        // The human's turn's end kept for its next start (E24 M5 T5: a hot seat's).
        self.ends.insert(self.player, ended.clone());
        self.player = turn.player;
        // (A turn a hot seat's view missed is taken without a sound: its walks show again next.)
        if server || !waiting {
            self.others_sound(t);
        }
        // A server's view takes the input on this turn (E24 M8 T5b2c1, design-m8 §8.24): the
        // adventure cursor stays (*provisional*: the network game's turn message 1016 was not read
        // for it).
        if !waiting {
            self.set_cursor(DEFAULT_CURSOR, self.rules.busy);
        }
        self.buttons.move_hero = false;
        self.kingdom.selected = Selected::None;
        self.drawn.computer = true;
        self.drawn.waiting = waiting;
        self.draw_lists();
        self.asked = 0;
        // One panel through the computers' turns (`status_window_other_turn` 0x415F20 builds none
        // while one shows, 0x415F3E): its next step gives it this one's crest. A server's game
        // builds it anew at each turn (its message 1016, 0x405F53).
        let status = match self.kingdom.status {
            Some(Status::Turn(shown)) if !waiting => TurnStatus {
                value: status.value,
                ..shown
            },
            _ => {
                self.other_stepped = t;
                TurnStatus {
                    crest: u32::from(turn.player),
                    sand: 0,
                    glass: 0,
                    ..status
                }
            }
        };
        self.ai_walked = false;
        self.show_status(Status::Turn(status));
        self.ai = Some(AiTurn {
            kingdom: turn.kingdom,
            status,
            slot: walks.first().map_or(0, |w| w.slot),
            walks: walks.into(),
            steps: VecDeque::new(),
            done: 0,
            ends: VecDeque::new(),
            judged: None,
            chosen: false,
            open,
            ended,
            defends: VecDeque::new(),
            leaving: VecDeque::new(),
            glass: VecDeque::new(),
            level: None,
            begun: 0,
            taken: 0,
            defended: 0,
            grafts: grafts.into(),
        });
        self.black_out(t);
        // The minimap drawn as the turn begins (`next_player_turn` 0x4C76EC; E24 M8 T10), a
        // computer's too: no shield, no cover (MCL-Q194 (b)). The mouse looked at again as the
        // turn's own (E24 M8 T5b2c1).
        if waiting {
            if server {
                self.turned = Some((t, false));
            }
            self.draw_minimap();
            self.look_again();
        }
        self.ai_on(t)?;
        Ok(())
    }

    /// Another player's turn's music from `t` (design §5.1; E24 M4 T4c: the tables' tracks in
    /// turn, *provisional*; since E24 M5 T4b in play the client's own pick), nothing else heard
    /// until the viewer's own start ([`Sound::others_turn`], design-m8 §8.53).
    fn others_sound(&mut self, t: u32) {
        let Some(sound) = &mut self.sound else {
            return;
        };
        let tracks = &self.rules.turn.computer;
        let k = match &mut self.picks {
            _ if tracks.is_empty() => 0,
            Some(picks) => picks.below(tracks.len()),
            None => self.next_turn % tracks.len(),
        };
        sound.others_turn(t, tracks.get(k).map(String::as_str));
    }

    /// The viewer's own turn's sounds from `t` (`player_turn_start` 0x4CC85D to 0x4CC88A; E24 M8,
    /// design-m8 §8.53): the map's heard again, the terrain's track asked and the ambient sounds
    /// restarted around the view's middle as it stands ([`Sound::own_turn`]); after another
    /// player's turn in a server's view its tone before them ([`Loop::own_begins`]).
    fn own_sound(&mut self, t: u32) {
        let (middle, standing) = (self.middle(), self.standing());
        if let Some(sound) = &mut self.sound {
            sound.own_turn(t, middle, standing);
        }
    }

    /// A computer player's turn from `t` (E24 M4 T1b2, design §5.2): its step's frames as their
    /// times come, each step's end (the points taken after the animation: the recording's, the
    /// standing group at a move's last step, the offset 0); a move's end's changes (E24 M4 T6,
    /// R1-3, R1-5: [`End`]); its next step, its next hero's turn, its end (none for a turn the
    /// record ends in, R1-1). Whether it ended; none without a computer's turn under way.
    fn ai_on(&mut self, t: u32) -> Result<Option<bool>, Unplayable> {
        loop {
            // What fades out of the map (E24 M8, design-m8 §8.69).
            if self.fades(t) {
                return Ok(Some(false));
            }
            let passes = self.passes();
            let ahead = self.next_known(t);
            // A word or a box the host told before what was grafted on next (E24 M8): it first.
            let next = self.ai.as_ref().and_then(|ai| ai.grafts.front());
            let host = next.is_some_and(|&(g, _)| self.host_first(t, g));
            let Some(ai) = &mut self.ai else {
                return Ok(None);
            };
            if let Some((direction, frame, until)) = self.ai_step {
                if t < until && !passes {
                    return Ok(Some(false));
                }
                // A move's last step (E24 M4 T6, R1-3: each command's move ends at its own).
                // Not in a walk shown again (E24 M8 T11): its steps' animations one after the other,
                // whichever commands took them, a streamed walk's one each (L7); nor in one aside (E24
                // M8, design-m8 §8.69).
                let told = self.missed.as_deref().is_some_and(missed::Missed::waits);
                let through = (self.drawn.replaying || told) && ahead == Some(aside::Known::Step);
                let end = ai.ends.front();
                let end = end.filter(|e| e.after == ai.done && !(through && e.quiet()));
                // Steps a server's host grafted on later (E24 M8 T5b1) are not known yet: the
                // hero stands at the last one known.
                let known = ahead == Some(aside::Known::Step);
                let last = !known && told || ai.steps.is_empty() || end.is_some() || ai.held(t);
                // A move that ends taking an object from beside: the object's node is the move's
                // last, not this step (E24 M4 T4c2: `game-ai` at 660, its draw at 1180).
                let beside = end.is_some_and(|e| !e.taken.is_empty());
                // One aside whose next step may be on its way.
                let open = told && ahead.is_none() && end.is_none_or(End::quiet);
                if let Some(&pixels) = self.computer_pixels.get(frame).filter(|_| !passes) {
                    self.ai_step = Some((
                        direction,
                        frame.saturating_add(1),
                        t.saturating_add(self.rules.walk.frame_ms),
                    ));
                    let [dx, dy] = direction.delta();
                    self.walk.offset[0] -= pixels * dx;
                    self.walk.offset[1] -= pixels * dy;
                    self.frame_drawn(t);
                    continue;
                }
                self.ai_step = None;
                self.ai_spend(t);
                if last && !(open && self.strides(t)) {
                    self.stand();
                    // One aside back on its tile between its moves (E24 M8, design-m8 §8.69).
                    if told {
                        self.lifted = false;
                        self.keep_hero();
                    }
                    if !beside {
                        self.last_drawn(t);
                    }
                }
                // The step's end's sounds (0x481216 to 0x48141B; E24 M4 T4c): a new terrain at the
                // view's middle asks for its music, its step sound played or queued.
                // None of a walk shown again (E24 M8 T11: a record's step is its animation alone) or
                // aside.
                let middle = self.middle();
                let walks = self.hero.filter(|_| !self.drawn.replaying && !told);
                if let (Some(sound), Some(hero)) = (&mut self.sound, walks) {
                    // Whether a computer's hero flies no view tells: the terrain's.
                    sound.fly(false);
                    sound.step_end(t, middle, hero.at, last, self.walk.frame);
                }
                self.walk.offset = [0, 0];
                // The step's visit of a boat (`visit_object`'s cases 8 and 3; E24 M4 T4c2): the
                // landing's dissolve holds the turn.
                match self.aboard.take() {
                    Some(Aboard::Board(boat)) => self.ai_board(boat),
                    Some(Aboard::Land) => {
                        self.ai_land(t);
                        return Ok(Some(false));
                    }
                    None => {}
                }
                continue;
            }
            // What a move's end takes off the map, one after another (E24 L6).
            if let Some(leaving) = ai.leaving.pop_front() {
                if self.ai_leaves(t, leaving) {
                    return Ok(Some(false));
                }
                continue;
            }
            // A server's turn grafted on (E24 M8 T5b1): what came at `g` not taken before `g`.
            if let Some(&(g, mark)) = ai.grafts.front()
                && ai.at() >= mark
            {
                if t < g || host {
                    self.stands_due(t);
                    self.ai_held(t);
                    return Ok(Some(false));
                }
                ai.grafts.pop_front();
                self.part_told(g);
                continue;
            }
            ai.fill();
            // A battle after the moves taken comes before what was told after it without a step (E24
            // M8 T9: what the battle changed, an end of its own).
            let after = |d: &Defend| d.moves.is_some_and(|n| ai.taken >= n);
            let fights = ai.defends.front().is_some_and(after);
            // A move's end (E24 M4 T6, R1-3, R1-5): its command's changes, its pickup last.
            if !fights && ai.ends.front().is_some_and(|e| e.after <= ai.done) {
                let end = ai.ends.pop_front().unwrap_or_default();
                ai.taken += 1;
                let seen = ai.judged.map(|_| end.seen);
                self.move_begins();
                // What the viewer waits through or is shown again: all of it at once, faded where it lies
                // (E24 M8, design-m8 §8.69).
                if self.missed.is_some() {
                    if self.ai_told(t, &end, seen) {
                        return Ok(Some(false));
                    }
                    continue;
                }
                let taken = (end.taken.iter()).map(|&taken| Leaving::Object(taken, seen));
                let mut leaving: VecDeque<_> = taken.collect();
                let (lost, gone) = (end.lost.clone(), end.gone.clone());
                leaving.push_front(Leaving::Rest(Box::new(end)));
                // A beaten hero first: those come into sight since the start by their types.
                let gone: Vec<usize> = (gone.iter())
                    .filter_map(|&id| self.standing_hero(id))
                    .collect();
                for index in lost.into_iter().chain(gone).rev() {
                    leaving.push_front(Leaving::Hero(index, seen));
                }
                self.ai = self.ai.take().map(|ai| AiTurn { leaving, ..ai });
                continue;
            }
            // The walk's battle against a hot seat's human at its end (E24 M5 T6c); since E24 M8
            // T6b1 a server's computer's against the waiting viewer, once its moves before it
            // ended (its hero may walk on after it, and attack again: E24 M8 T9, R6-2).
            let due = |d: &Defend| d.moves.map_or(ai.steps.is_empty(), |n| ai.taken >= n);
            if ai.defends.front().is_some_and(due)
                && let Some(defend) = ai.defends.pop_front()
            {
                ai.defended += 1;
                if self.shows_again() {
                    self.fought_again(t, &defend);
                    continue;
                }
                return self.defend_start(t, defend).map(|()| Some(false));
            }
            if let Some(step) = ai.steps.pop_front() {
                ai.done += 1;
                self.stray(step.out);
                if self.computer_step(t, (step.to, step.unseen), step.sea) {
                    return Ok(Some(false));
                }
                continue;
            }
            if let Some(walk) = ai.walks.pop_front() {
                if let Some(told) = self
                    .missed
                    .as_deref_mut()
                    .and_then(missed::Missed::told_mut)
                {
                    told.begins = true;
                }
                // What the turn told before its first hero's step in sight (E24 M8 T9): no hero
                // chosen, its ends' changes alone.
                // An attack on the waiting viewer with no walk of its hero's in sight (E24 M8 T8a) too.
                // A hero chosen without a step (E24 L6) is in no walk shown again: the original's
                // records choose one at its steps alone (`turn_record_step_again` 0x49A7C0). One taken at
                // once is chosen: its steps may be told later (R-l6-4).
                let still = walk.steps.is_empty() && walk.defends.is_empty();
                ai.glass = walk.glass.iter().copied().collect();
                if walk.bare() || (still && self.drawn.replaying) {
                    ai.steps.clear();
                    ai.ends = walk.ends.into();
                    (ai.begun, ai.done, ai.taken) = (ai.begun + 1, 0, 0);
                    ai.defends = walk.defends.into();
                    ai.defended = 0;
                    ai.judged = walk.seen;
                    continue;
                }
                let again = core::mem::replace(&mut ai.chosen, true);
                ai.slot = walk.slot;
                ai.defends = walk.defends.iter().cloned().collect();
                ai.steps = steps_from(&walk, 0).collect();
                ai.ends = walk.ends.iter().cloned().collect();
                (ai.begun, ai.done, ai.taken) = (ai.begun + 1, 0, 0);
                ai.defended = 0;
                ai.judged = walk.seen;
                ai.fill();
                let hero = match &walk.came {
                    Some(came) => self.came(came),
                    None => walk.hero,
                };
                self.ai_hero(t, hero, again, walk.seen);
                // One that stands still, shown as long as the original's machine thinks: its draw kept
                // for the window as a single step's (E24 L6, MCL-Q45 (a), *provisional*).
                let shown = !self.blackout && self.missed.is_none() && walk.seen == Some(true);
                if still && walk.ends.is_empty() && shown {
                    let state = self.state(t);
                    self.within.push(state);
                }
                continue;
            }
            // A turn the record ends in (E24 M4 T6, R1-1): the map left in its screen.
            if ai.open {
                self.stands_due(t);
                self.ai_held(t);
                return Ok(Some(false));
            }
            let ended = core::mem::take(&mut ai.ended);
            self.ai = None;
            self.ai_end(t, ended)?;
            return Ok(Some(true));
        }
    }

    /// The lifted hero put back on its tile as the view moves (`adventure_hero_stop` 0x417680 with
    /// 0, 0; its callers `view_scroll` 0x4196F2, `minimap_click` 0x40A112, the underground's
    /// command 0x409F84, `view_world_run` 0x5FC096, none with a test of the turn). Not another
    /// player's walker aside: it walks on where it is (E24 M8, design-m8 §8.69).
    fn put_back(&mut self) {
        self.lifted &= self.told().is_some();
    }

    /// A computer's hero's turn (`ai_hero_turn` 0x5261F0, design §5.2): kind 5's step; the
    /// selected one put back (`adventure_hero_stop`: shown on its tile; `again`, a hero of this
    /// turn before, its redraw's objects' step when due, 0x4177D3, *provisional*: E24 M4 T4c2,
    /// `game-ai`'s second hero chosen at 1180) and this one selected (`hero_select` with 1, 0, 1:
    /// lifted, standing; the view's corner its tile less the middle, never clamped, drawn and
    /// shown when the viewer sees its tile or a neighbour, never under Blackout Computer; no list,
    /// status window or minimap drawn). `seen`: the record's judgement of that tile (E24 M4 T6,
    /// R1-2, [`Steps::seen`]), else the viewer's explored tiles'. Since E24 M8 T11 a hero the viewer
    /// waits through is not shown chosen; one whose walk shows again is, the minimap drawn too
    /// (0x418046: no shield stands), unless its last walk left it chosen (`hero_walk_record`'s
    /// method 0x49A7C0: the current player's hero, +0x20C).
    fn ai_hero(&mut self, t: u32, index: usize, again: bool, seen: Option<bool>) {
        self.ai_status_step(t);
        self.keep_hero();
        self.hidden = false;
        if again {
            self.step_objects(t);
        }
        let replaying = self.drawn.replaying;
        if replaying && self.lifted && self.index == Some(index) {
            return;
        }
        self.index = Some(index);
        self.hero = self.heroes.get(index).copied();
        self.stand();
        // (Under Blackout Computer never, 0x417D80: a record's judgement too, E24 M8 T10.)
        let once = self.told().is_some();
        let seen = !self.blackout
            && !once
            && seen.unwrap_or_else(|| self.hero.is_some_and(|h| self.sees(h.at)));
        // (One the viewer waits through, or shown again out of its sight, stays on its tile.)
        self.lifted = seen || !(once || replaying);
        if seen {
            self.centre();
            if replaying {
                self.draw_minimap();
            }
            self.draw(t);
            // `hero_select`'s sounds (0x4180A0; E24 M4 T4c): the terrain's music when it differs.
            let middle = self.middle();
            if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
                sound.select(t, middle, hero.at, true);
            }
        }
    }

    /// A computer's hero's step onto `to` (`ai_hero_step` 0x42FC50, `hero_move_step` 0x4805E0;
    /// design §5.2; `unseen` a record's step whose start it does not give, E24 M4 T4c; `sea` what
    /// it does with a boat, E24 M4 T4c2, design §5.18): kind 5's step (*provisional*: at every
    /// step's start, its 50 ms deciding; which call steps it is not read); the steps the facts do
    /// not show before it (unseen: no time, nothing drawn) bring the hero to its start, their
    /// points the recording's. A step the viewer sees (`step_seen` 0x480000: its start or its end
    /// tile or a neighbour of either explored; never under Blackout Computer) hides the cursor
    /// until the turn's end (`mouse_hide`) and is a human's step (the view centred on the hero's
    /// new tile, never clamped: MCL-Q31's view under the fog as the original's), its frames at
    /// Computer Walk Speed; at speed 4 its one draw kept for the window ([`Loop::take_held`]); its
    /// boarding's start dissolves the hero off the land before them, the step's animation after
    /// it ([`Then::AiBoard`]), its landing's start puts the boat back first, as a human's
    /// ([`Loop::board_start`], [`Loop::land_start`]: the class switch is the same code). One it
    /// does not see moves the hero and takes no time, its boat's visit made at once
    /// ([`Loop::sea_unseen`]: `view_shown` 0, so nothing is drawn). Whether the step holds the
    /// turn (the boarding's dissolve).
    fn computer_step(&mut self, t: u32, (to, unseen): (Hero, bool), sea: Option<Sea>) -> bool {
        self.ai_status_step(t);
        let number = usize::try_from(to.facing.number()).unwrap_or(0);
        let back = Direction::ALL[number.saturating_add(4) % Direction::ALL.len()];
        let at = self.hero.map(|h| h.at);
        let from = self.next(to.at, back).or(at).unwrap_or(to.at);
        self.hero = self.hero.map(|h| Hero { at: from, ..h });
        self.ai_spend(t);
        // A record's step is one the viewer sees (E24 M4 T6, R1-2: the engine's `step_seen`).
        let judged = self.ai.as_ref().is_some_and(|ai| ai.judged.is_some());
        let seen = !unseen && !self.blackout && (judged || self.sees(from) || self.sees(to.at));
        // One the viewer waits through aside, where it lies in the view (E24 M8, design-m8 §8.69).
        let told = self.told().is_some();
        let aside = told && seen && self.step_shows(t, from, to.at);
        if !seen || told && !aside {
            if self.at_once() {
                self.lifted = false;
            }
            // One onto the map in sight faces as the hero did (E24 M4 T6, R1-8; since E24 L6 out of a
            // garrison alone).
            let facing = self.hero.map_or(to.facing, |h| h.facing);
            self.hero = Some(Hero {
                facing: if unseen { facing } else { to.facing },
                ..to
            });
            self.sea_unseen(to.at, sea);
            return false;
        }
        // The boat it comes into sight in, or none (E24 M8 T9, R3-6), before any of it is drawn.
        if matches!(sea, Some(Sea::Seen(_))) {
            self.sea_unseen(to.at, sea);
        }
        // (Another's walk aside is none of this view's own redraws.)
        self.ai_walked |= !aside;
        // Not on another player's turn that takes the input (E24 M8 T5b2c1, *provisional*:
        // `network_map_message` 0x482010 not read): the mouse stays the viewer's.
        if !self.drawn.waiting {
            self.cursor.shown = false;
        }
        self.computer_pixels = self.rules.computer_pixels(self.computer_speed);
        let single = self.computer_pixels.is_empty();
        if !self.lifted {
            // A step after the hero's boarding in its walk (the Admiral's Hat's points; not
            // recorded, *provisional*): `mobilize_hero` 0x480914 lifts it and shows the view,
            // without a human's path; the view centred on it (`hero_select` with 0, 0, 1), which
            // the waiting viewer moved since ([`Loop::put_back`]).
            self.lifted = true;
            self.hidden = false;
            self.stand();
            if !aside {
                self.centre();
            }
            if self.drawn.replaying {
                self.draw_minimap();
            }
            self.draw(t);
        }
        if aside {
            self.draw_told(t);
        }
        match sea {
            // A walk shown again or aside dissolves nothing (E24 M8 T11): the hero steps onto the
            // boat's tile, aboard at the step's end, or off it, the boat left.
            Some(Sea::Board(kind)) if aside || self.drawn.replaying => {
                self.aboard = self.boarded(to.at, kind).map(Aboard::Board);
            }
            Some(Sea::Land(boat)) if aside || self.drawn.replaying => {
                self.boats.empty.push(boat);
                self.sail(None);
            }
            Some(Sea::Board(kind)) => {
                if let Some(boat) = self.boarded(to.at, kind) {
                    self.board_start(t, to.facing, boat);
                    self.lose(t, Then::AiBoard(to, single));
                    return true;
                }
            }
            Some(Sea::Land(boat)) => self.land_start(t, to.facing, boat),
            Some(Sea::Unfaced(_)) => self.refuse(to.at, Unplayable::Landing),
            Some(Sea::Seen(_)) | None => {}
        }
        self.ai_animate(t, to, single);
        false
    }

    /// A computer's step's animation onto `to` ([`Loop::animate`]; `single` at speed 4: its one
    /// draw kept for the window), its frames from `t` ([`Loop::ai_on`]).
    fn ai_animate(&mut self, t: u32, to: Hero, single: bool) {
        self.animate(t, to.facing, to.at, single);
        // One of a walk shown again or aside stands its time on the map's clock (E24 M8 T11).
        let until = self.single_until(t).filter(|_| single);
        if single && until.is_none() {
            let state = self.state(t);
            self.within.push(state);
        }
        self.ai_step = Some((to.facing, 0, until.unwrap_or(t)));
    }

    /// A computer's hero's boat boarded at its step's end (`visit_object`'s case 8,
    /// `hero_boards_boat` 0x4A1010; E24 M4 T4c2, design §5.18): the boat taken off its tile, the
    /// hero in it with its type and its owner's colour; its points 0 (the record holds none:
    /// MCL-Q43) and the hero list's slot −1 (the viewer's, nothing selected in a computer's turn:
    /// nothing drawn). For a player not human here (0x4A10C7) the boat's picture is not lifted nor
    /// the view drawn: the hero stays off its tile and not lifted, so that nothing draws it until
    /// it is put back ([`Loop::ai_hero`], [`Loop::ai_end`]: `adventure_hero_stop`), the screen
    /// the animation's last frame (the boat on its tile, no hero; `game-ai-boat` at 1430).
    fn ai_board(&mut self, boat: LiveBoat) {
        self.boats.empty.retain(|b| b.at != boat.at);
        self.sail(Some(Boat {
            kind: boat.kind,
            colour: self.player,
        }));
    }

    /// A computer's hero's land stepped onto from its boat at its step's end (`visit_object`'s case
    /// 3, `hero_lands_from_boat` 0x49E670, no test of the player there; E24 M4 T4c2, design
    /// §5.18): out of its boat, standing, lifted, then [`Loop::lose`]: the hero dissolved in on
    /// the land (`killfade.82M`), its turn going on at its end ([`Then::AiLanded`]); the points and
    /// the slot as [`Loop::ai_board`]'s.
    fn ai_land(&mut self, t: u32) {
        self.sail(None);
        self.stand();
        self.lifted = true;
        self.hidden = false;
        self.lose(t, Then::AiLanded);
    }

    /// A computer's move's last step's end (`hero_move_step` with `ai_hero_step`'s fifth argument
    /// 1, 0x42FDF6, and the view shown: 0x481237 to 0x481264; E24 M4 T4c2): the view drawn and the
    /// objects' step when due (`game-ai-boat`'s landing at 2260). A walk that ends taking an object
    /// from beside has the object's node last, which takes no step: none (`game-ai` at 660).
    fn last_drawn(&mut self, t: u32) {
        self.draw(t);
        self.step_objects(t);
    }

    /// A computer's step's boat visit out of the viewer's sight (E24 M4 T4c2): its boarding or
    /// landing made at once, nothing drawn (`hero_move_step` sets `view_shown` to whether the
    /// viewer sees the step, 0x48071F, and the dissolves and draws test it).
    fn sea_unseen(&mut self, at: Pos, sea: Option<Sea>) {
        match sea {
            Some(Sea::Board(kind)) => {
                if let Some(boat) = self.boarded(at, kind) {
                    self.ai_board(boat);
                }
            }
            Some(Sea::Land(boat)) => {
                self.boats.empty.push(boat);
                self.sail(None);
            }
            Some(Sea::Unfaced(_)) => self.refuse(at, Unplayable::Landing),
            // The boat it comes into sight in (E24 M8 T9, R3-6).
            Some(Sea::Seen(boat)) => {
                let colour = self.player;
                self.sail(boat.map(|kind| Boat { kind, colour }));
            }
            None => {}
        }
    }

    /// The next of what a computer's move's end does on the map (E24 L6, [`Leaving`]) at `t`; whether
    /// a dissolve holds the turn.
    fn ai_leaves(&mut self, t: u32, leaving: Leaving) -> bool {
        match leaving {
            Leaving::Hero(index, seen) => self.ai_lost(t, index, seen),
            Leaving::Object(taken, seen) => self.ai_take(t, taken, seen),
            Leaving::Rest(end) => {
                self.changed(&end.removed, &end.flags, (&[], &[]), &end.boats);
                self.ai_sight(t, &end);
                false
            }
        }
    }

    /// What else the move's end `end` told (E24 M8 T9) at `t`: the view drawn where it shows any of
    /// it, a reveal the minimap too (`network_message` 0x4060B2, 0x4061C6; E24 M8 T10); with the rest
    /// where the viewer waits through it.
    fn ai_sight(&mut self, t: u32, end: &End) {
        if self.sight(&end.told) && !self.at_once() {
            self.draw(t);
            if !end.told.explored.is_empty() || !end.told.hidden.is_empty() {
                self.draw_minimap();
            }
        }
    }

    /// What the move's end `end` does on the map at `t` where the viewer waits through the turn or is
    /// shown it again (E24 M8, design-m8 §8.69): all of it at once, a beaten hero and what is taken
    /// fading out where they lie ([`Loop::beaten`], [`Loop::fade`]); one shown again dissolves nothing
    /// (E24 M8 T11: the removal's record's method 0x49B280). `seen` as [`Loop::ai_take`]'s. Whether a
    /// fade of what it takes holds the turn.
    fn ai_told(&mut self, t: u32, end: &End, seen: Option<bool>) -> bool {
        self.at_once();
        let left = self.left.len();
        self.changed(&end.removed, &end.flags, (&end.lost, &end.gone), &end.boats);
        let lost = self.left.get(left..).unwrap_or_default().to_vec();
        self.ai_sight(t, end);
        self.beaten(t, &lost);
        let Some(&(anchor, ..)) = end.taken.first() else {
            return false;
        };
        let at = self.hero.map(|h| h.at);
        let towards = at.and_then(|h| Direction::between(h, anchor));
        (towards.into_iter()).for_each(|direction| self.turn_to(direction));
        self.stand();
        let objects: Vec<usize> = end.taken.iter().map(|&(_, o, _)| o).collect();
        self.take_off(&objects);
        let seen = !self.blackout && seen.unwrap_or_else(|| at.is_some_and(|a| self.sees(a)));
        if let Some(at) = at.filter(|&at| seen && self.fades_at(at)) {
            self.fade(t, at, objects, Vec::new());
            return true;
        }
        if self.drawn.replaying {
            self.draw(t);
        }
        false
    }

    /// The hero `index` off the map in a computer's turn, the walking one or the one it beat (E24 L6,
    /// `MCL-STUB-88` lifted: `battle_aftermath` 0x4AC930 with 0, from `sim_apply_losses` 0x4248C5):
    /// where the viewer sees the battle (`seen`, as [`Loop::ai_take`]'s) the view drawn with it,
    /// `killfade.82M` and the view's middle dissolved into the view without it, else gone at once.
    /// Whether a dissolve holds the turn.
    fn ai_lost(&mut self, t: u32, index: usize, seen: Option<bool>) -> bool {
        let at = self.heroes.get(index).map(|h| h.at);
        let seen = seen.unwrap_or_else(|| at.is_some_and(|at| self.sees(at)));
        // (Not under Blackout Computer.)
        let shows = seen && !self.blackout && !self.left.contains(&index);
        if Some(index) == self.index {
            self.lifted = false;
            self.keep_hero();
            self.hero = None;
            self.index = None;
            self.selected_id = None;
        }
        if shows {
            self.step_objects(t);
            self.draw(t);
        }
        self.gone_hero(index);
        if shows {
            self.lose(t, Then::Ai);
        }
        shows
    }

    /// The object `taken` (its anchor, its index, its dissolve's sound) a computer's hero takes at its
    /// move's end (E24 M4 T4c, design §5.16: `visit_resource_pile` 0x4A4BE0 as the viewer's own,
    /// §5.3; since E24 L6 a monster beaten too, `monster_fight` 0x4A6D2B): the hero turned to it,
    /// standing; where the viewer sees the hero's tile (`seen`: the record's judgement, E24 M4 T6,
    /// R1-2; else the explored tiles') its removal dissolved with its sound ([`Loop::take`]: the
    /// computer's turn going on at its end), else taken off at once. Whether a dissolve holds the
    /// turn.
    fn ai_take(
        &mut self,
        t: u32,
        (anchor, object, fade): (Pos, usize, Fade),
        seen: Option<bool>,
    ) -> bool {
        // Kind 5's step at the visit (*provisional*: recorded, `game-ai` at 660; its caller not
        // read).
        self.ai_status_step(t);
        let at = self.hero.map(|h| h.at);
        if let Some(direction) = at.and_then(|h| Direction::between(h, anchor)) {
            self.turn_to(direction);
        }
        self.stand();
        let seen = seen.unwrap_or_else(|| at.is_some_and(|a| self.sees(a)));
        if !seen || self.blackout {
            self.take_off(&[object]);
            return false;
        }
        self.take_then(t, object, Gain::default(), fade, Then::Ai);
        true
    }

    /// The turn waits at `t` for what its host tells next (E24 L6, design-last §9.60): on this
    /// machine the computer thinks meanwhile, its planning stepping kind 5 (0x42E301, 0x42EAB6,
    /// 0x42EF6F, 0x42F649, 0x42F86D); what it told so far drawn.
    fn ai_held(&mut self, t: u32) {
        if self.host.is_some() {
            self.ai_status_step(t);
        }
        self.draw_told(t);
    }

    /// A computer player's turn's end (`ai_player_turn`'s, design §5.2): the last hero put back on
    /// its tile (`adventure_hero_stop` with 0, 1), the cursor shown again (`mouse_show` 0x50D5B0)
    /// as the adventure cursor's arrow (*provisional*: where its type is set back is not read),
    /// the objects stepped once (E24 M4 T4c2: the turn's end's redraw); then the next turn:
    /// another computer's, or the next day (refused in a recording when the facts give none or
    /// its selection is not known).
    fn ai_end(&mut self, t: u32, ended: Ended) -> Result<(), Unplayable> {
        self.lifted = false;
        self.keep_hero();
        self.hidden = false;
        // One of the others' turns shown again (E24 M8 T11): the next of them, or the viewer's own.
        if self.again_on(t, false)? {
            return Ok(());
        }
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        self.cursor.shown = true;
        // The turn's end's redraw (`adventure_hero_stop`'s, 0x4177D3), the objects stepped when
        // due, then the deadline at least a step on from the clock (*provisional*: recorded, not
        // read; E24 M4 T4c2, after the move's last step's own step in [`Loop::ai_on`]: `ai-walk`'s
        // two at 1660, the next at 1840; `game-ai-boat`'s two at 1480, the next at 1660, and its
        // one at 2780 after the landing's dissolve, the next at 2960, not at the late deadline).
        // Not after a computer's attack on a hot seat's human (E24 M5 T6c, design §5.34: its
        // `view_shown` put back as the walk out of sight left it, 0x4AE89D; recorded,
        // `seat-defend-town`'s turn's end at the fade in's end, `seat-defend-hero`'s after the
        // dissolve, both with no step). Nor after one with no step the viewer saw (E24 L6's review,
        // R-l6-8; recorded, `game-ai-boat`'s day 3, a pile taken from beside: none at 4980, the next
        // at 5160, a deadline passed moved on as at the viewer's own turn's end; what clears it in
        // the original was not read, but out of sight `view_shown` 0x417776).
        let attacked = core::mem::take(&mut self.attacked);
        if self.ai_walked && !attacked {
            self.step_objects(t);
        }
        if self.ai_walked || attacked || self.frame_at <= t {
            let next = t.saturating_add(self.rules.frame_ms.max(1));
            self.frame_at = self.frame_at.max(next);
        }
        let refused = Unplayable::Command(panels::id::END_TURN);
        let Some(next) = self.turns.get(self.next_turn) else {
            return self.unbuilt(refused);
        };
        if let Status::Turn(status) = next.turn.status {
            let next = next.clone();
            if !self.computer_playable(&next) {
                return self.unbuilt(refused);
            }
            return self.computer_start(t, next, status, ended);
        }
        // The walks the viewer waited through first (E24 M8 T11).
        match self.others_over(t, ended) {
            Some(ended) => self.own_next(t, ended),
            None => self.again_on(t, false).map(|_| ()),
        }
    }

    /// The next human's turn from `t` after another player's, `ended` what the viewer's own last
    /// turn's end left ([`Loop::ai_end`]).
    fn own_next(&mut self, t: u32, ended: Ended) -> Result<(), Unplayable> {
        let refused = Unplayable::Command(panels::id::END_TURN);
        let next = self.turns.get(self.next_turn).cloned();
        let choice = |mut next: NextTurn| Some((self.day_choice(&mut next)?, next));
        let Some((choice, next)) = next.and_then(choice) else {
            return self.unbuilt(refused);
        };
        self.next_turn += 1;
        // A hot seat's human after the computer's turn (E24 M5 T5): its cover first.
        if self.covers(&next) {
            self.hand_over(t, next, choice);
            return Ok(());
        }
        // Else timed from its start, as after the viewer's own turn (E24 M5 T8, F4, R4-2:
        // `turn_timer_start` 0x4C78F0 at every human's start; play's one human between the
        // computers' turns had no timer from its second day); a hot seat's viewer after the
        // turns its replay's cover played (MCL-Q97 (b)) as after its cover.
        if let Some(seat) = &self.seat {
            self.timer = seat.timed;
        }
        self.timer_start(t);
        // Boxes before its redraw (E24 M7 T6c4, design-m7 §7.49: play's start after a computer's
        // turn in sight, or a hot seat's viewer's after the turns its replay's cover played).
        if next.before.as_ref().is_some_and(Before::redraws) {
            self.before_open(t, next, choice, ended);
            return Ok(());
        }
        self.day_start(t, next, choice, ended);
        Ok(())
    }

    /// The selected hero kept among the map's heroes on its tile and facing (E24 M4 T1b2: a
    /// computer's, put back).
    fn keep_hero(&mut self) {
        if let (Some(index), Some(hero)) = (self.index, self.hero)
            && let Some(h) = self.heroes.get_mut(index)
        {
            *h = hero;
        }
    }

    /// The computer's walking hero's points memory holds at `t` as [`Start::points`] gives them
    /// (the recording's `points` lines follow the current player's selected hero).
    fn ai_spend(&mut self, t: u32) {
        let given = self.points.iter().take_while(|(at, _)| *at <= t).last();
        if let (Some(&(_, points)), Some(ai)) = (given, &mut self.ai)
            && let Some(hero) = ai.kingdom.heroes.get_mut(ai.slot)
        {
            hero.points = points;
        }
    }

    /// Kind 5's step (`status_other_turn_step` 0x4536F0, design §5.2): once its step's time has
    /// passed since the last, the glass and the sand stepped by the computer's heroes' points
    /// left ([`OtherArt::stepped`]; since E24 L6 by the level its host told, [`Steps::glass`]), drawn
    /// and shown at once. Not where the computer is played elsewhere (a server's game: its planning
    /// alone steps it, design-last §9.60), nor in walks shown again (`turn_records_replay`).
    fn ai_status_step(&mut self, t: u32) {
        if self.missed.is_some() || self.drawn.replaying {
            return;
        }
        let other = self.rules.other;
        // On this machine none used until the host tells of some (R-l6-3).
        let here = self.host.as_ref().is_some_and(|host| !host.others);
        let stepped = match &mut self.ai {
            Some(ai) if t.saturating_sub(self.other_stepped) >= other.step => {
                self.other_stepped = t;
                let left = ai
                    .kingdom
                    .heroes
                    .iter()
                    .fold(0_i32, |sum, h| sum.saturating_add(h.points));
                // The next computer's panel is the one before's, its crest and an empty glass at the
                // step, the sand going on (0x453747 on).
                let crest = u32::from(self.player);
                if ai.status.crest != crest {
                    ai.status = TurnStatus {
                        crest,
                        glass: 0,
                        ..ai.status
                    };
                }
                let (value, left) = match ai.level.or(here.then_some(0)) {
                    Some(level) => {
                        let full = i32::try_from(other.glass.saturating_sub(1)).unwrap_or(0);
                        (full, full.saturating_sub(i32::from(level)))
                    }
                    None => (ai.status.value, left),
                };
                ai.status = other.stepped(TurnStatus { value, ..ai.status }, left);
                Some(ai.status)
            }
            _ => None,
        };
        if let Some(status) = stepped {
            self.show_status(Status::Turn(status));
        }
    }

    /// A status window shown at once, memory's and the screen's.
    fn show_status(&mut self, status: Status) {
        self.kingdom.status = Some(status.clone());
        Arc::make_mut(&mut self.drawn.kingdom).status = Some(status);
    }

    /// Whether the viewer sees `at`: the tile or one of its neighbours inside the map explored
    /// (`tile_or_neighbour_seen` 0x41A750); nothing without the mouse-over's facts.
    fn sees(&self, at: Pos) -> bool {
        let [x, y, z] = [i32::from(at.x), i32::from(at.y), i32::from(at.z)];
        self.hover.as_ref().is_some_and(|hover| {
            (-1..=1).any(|dy| (-1..=1).any(|dx| hover.explored([x + dx, y + dy, z])))
        })
    }

    /// The map hero (its index among [`Start::heroes`]) of the kingdom's hero `i`: the one of its
    /// record index by the mouse-over's facts (memory's), else its choice's (a recording's
    /// `[chosen]`, or a map's start's).
    fn map_hero(&self, i: usize) -> Option<usize> {
        let by_facts = self.hover.as_ref().and_then(|hover| {
            let facts = hover.facts();
            let id = facts.hero_list.get(i)?.0;
            // One standing on the map first (E24 M7 T3b2a: a hero out of a garrison again stands
            // after the map's heroes), else the first of its record (a record's list, which the
            // facts keep as it was after a hero lost).
            self.standing_hero(id).or_else(|| {
                facts
                    .heroes
                    .iter()
                    .position(|h| h.0 == id)
                    .filter(|&index| index < self.heroes.len())
            })
        });
        by_facts.or_else(|| self.chosen_hero(i).map(|c| c.hero))
    }

    /// The map hero of record index `id` that went into a garrison last (E24 M7 T8b,
    /// [`Loop::town_after`]), by its index among the map's heroes; none for one this view never
    /// drew go in, or without the mouse-over's facts.
    fn left_hero(&self, id: u8) -> Option<usize> {
        let facts = &self.hover.as_ref()?.facts().heroes;
        self.left
            .iter()
            .rev()
            .find(|&&i| facts.get(i).is_some_and(|h| h.0 == id))
            .copied()
    }

    /// The map hero (its index among the map's heroes) of record index `id` standing on the map by
    /// the mouse-over's facts: not one gone off it (E24 M7 T3b2a: a hero out of a garrison again
    /// stands after the map's heroes, its old place left); none without the facts.
    fn standing_hero(&self, id: u8) -> Option<usize> {
        let facts = &self.hover.as_ref()?.facts().heroes;
        (0..self.heroes.len())
            .find(|i| !self.left.contains(i) && facts.get(*i).is_some_and(|h| h.0 == id))
    }

    /// A town screen's moves told at its close (E24 M7 T3b2a, design-m7 §7.23, *provisional*: read,
    /// not recorded; [`TownAfter`]). The heroes gone into a garrison taken off the map and the
    /// mouse-over (`hero_hide` 0x4D76E0), the selection cleared when it was one of them
    /// (`town_visitor_to_garrison` 0x4B9FC0: the player's +0x4 −1, the manager's +0x1EC and
    /// +0x20C 0, the hero no longer lifted); the heroes come out of one added after the map's heroes
    /// as a reveal's ([`Loop::see`]: `hero_place` 0x4D7900 shows them on the entrance), facing
    /// right as the view tells (since E24 M7 T8b: `hero_place` writes +0x47 = 2 unconditionally at
    /// 0x4D79A1, whatever the hero faced when it went in). The lists
    /// as the engine's view has them after (`hero_place` appends; a hero gone closes the list up):
    /// each slot's choice by its map hero with its status window, the path a choice of the same
    /// map hero kept (none for one come out), since E24 M7 T3b2b a row of the same map hero still
    /// asleep (the hero's +0x11C, which the engine does not keep), since E24 M7 T8b a hero come
    /// out asleep when it went in asleep (no garrison move writes +0x11C:
    /// `town_visitor_to_garrison` 0x4B9FC0, `town_garrison_to_visitor` 0x5BE390,
    /// `town_swap_heroes` 0x5BE450, `hero_place`), the selected hero's slot where the list moved
    /// it, the
    /// hero list's first slot kept (`hero_list_update` with −1); the towns' status windows; since
    /// E24 M7 T4d2 (design-m7 §7.30) the town list's rows (a build's day's mark, a Fort's
    /// portrait), the towns' new pictures (a first fort level's or the Capitol's,
    /// `object_template_redraw` 0x4C9990 at the build) drawn from the view's next draw and the
    /// resources (a build's cost: the resource bar). Then
    /// the close's whole update (`manager_run` 0x4B0C70's `adventure_full_update` 0x417420 with 1,
    /// 0): the status window built again, forced (`status_window_choose` with 1, 0, 0: the selected
    /// hero's, else the selected town's, else the date's at its first frame with its sound), the
    /// kind asked back to 0 after it (`status_window_set_kind` 0, −1) and the minimap; the caller
    /// draws the lists and the view.
    fn town_after(&mut self, t: u32, after: &TownAfter) {
        let gone: Vec<usize> = after
            .gone
            .iter()
            .filter_map(|&id| self.standing_hero(id))
            .collect();
        let asleep = self.asleep_heroes();
        for &index in &gone {
            if asleep.contains(&index) {
                self.slept.push(index);
            }
            self.leave(index);
        }
        for &(id, at) in &after.moved {
            self.sent(id, at, after.unshown);
        }
        self.explore(&after.revealed);
        let mut came_asleep = Vec::new();
        for seen in &after.came {
            let went = self.left_hero(seen.id);
            let index = self.see(seen);
            if went.is_some_and(|went| self.slept.contains(&went)) {
                came_asleep.push(index);
            }
        }
        if !after.pictures.is_empty() {
            Arc::make_mut(&mut self.drawn.pictures).extend(after.pictures.iter().cloned());
        }
        if let Some(resources) = after.resources {
            self.kingdom.resources = resources;
            Arc::make_mut(&mut self.drawn.kingdom).resources = resources;
        }
        // The boats the screen built (E24 M7 T6e1: the town's Shipyard's), shown from the next draw.
        self.put_boats(&after.boats);
        self.relist(after, &came_asleep);
        self.choose(t, true);
        self.asked = 0;
        self.draw_minimap();
    }

    /// The map hero of record index `id` on the tile `at` now, facing as it did (E24 M7 T6e4,
    /// design-m7 §7.81: a town's Castle Gate, `hero_relocate` 0x41D930); its path from the old tile
    /// gone, shown or kept (its destination stays, `goals`), but where the gate alone selects its
    /// hero (`unshown`): the arrows shown then stay ([`Loop::choose_unshown`]). Nothing for a hero
    /// not on the map.
    fn sent(&mut self, id: u8, at: Pos, unshown: bool) {
        let Some(index) = self.standing_hero(id) else {
            return;
        };
        (self.heroes.get_mut(index).into_iter()).for_each(|hero| hero.at = at);
        (self.chosen.heroes.iter_mut().flatten())
            .filter(|c| c.hero == index)
            .for_each(|c| c.path.clear());
        if self.index == Some(index) {
            self.hero = self.hero.map(|h| Hero { at, ..h });
            if !unshown {
                self.path.clear();
                self.buttons.move_hero = false;
            }
        }
    }

    /// The kingdom's hero `i` chosen as a Castle Gate selected it alone (E24 M7 T9, design-m7
    /// §7.98, [`TownAfter::unshown`]): [`Loop::choose_hero`] with no terrain's music asked, the
    /// ambient sounds as at every `hero_select` (0x4180FF); a path shown and Move Hero as they were
    /// (E24 L11, `MCL-STUB-212` lifted: with its last flag clear `hero_select` neither clears the
    /// path's flag, 0x417B5B, nor makes the path, 0x417F64), so the arrows laid from the old
    /// entrance stay until the next choice ([`Loop::strayed`]); the hero left standing on its
    /// entrance (`hero_relocate`'s `adventure_hero_stop`).
    fn choose_unshown(&mut self, t: u32, i: usize, chosen: ChosenHero) {
        let sound = self.sound.take();
        let (path, moves) = (core::mem::take(&mut self.path), self.buttons.move_hero);
        self.take_hero(t, i, chosen);
        (self.path, self.buttons.move_hero) = (path, moves);
        self.unshown();
        self.put_back();
        self.draw(t);
        self.look_again();
        self.sound = sound;
        let middle = self.middle();
        if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
            sound.select(t, middle, hero.at, false);
        }
    }

    /// Whether the path shown leads from another tile than the hero's: its arrows as they were laid
    /// before a Castle Gate sent it ([`Loop::choose_unshown`]). A walk makes the path again from
    /// where the hero stands (`hero_move_loop` 0x407D4E, 0x407DA9).
    pub(super) fn strayed(&self) -> bool {
        let first = self.path.first().map(|&(way, arrow)| (way, arrow.at));
        self.hero
            .zip(first)
            .is_some_and(|(hero, (way, at))| self.next(hero.at, way) != Some(at))
    }

    /// The map heroes (their indexes among the map's heroes) whose kingdom row is asleep.
    fn asleep_heroes(&self) -> Vec<usize> {
        self.chosen
            .heroes
            .iter()
            .zip(&self.kingdom.heroes)
            .filter(|(_, row)| row.asleep)
            .filter_map(|(c, _)| c.as_ref().map(|c| c.hero))
            .collect()
    }

    /// The map hero `index` off the map, the mouse-over and the selection (a town screen's
    /// `hero_hide` 0x4D76E0, a dismissal's `hero_leave_game` 0x4D9EC0): listed as left, the
    /// selection cleared when it was the one (the player's +0x4 −1, the manager's +0x1EC and +0x20C
    /// 0, the hero no longer lifted).
    fn leave(&mut self, index: usize) {
        self.left.push(index);
        if self.index == Some(index) {
            // Where it last stood and faced kept with the map's heroes, as a choice's change
            // keeps it ([`Loop::keep_hero`]): the host's [`Loop::heroes`] and the mouse-over's
            // places read them.
            for (h, hero) in self.heroes.get_mut(index).into_iter().zip(self.hero) {
                *h = hero;
            }
            self.hero = None;
            self.index = None;
            self.selected_id = None;
            self.lifted = false;
            self.path.clear();
            self.kingdom.selected = Selected::None;
            // Sleep and cast a spell stay drawn enabled with none selected, as after a hero
            // that left the game ([`Buttons::left`]): nothing redraws them here, and an
            // entry's visit end draws them by the hero taken before the visit
            // (`visit_and_update` 0x4AAB35, 0x4AAB3E), owned still.
            self.buttons.left = !self.buttons.off;
        }
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).leave(index);
        }
    }

    /// The kingdom's lists as `after` has them (a screen's moves: [`Loop::town_after`]): each
    /// hero slot's choice by its map hero with its status window, the path of the same map hero
    /// kept, a row of the same map hero still asleep (and of the map heroes `slept`: come out of a
    /// garrison asleep), the selected hero's slot where the list moved it (none when it left), the
    /// mouse-over's list; the towns' status windows; the selection's window.
    fn relist(&mut self, after: &TownAfter, slept: &[usize]) {
        let indexes: Vec<(u8, Option<usize>)> = after
            .heroes
            .iter()
            .map(|&(id, ..)| (id, self.standing_hero(id)))
            .collect();
        let before = core::mem::take(&mut self.chosen.heroes);
        self.chosen.heroes = after
            .heroes
            .iter()
            .zip(&indexes)
            .map(|((_, _, status), &(_, index))| {
                let hero = index?;
                let path = before
                    .iter()
                    .flatten()
                    .find(|c| c.hero == hero)
                    .map(|c| c.path.clone())
                    .unwrap_or_default();
                Some(ChosenHero {
                    hero,
                    status: status.clone(),
                    path,
                })
            })
            .collect();
        let rows = core::mem::take(&mut self.kingdom.heroes);
        let asleep = |hero: usize| {
            slept.contains(&hero)
                || before
                    .iter()
                    .zip(&rows)
                    .any(|(c, row)| row.asleep && c.as_ref().is_some_and(|c| c.hero == hero))
        };
        self.kingdom.heroes = after
            .heroes
            .iter()
            .zip(&indexes)
            .map(|(&(_, row, _), &(_, index))| KingdomHero {
                asleep: index.is_some_and(&asleep),
                ..row
            })
            .collect();
        if let Selected::Hero(_) = self.kingdom.selected {
            self.kingdom.selected = self
                .index
                .and_then(|index| indexes.iter().position(|&(_, i)| i == Some(index)))
                .map_or(Selected::None, Selected::Hero);
        }
        // The mouse-over's list's hints (none without its facts).
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).relist(&indexes);
        }
        self.towns_after(&after.towns);
        self.kingdom.selection = match self.kingdom.selected {
            Selected::Hero(i) => self.chosen_hero(i).map(|c| Status::Hero(c.status.clone())),
            Selected::Town(i) => self
                .chosen
                .towns
                .get(i)
                .cloned()
                .flatten()
                .map(|c| Status::Town(c.status)),
            // An ally's as it was: the viewer's screens change nothing of it.
            Selected::Ally(..) => self.kingdom.selection.take(),
            Selected::None => None,
        };
    }

    /// A message box opened (`message_box` 0x4F6570; E17 design §7.19): the mouse shown whatever
    /// hid it, its hides' count forgotten (`mouse_show` with 1 at 0x4F749D), the default cursor's
    /// frame 0 at it (`mouse_set_cursor(0, 0)` at 0x4F74AC), the box drawn and shown over the map,
    /// the input queue emptied as it opens; `question` End Turn's (its OK ends the turn), else the
    /// week's (the date's window stepping behind it).
    fn open_box(&mut self, message: Arc<MessageBox>, told: Told) {
        if let Told::Started(resources) | Told::Before(resources) = told {
            for (have, add) in self.kingdom.resources.iter_mut().zip(resources) {
                *have = have.saturating_add(add);
            }
            Arc::make_mut(&mut self.drawn.kingdom).resources = self.kingdom.resources;
        }
        let cursor = [self.cursor.kind, self.cursor.frame];
        self.set_cursor(DEFAULT_CURSOR, 0);
        self.cursor.shown = true;
        let deadline = self.deadline(&told);
        let learns = self.learns(&message, &told);
        self.boxed = Some(Boxed {
            told,
            open: Open::new((*message).clone()),
            cursor,
            deadline,
            learns,
        });
        self.drawn.message = Some(message);
        self.flush = true;
    }

    /// The cursor set (`mouse_set_cursor`): its type and frame, drawn at the mouse now.
    fn set_cursor(&mut self, kind: u32, frame: u32) {
        self.cursor.kind = kind;
        self.cursor.frame = frame;
        self.cursor.at = self.rules.drawn_at(self.pointer);
    }

    /// The adventure cursor's frame set by the mouse over the map or the panels
    /// (`mouse_set_cursor(frame, 1)`, 0x40E360's: a box's or the book's cursor given back before it,
    /// MCL-Q217, goes; recorded: `cast-visions-sound` at 1781), drawn where the poll moves it.
    const fn map_cursor(&mut self, frame: u32) {
        [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, frame];
    }

    /// A message box's loop's turn (0x602520 with `message_box_proc` 0x4F08D0): the week's box
    /// calls `status_panel_update` with 1, the adventure dialog's +0x6C set (0x4CCAE5), so the
    /// date's window steps behind it (§4.9); none while the mouse holds one of its buttons (the
    /// button's own loop), none behind End Turn's question.
    fn box_step(&mut self, t: u32) {
        let steps = self
            .boxed
            .as_ref()
            .is_some_and(|b| b.told == Told::Week && !b.open.holds_mouse());
        if let (true, Some(Status::Date(date))) = (steps, self.kingdom.status.clone())
            && let Some(status) = self.date_window(t, Some(date), true)
        {
            self.kingdom.status = Some(status.clone());
            Arc::make_mut(&mut self.drawn.kingdom).status = Some(status);
        }
        // A wait's creature steps (E24 M8 T6b3).
        self.wait_step(t);
    }

    /// An action while a message box is open (its modal loop; E17 design §7.19): the mouse's
    /// moves, presses and releases and the box's keys go to the box ([`Open`]); a button pressed
    /// is drawn and shown with its sound (`button.wav`: `def_button_message`, as the panels'), a
    /// click closes the box ([`Loop::close_box`]); every other message is dropped (no edge scroll,
    /// no hint: the map stands still). The mouse's point is the latest given.
    fn box_act(&mut self, t: u32, action: Action, fresh: bool) -> Result<(), Unplayable> {
        if self.popup_held() {
            return self.popup_act(t, action, fresh);
        }
        if self.described_act(t, action, fresh)? {
            return Ok(());
        }
        if fresh
            && let Action::Pointer(at) | Action::Click(at) | Action::Press(at) | Action::Release(at) =
                action
        {
            self.pointer = at;
        }
        // A click a press and a release (a press never closes the box).
        let closed = match action {
            Action::Click(at) => {
                self.box_input(t, Action::Press(at));
                self.box_input(t, Action::Release(at))
            }
            _ => self.box_input(t, action),
        };
        match closed {
            Some(id) => self.close_box(t, id),
            None => Ok(()),
        }
    }

    /// An input's message to the open box ([`Loop::box_act`]): a button pressed or released
    /// drawn and shown, a press with its sound; the id of the button whose click closes it. A
    /// level-up's dialog (E24 M4 T2c, design §5.5) takes its keys 1 and 2 and a press on an
    /// offer's picture or frame as the offer's choice ([`levels::choose`]: the dialog drawn again)
    /// and Escape as its OK's hotkey.
    fn box_input(&mut self, t: u32, action: Action) -> Option<u16> {
        let boxed = self.boxed.as_mut()?;
        let before = pressed(&boxed.open);
        let offers = match &boxed.told {
            Told::Level(leveling) => Some(leveling.open.offers.len()),
            _ => None,
        };
        let message = &mut boxed.open.message;
        let choose = |message: &mut MessageBox, n: usize, offers: usize| {
            if levels::choose(message, n, offers) {
                Outcome::Changed
            } else {
                Outcome::Nothing
            }
        };
        let outcome = match action {
            Action::Pointer(at) => boxed.open.moved(at),
            Action::Press(at) => match offers.zip(levels::offer_at(message, at)) {
                Some((offers, n)) => choose(message, n, offers),
                None => boxed.open.press(at),
            },
            Action::Release(_) | Action::RightRelease => boxed.open.release(),
            Action::BoxKey(Key::Cancel) if offers.is_some() => {
                boxed.open.key(Key::Ok, key_name(Key::Cancel))
            }
            Action::BoxKey(key) => boxed.open.key(key, key_name(key)),
            Action::BoxKeyUp(key) => boxed.open.key_up(key_name(key)),
            Action::Offer(n) => match offers {
                Some(offers) => choose(message, n, offers),
                None => Outcome::Nothing,
            },
            _ => Outcome::Nothing,
        };
        match outcome {
            Outcome::Nothing => None,
            Outcome::Changed => {
                let now = pressed(&boxed.open);
                self.drawn.message = Some(Arc::new(boxed.open.message.clone()));
                if now.is_some() && now != before {
                    self.press_sound(t);
                }
                None
            }
            Outcome::Closed(id) => Some(id),
        }
    }

    /// The box closed by its button `id`'s click: the cursor before it set again, the screen
    /// under it shown as it was (the map stood still); End Turn's question's OK goes on to the
    /// turn's change, anything else to the map's idle step in that millisecond (recorded: its
    /// redraws due since run then).
    fn close_box(&mut self, t: u32, id: u16) -> Result<(), Unplayable> {
        let Some(boxed) = self.boxed.take() else {
            return Ok(());
        };
        self.drawn.message = None;
        // What the right button held over it goes with it (E24 L3: closed by the game's own hand).
        if self.describing.is_some() {
            self.described_gone();
        }
        // The cursor before it set again where the mouse manager last drew it (the poll moves
        // it: recorded, `level-up-right`'s OK clicked at 2000, the cursor at its old place until
        // 2013; E24 M4 T2c).
        [self.cursor.kind, self.cursor.frame] = boxed.cursor;
        // A question among a turn's start's boxes: its answer the host's to play.
        if let (Told::Event | Told::Started(_) | Told::Before(_), boxes::YES | boxes::NO) =
            (&boxed.told, id)
        {
            self.start_answers.push((t, id == boxes::YES));
        }
        if boxed.learns {
            return self.learnt(t, boxed.told);
        }
        match boxed.told {
            Told::Found(i, k) => return self.found_closed(t, i, k),
            Told::Asked(i, question) => {
                // A choice's OK closes with the picture chosen (E24 M4 T2b2 part B).
                let id = match (id, boxed.open.chosen()) {
                    (boxes::OK, Some(chosen)) => chosen,
                    _ => id,
                };
                return self.answer(t, i, *question, id);
            }
            Told::Answer(i, k, answer) => return self.answered(t, i, k + 1, *answer),
            Told::Level(leveling) => {
                let chosen = levels::chosen(&boxed.open.message, leveling.open.offers.len());
                return self.leveled(t, *leveling, chosen);
            }
            Told::DaysLeft => self.choose(t, true),
            // A hot seat's cover's OK and a timed event's close (E24 M5 T5, design §5.31).
            Told::Cover => return self.covered_ok(t),
            // A computer's attack's box (E24 M5 T6c, design §5.34).
            Told::Defend => {
                self.defend_ok(t);
                return Ok(());
            }
            // The expiry's box closed (E24 M5 T5 part five, design §5.32): the timer stopped
            // (0x408835) and the turn's change (`next_player_turn` 0x408840), no question asked.
            Told::Expired => {
                self.timer_stop();
                self.timer = false;
                return self.turn_change(t);
            }
            Told::Cast(cast) => return self.cast_closed(t, &cast),
            Told::Dig(k) => return self.dig_box(t, k + 1),
            Told::Host(k) => self.host_closed(t, k, id),
            Told::Popup(_) => self.popup_gone(),
            // A hidden battle's question answered, its result window closed (E24 M8 T6c).
            Told::Hidden(k) => {
                self.hidden_closed(t, k, id == boxes::YES);
                return Ok(());
            }
            Told::HiddenResult => {
                self.hidden_result_left();
                return self.hidden_told(t, 0);
            }
            Told::HiddenBox(k) => return self.hidden_told(t, k + 1),
            // The wait ended by the host (E24 M8 T6b3): the loser's leave.
            Told::Wait(waiting) => return self.aftermath(t, waiting.battle),
            Told::Raised(battle) => {
                self.raised_closed(t);
                return self.aftermath(t, battle);
            }
            told @ (Told::Event | Told::Started(_) | Told::Before(_)) => {
                return self.start_boxed(t, &told);
            }
            _ => {}
        }
        // A box waiting opens in this millisecond (E24 M4 T2a2).
        if let Some((next, told)) = self.waiting.pop_front() {
            self.open_box(next, told);
            return Ok(());
        }
        match (boxed.told, id) {
            (Told::Question, boxes::YES) => self.turn_change(t),
            (Told::Leave(leave), boxes::YES) => {
                self.screens.left = Some((t, leave));
                Ok(())
            }
            (Told::Warning, _) => self.turn_proceed(t),
            (Told::Hosted, _) => {
                self.look_again();
                self.idle_message(t);
                Ok(())
            }
            // A visit's last box of its own (told again, an event's warning): the walk's end's
            // request after it (E24 M7 T9).
            (Told::Plain, _) => {
                self.walk_end_music(t);
                self.idle_message(t);
                Ok(())
            }
            _ => {
                self.idle_message(t);
                Ok(())
            }
        }
    }

    /// A find's first visit's box `k` closed (E24 M4 T2a2): the next opens in that millisecond,
    /// what it shows shown first (an event's resources: `find-event`'s gold at 1060); after the
    /// last the object taken (an artifact's: its dissolve, the gain shown at its end), else the
    /// gain shown, then the scenario's test (an event's: its warning a box of its own) or the
    /// idle step.
    fn found_closed(&mut self, t: u32, i: usize, k: usize) -> Result<(), Unplayable> {
        let found = Arc::clone(&self.finds);
        let Some(found) = found.get(i) else {
            self.idle_message(t);
            return Ok(());
        };
        if let Some((next, shows)) = found.first.get(k + 1) {
            self.gain(*shows);
            self.open_box(Arc::clone(next), Told::Found(i, k + 1));
            return Ok(());
        }
        // A Den of Thieves' window after its box (E24 M7 T6b4, design-m7 §7.44; `visit_object`'s
        // case 97): with a host that takes it asked (none where the host closed it already), its
        // close the visit's end ([`Loop::dialog_gone`]).
        if let (Some(guild), Some(host)) =
            (&found.thieves, self.host.as_ref().filter(|h| h.thieves))
        {
            if !host.closed.contains(&t) {
                let guild = Arc::clone(guild);
                self.thieves_asked
                    .get_or_insert(ThievesAsked { at: t, guild });
            }
            self.entered = Some((t, i));
            return Ok(());
        }
        // An Obelisk's puzzle map after its box (E24 L8; `visit_object` 0x4A9911).
        if found.puzzle && self.host.as_ref().is_some_and(|h| h.screens.puzzles) {
            self.entered = Some((t, i));
            return self.puzzle_open(t);
        }
        self.found_done(t, i, found)
    }

    /// Find `i`'s (`found`'s) first visit after its first boxes (or since E24 M7 T3a2 a hero's
    /// entry's town screen): its flag, marks, question, the object taken, its gain and level-ups,
    /// then [`Loop::found_end`].
    fn found_done(&mut self, t: u32, i: usize, found: &Found) -> Result<(), Unplayable> {
        // Its flag raised after its first boxes (E24 M4 T2d1: a mine's, a Lighthouse's), its
        // marks the mouse-over's (E24 M5 T10d).
        self.raise(found.flag);
        self.mark(found.marked);
        // Its battle after its warning (E24 L4: an event's guards, a Whirlpool's exit's hero).
        if let Some(fight) = &found.fight {
            if found.gain != Gain::default() {
                self.gain(found.gain);
                self.visiting(i);
            }
            self.battle_stop(t);
            self.switch_out(t, i, fight.clone(), None);
            return Ok(());
        }
        // Its question after its first boxes (E24 M4 T2b2).
        if self.ask(t, i) {
            return Ok(());
        }
        if let Some(object) = found.taken {
            let then = self.freed(i).map_or(Then::Taken, Then::Freed);
            let mut gain = found.gain;
            // Its resources on the bar before it goes (`give_resource` 0x4E3600 ahead of the
            // pickups' tail: a Campfire's, a Sea Chest's; E24 L1, recorded, `find-pickups`).
            self.gain(Gain {
                resources: core::mem::take(&mut gain.resources),
                ..Gain::default()
            });
            self.take_then(t, object, gain, Fade::Pickup, then);
            return Ok(());
        }
        self.gain(found.gain);
        // A Whirlpool's jump after its losses' box (E24 L1).
        if let Some(leap) = self.leaps(i) {
            self.leap(t, i, &leap);
            return Ok(());
        }
        // The levels its experience reaches (E24 M4 T2c: the Learning Stone's after its box,
        // `level-up` at 1060; an event's after its rewards' boxes, `grant_rewards`).
        if let Some(After::Found(i)) = self.level_up(t, After::Found(i))? {
            return self.found_end(t, i);
        }
        Ok(())
    }

    /// Find `i`'s first visit's end after its gain (and since E24 M4 T2c its level-ups): an
    /// event's hero's slot drawn and the scenario's test (its warning a box of its own), else the
    /// hero's slot with memory's points (since E24 M5 T9c2, design §5.44: `find-oasis`' 2400 at
    /// 1060), or both lists and the whole screen where its handler shows them after its box
    /// (E24 M5's follow-up, design §5.55: [`Lists::After`]), and `visit_and_update` 0x4AAAA0's
    /// redraws after the visit ([`Loop::visit_redraws`]); then the step's end's test (a key's
    /// 0x40913E, the path's 0x408193): a hero that cannot move on turns Move Hero off and Next
    /// Hero by the kingdom (`find-swan-pond`'s 0 0 at 1060; another's buttons stay); then a click's
    /// walk's request of the terrain's music (E24 M7 T9: [`Loop::walk_end_music`]) and the idle
    /// step.
    fn found_end(&mut self, t: u32, i: usize) -> Result<(), Unplayable> {
        if self.shipyard_used(t, i) {
            return Ok(());
        }
        let (event, lists) = self
            .finds
            .get(i)
            .map_or((false, Lists::Kept), |f| (f.event, f.lists));
        if event {
            self.draw_slot();
        } else {
            self.spend(t);
            self.settle(t);
            if lists == Lists::After {
                self.draw_lists();
            } else {
                self.draw_slot();
            }
            self.visit_redraws(t);
            // One of the engine's walks that visits from beside ends with its find's box (E24 L1: a
            // Corpse, a Buoy; a taken object's after its dissolve).
            if self.walking.is_some() {
                self.finish(t, true);
            }
            // A recording's points left decide it (*provisional*: none left, unable; the
            // engine's walks keep the engine's `movable`).
            if self.moves.is_none()
                && let Some(i) = self.selected_hero()
                && let Some(hero) = self.kingdom.heroes.get_mut(i)
            {
                hero.movable = hero.points > 0;
            }
            // Both lists drawn and the whole screen shown (`hero_list_update` with −1, 1, 1:
            // 0x4081B9, 0x409167; E24 M5's follow-up, design §5.55).
            if !self.can_move_on() {
                self.buttons.move_hero = false;
                self.cannot_move_on();
            }
        }
        if event && let Some(warning) = self.town_test()? {
            self.open_box(warning, Told::Plain);
            return Ok(());
        }
        self.walk_end_music(t);
        self.idle_message(t);
        Ok(())
    }

    /// The selected hero's levels its experience now reaches (E24 M4 T2c, design §5.5:
    /// `hero_level_up` 0x4DA720, a level at a time), each with its level's dialog
    /// ([`Start::level_ups`]); none while its experience is not known (a hero's other than the
    /// one at 0, *provisional*). A level whose dialog the facts lack is refused in a recording
    /// ([`Unplayable::LevelUp`]) and passed over live.
    fn levels_due(&mut self) -> Result<VecDeque<LevelBox>, Unplayable> {
        // A record's visit's own, due since its experience was shown (E24 M4 T6, R2-3).
        let mut due = core::mem::take(&mut self.due_levels);
        let Some(experience) = self.experience.filter(|_| self.index == self.experienced) else {
            return Ok(due);
        };
        let reached = self.rules.level_up.level_of(experience);
        while self.hero_level < reached {
            self.hero_level += 1;
            let level = self.hero_level;
            match self.level_ups.iter().find(|b| b.level == level) {
                Some(up) => due.push_back(up.clone()),
                None => self.unbuilt(Unplayable::LevelUp(level))?,
            }
        }
        Ok(due)
    }

    /// The level-ups due now shown one after another (E24 M4 T2c), `after` following the last;
    /// `after` given back when none is due.
    fn level_up(&mut self, t: u32, after: After) -> Result<Option<After>, Unplayable> {
        self.due_levels = self.levels_due()?;
        Ok(self.levels_shown(t, after))
    }

    /// The level-ups known due ([`Loop::due_levels`]) shown one after another, `after` following
    /// the last; `after` given back when there is none.
    fn levels_shown(&mut self, t: u32, after: After) -> Option<After> {
        let mut due = core::mem::take(&mut self.due_levels);
        let Some(open) = due.pop_front() else {
            return Some(after);
        };
        // Play's status after the reply that opened them (E24 M6 T3a), unless an answer's
        // later.
        let raised = Gain {
            shown: self.shown_due.take(),
            ..Gain::default()
        };
        // A defended battle's hero is no hero the viewer selected (E24 L2, R-l2-3): its answers' key
        // is its battle's, not the walking hero's nor the viewer's at its End Turn.
        let defended = (self.defending.as_ref()).filter(|_| after == After::Defended);
        let hero = defended.map(|d| defend::defended_key(d.battle()));
        self.open_level(
            t,
            Leveling {
                open,
                rest: due,
                raised,
                after,
                hero,
            },
        );
        None
    }

    /// The dialog of `leveling`'s open level built (`hero_level_up` 0x4DA9F2 on): its sound
    /// (`nwherolv.82m`, 0x4DAA26), then the dialog, modal, the mouse shown with the arrow
    /// (`mouse_set_cursor` (0, 1): recorded, `level-up`'s cursor at 1060).
    fn open_level(&mut self, t: u32, leveling: Leveling) {
        if let Some(sound) = &mut self.sound
            && !self.rules.level_up.sound.is_empty()
        {
            sound.effect(t, &self.rules.level_up.sound);
        }
        let dialog = Arc::clone(&leveling.open.dialog);
        self.open_box(dialog, Told::Level(Box::new(leveling)));
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        self.cursor.shown = true;
    }

    /// A level-up's dialog closed by its OK with the offer `chosen` (E24 M4 T2c, design §5.5): its
    /// primary skill raised, the offer learned, the next level's dialog built in that millisecond
    /// (recorded: `level-up-twice`'s at 4260, the status window as it was); after the last what
    /// they raised shown (`level-up`'s Defense at 2260, `level-up-twice`'s Knowledge and its
    /// Advanced Leadership's morale at 5260), the mouse looked at again (the dialog's arrow gives
    /// way to the tile's cursor, `level-up`'s at 2260), then what follows the visit's level-ups
    /// ([`After`]). *Provisional:* the offer learned is the engine's (Part B); the viewer shows
    /// only a Leadership's morale and a Luck's luck ([`LevelArt`]).
    fn leveled(
        &mut self,
        t: u32,
        mut leveling: Leveling,
        chosen: Option<usize>,
    ) -> Result<(), Unplayable> {
        // A record's level-up closed with the offer its answer took (E24 M4 T4b1).
        if leveling
            .open
            .chosen
            .is_some_and(|want| chosen != Some(want))
        {
            self.unbuilt(Unplayable::LevelUp(leveling.open.level))?;
        }
        // Live, a hosted level-up's offer is the host's (E24 M5 T4b, design §5.27): the levels
        // the engine opens after it shown after it; asked first, the click changing nothing.
        if let (true, Some(host), Some(offer)) = (leveling.open.hosted, &self.host, chosen) {
            let hero = leveling.hero.or(self.index).unwrap_or_default();
            let level = leveling.open.level;
            match host.leveled(hero, level) {
                Some(next) => {
                    leveling.rest.extend(next.iter().cloned());
                    // The engine's facts after the answer (E24 M6 T3a, MCL-Q65): the status the
                    // last level-up's close shows.
                    if let Some(shown) = host.shown_after(hero, level) {
                        leveling.raised.shown = Some(shown);
                    }
                    self.answers_taken += 1;
                }
                None => {
                    self.level_asked.get_or_insert(LevelAsked {
                        at: t,
                        hero,
                        level,
                        offer,
                    });
                    return Ok(());
                }
            }
        }
        let raised = &mut leveling.raised;
        if let Some(skill) = raised.skills.get_mut(usize::from(leveling.open.primary)) {
            *skill = skill.saturating_add(1);
        }
        let learned = chosen.and_then(|n| leveling.open.offers.get(n));
        let art = &self.rules.level_up;
        // The tables' Leadership and Luck a recording's and a record's alone: play takes the
        // engine's facts after the answer (E24 M6 T3a, MCL-Q65: `raised.shown`).
        if let Some(offer) = learned.filter(|_| self.host.is_none()) {
            if art.morale == Some(offer.skill) {
                raised.morale = raised.morale.map(|m| m.saturating_add(1));
            }
            if art.luck == Some(offer.skill) {
                raised.luck = raised.luck.saturating_add(1);
            }
        }
        if let Some(next) = leveling.rest.pop_front() {
            leveling.open = next;
            self.open_level(t, leveling);
            return Ok(());
        }
        // A defender's level-ups in a computer's turn (E24 M5 T6c, design §5.34), and since E24
        // M5 T9b another human's defending hero's: its hero is none of the viewer's panels'
        // (`hero_level_up` 0x4AE42C), the mouse not looked at.
        if leveling.after != After::Defended && leveling.hero.is_none() {
            // After a battle shown as the hero is chosen again (E24 L4: [`Loop::choose_again`]).
            match &mut self.chosen_again {
                Some(owed) => owed.push(leveling.raised),
                None => self.gain(leveling.raised),
            }
            self.column = None;
            self.moved();
        }
        // The viewer's own hero's at its turn's start: its status shown by whatever the start shows
        // next, as an assembly's at a start's box.
        let started = matches!(leveling.after, After::Start(_)).then_some(leveling.hero);
        let id = started.flatten().and_then(|i| self.record_index(i));
        if let Some((id, shown)) = id.zip(leveling.raised.shown) {
            self.show_hero(id, shown);
        }
        match leveling.after {
            After::Found(i) => self.found_end(t, i),
            After::Answer(i, answer) => self.answer_end(t, i, *answer),
            After::Step(queued) => {
                self.finish_beside(t);
                self.resume(t, queued)
            }
            After::Visited(i) => {
                self.visited(t, i);
                Ok(())
            }
            After::Defended => self.defended_end(t),
            After::Battle(battle) => self.aftermath(t, battle),
            After::Start(told) => self.start_boxed(t, &told),
        }
    }

    /// A find on the tile a walk ends on told (E24 M4 T2a2, design §5.3: the step and its box in
    /// one millisecond, recorded): its first boxes, told again its later one; whether one opened.
    /// A find whose object blocks its tile ([`Found::blocks`]) is a key's step's
    /// ([`Loop::visit_beside`]). Since E24 M4 T2b2 a find with a question asks it after its first
    /// boxes at every visit, until its OK is taken; then it tells nothing.
    fn tell_find(&mut self, t: u32) -> bool {
        let Some(i) = self.find_here() else {
            // A visit that tells nothing here: the bar its end's all the same (E24 L1).
            self.log_button(t);
            self.purse(t);
            return false;
        };
        self.tell_found(t, i)
    }

    /// The find on the selected hero's tile its walk's end tells ([`Loop::tell_find`]), none.
    fn find_here(&self) -> Option<usize> {
        let at = self.hero.map(|h| h.at)?;
        // A record's find is its walk's end's (E24 M4 T6, R2-1): the walk just ended.
        let walk = self.last_move;
        self.finds.iter().position(|f| {
            f.at == at && f.blocks.is_none() && f.walk.is_none_or(|w| Some(w) == walk)
        })
    }

    /// Find `i` told on the selected hero's tile ([`Loop::tell_find`]'s; since E24 M5 T4b Space's
    /// revisit's too): its first boxes, told again its later one, its question; whether a box
    /// opened.
    fn tell_found(&mut self, t: u32, i: usize) -> bool {
        self.visiting(i);
        let found = Arc::clone(&self.finds);
        let found = &found[i];
        if self.answered.contains(&i) {
            return false;
        }
        if self.told.contains(&i) && found.ask.is_none() {
            return found
                .again
                .clone()
                .map(|again| self.open_box(again, Told::Plain))
                .is_some();
        }
        if !self.told.contains(&i) {
            self.told.push(i);
        }
        // Live, a savage monster's fight told where the walk stopped (E24 M5 T6a, design §5.33,
        // *provisional*: its zone entered, as an offer there is told): drawn as its attack, the
        // view drawn and shown, the hero put back on its tile, then the battle's switch, as a
        // fight from beside ([`Loop::visit_beside`]).
        if let (Some(fight), None, true) = (&found.fight, found.blocks, found.first.is_empty()) {
            let attack = fight.object.zip(fight.attacker);
            self.drawn.attacking = attack.map(|(object, frame)| Attacking { object, frame });
            self.draw(t);
            self.step_objects(t);
            self.battle_stop(t);
            self.switch_out(t, i, fight.clone(), None);
            return true;
        }
        // An undefended town the entry took, the viewer's before its screen (E24 M8 T10).
        self.walked_in(i);
        // Live, a hero's entry into a town of the viewer's (E24 M7 T3a2, design §7.21): with a
        // host that takes it the town screen asked (none where the host closed it already), its
        // close the visit's end ([`Loop::dialog_gone`]).
        if let (Some(object), Some(host)) = (found.town, self.host.as_ref().filter(|h| h.towns)) {
            if !host.closed.contains(&t) {
                let opened = TownOpened::Entered(object);
                self.town_asked.get_or_insert(TownAsked {
                    at: t,
                    opened,
                    door: None,
                    waiting: false,
                });
            }
            self.entered = Some((t, i));
            return true;
        }
        match found.first.first() {
            Some((first, shows)) => {
                // The Stables' movement: both lists drawn and the whole screen shown before the
                // box (0x4A60E7, E24 M5's follow-up, design §5.55).
                if found.lists == Lists::Before {
                    self.draw_lists();
                }
                self.gain(*shows);
                self.open_box(Arc::clone(first), Told::Found(i, 0));
                true
            }
            None => {
                // Its flag raised before its question (E24 M4 T2d1: a dwelling's), its marks
                // the mouse-over's (E24 M5 T10d).
                self.raise(found.flag);
                self.mark(found.marked);
                if self.ask(t, i) {
                    return true;
                }
                // A teleporter's jump (E24 L1).
                if let Some(leap) = self.leaps(i) {
                    self.leap(t, i, &leap);
                    return false;
                }
                // Live, level-ups and no box (E24 M5 T4b, design §5.27: the Tree of Knowledge's
                // free level): what the panels show, then their dialogs (the engine holds them
                // open), the visit's end after them.
                if !found.levels.is_empty() {
                    self.due_levels.extend(found.levels.iter().cloned());
                    self.leveling = None;
                    self.gain(found.gain);
                    let after = self.level_up(t, After::Found(i));
                    return after.is_ok_and(|after| after.is_none());
                }
                // A visit with no box (a record's flag raised alone, E24 M4 T6, the reviewers' R3-4,
                // or what it gives alone): what the panels show, whatever it is (E24 L1, design
                // §9.10), then the visit's end's redraws (`visit_and_update` 0x4AAAA0), the view at
                // its next draw.
                self.gain(found.gain);
                self.visit_redraws(t);
                false
            }
        }
    }

    /// Find `i`'s question asked (E24 M4 T2b2 part A1, design §5.4; recorded in the visit's
    /// millisecond, [`Loop::pose`]); whether it has one.
    fn ask(&mut self, t: u32, i: usize) -> bool {
        let finds = Arc::clone(&self.finds);
        let Some(question) = finds.get(i).and_then(|f| f.ask.as_ref()) else {
            return false;
        };
        self.pose(t, i, question.clone());
        true
    }

    /// Find `i`'s `question` asked: the status window built again first when its handler does
    /// (`status_window_choose` 0x415DE0 with 0, 1, 1), then its box (E24 M4 T2b2 part A2: kept as
    /// the one open, a first question's or an answer's next).
    fn pose(&mut self, t: u32, i: usize, question: Question) {
        if question.chooses {
            self.choose(t, true);
        }
        // The host's window (E24 M6 T1c2): no box, its OK's answer asked at once; the map still
        // until the host answers (`Loop::under_dialog`). One the host could not open (E24 M6 T8,
        // design-m6 §6.50): its box.
        let opens = (self.host.as_ref().zip(question.hosted))
            .is_some_and(|(host, nth)| !host.unopened.contains(&(i, nth)));
        if question.window && opens {
            let failed = self.answer(t, i, question, boxes::OK).err();
            self.off_record = self.off_record.take().or(failed);
            self.window_open = self.answer_asked.is_some();
            return;
        }
        // A Shipyard's boat dialog (E24 M6 T6a, design-m6 §6.31): no box, the dialog.
        if let Some(open) = question.shipyard.clone() {
            self.shipyard_open(i, question, open);
            return;
        }
        let asked = Arc::clone(&question.asked);
        self.open_box(asked, Told::Asked(i, Box::new(question)));
    }

    /// Find `i`'s question closed by its button `id` (E24 M4 T2b2 part A1): its OK's answer or
    /// its Cancel's shown ([`Loop::answered`]; an OK's marks the find answered), refused where
    /// the answer is not built (live: the visit ended, [`Loop::visited`]; recorded, `ask-pile`'s
    /// and `ask-mine`'s Cancel: the idle step at 1060). Since part B a choice's `id` the picture
    /// chosen: the first's answer [`Question::yes`] (a plain OK's too), the second's
    /// [`Question::second`], its Cancel's [`Question::no`] (marking the find where it
    /// [`Answer::marks`]: the Arena's).
    fn answer(&mut self, t: u32, i: usize, question: Question, id: u16) -> Result<(), Unplayable> {
        let (pick, reply) = match id {
            boxes::YES | boxes::OK | boxes::CHOICE => (Pick::Yes, question.yes),
            _ if id == boxes::CHOICE + 1 => (Pick::Second, question.second),
            _ => (Pick::No, question.no),
        };
        // Live, a hosted question's answer is the host's (E24 M5 T4b, design §5.27): given, it
        // shows; else it is asked, and the click changes nothing until it is given.
        let reply = match (reply, question.hosted, &self.host) {
            (None, Some(nth), Some(host)) => {
                let asked = AnswerKey { find: i, nth, pick };
                if let Some(given) = host.answer(asked) {
                    let given = given.clone();
                    self.answers_taken += 1;
                    Some(given)
                } else {
                    self.answer_asked
                        .get_or_insert(AnswerAsked { at: t, asked });
                    return Ok(());
                }
            }
            (reply, ..) => reply,
        };
        if let Some(reply) = reply {
            if !matches!(id, boxes::NO | boxes::CANCEL) || reply.marks {
                self.answered.push(i);
            }
            return self.answered(t, i, 0, reply);
        }
        let at = self.finds[i].at;
        self.unbuilt(Unplayable::Answer([
            i32::from(at.x),
            i32::from(at.y),
            i32::from(at.z),
        ]))?;
        self.visited(t, i);
        Ok(())
    }

    /// Find `i`'s answer's box `k` opened, what it shows shown first (E24 M4 T2b2 part A1:
    /// `ask-tomb`'s 162, `ask-hire`'s GENRLTXT 424 in the OK's millisecond); past the last the
    /// answer's gain shown, then (part A2) the status window built again where the answer does,
    /// its next question asked, its object taken ([`Loop::take`]: the step's end after the
    /// dissolve) or its terrains revealed (the view and the minimap drawn again: `visit_object`'s
    /// common end 0x4A9AD3), and the visit ended.
    fn answered(
        &mut self,
        t: u32,
        i: usize,
        k: usize,
        mut answer: Answer,
    ) -> Result<(), Unplayable> {
        // Its battle first (E24 M4 T5b2, design §5.21: a mine's guards'), the hero put back on
        // its tile before it (E24 M5 T1a, design §5.22: the view drawn, then the objects stepped
        // when due, recorded, `battle-mine` at 1060), its boxes after it.
        if let Some(fight) = answer.fight.take() {
            self.battle_stop(t);
            self.switch_out(t, i, fight, Some(Box::new(answer)));
            return Ok(());
        }
        if let Some((next, shows)) = answer.boxes.get(k) {
            self.gain(*shows);
            let next = Arc::clone(next);
            self.open_box(next, Told::Answer(i, k, Box::new(answer)));
            return Ok(());
        }
        let mana = self.mana_shown();
        self.gain(answer.gain);
        // The original's visit's end draws the lists and shows none of them: the spell points a
        // question gave stand on the mana bar at its next show, in the status window at once (E24
        // L9b, recorded, `quest-done-mana`); the client's bar at once, as a cast's (MCL-Q14).
        if self.rules.bugs == Bugs::Original && answer.gain.mana != 0 {
            let has = self.mana_shown();
            self.window_mana(|_| has);
            self.show_mana(mana);
        }
        // Its boat (E24 M6 T6a, design-m6 §6.31: a Shipyard's Build, `create_boat` 0x4BB250's
        // `hero_show`): drawn at the view's next draw (recorded, `shipyard-build`'s at 680), in
        // place of a boat a record tells there too.
        if let Some(boat) = answer.boat.take() {
            self.put_boats(&[boat]);
        }
        // Its flag past its boxes (E24 M4 T5b2: a guarded mine's, `set_mine_owner` 0x4C66E0
        // after MINEEVNT's box): drawn at the view's next draw.
        self.raise(answer.flag.take());
        // The levels its experience reaches (E24 M4 T2c: Pandora's Box's after its rewards'
        // boxes, `grant_rewards`).
        self.due_levels.extend(core::mem::take(&mut answer.levels));
        if let Some(After::Answer(i, answer)) =
            self.level_up(t, After::Answer(i, Box::new(answer)))?
        {
            return self.answer_end(t, i, *answer);
        }
        Ok(())
    }

    /// The selected hero's spell points as the hero list last showed them.
    fn mana_shown(&self) -> Option<i32> {
        let hero = self.selected_hero();
        let shown = hero.and_then(|hero| self.drawn.kingdom.heroes.get(hero));
        shown.map(|hero| hero.mana)
    }

    /// The selected hero's spell points shown as `mana` on the hero list, memory's as they are.
    fn show_mana(&mut self, mana: Option<i32>) {
        let hero = self.selected_hero();
        let drawn = Arc::make_mut(&mut self.drawn.kingdom);
        let slot = hero.and_then(|hero| drawn.heroes.get_mut(hero));
        for (slot, mana) in slot.into_iter().zip(mana) {
            slot.mana = mana;
        }
    }

    /// Find `i`'s answer's end after its gain (and since E24 M4 T2c its level-ups): the status
    /// window built again where the answer does, its next question asked, its object taken
    /// ([`Loop::take`], what [`Answer::after`] gives shown at the dissolve's end) or its terrains
    /// revealed, and the visit ended.
    fn answer_end(&mut self, t: u32, i: usize, answer: Answer) -> Result<(), Unplayable> {
        if answer.chooses {
            self.choose(t, true);
        }
        // A pile's kind 6 (E24 M5 T6e2): asked until the tables' time from now, as a find's.
        if let Some(status) = answer.found {
            self.found = Some(status);
            self.asked = KIND_FOUND;
            self.end = t.saturating_add(self.rules.finds.found_ms);
            self.choose(t, true);
        }
        if let Some(then) = answer.then {
            self.pose(t, i, *then);
            return Ok(());
        }
        if let Some((object, fade)) = answer.taken {
            // A guard's, met where the walk ended (E24 L4): the visit's end after its dissolve.
            let guard = self.finds.get(i).is_some_and(Found::guards);
            let then = if guard { Then::Visited(i) } else { Then::Taken };
            self.take_then(t, object, answer.after, fade, then);
            return Ok(());
        }
        if self.reveal(answer.reveal) {
            self.draw(t);
            self.draw_minimap();
        }
        self.visited(t, i);
        Ok(())
    }

    /// What an answer reveals shown at the view's and the minimap's next draws: a recording's
    /// terrains, play's tiles with the walks' (E24 M5 T4c, design §5.29); whether it reveals any.
    fn reveal(&mut self, reveal: Reveal) -> bool {
        match reveal {
            Reveal::Terrains(mask) if mask != 0 => self.drawn.revealed |= mask,
            Reveal::Tiles(tiles, sighted) if !tiles.is_empty() => {
                self.explore(&tiles);
                self.sight(&sighted);
            }
            _ => return false,
        }
        true
    }

    /// Find `i`'s visit ended with nothing more to show (E24 M4 T2b2 part A1): `visit_and_update`'s
    /// redraws ([`Loop::visit_redraws`]), then one from beside
    /// ends its step ([`Loop::finish`], as after a dissolve), one on its entrance looks at
    /// the mouse again as the step's end does (part B: `choose-arena`'s cursor over the view at
    /// 1460, the mouse moved there during the box; *provisional*: the visit's place in the step,
    /// `hero_move_step` 0x4805E0, not read), then the idle step.
    fn visited(&mut self, t: u32, i: usize) {
        if self.shipyard_used(t, i) {
            return;
        }
        self.drawn.attacking = None;
        // The visit that goes on after its guard's (E24 L4).
        if self.go_on(t, i) {
            return;
        }
        // The jump after a battle or a meeting on a teleporter's exit (E24 L1; `visit_hero`
        // 0x4A2800, then `hero_relocate` where the mover still stands).
        if let Some(leap) = self.leaps(i) {
            self.leap(t, i, &leap);
            return;
        }
        if self.settle(t) {
            self.draw_slot();
        }
        if self.finds.get(i).is_some_and(|f| f.blocks.is_some()) {
            // The redraws after the visit (E24 M5's follow-up, design §5.55), then the step's end.
            self.visit_redraws(t);
            self.finish_beside(t);
        } else {
            // The redraws after the visit (`visit_and_update` 0x4AAAA0; E24 M4 T2d1 the
            // minimap: a dwelling's flag raised before its hire, `flag-dwelling`'s at 1660;
            // since E24 M5's follow-up, design §5.55, the rest of them).
            self.visit_redraws(t);
            self.column = None;
            self.moved();
            // The visit on the walk's last tile ended: the walk's end's request after it (E24 M5
            // T6a, MCL-Q47: after its battle; every visit since E24 M7 T9).
            self.walk_end_music(t);
        }
        self.idle_message(t);
    }

    /// The flag `flag` raised (E24 M4 T2d1, design §5.6): the object's owner the colour in memory
    /// ([`Loop::owners`]), nothing drawn: the minimap shows it at the visit's end, the view at its
    /// next draw. A flag already raised changes nothing.
    fn raise(&mut self, flag: Option<(usize, u8)>) {
        let Some((object, colour)) = flag else {
            return;
        };
        if self.owners.contains(&(object, Some(colour))) {
            return;
        }
        self.set_owner(object, Some(colour));
    }

    /// The object `object`'s owner now `owner` in memory, none for one freed (E24 M8 T9, R3-2: as
    /// [`Loop::raise`]); whether it was another.
    fn own(&mut self, object: usize, owner: Option<u8>) -> bool {
        let told = self.owners.iter().find(|(o, _)| *o == object);
        let held = match (told, &self.hover) {
            (Some(&(_, held)), _) => Some(held),
            (None, Some(hover)) => Some(hover.owner(object)),
            (None, None) => None,
        };
        if held == Some(owner) {
            return false;
        }
        self.set_owner(object, owner);
        true
    }

    /// The object `object`'s owner kept as `owner`, the mouse-over's too (E24 M5 T8, R2-2: a hint
    /// or a cursor over it after).
    fn set_owner(&mut self, object: usize, owner: Option<u8>) {
        let owners = Arc::make_mut(&mut self.owners);
        match owners.iter_mut().find(|(o, _)| *o == object) {
            Some(held) => held.1 = owner,
            None => owners.push((object, owner)),
        }
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).own(object, owner);
        }
    }

    /// The mouse-over's marks of a find's visit (E24 M5 T10d, `MCL-STUB-23` narrowed: its hint
    /// after it, [`crate::hover::Hover::mark`]), the selected hero's; nothing drawn.
    fn mark(&mut self, marked: Option<(usize, hover::Marks)>) {
        if let (Some((object, marks)), Some(hover)) = (marked, &mut self.hover) {
            Arc::make_mut(hover).mark(object, marks);
        }
    }

    /// Whether the visit where the selected hero's step ended runs inside it ([`in_step`]) and is not told
    /// yet: an event (E24 M4 T2a2 part B) or since E24 L4 a guard met there (recorded, `after-mine`'s
    /// movement bar at 100).
    fn event_due(&self) -> bool {
        let at = self.hero.map(|h| h.at);
        self.finds.iter().enumerate().any(|(i, f)| {
            // A record's its own walk's (E24 M8 T9: one the map keeps fires again).
            let walk = f
                .walk
                .is_none_or(|w| self.walking.is_some_and(|(m, _)| m == w));
            in_step(f) && walk && Some(f.at) == at && !self.told.contains(&i)
        })
    }

    /// The find a key's step onto `at` visits from beside (E24 M4 T2a2 part B): one whose object
    /// blocks its tile (since T2b2 [`Found::blocks`]: a guarded pile's too), not taken yet; its
    /// place among the finds.
    fn beside(&self, at: Pos) -> Option<usize> {
        // A record's find is its walk's (E24 M4 T6, R2-1): the one under way, else the next.
        let walk = self.walking.map_or(self.next_move, |(m, _)| m);
        self.finds.iter().position(|f| {
            f.blocks
                .is_some_and(|o| f.at == at && !self.drawn.gone.contains(&o))
                && f.walk.is_none_or(|w| w == walk)
        })
    }

    /// Find `i`'s visit begun (E24 M4 T6, the reviewer's R2-3): a record's level-ups wait for its
    /// experience ([`Found::levels`]), none due from an earlier visit.
    fn visiting(&mut self, i: usize) {
        self.leveling = Some(i);
        self.due_levels.clear();
        self.shown_due = None;
    }

    /// A key's step onto a pile or an artifact (E24 M4 T2a2 part B, design §5.3; recorded,
    /// `find-pile`, `find-artifact`; *provisional*: `hero_move_step` 0x4805E0's blocked visit not
    /// read): the mouse hidden, the hero lifted (the view centred on it and drawn) and turned that
    /// way but left on its tile, its points spent, its slot and the minimap drawn; then the visit
    /// (`visit_resource_pile` 0x4A4BE0, `visit_artifact` 0x49F7E0): a pile's resources shown on
    /// the resource bar and its kind 6 asked, chosen and drawn, then the pile taken; an
    /// artifact's box (the mouse shown over it), the artifact taken at its close. The step's end
    /// ([`Loop::finish`]) comes after the dissolve. Since E24 M4 T2b2 a find with a question
    /// asks it (the mouse shown over it; recorded, `ask-pile`, `ask-artifact`), its visit's end
    /// the step's ([`Loop::visited`]).
    fn visit_beside(&mut self, t: u32, direction: Direction, at: Pos, i: usize) {
        self.beside_start(t, direction, at);
        self.before_visit(t, false);
        self.visit_sound(t, Some(at));
        let again = self.told.contains(&i);
        self.told.push(i);
        self.visiting(i);
        let finds = Arc::clone(&self.finds);
        let found = &finds[i];
        // An object left on the map told as its visit left it (E24 L1: a Corpse, recorded,
        // `find-pickups`).
        if let Some(later) = found
            .again
            .as_ref()
            .filter(|_| again && found.ask.is_none())
        {
            self.cursor.shown = true;
            self.open_box(Arc::clone(later), Told::Plain);
            return;
        }
        if let Some((first, shows)) = found.first.first() {
            self.gain(*shows);
            self.cursor.shown = true;
            self.open_box(Arc::clone(first), Told::Found(i, 0));
            return;
        }
        if let (Some(fight), Some(object), Some(hero)) = (&found.fight, found.blocks, self.hero) {
            // A savage monster fought at once (E24 M4 T5b2, design §5.21): drawn as its attack,
            // the view drawn and shown (as a question's), the hero put back on its tile (E24 M5
            // T1a, design §5.22), then the battle's switch. Since E24 M5 T6c another player's
            // hero or town the same, nothing drawn attacking (design §5.34).
            let left = u32::from(hero.at.x < found.at.x);
            let attacker = fight.attacker.filter(|_| fight.defender.is_none());
            self.drawn.attacking = attacker.map(|frame| Attacking {
                object,
                frame: frame + left,
            });
            // A click's walk made its path again before a guarded object's or a monster's visit
            // (`hero_move_loop` 0x4080C9, the visit at 0x4080E9): with none left move hero off
            // (E24 M5 T6c: recorded, `seat-human-hero` at 500).
            if self.by == By::Walk && self.path.is_empty() {
                self.buttons.move_hero = false;
            }
            self.draw(t);
            self.step_objects(t);
            self.battle_stop(t);
            self.switch_out(t, i, fight.clone(), None);
            return;
        }
        if let Some(question) = &found.ask {
            // A monster drawn as its attack (its frame + 1 with the hero left of it), the view
            // drawn and shown (`visit_object` 0x4A97B2 to 0x4A97F4; E24 M4 T2b2 part A2).
            if let (Some(frame), Some(object), Some(hero)) =
                (question.attacker, found.blocks, self.hero)
            {
                let left = u32::from(hero.at.x < found.at.x);
                self.drawn.attacking = Some(Attacking {
                    object,
                    frame: frame + left,
                });
                self.draw(t);
                self.step_objects(t);
            }
            self.cursor.shown = true;
            self.ask(t, i);
            return;
        }
        self.gain(found.gain);
        if let Some(status) = &found.found {
            // Kind 6 asked until the tables' time from now, the chooser at once (1, 1, 1).
            self.found = Some(status.clone());
            self.asked = KIND_FOUND;
            self.end = t.saturating_add(self.rules.finds.found_ms);
            self.choose(t, true);
        }
        match found.taken {
            Some(object) => self.take(t, object, Gain::default(), Fade::Pickup),
            None => self.visited(t, i),
        }
    }

    /// A path's last node onto find `i`'s object, which blocks its tile `next` (E24 M4 T6, the
    /// reviewer's R5-1, *provisional*: `hero_move_step` 0x4805E0's blocked visit not read; design
    /// §5.18, a computer's walk that ends taking an object from beside has the object's node
    /// last, which takes no step): the node's arrow zeroed as a step's start does
    /// ([`Loop::mobilize`], 0x480B30), then the visit as a key's step's ([`Loop::visit_beside`]:
    /// a record's monster fought, a pile or an artifact taken).
    /// Since E24 M4 T6 (*provisional*) a record's node its walk visits from beside with nothing the
    /// map shows ([`Beside::Unshown`]: [`Loop::pass_by`]).
    fn last_node(&mut self, t: u32, direction: Direction, next: Pos, node: Beside) {
        self.path.retain(|(_, a)| a.at != next);
        match node {
            Beside::Find(i) => self.visit_beside(t, direction, next, i),
            Beside::Unshown => self.pass_by(t, direction, next),
        }
    }

    /// What a path's last node onto `next` takes in place of a step (E24 M4 T6): a find's visit
    /// from beside ([`Loop::beside`]), else on a record whose walk stops one short of its path
    /// ([`Move::stops`]) a visit the map does not show; none: a step.
    fn node(&self, next: Pos) -> Option<Beside> {
        if let Some(found) = self.beside(next) {
            return Some(Beside::Find(found));
        }
        self.record_walk()
            .is_some_and(Move::beside)
            .then_some(Beside::Unshown)
    }

    /// The record's walk under way, else its next (E24 M4 T6).
    fn record_walk(&self) -> Option<&Move> {
        let m = self.walking.map_or(self.next_move, |(m, _)| m);
        self.moves.as_ref()?.get(m)
    }

    /// A record's path's last node its walk visits from beside with nothing the map shows (E24 M4
    /// T6, *provisional*: a meeting, M5's screen; an object whose visit tells nothing Part A
    /// builds): as a find's visit from beside ([`Loop::visit_beside`]) the hero turned to it, its
    /// points spent, its slot and the minimap drawn; then the visit's end with nothing shown
    /// ([`Loop::visited`]'s for an object that blocks its tile), its events folded.
    fn pass_by(&mut self, t: u32, direction: Direction, next: Pos) {
        self.beside_start(t, direction, next);
        self.before_visit(t, false);
        self.visit_sound(t, Some(next));
        self.finish_beside(t);
        self.idle_message(t);
    }

    /// A visit from beside of the object on `at` begun ([`Loop::visit_beside`], [`Loop::pass_by`]):
    /// the mouse hidden; on one of the engine's walks (E24 M4 T4b1, design §5.14) a move onto the
    /// object's tile with no step, its points the move's (since E24 M4 T6, R5-1, a path's last
    /// node too, its walk under way: [`Loop::last_node`]); the hero lifted (the view centred on
    /// it and drawn) and turned `direction` but left on its tile, its standing group, frame 0 and
    /// (E24 M5 T9b, design §5.42) the step sound stopped (`visit_from_neighbour` 0x480240 does
    /// `hero_walk_end`'s work first, 0x480272 to 0x4802B3, so a path's walk to it falls silent
    /// before its box), the view drawn with it, its points spent, its slot and the minimap drawn.
    fn beside_start(&mut self, t: u32, direction: Direction, at: Pos) {
        self.cursor.shown = false;
        self.walked = true;
        if self.walking.is_none() {
            self.take_move(at);
        }
        self.step_on_record(at);
        if !self.lifted {
            self.lift(t, true);
            self.draw(t);
        }
        self.hero = self.hero.map(|hero| Hero {
            facing: direction,
            ..hero
        });
        self.stand();
        if let Some(sound) = &mut self.sound {
            sound.walk_end(t);
        }
        // Drawn so, before the visit's box (`view_draw_here`, `view_show_step`; E24 L1, recorded,
        // `find-pickups`, `find-full`).
        self.draw(t);
        self.step_objects(t);
        self.spend(t);
        self.draw_minimap();
        self.draw_slot();
    }

    /// The tile `at` where the map's facts have an entrance on it, the selected hero apart.
    fn entrance(&self, at: Option<Pos>) -> Option<hover::Tile> {
        let lifted = self.selection().map(|s| Selection { lifted: true, ..s });
        let (facts, at) = self.hover.as_ref().zip(at)?;
        let place = [i32::from(at.x), i32::from(at.y), i32::from(at.z)];
        facts.current(place, lifted).filter(|t| t.entrance)
    }

    /// A human's visit of the object on `at` begun (`visit_and_update` 0x4AAAA0, before
    /// `visit_object`; E24 M5 T9b, design §5.42): its sound by the tile's class (`visit_sound`
    /// 0x4AB410: a chest's `Chest.wav` with its box, an artifact's `Treasure.wav`, a mine's by
    /// its guards), the tile as the mouse-over's facts hold it now with the visiting hero lifted
    /// off its own (another hero or a boat there is what the tile records). Nothing on a tile
    /// that is no entrance, without a tile (no hero), or without the facts (*provisional*: a
    /// recording's without them).
    fn visit_sound(&mut self, t: u32, at: Option<Pos>) {
        let (Some(facts), Some(tile)) = (&self.hover, self.entrance(at)) else {
            return;
        };
        let guarded = tile
            .object
            .and_then(|o| facts.facts().contents.get(&o))
            .is_some_and(
                |c| matches!(c, hover::Content::Mine { guards, .. } if !guards.is_empty()),
            );
        if let Some(sound) = &mut self.sound {
            sound.visit_object(t, tile.class, guarded);
        }
    }

    /// The object `object` taken off the map (`remove_map_object` 0x4AABB0 between the view's
    /// draws of `visit_resource_pile` 0x4A4BE0 and `artifact_pickup_remove` 0x49E170; design
    /// §5.3): the palettes' cycling held, the view drawn and shown with it, the object removed,
    /// the pickup's sound (the viewer's own, [`pickup`]; since E24 M4 T2b2 part A2 by `fade`,
    /// `hero_loss_effect` 0x4ACBB0's: a monster's `killfade.82M`), the mouse hidden, the view
    /// drawn without it and the tables' rectangle dissolved into that in eight steps from now
    /// ([`Loop::dissolve_step`]), `gain` shown at its end.
    fn take(&mut self, t: u32, object: usize, gain: Gain, fade: Fade) {
        self.take_then(t, object, gain, fade, Then::Taken);
    }

    /// [`Loop::take`] with `then` after the dissolve (E24 M4 T4c: a computer's pickup).
    fn take_then(&mut self, t: u32, object: usize, gain: Gain, fade: Fade, then: Then) {
        self.draw(t);
        let before = Arc::new(self.drawn.clone());
        self.drawn.attacking = None;
        let taken = self.drawn.gone.len();
        let gone = Arc::make_mut(&mut self.drawn.gone);
        gone.push(object);
        gone.sort_unstable();
        gone.dedup();
        self.hover_off(&[object]);
        if let Then::Freed(after) = &then {
            self.let_out(t, after);
        }
        let n = self.pickup_pick(taken);
        let name = match fade {
            Fade::Pickup => pickup(&self.rules.finds, n),
            Fade::Killfade => Some(self.rules.finds.killfade.as_str()),
        };
        if let (Some(sound), Some(name)) = (&mut self.sound, name) {
            sound.effect(t, name);
        }
        self.dissolve(t, before, gain, true, then);
    }

    /// The view's middle dissolved from `before` into the view as last drawn, from `t`
    /// (`screen_dissolve` 0x602DC0, [`Loop::dissolve_step`]): the mouse hidden, the palettes'
    /// cycling held when it `holds`, `gain` shown at its end and `then` after it.
    ///
    /// The mouse is hidden by a count (`mouse_hide` 0x50D540): after a computer's it is as before
    /// (its steps in sight hide it to its turn's end). On another player's turn in a server's view
    /// nothing dissolves (`network_map_message` 0x482010; E24 M8 T11), but a hero beaten in the
    /// viewer's own battle.
    fn dissolve(&mut self, t: u32, before: Arc<Draw>, gain: Gain, holds: bool, then: Then) {
        let shown = self.cursor.shown;
        self.cursor.shown = false;
        let [x, y, w, h] = self.rules.finds.dissolve.map(i64::from);
        self.dissolve_over(
            t,
            Dissolving {
                start: t,
                before,
                shown,
                from: None,
                rect: [x, y, x + w, y + h],
                step_ms: self.rules.finds.dissolve_ms,
                queued: Vec::new(),
                gain,
                holds,
                then,
            },
        );
    }

    /// A dissolve under way from `t` ([`Loop::dissolve_step`]): its first step shown at once.
    fn dissolve_over(&mut self, t: u32, dissolving: Dissolving) {
        self.dissolving = Some(dissolving);
        self.dissolve_step(t);
    }

    /// A dissolve's end (E24 M4 T2a2 part B, T2d2): an object taken shows its gain, the levels its
    /// experience reaches, then the key's step's end; a boarding's step goes on (its animation onto
    /// the boat, the actions given meanwhile waiting in the walk's queue); a landing's visit ends
    /// with `visit_and_update`'s redraws, then the walk's end; then the actions given meanwhile.
    fn dissolved(&mut self, t: u32, dissolving: Dissolving) -> Result<(), Unplayable> {
        let Dissolving {
            before,
            shown,
            from,
            rect,
            mut queued,
            gain,
            then,
            ..
        } = dissolving;
        match then {
            // A computer's pickup or landing: its turn on in the dissolve's last millisecond.
            Then::Ai | Then::AiLanded => {
                self.cursor.shown = shown;
                return self.ai_on(t).map(|_| ());
            }
            Then::Defended => return self.defended_left(t),
            // A computer's boarding: its step's animation onto the boat, its turn on.
            Then::AiBoard(to, single) => {
                self.cursor.shown = shown;
                self.ai_animate(t, to, single);
                return self.ai_on(t).map(|_| ());
            }
            Then::Lost(fallen) => self.left_map(t, queued, fallen)?,
            Then::Dismissed(after) => {
                self.draw_minimap();
                self.draw_lists();
                self.town_after(t, &after);
                self.draw_lists();
                self.draw(t);
                self.cursor.shown = true;
                // MCL-Q22 (b): over the view the mouse's tile looked at again, its hint of before
                // the screen gone with the hero (off the view [`Loop::hint_again`]'s).
                if self.rules.bugs == Bugs::Fixed && self.rules.over_view(self.pointer) {
                    self.look_again();
                }
                return self.resume(t, queued);
            }
            Then::Beaten(find, defender) => {
                self.draw_minimap();
                self.draw_lists();
                match defender {
                    Defender::Town(town, colour) => self.captured(t, find, town, colour),
                    Defender::Hero | Defender::Garrison(..) => self.visited(t, find),
                }
                self.flushed(&mut queued);
                return self.resume(t, queued);
            }

            Then::Resume => {
                // A draw's monster taken after the hero: the walk's end's request after it (E24
                // M5 T6a, MCL-Q47).
                self.walk_end_music(t);
                self.cursor.shown = true;
                self.resume(t, queued)?;
            }
            Then::Taken | Then::Visited(_) | Then::Freed(_) => {
                // A freed hero's list drawn and the whole screen shown (`hero_list_update` with
                // −1, 1, 1 at 0x4A4218; E24 L1).
                if matches!(then, Then::Freed(_)) {
                    self.draw_lists();
                }
                // A monster a battle took off where the walk stopped (E24 M5 T13, design §5.54:
                // the fifth hand test's cursor unseen after the Griffins' fight): the dissolve's
                // end shows the mouse again, as the original's dissolves do (the mouse hidden,
                // `screen_dissolve` 0x602DC0, the mouse shown: design §5.3's pile, §5.23's
                // `killfade.82M`). The walk ended at the battle, so nothing later shows it; a
                // walk's pickup stays hidden until the walk's end shows it (the original's hide
                // count), as before.
                if matches!(then, Then::Visited(_)) {
                    self.cursor.shown = true;
                }
                self.gain(gain);
                // The levels its experience reaches (E24 M4 T2c: a chest's after its removal,
                // `level-up-twice` at 1980), the step's end after them; since E24 M5 T6a a
                // monster a battle took off where the walk stopped: the visit's end after them.
                let after = match then {
                    Then::Visited(i) => After::Visited(i),
                    _ => After::Step(core::mem::take(&mut queued)),
                };
                match self.level_up(t, after)? {
                    Some(After::Step(steps)) => {
                        self.finish_beside(t);
                        queued = steps;
                    }
                    Some(After::Visited(i)) => {
                        self.visited(t, i);
                        self.flushed(&mut queued);
                    }
                    _ => return Ok(()),
                }
                self.resume(t, queued)?;
            }
            Then::Board(boarding) => {
                let Boarding {
                    mut moving,
                    next,
                    single,
                } = *boarding;
                for action in queued {
                    wait_in(&mut moving, action, self.rules.bugs);
                }
                self.animate(t, moving.direction, next, single);
                self.stride_drawn(t, single);
                if let Some(queued) = self.carry_on(t, moving) {
                    self.resume(t, queued)?;
                }
            }
            Then::Landed(key) => {
                self.updated(t);
                self.walk_done(t, key);
                if key && !self.can_move_on() {
                    self.stuck(t);
                }
                // What a walk's end tells on its last tile (E24's soak: a monster that attacks the hero as
                // he lands, whose battle never showed, so that the turn could not end; an event).
                if self.find_here().is_some() && self.tell_find(t) {
                    queued.clear();
                } else {
                    self.walk_end_music(t);
                }
                self.resume(t, queued)?;
            }
            Then::Summoned(cast, boat) => {
                // The new picture copied back, its rectangle shown (E17 design §7.25): the screen
                // the view without the boat there, as shown before elsewhere; the back buffer that
                // view whole.
                let back = Arc::new(self.drawn.clone());
                self.drawn.dissolve = Some(Dissolve {
                    before,
                    from,
                    rect,
                    step: DISSOLVE_DONE,
                });
                self.arrive(t, cast, boat, Some(back), queued);
            }
            // The cast's wait for its spell's sound (E24 M6 T9, `sounding`), then its end.
            Then::Cast(cast) => {
                // The view shown with the objects' step when due (`view_show_step`), before it.
                self.step_objects(t);
                self.wait_sample(t, queued, Sounded::Summoned(cast))?;
            }
            Then::Scuttled(cast) => {
                self.drawn.dissolve = Some(Dissolve::ended(before, from, rect));
                // MCL-Q290 (b) (the user, 2026-12-22): play sets the adventure cursor back once
                // the boat is sunk, as at a cast's box's close (MCL-Q217 (b)); the original leaves
                // the dialog's until the mouse reaches another tile ([`Bugs::Original`], the
                // comparisons').
                if self.rules.bugs == Bugs::Fixed {
                    self.set_cursor(CURSOR_TYPE, self.rules.arrow);
                }
                self.wait_sample(t, queued, Sounded::Scuttled(cast))?;
            }
            Then::Relocated(cast) => {
                self.drawn.dissolve = Some(Dissolve::ended(before, from, rect));
                self.wait_sample(t, queued, Sounded::Relocated(cast))?;
            }
            Then::Leapt(find) => {
                self.drawn.dissolve = Some(Dissolve::ended(before, from, rect));
                return self.wait_sample(t, queued, Sounded::Leapt(find));
            }
        }
        Ok(())
    }

    /// Battle `battle` handed over at `t` (E24 M4 T5b1; a `switch`'s or a walk's end's plain cut,
    /// [`Loop::battles`]); live, one whose result the host has not given asked of it (E24 M5 T6a,
    /// design §5.33: [`Loop::battle_asked`]).
    fn battle_over(&mut self, t: u32, battle: u32, switch: bool) {
        self.battles.push((t, battle));
        let asked = BattleAsked {
            at: t,
            battle,
            switch,
            hidden: false,
        };
        ask_battle(self.host.as_deref(), &mut self.battle_asked, asked);
        clock::ran_through(&self.ran, self.turn_timer.as_mut(), battle);
    }

    /// Whether a find's fight is battle `battle` (E24 M5 T6a, live; since E24 M5 T6e3 a record's
    /// too, design §5.37: a monster's zone entered, an event's guards): its switch hands it over,
    /// not the walk's end that began it.
    fn fights_here(&self, battle: u32) -> bool {
        self.finds
            .iter()
            .any(|f| f.fight.as_ref().is_some_and(|f| f.battle == battle))
    }

    /// A battle's start at `t` (E24 M5 T1a, design §5.22): `adventure_hero_stop` with 0, 1
    /// (`monster_battle` 0x4AC593, `adventure_battle` 0x4AD54E): a lifted hero put back on its
    /// tile (its standing group, frame 0), the view drawn and shown at once, then the objects
    /// stepped when due (0x4177D3). The original does nothing for a hero not lifted; here every
    /// battle comes from a visit from beside, which lifted it ([`Loop::beside_start`]). The hero
    /// stands on its tile, drawn without pass 9's blend, until the map's return lifts it
    /// ([`Loop::after_battle`]).
    fn battle_stop(&mut self, t: u32) {
        self.lifted = false;
        self.stand();
        self.keep_hero();
        self.draw(t);
        self.step_objects(t);
    }

    /// A battle's switch begun at `t` by find `i`'s visit (E24 M4 T5b2, design §5.19, §5.21,
    /// *provisional*): the busy cursor, the screen as it shows faded out from now
    /// ([`Loop::switch_step`]), the battle listed as handed over by the switch.
    fn switch_out(&mut self, t: u32, i: usize, fight: Fight, rest: Option<Box<Answer>>) {
        // A hidden battle (E24 M8 T6c, design-m8 §8.39): no fade, nothing drawn; handed over to
        // the host at once (live: its questions and its result told back), its boxes over the map
        // ([`Loop::hidden_step`]).
        if fight.hidden.is_some() {
            let due = self.asks_again(i);
            self.hidden_out(t, (i, due), fight, rest);
            return;
        }
        self.set_cursor(DEFAULT_CURSOR, self.rules.busy);
        self.cursor.shown = false;
        self.switched.push(fight.battle);
        self.due = self.asks_again(i);
        self.switching = Some(Switching {
            phase: Phase::Out,
            start: t,
            before: Arc::new(self.drawn.clone()),
            find: i,
            fight,
            rest,
            hidden: Hidden::default(),
            answered: 0,
        });
    }

    /// A battle's switch's turn at `t` (E24 M4 T5b2, design §5.19, §5.21; recorded, `battle-*`):
    /// the map's fade out's shifts 1 and 2 of the screen as it showed, 50 ms apart, then at the
    /// black the combat cursor and the battle's fade in at once, its shifts 2, 1 and the battle
    /// whole 50 ms apart (the battle handed over then: [`Loop::battles`]); from its result's OK the
    /// battle's fade out likewise, then at the black the map back (the whole screen drawn, the
    /// mouse-over again, the adventure cursor) and faded in likewise; at its end the battle's
    /// result on the map ([`Loop::after_battle`]).
    fn switch_step(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(switching) = &self.switching else {
            return Ok(());
        };
        if switching.phase == Phase::Hidden {
            self.hidden_step(t);
            return self.hidden_end(t);
        }
        let since = t.saturating_sub(switching.start);
        let steps = since / FADE_MS;
        if since == 0 || since % FADE_MS != 0 {
            return Ok(());
        }
        let battle = Some(switching.fight.battle);
        let shift = |s: u32| u8::try_from(s).unwrap_or(FADE_BLACK);
        match switching.phase {
            Phase::Out if steps < 3 => {
                let mut faded = (*switching.before).clone();
                faded.switch = Some(Switch {
                    battle: None,
                    shift: shift(steps),
                    ended: false,
                });
                self.drawn = faded;
            }
            Phase::Out => {
                self.set_cursor(BATTLE_CURSOR, self.rules.battle_cursor);
                self.cursor.shown = true;
                self.drawn.switch = Some(Switch {
                    battle,
                    shift: 2,
                    ended: false,
                });
                self.rephase(t, Phase::In);
            }
            Phase::In if steps < 2 => {
                self.drawn.switch = Some(Switch {
                    battle,
                    shift: shift(2 - steps),
                    ended: false,
                });
            }
            Phase::In => {
                self.drawn.switch = Some(Switch {
                    battle,
                    shift: 0,
                    ended: false,
                });
                let (n, winner) = (switching.fight.battle, switching.fight.winner);
                self.whole = Some((t, winner));
                self.battle_over(t, n, true);
                self.rephase(t, Phase::Battle);
            }
            Phase::Battle | Phase::Hidden => {}
            Phase::Back if steps < 3 => {
                self.drawn.switch = Some(Switch {
                    battle,
                    shift: shift(steps),
                    ended: true,
                });
            }
            Phase::Back => self.map_back(t),
            Phase::Map if steps < 2 => {
                self.drawn.switch = Some(Switch {
                    battle: None,
                    shift: shift(2 - steps),
                    ended: false,
                });
            }
            Phase::Map => {
                self.drawn.switch = None;
                // The switch under way (always: this is its turn) ends.
                self.switching
                    .take()
                    .map(|switching| self.after_battle(t, switching))
                    .transpose()?;
            }
        }
        Ok(())
    }

    /// Whether the walk's end asks for the terrain's music again after the battle of find `i`'s
    /// visit (E24 M5 T6a, design §5.33, MCL-Q47, read; [`By`]): a click's walk after every visit
    /// (0x408141); a key's step after its step (0x40908D), so after a battle inside the step
    /// ([`in_step`]) but not after its visit's (0x4090A9: a monster attacked, a mine's guards; the
    /// tune plays out, then silence, read, not observed); Space's visit never (0x408E65).
    fn asks_again(&self, i: usize) -> Due {
        let asks = match self.by {
            By::Walk => true,
            By::Key => self.finds.get(i).is_some_and(in_step),
            By::Space => false,
        };
        if asks { Due::Battle } else { Due::None }
    }

    /// A walk or a step over at `t`, its visit still to come (E24 M7 T9, design-m7 §7.102; read):
    /// a click's walk asks for the terrain's music after the visit (`visit_and_update` at
    /// 0x4080E9, which runs its town screen, its dialogs and its battles, then 0x408153:
    /// [`Loop::walk_end_music`]); a key's step before it (0x40908D, the visit at 0x4090A9), but
    /// after one `inside` the step ([`in_step`]); Space's visit never asks. Heard where a window's
    /// track plays over the map since ([`Sound::walk_music`]).
    fn before_visit(&mut self, t: u32, inside: bool) {
        match self.by {
            By::Key if !inside => {
                if let Some(sound) = &mut self.sound {
                    sound.walk_music(t);
                }
            }
            By::Walk | By::Key => self.due = Due::Visit,
            By::Space => {}
        }
    }

    /// Whether the visit the walk's end is about to tell ([`Loop::tell_find`]) runs inside its
    /// last step ([`in_step`]; E24 M7 T9): not one told before or answered.
    fn inside(&self) -> bool {
        self.find_here().is_some_and(|i| {
            let again = self.finds[i].ask.is_some() || !self.told.contains(&i);
            in_step(&self.finds[i]) && again && !self.answered.contains(&i)
        })
    }

    /// The walk's end's request of the terrain's music (0x408153, MCL-Q47 read), once, where its
    /// visit is over (E24 M7 T9; E24 M5 T6a, design §5.33, after a battle's alone): nothing
    /// visited, its boxes closed, its window's or its town screen's close, a taken object's
    /// dissolve, a level-up's dialogs, after a battle the map faded in and its monster dissolved, a
    /// lost hero's next choice. After a battle the result's tune fades out for it
    /// ([`Sound::again`]), else a window's track that plays since ([`Sound::walk_music`]).
    fn walk_end_music(&mut self, t: u32) {
        let due = core::mem::take(&mut self.due);
        if let Some(sound) = &mut self.sound {
            match due {
                Due::None => {}
                Due::Visit => sound.walk_music(t),
                Due::Battle => sound.again(t),
            }
        }
    }

    /// The switch's next phase from `t`.
    fn rephase(&mut self, t: u32, phase: Phase) {
        if let Some(switching) = &mut self.switching {
            switching.phase = phase;
            switching.start = t;
        }
    }

    /// A hidden battle begun at `t` by find `i`'s visit (or a defended one's, E24 M8 T6b1) with
    /// `fight` (E24 M8 T6c, design-m8 §8.39, [`Phase::Hidden`]): no fade and nothing drawn, the
    /// battle handed over to the host at once (live: its questions told back, its result given),
    /// the questions it told already its; the walk's end's request of the terrain's music still
    /// `due` after it.
    fn hidden_out(
        &mut self,
        t: u32,
        (i, due): (usize, Due),
        mut fight: Fight,
        rest: Option<Box<Answer>>,
    ) {
        let battle = fight.battle;
        let mut hidden = fight.hidden.take().unwrap_or_default();
        // The host's questions as it told them, then those the battle's end asks (E24 L4).
        let told = self.host.as_deref().map(|h| &h.hidden);
        let told = (told.into_iter().flatten())
            .filter(|(b, _)| *b == battle)
            .map(|(_, ask)| ask.clone());
        hidden.asks.splice(..0, told);
        self.due = due;
        self.switching = Some(Switching {
            phase: Phase::Hidden,
            start: t,
            before: Arc::new(self.drawn.clone()),
            find: i,
            fight,
            rest,
            hidden,
            answered: 0,
        });
        let asked = BattleAsked {
            at: t,
            battle,
            switch: true,
            hidden: true,
        };
        ask_battle(self.host.as_deref(), &mut self.battle_asked, asked);
        clock::ran_through(&self.ran, self.turn_timer.as_mut(), battle);
        self.hidden_step(t);
    }

    /// A hidden battle's turn at `t` (E24 M8 T6c, design-m8 §8.39, [`Phase::Hidden`]): while no
    /// box is open, its next question once asked opens over the map (the host's millisecond, a
    /// record's at once), else its result window once given and due, with its tune (`Cue::Music`:
    /// `battle_end`'s, the music's terrain asked again at the walk's end, [`Loop::walk_end_music`]).
    fn hidden_step(&mut self, t: u32) {
        self.clip_step(t);
        let Some(switching) = self.switching.as_ref().filter(|_| self.boxed.is_none()) else {
            return;
        };
        let (k, hidden) = (switching.answered, &switching.hidden);
        let result = || hidden.result.as_ref().filter(|r| r.at <= t);
        let opened = match hidden.asks.get(k) {
            Some(ask) => (ask.at <= t).then(|| (ask.dialog.clone(), Told::Hidden(k), None, None)),
            None => result().map(|r| {
                let track = Some(r.track.clone());
                (r.dialog.clone(), Told::HiddenResult, track, r.clip.clone())
            }),
        };
        let Some((dialog, told, track, clip)) = opened else {
            return;
        };
        if let (Some(sound), Some(track)) = (&mut self.sound, &track) {
            sound.tune(t, track);
        }
        // The mouse as the battle sets it (E24 L4, recorded: `after-hidden` at 100, `-whole` at 100
        // and 860): the busy cursor through its questions, the battle's pointer over the result.
        let (kind, frame) = match told {
            Told::HiddenResult => (BATTLE_CURSOR, self.rules.battle_cursor),
            _ => (DEFAULT_CURSOR, self.rules.busy),
        };
        self.open_box(dialog, told);
        self.set_cursor(kind, frame);
        self.clip_open(t, clip);
    }

    /// The hidden battle whose end came with no result window over at `t` (E24 L2, R-l2-2,
    /// [`Hidden::over`]; none expected: its record tells every one its fighter's): what the window's
    /// OK does, once no box of its is open and no question of its waits.
    fn hidden_end(&mut self, t: u32) -> Result<(), Unplayable> {
        let ended = |switching: &Switching| {
            let hidden = &switching.hidden;
            switching.phase == Phase::Hidden
                && hidden.asks.len() <= switching.answered
                && hidden.result.is_none()
                && hidden.over.is_some_and(|at| at <= t)
        };
        if self.boxed.is_none() && self.switching.as_ref().is_some_and(ended) {
            return self.hidden_told(t, 0);
        }
        Ok(())
    }

    /// A hidden battle's question `k` closed at `t` with its OK where `ok` (E24 M8 T6c): live, the
    /// answer the host's to play unless it played it ([`Loop::hidden_asked`]); the next box then.
    fn hidden_closed(&mut self, t: u32, k: usize, ok: bool) {
        let battle = self.switching.as_mut().map_or(0, |switching| {
            switching.answered = k + 1;
            switching.fight.battle
        });
        let given = (self.host.as_deref()).is_none_or(|h| h.hidden_answers.contains(&(battle, k)));
        if !given {
            self.hidden_asked = Some(HiddenAsked {
                at: t,
                battle,
                k,
                ok,
            });
        }
        self.hidden_step(t);
    }

    /// The battle's result window's OK at `t` (E24 M4 T5b2): its fade out from now.
    fn switch_back(&mut self, t: u32) {
        let battle = self.switching.as_ref().map(|s| s.fight.battle);
        self.drawn.switch = Some(Switch {
            battle,
            shift: 0,
            ended: true,
        });
        self.rephase(t, Phase::Back);
    }

    /// The map back at the black after the battle (`manager_run` 0x4B0C70, design §5.19): its
    /// palettes' cycling and objects' steps on again (*provisional*: the next cycle 20 ms on, as
    /// recorded), the whole screen drawn with the attack's picture cleared, the adventure cursor
    /// set but the mouse hidden until the fade in's end (E24 M5 T1a, design §5.22: shown after
    /// `manager_run`, 0x4AE30F), the hero on its tile as the battle's start left it, the fade
    /// in's first step at once.
    fn map_back(&mut self, t: u32) {
        // A computer's attack's cover gone (E24 M5 T6c: `covered_view_redraw` after the battle);
        // its cursor set after the fade in (`adventure_battle` 0x4AE302: recorded,
        // `seat-defend-*`'s at the fade in's end), not by the map's return. Under Blackout Computer
        // the turn's own again (E24 M8 T10, 0x40757B).
        self.covered = self.blackout_cover();
        self.palette_at = t.saturating_add(BACK_CYCLE_MS);
        let defended = self
            .switching
            .as_ref()
            .is_some_and(|s| s.fight.after == AfterBattle::Defended);
        if !defended {
            self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        }
        self.cursor.shown = false;
        // The hero with what the battle left it (E24 L4: recorded, `after-order`'s raised Skeletons at
        // 710, before the fade in).
        let left = self.switching.as_ref().filter(|_| !defended);
        if let Some((army, mana)) = left.map(|s| (s.fight.army, s.fight.mana)) {
            self.army_left(army, mana);
        }
        // Every item drawn (`adventure_full_update`): the lists, the chat's edit over the hint
        // (E24 M5 T6c: `seat-human-hero`'s hint from its click gone by the lists' draw at 1 830);
        // in a server's view the minimap (E24 M8 T10).
        self.draw_lists();
        if self.drawn.waiting {
            self.draw_minimap();
        }
        self.draw(t);
        self.drawn.switch = Some(Switch {
            battle: None,
            shift: 2,
            ended: false,
        });
        self.rephase(t, Phase::Map);
    }

    /// The selected hero back from a battle with the `army` and the `mana` it left it, each where told.
    pub(super) fn army_left(&mut self, army: Option<[Option<Stack>; 7]>, mana: Option<i32>) {
        if let Some(army) = army {
            self.army_now(army);
        }
        if let Some(mana) = mana {
            self.spend_mana(mana);
        }
    }

    /// The selected hero's army now `army`, by slot (E24 M5 T6a: after a battle, the engine's), in
    /// its windows and its choice's.
    fn army_now(&mut self, army: [Option<Stack>; 7]) {
        let kingdom = &mut self.kingdom;
        for status in [&mut kingdom.status, &mut kingdom.selection] {
            if let Some(Status::Hero(hero)) = status {
                hero.army = army;
            }
        }
        let chosen = self
            .selected_hero()
            .and_then(|i| self.chosen.heroes.get_mut(i));
        for chosen in chosen.into_iter().flatten() {
            chosen.status.army = army;
        }
        Arc::make_mut(&mut self.drawn.kingdom)
            .status
            .clone_from(&self.kingdom.status);
    }

    /// The hero screen's dismissal at its close at `t` (E24 M6 T3c1b, design-m6 §6.11; recorded
    /// since E24 M6 T9, §6.59: `dismiss`), `after` the screen's moves with the dismissed hero:
    /// `hero_screen_show` 0x4E19AA, the window manager's result 0x81, calls `hero_leave_game`
    /// 0x4D9EC0 with 1, 0 (the selected hero lifted first, the hero off its tile, its slot out of the kingdom's list drawn again
    /// at once, the player's selected hero −1 when it was the one; the lists here as the engine's
    /// view has them after, [`Loop::relist`]), then from the adventure map `hero_loss_effect`
    /// with 0 ([`Loop::lose`]: `killfade.82M`, the view's middle dissolved into the view without
    /// it), then [`Then::Dismissed`]: `minimap_redraw`, `hero_list_update` with −1, then the
    /// caller's whole update (`hero_move_loop` 0x408401: `adventure_full_update` with 1, 0;
    /// [`Loop::town_after`]). A hero the map does not hold leaves nothing to dissolve: the dissolve
    /// runs over the view as it is.
    fn dismissed(&mut self, t: u32, after: Arc<TownAfter>) {
        let index = after.dismissed.and_then(|id| self.standing_hero(id));
        // The selected hero lifted and the view centred on it unless it is already
        // (`mobilize_hero` 0x4D9FD9 with 0, 0, 1), so the picture dissolved shows it drawn once
        // more at half strength (pass 9; recorded); its path no longer shown (`path_cancel`
        // 0x4D9FE7 with 0, 0, 0: its destination kept).
        if self.hero.is_some() && !self.lifted {
            self.lift(t, true);
        }
        self.keep_path();
        self.path.clear();
        self.relist(&after, &[]);
        self.draw_lists();
        // The status bar empty until the dissolve's end (recorded, `dismiss`), not MCL-Q22's: the
        // hint of before the screen may name the hero that left.
        self.drawn.hint = Hint::Empty;
        self.draw(t);
        if let Some(index) = index {
            self.aim_lost(index);
            self.leave(index);
        }
        self.lose(t, Then::Dismissed(after));
    }

    /// `hero_loss_effect` 0x4ACBB0 with 0 (E24 M4 T2d2, design §5.7: a boat boarded or left):
    /// `killfade.82M`, the mouse hidden, the view's middle as the screen last showed it dissolved
    /// into the view drawn now, the palettes cycling on; `then` at its end. The view's draw
    /// chooses the status window, shown at once (E24 M4 T4b2: the date's frame stepped).
    fn lose(&mut self, t: u32, then: Then) {
        let before = self.drawn_over(t);
        if let Some(sound) = &mut self.sound {
            sound.effect(t, &self.rules.finds.killfade);
        }
        self.dissolve(t, before, Gain::default(), false, then);
    }

    /// The view drawn for a dissolve, and the screen it dissolves from: the screen as last shown
    /// with the status window that draw chose. The draw (`view_draw_here` 0x40F870, as
    /// `hero_loss_effect` 0x4ACBB0 and `summon_boat_cast` 0x41C8A0 call it) runs
    /// `adventure_view_draw`'s `status_window_choose` 0x40F861, and `status_date_update` 0x4511A0
    /// shows the date's step at once, outside the box dissolved (E24 M4 T4b2: `game-boats`'
    /// landing at 4250; since E24 M4 T6, the reviewer's R3-5, Summon Boat's two dissolves too).
    fn drawn_over(&mut self, t: u32) -> Arc<Draw> {
        let mut before = self.drawn.clone();
        self.draw(t);
        if before.kingdom.status != self.drawn.kingdom.status {
            Arc::make_mut(&mut before.kingdom)
                .status
                .clone_from(&self.drawn.kingdom.status);
        }
        Arc::new(before)
    }

    /// A dissolve's turn at `t` (`screen_dissolve` 0x602DC0; E17 design §7.25): step k shown at
    /// the start plus k times its step's time (0 the picture before, 7 the last before the
    /// view without the object); eight steps on, the view without it shown, the mouse shown, the
    /// step's end ([`Loop::finish`]) and the actions given meanwhile, then the idle step. Whether
    /// the dissolve is over.
    fn dissolve_step(&mut self, t: u32) -> bool {
        let Some(dissolving) = &self.dissolving else {
            return true;
        };
        let since = t.saturating_sub(dissolving.start);
        let step_ms = dissolving.step_ms.max(1);
        if since >= step_ms.saturating_mul(DISSOLVE_STEPS) {
            self.drawn.dissolve = None;
            return true;
        }
        if since % step_ms == 0 {
            self.drawn.dissolve = Some(Dissolve {
                before: Arc::clone(&dissolving.before),
                from: dissolving.from.clone(),
                rect: dissolving.rect,
                step: u8::try_from(since / step_ms).unwrap_or(0),
            });
        }
        false
    }

    /// A find's gain shown (E24 M4 T2a2, *provisional*: the engine's in time): the kingdom's
    /// resources, the resource bar drawn; the selected hero's primary skills, morale (−3 to 3; the
    /// week's seventh day's on that day) and luck (−3 to 3) in its windows and its army's new
    /// creatures (each the slot of its kind, else the first empty one; none with no room; since
    /// E24 M5 T4c play's slots as the record tells them, [`Gain::slotted`]), its spell points in
    /// the kingdom's list, the window shown drawn; since E24 M4 T2c its experience, which nothing
    /// shows (its levels: [`Loop::levels_due`]). Since E24 M6 T3a (MCL-Q65, *provisional*) play's
    /// [`Gain::shown`] sets the hero's primary skills, morale and luck after the sums (the
    /// engine's facts after the reply: an artifact's, a Leadership's), or with level-ups due after
    /// the gain waits for the last one's close ([`Loop::shown_due`]).
    fn gain(&mut self, gain: Gain) {
        // A record's visit's level-ups due with its experience (E24 M4 T6, the reviewer's R2-3:
        // the record's, any hero's).
        if gain.experience != 0
            && let Some(i) = self.leveling.take()
            && let Some(found) = self.finds.get(i)
        {
            self.due_levels.extend(found.levels.iter().cloned());
        }
        // The experience (E24 M4 T2c): the selected hero's when it is the one known.
        if gain.experience != 0 && self.index == self.experienced {
            self.experience = self
                .experience
                .map(|e| e.saturating_add_signed(gain.experience));
        }
        if gain.resources != [0; 7] {
            for (have, more) in self.kingdom.resources.iter_mut().zip(gain.resources) {
                *have = have.saturating_add(more);
            }
            // A clicked Shipyard's price: the original draws no resource bar after it (E24 M6 T9,
            // recorded, `shipyard-click` at 700; a slip, `timeline::shipyards`).
            if self.shipyard.is_none() || self.rules.bugs == Bugs::Fixed {
                Arc::make_mut(&mut self.drawn.kingdom).resources = self.kingdom.resources;
            }
        }
        if gain.mana != 0
            && let Some(i) = self.selected_hero()
            && let Some(hero) = self.kingdom.heroes.get_mut(i)
        {
            hero.mana = hero.mana.saturating_add(gain.mana);
            let mana = hero.mana;
            if let Some(drawn) = Arc::make_mut(&mut self.drawn.kingdom).heroes.get_mut(i) {
                drawn.mana = mana;
            }
            // A window with its own (a cast's, [`Loop::spend_mana`]) has them too.
            self.window_mana(|own| own.map(|_| mana));
        }
        let morale = gain.morale[usize::from(self.kingdom.date.day == 7)];
        let army = gain.army.iter().flatten().count() > 0 || gain.emptied != 0;
        let shown = match gain.shown {
            Some(shown) if !self.due_levels.is_empty() => {
                self.shown_due = Some(shown);
                None
            }
            shown => shown,
        };
        if gain.skills == [0; 4] && morale == 0 && gain.luck == 0 && !army && shown.is_none() {
            return;
        }
        let raise = |hero: &mut HeroStatus| {
            for (skill, more) in hero.skills.iter_mut().zip(gain.skills) {
                *skill = skill.saturating_add(more);
            }
            hero.morale = hero.morale.saturating_add(morale).clamp(-3, 3);
            hero.luck = hero.luck.saturating_add(gain.luck).clamp(-3, 3);
            if let Some(shown) = shown {
                hero.skills = shown.skills;
                hero.morale = shown.morale;
                hero.luck = shown.luck;
            }
            if gain.slotted {
                // Play's: each slot's stack as the record tells it (E24 M5 T4c), an emptied one
                // emptied (E24 M6 T1c2).
                for (slot, (held, now)) in hero.army.iter_mut().zip(gain.army).enumerate() {
                    if now.is_some() || gain.emptied & (1 << slot) != 0 {
                        *held = now;
                    }
                }
            } else {
                for stack in gain.army.iter().flatten() {
                    joined(&mut hero.army, *stack);
                }
            }
        };
        let kingdom = &mut self.kingdom;
        for status in [&mut kingdom.status, &mut kingdom.selection] {
            if let Some(Status::Hero(hero)) = status {
                raise(hero);
            }
        }
        if let Some(Some(chosen)) = self
            .selected_hero()
            .and_then(|i| self.chosen.heroes.get_mut(i))
        {
            raise(&mut chosen.status);
        }
        Arc::make_mut(&mut self.drawn.kingdom)
            .status
            .clone_from(&self.kingdom.status);
    }

    /// The cast button's command (`adventure_cast_open` 0x41C2F0; E24 M4 T2d3, design §5.8,
    /// *provisional*): the selected hero lifted and centred, the whole screen shown when it was
    /// not (`mobilize_hero` with 0, 0, 1: its lists' redraw leaving the status bar empty,
    /// MCL-Q22), the view drawn and shown with the objects' step when due (`view_show_step`), the
    /// adventure cursor; then the spell book, modal ([`Loop::book_act`]; its screens are M5's).
    /// Not built past the casts a recording gives ([`Start::casts`]); live (the window) nothing,
    /// in play since E24 M5 T4c the spell book's notice ([`Loop::screen`]). Since E24 M6 T5c2
    /// (design-m6 §6.22) in play with a host that takes it ([`Hosted::books`]) the book asked of
    /// it ([`Loop::book_asked`]) after the opening's steps, unless the host closed the one asked
    /// at `t` already; with no hero selected nothing (0x41C31D: the command's end).
    fn cast_open(&mut self, t: u32) -> Result<(), Unplayable> {
        let hosted = self.live && self.host.as_ref().is_some_and(|h| h.books);
        if hosted {
            let Some(place) = self.selected_hero() else {
                return Ok(());
            };
            if !self.host.as_ref().is_some_and(|h| h.closed.contains(&t)) {
                self.book_asked.get_or_insert(BookAsked { at: t, place });
            }
        } else if self.live || self.next_cast >= self.casts.len() {
            return self.screen(Unplayable::Command(panels::id::CAST), Notice::Book);
        }
        // The hero's points memory holds (a recording's `points`, E24 M6 T5d2a: written after the
        // live part was read), which the lists' redraw shows under the book (`cast-portal-tired`'s
        // movement bar at the book's close).
        self.spend(t);
        if !self.lifted {
            self.lift(t, true);
        }
        self.draw(t);
        self.step_objects(t);
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        // A recording's book until its cast's click ([`Loop::book_act`]); a hosted one the host's.
        self.book = !hosted;
        Ok(())
    }

    /// An action while the spell book is open (`spell_book_proc` 0x59D429 with the adventure
    /// bookmark; E24 M4 T2d3, *provisional*: the book is M5's): a click on a spell's place closes
    /// it with that spell and casts it, the next of [`Start::casts`], which must be given at the
    /// click's millisecond; since E24 M6 T5f1 (design-m6 §6.29) a box key's press (Escape's,
    /// Enter's) closes it with no spell when that cast is the book's close
    /// ([`crate::casts::CLOSED`]); every other input is dropped, the mouse's point read.
    fn book_act(&mut self, t: u32, action: Action, fresh: bool) -> Result<(), Unplayable> {
        if fresh && let Some(at) = action.point() {
            self.pointer = at;
        }
        let closes = self
            .casts
            .get(self.next_cast)
            .is_some_and(|c| c.at == t && c.spell == CLOSED);
        match action {
            Action::Click(_) => self.book_close(t),
            Action::BoxKey(_) if closes => self.book_close(t),
            _ => Ok(()),
        }
    }

    /// The book closed at `t` by its answer, the next of [`Start::casts`], which must be given at
    /// that millisecond (a recording's click or key, play's host's close: [`Loop::dialog_gone`]):
    /// its spell cast ([`Loop::cast`]), or none ([`Loop::book_closed`]).
    fn book_close(&mut self, t: u32) -> Result<(), Unplayable> {
        let cast = self
            .casts
            .get(self.next_cast)
            .filter(|c| c.at == t)
            .cloned()
            .ok_or(Unplayable::Cast(t))?;
        self.next_cast += 1;
        self.book = false;
        // The book's last cursor stays until the cast's end: the default one's frame over its
        // place, where the mouse manager last drew it.
        [self.cursor.kind, self.cursor.frame] = [DEFAULT_CURSOR, self.rules.book];
        if cast.spell == CLOSED {
            return self.book_closed(t);
        }
        self.cast(t, cast)
    }

    /// The book closed with no spell (E24 M6 T5f1, design-m6 §6.29, *provisional*:
    /// `adventure_cast_open` 0x41C3C4's jump to its end on the window manager's 0x7801): nothing
    /// cast, nothing drawn but the screen under the book as it was (the map stood still), the
    /// adventure cursor where the mouse manager last drew one (recorded: `cast-escape`'s arrow at
    /// 300, as after Fly's cast), then the idle step, whose redraw has been due since the book
    /// opened (recorded: the objects stepping at the close).
    fn book_closed(&mut self, t: u32) -> Result<(), Unplayable> {
        [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, self.rules.arrow];
        self.idle_message(t);
        Ok(())
    }

    /// The spell the book answered cast (`adventure_cast_open` 0x41C3C4 on; E24 M6 T5d1,
    /// design-m6 §6.23, *provisional*: the recording's facts; since E24 M6 T5f1, design-m6 §6.29,
    /// in play the engine's, [`Loop::add_cast`]): a box shown ([`Loop::cast_told`]: the ground's
    /// refusals, Fly's and Summon Boat's, since T5d2a Town Portal's, design-m6 §6.24, since T5f1
    /// Visions' 66), else Summon Boat's boat ([`Loop::summon`]), Fly's and Water Walk's level
    /// ([`Loop::cast_level`], since T5f1 Disguise's alike), since T5d2b1 Town Portal's landing
    /// below Advanced ([`Loop::relocate`], design-m6 §6.25).
    fn cast(&mut self, t: u32, cast: Cast) -> Result<(), Unplayable> {
        // Town Portal's town list from Advanced (E24 M6 T5e part B, design-m6 §6.28).
        if cast.spell == TOWN_PORTAL && cast.gate.is_some() && cast.told.is_none() {
            return self.gate_open(t, cast);
        }
        // Dimension Door's and Scuttle Boat's target dialog (E24 M6 T5e, design-m6 §6.27) unless
        // a box comes before it: the ground's, the door's without points or casts left.
        let before = |b| {
            matches!(
                b,
                CastBox::Cursed | CastBox::Garrison | CastBox::Tired | CastBox::DoorsUsed
            )
        };
        if matches!(cast.spell, DIMENSION_DOOR | SCUTTLE_BOAT)
            && !cast.told.and_then(CastBox::of_record).is_some_and(before)
        {
            self.target_open(t, cast);
            return Ok(());
        }
        if let Some(record) = cast.told {
            return self.cast_told(t, cast, record);
        }
        match cast.spell {
            SUMMON_BOAT => self.summon(t, cast),
            FLY | WATER_WALK | DISGUISE => self.cast_level(t, &cast),
            TOWN_PORTAL => self.relocate(t, cast),
            VIEW_EARTH | VIEW_AIR => self.world_closed(t, &cast),
            _ => Err(Unplayable::Spell(cast.spell)),
        }
    }

    /// The view of the world closed (E24 M6 T6g, design-m6 §6.47, *provisional*: View Earth's and
    /// View Air's cast, `adventure_spell` 0x41C5DE and 0x41C68F: the window the host's, opened at
    /// the book's close, this its own close): the selected hero back on its tile
    /// (`adventure_hero_stop`, before the window), the whole screen updated and shown
    /// (`adventure_full_update` with 1, 0: the lists, the status window built, the view and the
    /// minimap, on which nothing of the window's stays), then the cost spent (its slot of the hero
    /// list drawn) and `status_window_choose` with 1, 1, 1; the adventure cursor, which the window
    /// set (0x5FC425), then the idle step. Since E24 M6 T9 the plain view's too ([`Cast::world`]:
    /// V's, no cost).
    fn world_closed(&mut self, t: u32, cast: &Cast) -> Result<(), Unplayable> {
        // On another player's turn (V's alone, *provisional*) the status window keeps the turn's
        // panel, as the underground's key.
        let waiting = self.drawn.waiting;
        self.put_back();
        self.draw_lists();
        if !waiting {
            self.choose(t, true);
        }
        self.draw_minimap();
        self.draw(t);
        if cast.spent.is_some() {
            if !cast.spends_at(t) {
                return Err(Unplayable::Cast(t));
            }
            self.spend_mana(cast.mana);
            self.choose(t, true);
        }
        self.options_over(t);
        [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, self.rules.arrow];
        self.idle_message(t);
        Ok(())
    }

    /// A cast's target dialog opened (E24 M6 T5e, design-m6 §6.27: `door_target_create`
    /// 0x4916F0, `scuttle_target_create` 0x491AF0, an 800 × 600 dialog holding one area over the
    /// view, run modal): nothing drawn of its own, the book's last cursor kept until a move, the
    /// window manager's answer −1 (no cell taken); its first turn in the click's millisecond
    /// (recorded: the objects' step at 300, the next one strictly past the deadline, at 361).
    fn target_open(&mut self, t: u32, cast: Cast) {
        self.targeting = Some(Targeting {
            index: self.next_cast.saturating_sub(1),
            cast: Box::new(cast),
            accept: false,
        });
        self.target_step(t);
    }

    /// The target dialog's turn (`door_target_proc` 0x491900's first test, the scuttle's alike):
    /// past the frame's deadline the view drawn and shown with the objects' step
    /// (`view_draw_here`, `view_show_step`), strictly past it where the map's idle step takes it
    /// at the deadline itself.
    fn target_step(&mut self, t: u32) {
        if t > self.frame_at {
            self.draw(t);
            self.step_objects(t);
        }
    }

    /// An action while the target dialog shows (E24 M6 T5e, design-m6 §6.27): the mouse's move
    /// over the view to another cell than the one the manager holds (+0xEC, +0xF0, the original's
    /// screen point / 32: [`Rules::column_at`]) sets the cursor, the spell's own frame over a tile
    /// it takes ([`Loop::target_takes`]: the window manager's +0x38 1), else the adventure arrow
    /// (0); off the view every move sets the arrow and takes nothing. The left button's press (a
    /// click's) on a cell taken closes the dialog with it ([`Loop::target_chosen`]); the right
    /// button's press and Escape close it cancelled ([`Loop::target_cancelled`]); every other
    /// input nothing.
    fn target_act(
        &mut self,
        t: u32,
        mut targeting: Targeting,
        action: Action,
        fresh: bool,
    ) -> Result<(), Unplayable> {
        if fresh && let Some(at) = action.point() {
            self.pointer = at;
        }
        if let Action::Pointer(at) | Action::Click(at) | Action::Press(at) | Action::Release(at) =
            action
        {
            self.target_moved(&mut targeting, at);
        }
        // Play's target asked of the host (E24 M6 T5f2): the dialog's closes wait for its answer.
        let asked = self.target_asked.is_some();
        match action {
            Action::Click(_) | Action::Press(_) if targeting.accept && !asked => {
                // The cell taken (the mouse's move set it): a tile of the map.
                let [c, r] = self.column.unwrap_or_default();
                let byte = |v: i32| u8::try_from(v).unwrap_or(u8::MAX);
                let tile = Pos {
                    x: byte(self.view.x.saturating_add(c)),
                    y: byte(self.view.y.saturating_add(r)),
                    z: self.view.z,
                };
                match self.target_answer(t, (targeting.index, &targeting.cast), tile) {
                    Some(cast) => self.target_chosen(t, cast),
                    None => {
                        self.targeting = Some(targeting);
                        Ok(())
                    }
                }
            }
            Action::RightPress | Action::BoxKey(Key::Cancel) if !asked => {
                self.target_cancelled(t, *targeting.cast)
            }
            _ => {
                self.targeting = Some(targeting);
                Ok(())
            }
        }
    }

    /// The cast the choice of `target` at `t` closes the dialog or list with (E24 M6 T5f2,
    /// design-m6 §6.30): a recording's own; play's the host's answer in the cast's place `index`
    /// once given ([`Loop::add_target`]), else none, the target asked of the host (once).
    fn target_answer(
        &mut self,
        t: u32,
        (index, cast): (usize, &Cast),
        target: Pos,
    ) -> Option<Box<Cast>> {
        if !cast.played || cast.answered {
            return Some(Box::new(cast.clone()));
        }
        if let Some(given) = self.casts.get(index).filter(|c| c.answered) {
            return Some(Box::new(given.clone()));
        }
        self.target_asked.get_or_insert(TargetAsked {
            at: t,
            cast: index,
            target,
        });
        None
    }

    /// The target dialog's mouse move to `at` (`door_target_proc` 0x4919C3 on): the cursor's
    /// type and frame set at once, drawn where the mouse manager last drew it until the next poll
    /// (recorded: `cast-door-lands`' door cursor at 400 at the parked point, at the move's at 429).
    fn target_moved(&mut self, targeting: &mut Targeting, at: [i32; 2]) {
        if !self.rules.over_view(at) {
            targeting.accept = false;
            [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, self.rules.arrow];
            return;
        }
        let column = self.rules.column_at(at);
        if self.column == Some(column) {
            return;
        }
        self.column = Some(column);
        let tile = self.rules.tile_at(self.view, at);
        let spell = targeting.cast.spell;
        targeting.accept = self.target_takes(&targeting.cast, tile);
        let frame = match (targeting.accept, spell) {
            (false, _) => self.rules.arrow,
            (true, SCUTTLE_BOAT) => self.rules.cast.scuttle_cursor,
            (true, _) => self.rules.cast.door_cursor,
        };
        [self.cursor.kind, self.cursor.frame] = [CURSOR_TYPE, frame];
    }

    /// Whether the target dialog of `cast` takes the tile `at` (no fog test, no owner test):
    /// Scuttle Boat an empty boat there (class 8 with the entrance bit), Dimension Door a tile
    /// with neither an object's blocked bit (0x100) nor an entrance (0x1000: an object's visit,
    /// a hero standing there, an empty boat), the lifted caster's own tile free (`hero_hide`
    /// cleared it); off the map nothing (*provisional*: the original reads past it). In play
    /// (E24 M6 T5f2, design-m6 §6.30) the engine's targets ([`Cast::targets`]: `ADV-QUIRK-86`'s
    /// own tile under `faithful` alone).
    fn target_takes(&self, cast: &Cast, [x, y, z]: [i32; 3]) -> bool {
        if let Some(targets) = &cast.targets {
            return targets
                .iter()
                .any(|p| [i32::from(p.x), i32::from(p.y), i32::from(p.z)] == [x, y, z]);
        }
        let spell = cast.spell;
        let empty_boat = self
            .boats
            .empty
            .iter()
            .any(|b| [i32::from(b.at.x), i32::from(b.at.y), i32::from(b.at.z)] == [x, y, z]);
        if spell == SCUTTLE_BOAT {
            return empty_boat;
        }
        let selection = self.selection();
        let tile = self
            .hover
            .as_ref()
            .and_then(|h| h.current([x, y, z], selection));
        !empty_boat && tile.is_some_and(|tile| !tile.blocked && !tile.entrance)
    }

    /// The target dialog closed with the cell taken (`adventure_spell_cast` 0x41D1CB on,
    /// `scuttle_boat_cast` 0x41CE95 on; design-m6 §6.27, *provisional*: the recording's facts,
    /// the engine's from T5f): Dimension Door's target of the wrong kind its box (GENRLTXT 71,
    /// charged at its close), else the landing ([`Loop::relocate`] with the door's sound, the
    /// facts' `to` the tile clicked, else refused); Scuttle Boat's failed draw its box (338,
    /// charged at its close), else the boat taken off its tile and its box dissolved
    /// ([`Loop::scuttle`]).
    fn target_chosen(&mut self, t: u32, cast: Box<Cast>) -> Result<(), Unplayable> {
        let tile = self
            .column
            .map(|[c, r]| [self.view.x.saturating_add(c), self.view.y.saturating_add(r)]);
        match cast.told.and_then(CastBox::of_record) {
            Some(CastBox::DoorFailed) if cast.spell == DIMENSION_DOOR => {
                self.cast_told(t, *cast, 71)
            }
            Some(CastBox::ScuttleFailed) if cast.spell == SCUTTLE_BOAT => {
                self.cast_told(t, *cast, 338)
            }
            // Play's refusal (E24 M6 T5f2: one with no box of the original's; since E24 M6 T8
            // one with a box too, and (R4-7) a charged miss no box shows, its cost spent).
            _ if cast.played && cast.to.is_none() && cast.scuttled.is_empty() => {
                self.refused_cast(t, *cast)
            }
            Some(_) => Err(Unplayable::Spell(cast.spell)),
            None if cast.spell == DIMENSION_DOOR => {
                let at = cast.to.map(|p| [i32::from(p.x), i32::from(p.y)]);
                if at.is_none() || at != tile {
                    return Err(Unplayable::Cast(t));
                }
                self.relocate(t, *cast)
            }
            None => self.scuttle(t, cast, tile),
        }
    }

    /// Play's cast refused at the target chosen in its dialog or Town Portal's list (E24 M6 T8,
    /// design-m6 §6.50: by the engine, or by the host once the turn's time ran out): the
    /// original's box of the refusal, else closed free as the list's cancel.
    fn refused_cast(&mut self, t: u32, cast: Cast) -> Result<(), Unplayable> {
        match cast.told {
            Some(record) => self.cast_told(t, cast, record),
            None => self.cast_closed(t, &cast),
        }
    }

    /// The target dialog closed cancelled (GENRLTXT 732, free): Dimension Door's minimap drawn
    /// first (`minimap_redraw` 0x41D312), Scuttle Boat's not; the facts' box 732, else refused.
    fn target_cancelled(&mut self, t: u32, mut cast: Cast) -> Result<(), Unplayable> {
        // Play's cancel (E24 M6 T5f2): nothing reaches the engine, the box laid out with the cast
        // ([`Loop::add_cast`]).
        if cast.played && !cast.answered {
            cast.told = Some(CastBox::Cancelled.record());
        }
        if cast.told != Some(CastBox::Cancelled.record()) {
            return Err(Unplayable::Cast(t));
        }
        if cast.spell == DIMENSION_DOOR {
            self.draw_minimap();
        }
        self.cast_told(t, cast, CastBox::Cancelled.record())
    }

    /// Town Portal's town list from Advanced opened over the map in the click's millisecond (E24
    /// M6 T5e part B, design-m6 §6.28: `hero_relocate_spell` 0x41D563, `town_gate_dialog_create`
    /// 0x5C1AB0 and its run 0x5C2770, *provisional*: the towns the facts' `gate`, the engine's
    /// from T5f): the dialog laid out by the adapter ([`Start::cast_gates`], else refused) drawn
    /// and shown; the book's last cursor kept (recorded: none set), the input queue kept, the map
    /// standing still under it.
    fn gate_open(&mut self, _t: u32, cast: Cast) -> Result<(), Unplayable> {
        let open = self
            .next_cast
            .checked_sub(1)
            .and_then(|i| self.cast_gates.get(i))
            .cloned()
            .flatten()
            .ok_or(Unplayable::Spell(cast.spell))?;
        self.drawn.gate = Some(Arc::clone(&open));
        self.gating = Some(Gating {
            index: self.next_cast.saturating_sub(1),
            cast: Box::new(cast),
            open,
        });
        Ok(())
    }

    /// An action while Town Portal's town list shows (its modal loop, design-m6 §6.28): the
    /// mouse's moves, presses and releases and the dialog's keys (Enter its OK, Escape its
    /// Cancel) go to the dialog (`h3_ui::town_gate::Open`); a button pressed is drawn and shown
    /// with its sound, a row's press selects its town and draws the rows again, the bar scrolls
    /// them. The OK closes it with the town chosen ([`Loop::gate_chosen`]), the Cancel cancelled
    /// ([`Loop::gate_cancelled`]); every other message is dropped. The cursor keeps its picture,
    /// its point the mouse's at the next poll.
    fn gate_act(
        &mut self,
        t: u32,
        mut gating: Gating,
        action: Action,
        fresh: bool,
    ) -> Result<(), Unplayable> {
        if fresh && let Some(at) = action.point() {
            self.pointer = at;
        }
        // A click a press and a release, each a button's press with its sound.
        let halves = match action {
            Action::Click(at) => vec![Action::Press(at), Action::Release(at)],
            other => vec![other],
        };
        for half in halves {
            let mut open = (*gating.open).clone();
            let before = pressed(&open.window);
            let answer = match half {
                Action::Press(at) => open.press(at),
                Action::Release(_) | Action::RightRelease => open.release(),
                Action::Pointer(at) => open.moved(at),
                Action::BoxKey(key) => open.key(key, key_name(key)),
                Action::BoxKeyUp(key) => open.key_up(key_name(key)),
                _ => TownGateAnswer::Nothing,
            };
            let now = pressed(&open.window);
            if now.is_some() && now != before {
                self.press_sound(t);
            }
            match answer {
                TownGateAnswer::Nothing => {}
                TownGateAnswer::Changed => {
                    gating.open = Arc::new(open);
                    self.drawn.gate = Some(Arc::clone(&gating.open));
                }
                // Play's choice asked of the host (E24 M6 T5f2): until its answer the list's
                // closes change nothing but its buttons.
                TownGateAnswer::Ok(_) | TownGateAnswer::Cancel if self.target_asked.is_some() => {
                    gating.open = Arc::new(open);
                    self.drawn.gate = Some(Arc::clone(&gating.open));
                }
                TownGateAnswer::Ok(i) => {
                    // The row chosen is one of the list's towns.
                    let none = Pos { x: 0, y: 0, z: 0 };
                    let entrance = (gating.cast.gate.as_ref())
                        .and_then(|towns| towns.get(i))
                        .map_or(none, |town| town.entrance);
                    return match self.target_answer(t, (gating.index, &gating.cast), entrance) {
                        Some(cast) => self.gate_chosen(t, *cast, i),
                        // The list as its OK left it until the answer.
                        None => {
                            gating.open = Arc::new(open);
                            self.drawn.gate = Some(Arc::clone(&gating.open));
                            self.gating = Some(gating);
                            Ok(())
                        }
                    };
                }
                TownGateAnswer::Cancel => return self.gate_cancelled(t, &gating.cast),
            }
        }
        self.gating = Some(gating);
        Ok(())
    }

    /// Town Portal's town list closed by its OK with the town `chosen` (its place in the list):
    /// the dialog gone (the screen under it shown again), then the landing on its entrance as
    /// below Advanced ([`Loop::relocate`], `hero_relocate_spell` 0x41D798 on); the facts' `to`
    /// that town's entrance, else refused; play's answer with no landing (E24 M6 T8, design-m6
    /// §6.50: the engine or the host refused the town) its box, or the list closed free, as the
    /// target dialog's ([`Loop::refused_cast`]).
    fn gate_chosen(&mut self, t: u32, cast: Cast, chosen: usize) -> Result<(), Unplayable> {
        self.drawn.gate = None;
        if cast.played && cast.to.is_none() {
            return self.refused_cast(t, cast);
        }
        let entrance = cast
            .gate
            .as_ref()
            .and_then(|towns| towns.get(chosen))
            .map(|town| town.entrance);
        if entrance.is_none() || entrance != cast.to {
            return Err(Unplayable::Cast(t));
        }
        self.relocate(t, cast)
    }

    /// Town Portal's town list cancelled (the window manager's answer −1, 0x41D798: nothing
    /// shown, free): the dialog gone, the cast's end as a box's free one ([`Loop::cast_closed`]:
    /// `status_window_choose` with 1, 1, 1, the idle step, recorded: the objects' step due since
    /// the list opened); the book's cursor kept until a move. A cost spent in the facts refused.
    fn gate_cancelled(&mut self, t: u32, cast: &Cast) -> Result<(), Unplayable> {
        self.drawn.gate = None;
        if cast.spent.is_some() {
            return Err(Unplayable::Cast(t));
        }
        self.cast_closed(t, cast)
    }

    /// Find `i`'s Shipyard's boat dialog opened over the map in place of its `question`'s box
    /// (E24 M6 T6a, design-m6 §6.31: `shipyard_dialog` 0x5D2720's create and modal run, `open`
    /// as its run starts): drawn and shown, the cursor as it was (recorded: none set), the input
    /// queue emptied, the map standing still under it.
    fn shipyard_open(&mut self, i: usize, question: Question, open: Arc<ShipyardOpen>) {
        self.drawn.shipyard = Some(Arc::clone(&open));
        self.shipyarding = Some(Shipyarding {
            find: i,
            question: Box::new(question),
            open,
        });
        self.flush = true;
    }

    /// The boat dialog's procedure's other messages (0x5D25C3, design-m6 §6.31): at the frame
    /// deadline the boat's next frame, the dialog drawn again, the deadline on by the later of
    /// 100 ms (not the map's 180) and the lateness; the map's own deadline, so no objects' step
    /// under it (recorded:
    /// `shipyard-build`'s boat at 180, 280, …, 580, the view's next step at 680 after the close at
    /// 600).
    fn shipyard_step(&mut self, t: u32, mut shipyarding: Shipyarding) {
        if t >= self.frame_at {
            let late = t - self.frame_at;
            self.frame_at = self
                .frame_at
                .saturating_add(h3_ui::shipyard::STEP_MS.max(late));
            let mut open = (*shipyarding.open).clone();
            open.step();
            shipyarding.open = Arc::new(open);
            self.drawn.shipyard = Some(Arc::clone(&shipyarding.open));
        }
        self.shipyarding = Some(shipyarding);
    }

    /// An action while a Shipyard's boat dialog shows (its modal loop, design-m6 §6.31): the
    /// mouse's moves name the item under it in the status line (`h3_ui::shipyard::Open::hover`)
    /// and move a held button on or off; its presses and releases and its keys (Enter Build,
    /// Escape Cancel) go to its buttons, a button pressed drawn with its sound. Build answers the
    /// question's OK, Cancel its Cancel ([`Loop::answer`]), the dialog gone first (live, an answer
    /// the host has not given asked of it, as a hosted box's). The right button's release ends a
    /// button's hold as the left's (its own loop, design-m6 §6.63); every other message (the right
    /// button's among them: the procedure has none) is dropped.
    fn shipyard_act(
        &mut self,
        t: u32,
        mut shipyarding: Shipyarding,
        action: Action,
        fresh: bool,
    ) -> Result<(), Unplayable> {
        if fresh && let Some(at) = action.point() {
            self.pointer = at;
        }
        // A click a press and a release, each a button's press with its sound.
        let halves = match action {
            Action::Click(at) => vec![Action::Press(at), Action::Release(at)],
            other => vec![other],
        };
        for half in halves {
            let mut open = (*shipyarding.open).clone();
            let before = pressed(&open.window);
            // The mouse's move first (the procedure's kind 4): the status line.
            let hovered = half.point().is_some_and(|at| open.hover(at));
            let answer = match half {
                Action::Press(at) => open.press(at),
                Action::Release(_) => open.release(),
                Action::RightRelease if open.window.holds_mouse() => open.release(),
                Action::Pointer(at) => open.moved(at),
                Action::BoxKey(key) => open.key(key, key_name(key)),
                Action::BoxKeyUp(key) => open.key_up(key_name(key)),
                _ => ShipyardAnswer::Nothing,
            };
            let now = pressed(&open.window);
            if now.is_some() && now != before {
                self.press_sound(t);
            }
            let id = match answer {
                ShipyardAnswer::Build => boxes::OK,
                ShipyardAnswer::Cancel => boxes::CANCEL,
                ShipyardAnswer::Changed => {
                    shipyarding.open = Arc::new(open);
                    self.drawn.shipyard = Some(Arc::clone(&shipyarding.open));
                    continue;
                }
                ShipyardAnswer::Nothing => {
                    if hovered {
                        shipyarding.open = Arc::new(open);
                        self.drawn.shipyard = Some(Arc::clone(&shipyarding.open));
                    }
                    continue;
                }
            };
            // The dialog gone, then its answer (live, one the host has not given yet asked of it,
            // as a hosted box's: nothing shown until it is given).
            self.drawn.shipyard = None;
            return self.answer(t, shipyarding.find, *shipyarding.question, id);
        }
        self.shipyarding = Some(shipyarding);
        Ok(())
    }

    /// Scuttle Boat's boat sunk (`scuttle_boat_cast` 0x41CEEA on; design-m6 §6.27,
    /// *provisional*): the facts' one boat scuttled, the tile clicked (else refused), taken off
    /// its tile (`hero_hide`), the spell's sound, its box (Summon Boat's, [`Loop::boat_box`])
    /// saved, the view drawn without it and dissolved into it in eight steps; the cost at the
    /// dissolve's end ([`Loop::cast_end`]).
    fn scuttle(
        &mut self,
        t: u32,
        cast: Box<Cast>,
        tile: Option<[i32; 2]>,
    ) -> Result<(), Unplayable> {
        let &[at] = cast.scuttled.as_slice() else {
            return Err(Unplayable::Spell(cast.spell));
        };
        if !cast.boats.is_empty() || tile != Some([i32::from(at.x), i32::from(at.y)]) {
            return Err(Unplayable::Cast(t));
        }
        self.boats.empty.retain(|b| b.at != at);
        self.cast_reveals(&cast);
        self.spell_sound(t, &cast);
        let before = self.drawn_over(t);
        let dissolving = self.cast_dissolve(t, before, None, at, Then::Scuttled(cast));
        self.dissolve_over(t, dissolving);
        Ok(())
    }

    /// Scuttle Boat's end at its dissolve's (`scuttle_boat_cast` 0x41CFE3 on; design-m6 §6.27):
    /// the boat out of use, the sound waited for (E24 M6 T9, `sounding`), then the cost spent
    /// (the facts', at their millisecond, else refused: [`Loop::spend_mana`], the hero list's slot,
    /// MCL-Q14) and `adventure_cast_open`'s `status_window_choose` with 1, 1, 1; no view shown of
    /// its own (Summon Boat's `view_show_step`), no cursor set (recorded: `cast-scuttle`'s scuttle
    /// cursor over the map after it; play's is the adventure one from the dissolve's end on,
    /// MCL-Q290); then the actions given meanwhile and the loop's turn, whose idle redraw (due since 720) draws the
    /// view with the palettes as they stand (recorded: the lake's step of 800 shown at 864).
    fn scuttled(&mut self, t: u32, cast: &Cast, queued: Vec<Action>) -> Result<(), Unplayable> {
        if !cast.spends_at(t) {
            return Err(Unplayable::Cast(t));
        }
        self.spend_mana(cast.mana);
        self.choose(t, true);
        self.resume(t, queued)
    }

    /// A cast's box (design-m6 §6.23): the record one of [`CastBox`]'s, laid out
    /// ([`Start::cast_boxes`]), no boat moved; opened over the map in the click's millisecond
    /// (`message_box` 0x4F6570 with no picture). Its cost spent only at its close, and only for a
    /// failed draw ([`Loop::cast_closed`]); else refused ([`Unplayable::Cast`]).
    fn cast_told(&mut self, t: u32, cast: Cast, record: u16) -> Result<(), Unplayable> {
        // Visions' box is its spell's alone (E24 M6 T5f1); every other spell's no box of it.
        let shown = CastBox::of_record(record)
            .filter(|_| cast.boats.is_empty())
            .filter(|&b| (b == CastBox::Visions) == (cast.spell == VISIONS));
        let Some(shown) = shown else {
            return Err(Unplayable::Spell(cast.spell));
        };
        let message = self
            .next_cast
            .checked_sub(1)
            .and_then(|i| self.cast_boxes.get(i))
            .cloned()
            .flatten()
            .filter(|_| shown.charged() == cast.spent.is_some())
            .ok_or(Unplayable::Cast(t))?;
        // Visions' sound before its box (E24 M6 T5f1, design-m6 §6.29: `adventure_spell`
        // 0x41C549, the spell table's +0x4).
        if shown == CastBox::Visions {
            self.spell_sound(t, &cast);
        }
        self.open_box(message, Told::Cast(Box::new(cast)));
        Ok(())
    }

    /// A cast's box closed (design-m6 §6.23): a failed draw's cost spent then (GENRLTXT 337,
    /// since E24 M6 T5e Scuttle Boat's 338 and Dimension Door's 71, design-m6 §6.27;
    /// `hero_spend_mana` 0x4D92D0 after the box: the facts' at the close's millisecond, else
    /// refused), then the opening's `status_window_choose` with 1, 1, 1 and the idle step.
    fn cast_closed(&mut self, t: u32, cast: &Cast) -> Result<(), Unplayable> {
        // MCL-Q217 (b) (the user, 2026-12-11; E24 M6 T5f1): play sets the adventure cursor back
        // at the box's close, where the original's leaves the book's last until the mouse moves
        // ([`Bugs::Original`], the comparisons').
        if self.rules.bugs == Bugs::Fixed {
            self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        }
        // A miss's tile (E24 M6 T8, R4-7: `strict-fixed`'s Scuttle Boat and Dimension Door reveal
        // a hidden target, `ADV-QUIRK-52` and `ADV-QUIRK-51` off; the original reveals nothing).
        if self.cast_reveals(cast) {
            self.draw_minimap();
            self.draw(t);
        }
        if cast.spent.is_some() {
            if !cast.spends_at(t) {
                return Err(Unplayable::Cast(t));
            }
            // Dimension Door's target of the wrong kind (GENRLTXT 71, E24 M6 T5e: 0x41D264 on):
            // the minimap drawn, then charged as a landing, the movement points memory holds (the
            // recording's) with the cost.
            if cast.spell == DIMENSION_DOOR {
                self.draw_minimap();
                self.spend(t);
                self.cast_points(cast);
            }
            self.spend_mana(cast.mana);
        }
        // Visions' sound waited for after its cost (0x41C5BC; E24 M6 T9, `sounding`).
        self.wait_sample(t, Vec::new(), Sounded::Told)
    }

    /// Fly or Water Walk cast (`adventure_spell` 0x41C490's cases 6 and 7; design-m6 §6.23):
    /// with no cost spent nothing at all (their level on already, or Angel Wings or Boots of
    /// Levitation worn: no sound, no box); else the spell's sound (the tables'), the cost spent
    /// in the click's millisecond (the facts', else refused), the hero list's slot drawn: Fly's by
    /// its own redraw (`hero_cast_fly` 0x4E59A0), Water Walk's by `hero_spend_mana`, alike
    /// (MCL-Q14: recorded, the mana bar as before). Then the opening's `status_window_choose`
    /// with 1, 1, 1 and the adventure cursor where the mouse manager last drew one; the idle step
    /// after it, the redraw due since the book opened; all of it once the spell's sound ended
    /// (E24 M6 T9, `sounding`).
    fn cast_level(&mut self, t: u32, cast: &Cast) -> Result<(), Unplayable> {
        if !cast.boats.is_empty() {
            return Err(Unplayable::Spell(cast.spell));
        }
        if cast.spent.is_some() {
            if !cast.spends_at(t) {
                return Err(Unplayable::Cast(t));
            }
            self.spell_sound(t, cast);
            self.spend_mana(cast.mana);
        }
        self.wait_sample(t, Vec::new(), Sounded::Level)
    }

    /// The selected hero's mana set to `mana` (a cast's cost spent) and its slot drawn
    /// ([`Loop::draw_slot`], MCL-Q14), the status windows' hero's with it (the slot may show
    /// another), shown once the window is chosen again (recorded with the sound on:
    /// `cast-visions-sound`'s number stands until the sound's end).
    fn spend_mana(&mut self, mana: i32) {
        if let Some(i) = self.selected_hero()
            && let Some(hero) = self.kingdom.heroes.get_mut(i)
        {
            hero.mana = mana;
        }
        self.draw_slot();
        self.window_mana(|_| Some(mana));
    }

    /// The selected hero's status windows' own spell points ([`HeroStatus::mana`]) as `set` makes
    /// them of what they are (none: the window shows the list's).
    fn window_mana(&mut self, set: impl Fn(Option<i32>) -> Option<i32>) {
        let kingdom = &mut self.kingdom;
        for status in [&mut kingdom.status, &mut kingdom.selection] {
            if let Some(Status::Hero(hero)) = status {
                hero.mana = set(hero.mana);
            }
        }
        if let Some(Some(chosen)) = self
            .selected_hero()
            .and_then(|i| self.chosen.heroes.get_mut(i))
        {
            chosen.status.mana = set(chosen.status.mana);
        }
    }

    /// Summon Boat cast (`adventure_spell` 0x41C490's case 0, `summon_boat_cast` 0x41C8A0; design
    /// §5.8, *provisional*: its boat the facts', its chance and refusals the engine's from Part B):
    /// the boat moved taken off its old tile; when that tile lies in the view on its level, its box
    /// (the tables', [`Loop::boat_box`]) saved, the view drawn without it (the status window it
    /// chooses shown at once, [`Loop::drawn_over`]) and dissolved into it in eight steps, the
    /// palettes cycling on; then its arrival ([`Loop::arrive`]). Only Summon Boat with one boat
    /// moved or made is built ([`Loop::cast`] gives it Summon Boat's casts alone).
    fn summon(&mut self, t: u32, cast: Cast) -> Result<(), Unplayable> {
        let &[boat] = cast.boats.as_slice() else {
            return Err(Unplayable::Spell(cast.spell));
        };
        let cast = Box::new(cast);
        if let Some(from) = boat.from {
            self.boats.empty.retain(|b| b.at != from);
            if self.in_view(from) {
                let before = self.drawn_over(t);
                let then = Then::Summoned(cast, boat);
                let dissolving = self.cast_dissolve(t, before, None, from, then);
                self.dissolve_over(t, dissolving);
                return Ok(());
            }
        }
        self.arrive(t, cast, boat, None, Vec::new());
        Ok(())
    }

    /// Summon Boat's boat put on its new tile, its type and facing the facts' (a boat made, type
    /// 0 facing right, likewise), the spell's sound (the spell table's +0x4), the new tile's box
    /// saved (from the back buffer: `back`, the view a first dissolve drew, else the screen), the
    /// view drawn with the boat (as [`Loop::summon`]'s) and dissolved into it; the cast's end at
    /// the dissolve's
    /// ([`Loop::cast_end`]), the actions `queued` and those given meanwhile after it.
    fn arrive(
        &mut self,
        t: u32,
        cast: Box<Cast>,
        boat: Summoned,
        back: Option<Arc<Draw>>,
        queued: Vec<Action>,
    ) {
        self.boats.empty.push(boat.to);
        self.spell_sound(t, &cast);
        let before = self.drawn_over(t);
        let mut dissolving = self.cast_dissolve(t, before, back, boat.to.at, Then::Cast(cast));
        dissolving.queued = queued;
        self.dissolve_over(t, dissolving);
    }

    /// A Summon Boat's dissolve from `t` over the box about the boat's tile `at`, from `before`
    /// (and `from`, [`Dissolve::from`]), at the tables' step, the palettes cycling on and the
    /// mouse shown (*provisional*); `then` at its end.
    fn cast_dissolve(
        &self,
        t: u32,
        before: Arc<Draw>,
        from: Option<Arc<Draw>>,
        at: Pos,
        then: Then,
    ) -> Dissolving {
        Dissolving {
            start: t,
            before,
            shown: self.cursor.shown,
            from,
            rect: self.boat_box(at),
            step_ms: self.rules.cast.dissolve_ms,
            queued: Vec::new(),
            gain: Gain::default(),
            holds: false,
            then,
        }
    }

    /// Whether the tile `at` lies in the view's columns and rows on its level (the tables' 19 ×
    /// 17 from the corner).
    fn in_view(&self, at: Pos) -> bool {
        let [columns, rows] = self.rules.cast.view;
        let (dx, dy) = (i32::from(at.x) - self.view.x, i32::from(at.y) - self.view.y);
        at.z == self.view.z && (0..columns).contains(&dx) && (0..rows).contains(&dy)
    }

    /// The box about the boat's tile `at` dissolved (`summon_boat_cast`; the tables' `boat_box`
    /// in tiles from it and `clip`, both ends inclusive): ((dx − 1) · 32, (dy − 1) · 32) to ((dx +
    /// 3) · 32, (dy + 2) · 32), dx and dy from the view's corner, cut to (8, 8) to (615, 551); as
    /// left, top, right, bottom, the last two exclusive.
    fn boat_box(&self, at: Pos) -> [i64; 4] {
        let [left, top, right, bottom] = self.rules.cast.boat_box.map(i64::from);
        let [cl, ct, cr, cb] = self.rules.cast.clip.map(i64::from);
        let side = i64::from(self.rules.tile);
        let (dx, dy) = (
            i64::from(at.x) - i64::from(self.view.x),
            i64::from(at.y) - i64::from(self.view.y),
        );
        [
            ((dx + left) * side).max(cl),
            ((dy + top) * side).max(ct),
            ((dx + right) * side).min(cr) + 1,
            ((dy + bottom) * side).min(cb) + 1,
        ]
    }

    /// Summon Boat's end after its arrival's dissolve (design §5.8), the view shown with the
    /// objects' step when due (`view_show_step`) and its sound waited for (E24 M6 T9,
    /// `sounding`): the cost spent (`hero_spend_mana` 0x4D92D0:
    /// the facts' mana, at their millisecond, else refused; the hero list's slot drawn,
    /// [`Loop::draw_slot`], MCL-Q14), the status window built again with it (the opening's
    /// `status_window_choose` with 1, 1, 1), the adventure cursor; then the actions given
    /// meanwhile and the loop's turn, whose redraw has been due since the book opened.
    fn cast_end(&mut self, t: u32, cast: &Cast, queued: Vec<Action>) -> Result<(), Unplayable> {
        if !cast.spends_at(t) {
            return Err(Unplayable::Cast(t));
        }
        // The window built with the hero's mana now (MCL-Q14: the slot may show another).
        self.spend_mana(cast.mana);
        self.choose(t, true);
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        self.resume(t, queued)
    }

    /// Town Portal below Advanced landing on the nearest town of the team (`hero_relocate_spell`
    /// 0x41D85E: `hero_relocate` 0x41D930 with the town's entrance and 0, 1, 0; E24 M6 T5d2b1,
    /// design-m6 §6.25, *provisional*: the destination and the reveal the facts' `to` and
    /// `revealed`, the engine's from T5f), in the click's millisecond: the hero put back and
    /// lifted again, the view centred on its old tile and the whole screen shown
    /// (`hero_select` with 0, 0, 1: [`Loop::lift`]; normally nothing new after the book); the
    /// spell's sound (the tables'); `path_cancel` (move hero disabled, a shown path cleared, the
    /// view drawn and shown); the view's corner the entrance less the middle, its level the
    /// entrance's (never clamped), the hero's tile the entrance, still lifted, the tiles revealed
    /// explored; then `adventure_full_update` with 0, 0 into the back buffer (the lists, the
    /// status window built, the minimap, the view at the new corner) and only the view's
    /// rectangle shown, dissolved in eight steps from the screen as it was (the tables'
    /// `relocate` and step; the palettes cycling on, the mouse shown, as Summon Boat's). A level
    /// changed shows the underground's button at once (`underground_button_level`; recorded since
    /// E24 M6 T9, §6.59, `cast-portal-below`, the minimap the old level's until the end): the
    /// screen around the rectangle the new level's, the rectangle and the minimap the old view's
    /// ([`Dissolve::from`]). The facts' reach no longer the hero's. Its end at the
    /// dissolve's ([`Loop::relocated`]). No `to` (a table recorded before T5d2b1) or a boat moved:
    /// refused ([`Unplayable::Spell`]). From Advanced (E24 M6 T5e part B, design-m6 §6.28) the
    /// same at the town list's OK ([`Loop::gate_chosen`]).
    fn relocate(&mut self, t: u32, cast: Cast) -> Result<(), Unplayable> {
        let Some(to) = cast.to.filter(|_| cast.boats.is_empty()) else {
            return Err(Unplayable::Spell(cast.spell));
        };
        self.lift(t, true);
        self.draw(t);
        self.spell_sound(t, &cast);
        let departed = self.depart(t, to);
        self.cast_reveals(&cast);
        self.alight(t, departed, Then::Relocated(Box::new(cast)));
        Ok(())
    }

    /// Town Portal's landing's end after its dissolve and the wait for the spell's sound (design-m6
    /// §6.25, E24 M6 T9, `sounding`): the ambient sounds around the view's middle and the terrain's
    /// music when it differs; the minimap at the new corner drawn and shown; the view's objects'
    /// step when due; the mouse-over done again where the mouse is (`adventure_mouse_again`
    /// 0x419570: the adventure cursor, the hint and the cursor of the tile under it). Then the
    /// spell's tail (0x41D863 on): the movement points memory holds (the recording's: less 300
    /// below Expert, [`Loop::spend`]), the cost spent (the facts', at their millisecond, else
    /// refused; the hero list's slot drawn, [`Loop::spend_mana`]), `status_window_choose` with 1,
    /// 1, 1; then the actions given meanwhile and the loop's turn.
    fn relocated(&mut self, t: u32, cast: &Cast, queued: Vec<Action>) -> Result<(), Unplayable> {
        if !cast.spends_at(t) {
            return Err(Unplayable::Cast(t));
        }
        self.alighted(t);
        self.spend(t);
        self.cast_points(cast);
        self.spend_mana(cast.mana);
        self.choose(t, true);
        self.resume(t, queued)
    }

    /// What `cast`'s reveal shows laid over the map's (E24 M6 T8, R4-3, R4-7, design-m6 §6.51): its
    /// tiles explored, the boats and the objects told with them, as a walk's first step's
    /// ([`Loop::step_on_record`]); the view's next draw shows them. Whether it revealed a tile.
    fn cast_reveals(&mut self, cast: &Cast) -> bool {
        if cast.revealed.is_empty() {
            return false;
        }
        self.explore(&cast.revealed);
        self.put_boats(&cast.seen.boats);
        self.sight(&cast.seen.sighted);
        true
    }

    /// Play's movement points of the selected hero after `cast`, the engine's ([`Cast::points`]:
    /// E24 M6 T5f1's landing, since E24 M6 T5f2 Dimension Door's failure too); memory's in a
    /// recording. With them whether it can still move, the engine's word ([`Cast::can_move`],
    /// ADV-MOV-018; E24 M6 T9, design-m6 §6.66): a jump only subtracts, so points below the
    /// cheapest step may be left (`hero_can_move` 0x4E5F30; a walk's rest below it the engine
    /// drops to 0, ADV-MOV-006), and nothing around the hero is asked: in a closed pocket it can.
    fn cast_points(&mut self, cast: &Cast) {
        if let (Some(points), Some(i)) = (cast.points, self.selected_hero())
            && let Some(hero) = self.kingdom.heroes.get_mut(i)
        {
            hero.points = i32::try_from(points).unwrap_or(i32::MAX);
            hero.movable = cast.can_move;
        }
    }

    /// The underground's command (`adventure_command` 0x409F6B; E24 M3 T6b2, design §4.14): on
    /// a map of two levels the selected hero put back on its tile (0x409F84), the view on the
    /// other level at the same corner (0x409FAE), the button's picture by it (0x403C40) and the
    /// whole screen updated and shown (`adventure_full_update` 0x417420 with 1: every item drawn,
    /// so the status bar's hint hidden, the status window built again, the view and the
    /// minimap); no sound, no mouse move.
    fn underground(&mut self, t: u32) {
        if self.levels < 2 {
            return;
        }
        // On another player's turn (E24 M8 T5b2c1, *provisional*) the status window keeps the
        // turn's panel.
        let waiting = self.drawn.waiting;
        self.put_back();
        self.view.z = u8::from(self.view.z == 0);
        self.draw_lists();
        if !waiting {
            self.choose(t, true);
        }
        self.draw_minimap();
        self.draw(t);
    }

    /// The left button pressed on the minimap (`minimap_click` 0x40A0C0, the left button's;
    /// E24 M3 T6b2, design §4.14): the selected hero put back on its tile (0x40A112), the view's
    /// corner the tile under the point less the view's middle, held within the scroll's limits
    /// (0x40A1D7 to 0x40A267), the minimap drawn and shown (0x40A280) and the view (0x40A2BB,
    /// shown 0x40A2D3) with the objects' step when due; then its own loop holds the mouse
    /// ([`Loop::drag`]).
    fn minimap_press(&mut self, t: u32, at: [i32; 2]) {
        self.put_back();
        let Some([left, top, ..]) = self.rules.panels.area(panels::id::MINIMAP) else {
            return;
        };
        let [mx, my] = self.rules.middle;
        let tile = |v: i32, from: i32| divided(v.saturating_sub(from).unsigned_abs(), self.scale);
        self.view.x = tile(at[0], left)
            .saturating_sub(mx)
            .clamp(-mx, self.last.saturating_sub(mx).max(-mx));
        self.view.y = tile(at[1], top)
            .saturating_sub(my)
            .clamp(-my, self.last.saturating_sub(my).max(-my));
        self.dragging = Some(at);
        self.minimap_drawn(t);
    }

    /// An action while the mouse holds the minimap down (its loop, 0x40A344 to 0x40A5BE: each
    /// turn the messages waiting, up to the release, the last move kept, the rest dropped): a move
    /// (the latest point, GetCursorPos) held inside the area (0x40A3C4 to 0x40A41B; its height by
    /// the width, harmless on the square area), its tile within the map (0x40A47B to 0x40A4BC: by
    /// the width) less the view's middle the corner, never otherwise held, the minimap and the
    /// view drawn and shown with the objects' step when due, the corner changed or not; the
    /// release (after the move the harness gives it at another point) ends the loop, the
    /// manager's next turn in the same millisecond (the redraw the hold kept from its deadline).
    /// The mouse manager's move (0x40A42A) draws nothing (its message handler 0x4EC560 returns
    /// at once); no hint, no cursor change, no edge scroll. The message's own point decides
    /// (0x40A3C7: `[ebp - 0x28]`, its copy's), the pointer set only by a `fresh` one (F4-3).
    fn drag(&mut self, t: u32, action: Action, fresh: bool) {
        let (Action::Pointer(at) | Action::Release(at)) = action else {
            return;
        };
        let moved = self.dragging != Some(at);
        self.dragging = Some(at);
        if fresh {
            self.pointer = at;
        }
        if matches!(action, Action::Pointer(_)) || moved {
            // (Another player's walker lifted again by a step since the press.)
            self.put_back();
            if let Some([left, top, right, _]) = self.rules.panels.area(panels::id::MINIMAP) {
                let last = right.saturating_sub(1);
                let bottom = top
                    .saturating_add(right.saturating_sub(left))
                    .saturating_sub(1);
                let (x, y) = (
                    at[0].clamp(left, last.max(left)),
                    at[1].clamp(top, bottom.max(top)),
                );
                let tile = |v: i32, from: i32| {
                    divided(v.saturating_sub(from).unsigned_abs(), self.scale)
                        .clamp(0, self.last.max(0))
                };
                let [mx, my] = self.rules.middle;
                self.view.x = tile(x, left).saturating_sub(mx);
                self.view.y = tile(y, top).saturating_sub(my);
            }
            self.minimap_drawn(t);
        }
        if matches!(action, Action::Release(_)) {
            self.dragging = None;
            self.idle_message(t);
        }
    }

    /// The minimap and the view drawn and shown at the corner, the objects stepped when due (a
    /// minimap's click and its moves, 0x40A2D8 and 0x40A561: as the idle step steps them).
    fn minimap_drawn(&mut self, t: u32) {
        self.draw_minimap();
        self.draw(t);
        self.step_objects(t);
    }

    /// The left button released with no loop of its own holding it (`dialog_send_to_items`
    /// 0x5FEDE0: the first item from the list's head whose state holds the press, `sub_44FF60`
    /// 0x450079; E24 M3 T6b2, design §4.14): a status window's item gives its command
    /// ([`Loop::status_click`]); the others' commands do nothing (the view's, the minimap's: its
    /// own loop took its release, so its state still holds the press, harmlessly).
    fn release(&mut self, t: u32) {
        if core::mem::take(&mut self.status_held) {
            self.status_click(t);
        }
    }

    /// The status window's click (`adventure_command` 0x409FD8, its items 2000 to 2200; design
    /// §4.8, §4.14): the kingdom's asked gives the date's, another kind asked but the selection's
    /// gives the selection's; the selection's gives the kingdom's, or the date's while the
    /// kingdom's shows; the date's and the kingdom's for the tables' time from now (0x40A030);
    /// then the window built again, drawn and shown (`status_window_choose` with 1, 1, 1).
    fn status_click(&mut self, t: u32) {
        let shown = self.kingdom.status.as_ref().map(Status::kind);
        match self.asked {
            2 => {
                self.asked = 1;
                self.end = t.saturating_add(self.rules.asked_ms);
            }
            0 => {
                self.asked = if shown == Some(2) { 1 } else { 2 };
                self.end = t.saturating_add(self.rules.asked_ms);
            }
            _ => self.asked = 0,
        }
        self.choose(t, true);
    }

    /// A list's arrow (`hero_list_scroll` 0x403220, `town_list_scroll` 0x403280): its first slot
    /// one up (not below 0) or one down (while more than its slots lie below it), the list
    /// updated without a place (its arrows' states by the new first slot), drawn and shown.
    fn scroll_list(&mut self, towns: bool, up: bool) {
        let list = usize::from(towns);
        let len = if towns {
            self.kingdom.towns.len()
        } else {
            self.kingdom.heroes.len()
        };
        let top = &mut self.kingdom.tops[list];
        if up {
            *top = top.saturating_sub(1);
        } else if len.saturating_sub(*top) > SLOTS {
            *top = top.saturating_add(1);
        }
        self.draw_lists();
    }

    /// A hero list's slot clicked (`adventure_click` 0x409829): the hero in it chosen, unless the
    /// slot lies past the list (the slot, not the top plus it, is tested: 0x409844) or holds the
    /// selected hero, whose screen it opens (a recording's refused; in play its notice since E24
    /// M5 T4c, the hosted screen since E24 M6 T3c1b: [`Loop::hero_screen`]).
    fn hero_slot(&mut self, t: u32, slot: usize, at: [i32; 2]) -> Result<(), Unplayable> {
        let i = self.kingdom.tops[0].saturating_add(slot);
        if slot >= self.kingdom.heroes.len() || i >= self.kingdom.heroes.len() {
            return Ok(());
        }
        if self.kingdom.selected == Selected::Hero(i) {
            return self.hero_screen(t, i, Unplayable::Panel(at));
        }
        let Some(chosen) = self.chosen_hero(i).cloned() else {
            return self.unbuilt(Unplayable::Panel(at));
        };
        self.keep_path();
        self.choose_hero(t, i, chosen);
        Ok(())
    }

    /// A town list's slot clicked (`adventure_click` 0x40987D, a slot holding a town: the empty
    /// ones take no click): move hero disabled and a path shown cleared, the view drawn and
    /// shown with the objects' step when due (0x4098BB to 0x40998A); then the town chosen, or its
    /// screen opened when it is the selected one (M7: refused; in play its notice since E24 M5
    /// T4c, *provisional*: before those draws).
    fn town_slot(&mut self, t: u32, slot: usize, at: [i32; 2]) -> Result<(), Unplayable> {
        let i = self.kingdom.tops[1].saturating_add(slot);
        if self.kingdom.selected == Selected::Town(i) {
            return self.town_screen(t, TownOpened::Listed(i), Unplayable::Panel(at));
        }
        self.take_town(t, i, at)
    }

    /// The player's town `i` chosen from its list ([`Loop::town_slot`]) or by T
    /// ([`Loop::next_town`]): one whose choice the live part does not give is refused in a recording
    /// (`at` the mouse).
    pub(super) fn take_town(&mut self, t: u32, i: usize, at: [i32; 2]) -> Result<(), Unplayable> {
        let Some(chosen) = self.chosen.towns.get(i).cloned().flatten() else {
            return self.unbuilt(Unplayable::Panel(at));
        };
        self.buttons.move_hero = false;
        self.keep_path();
        if !self.path.is_empty() {
            self.path.clear();
            self.draw(t);
            self.step_objects(t);
        }
        self.choose_town(t, i, chosen);
        Ok(())
    }

    /// Next hero's command (0x409D89): a path shown cleared, the view drawn and shown with the
    /// objects' step when due (0x409DF3, 0x409DFE); then the player's next hero chosen
    /// (`next_hero_find` 0x4BAA40: from the one after the selected, or the first, to the list's
    /// end, then from the first to the selected, the first awake that can still move), none
    /// found nothing. A hero found whose choice the live part does not give is refused in a
    /// recording, as its slot's click (E24 M3 T7's review, F4-6).
    fn next_hero(&mut self, t: u32) -> Result<(), Unplayable> {
        self.keep_path();
        if !self.path.is_empty() {
            self.path.clear();
            self.draw(t);
            self.step_objects(t);
        }
        let heroes = &self.kingdom.heroes;
        let from = self.selected_hero().map_or(0, |i| i.saturating_add(1));
        let next = (from..heroes.len())
            .chain(0..from.min(heroes.len()))
            .find(|&i| heroes.get(i).is_some_and(|h| h.movable && !h.asleep));
        let Some(i) = next else {
            return Ok(());
        };
        let Some(chosen) = self.chosen_hero(i).cloned() else {
            return self.unbuilt(Unplayable::Command(panels::id::NEXT_HERO));
        };
        self.choose_hero(t, i, chosen);
        Ok(())
    }

    /// Space (`adventure_key_down`'s case of scan code 57, 0x408CC4; design §4.15): nothing
    /// without a selected hero. A hero standing on its tile (+0x20C clear) is chosen again: move
    /// hero disabled (0x408D06), a path shown cleared with the view drawn and shown and the
    /// objects' step when due (0x408D31 to 0x408D6F), then `hero_select` with 0, 0, 1 (0x408D83:
    /// [`Loop::reselect`]). A hero lifted (after a step, a walk, a choice) is not. Then the
    /// object on the hero's tile is visited when the tile is an entrance (map_item +0xD bit 0x10,
    /// its class not 3: `visit_and_update` 0x4AAAA0 at 0x408E65): the engine's (M4, M5).
    /// On a record shown without a host (E24 L1, the record player's) the visit is the record's
    /// next by Space, its find by its key ([`crate::engine::REVISIT`]).
    fn visit(&mut self, t: u32) -> Result<(), Unplayable> {
        let recorded = self.host.is_none() && self.moves.is_some();
        let revisit = recorded.then(|| {
            self.revisits += 1;
            crate::engine::REVISIT + self.revisits - 1
        });
        if self.hero.is_none() {
            return Ok(());
        }
        if !self.lifted {
            self.stand_up(t);
        }
        // The hero's tile as the hero's lift leaves it (`hero_select`: the object under it, its
        // own class and entrance gone; observed in memory). Without the mouse-over's facts it
        // is not known: nothing (*provisional*).
        let (Some(hover), Some(selection)) = (&self.hover, self.selection()) else {
            return Ok(());
        };
        let at = [
            i32::from(selection.at.x),
            i32::from(selection.at.y),
            i32::from(selection.at.z),
        ];
        match hover.current(at, Some(selection)) {
            Some(tile) if tile.entrance && tile.class != 3 => {
                // Live, the engine's revisit (E24 M5 T4b, design §5.27); a record's its own.
                if self.hosted_revisit(t) {
                    return Ok(());
                }
                if let Some(key) = revisit {
                    let told = self.finds.iter().position(|f| f.walk == Some(key));
                    self.revisited(t, told);
                    return Ok(());
                }
                self.unbuilt(Unplayable::Visit(at))
            }
            _ => Ok(()),
        }
    }

    /// Whether Space's visit at `t` is the host's (E24 M5 T4b, design §5.27: the engine's
    /// `Revisit`): with one, the revisit of the stand given (its find told, or nothing where the
    /// engine refused it or it tells nothing; a stand's, so the next Space asks again), else
    /// asked: nothing changes until the host answers.
    fn hosted_revisit(&mut self, t: u32) -> bool {
        let Some(host) = &self.host else {
            return false;
        };
        let stand = self.stand_of(self.index.unwrap_or_default(), host);
        match host.revisit(stand) {
            Some(told) => {
                self.answers_taken += 1;
                self.revisited(t, told);
            }
            None => {
                self.revisit_asked
                    .get_or_insert(RevisitAsked { at: t, stand });
            }
        }
        true
    }

    /// The selected hero standing on its tile chosen again by a key (Space's 0x408D06 to 0x408D83,
    /// Enter's 0x40968E to 0x40970A): move hero disabled, a path shown cleared with the view drawn
    /// and shown and the objects' step when due, then [`Loop::reselect`].
    fn stand_up(&mut self, t: u32) {
        self.buttons.move_hero = false;
        if !self.path.is_empty() {
            let path = core::mem::take(&mut self.path);
            self.draw(t);
            self.step_objects(t);
            self.path = path;
        }
        self.reselect(t);
    }

    /// Space's visit at `t`: its sound first (`visit_and_update` 0x408E65; E24 M5 T9b), whatever it
    /// tells, then its find `told`; with none its end's quest log and resource bar all the same
    /// (E24 L1, L9).
    fn revisited(&mut self, t: u32, told: Option<usize>) {
        self.by = By::Space;
        self.visit_sound(t, self.hero.map(|h| h.at));
        match told {
            Some(i) => {
                self.tell_found(t, i);
            }
            None => {
                self.log_button(t);
                self.purse(t);
            }
        }
    }

    /// The selected hero chosen again (`hero_select` 0x417B20 with 0, 0, 1, as
    /// [`Loop::choose_hero`] but with what it shows now): put back on its tile and lifted, the
    /// view centred on it, the lists, the status window and the minimap ([`Loop::lift`]); its
    /// path made again from its destination (0x417FE2: the arrows it shows, *provisional*: the
    /// engine's path from M4; move hero by its green arrows); the view drawn and the whole screen
    /// shown; the mouse's move posted (0x418146).
    fn reselect(&mut self, t: u32) {
        self.path = self.route_again();
        self.lifted = false;
        self.lift(t, true);
        self.buttons.move_hero = self.green();
        self.make_path(t);
        self.draw(t);
        self.look_again();
    }

    /// What choosing the kingdom's hero `i` shows, when the live part gives it and its index
    /// names a map's hero.
    fn chosen_hero(&self, i: usize) -> Option<&ChosenHero> {
        self.chosen
            .heroes
            .get(i)?
            .as_ref()
            .filter(|c| c.hero < self.heroes.len())
    }

    /// The selected hero's path kept as its choice shows it again (its destination stays: the
    /// original makes the path again from it), and its tile and facing; then none shown. The path
    /// is kept in its order (E24 M5 T8, R2-3: the engine's turning back beside its start has no
    /// order by [`chain`]; [`remade`]), not memory's.
    fn keep_path(&mut self) {
        let arrows = self.route_again().into_iter().map(|(_, a)| a).collect();
        if let (Some(i), Some(index), Some(hero)) = (self.selected_hero(), self.index, self.hero) {
            if let Some(Some(chosen)) = self.chosen.heroes.get_mut(i) {
                chosen.path = arrows;
            }
            if let Some(h) = self.heroes.get_mut(index) {
                *h = hero;
            }
        }
    }

    /// The kingdom's hero `i` chosen (`hero_select` 0x417B20 with 0, 0, 1; design §4.13; the
    /// selected hero's path kept first, [`Loop::keep_path`]): move hero disabled and a path
    /// shown cleared (0x417B80, 0x417BA0), the selected hero put back
    /// on its tile (0x417BAC); the hero selected, lifted off its tile and the view centred on it
    /// (a hero of the viewer's always sees its tile: 0x417DAE), the lists updated, the status
    /// window built (0x41800B) and the minimap drawn ([`Loop::lift`]); its path made again
    /// (0x417FE2: the path its choice shows, move hero by its green arrows); the view drawn and
    /// the whole screen shown (0x418082); the mouse's move posted with the view's column
    /// forgotten (0x418146: +0xEC 0, the row kept) and taken at once.
    fn choose_hero(&mut self, t: u32, i: usize, chosen: ChosenHero) {
        self.take_hero(t, i, chosen);
        self.make_path(t);
        self.draw(t);
        self.look_again();
    }

    /// [`Loop::choose_hero`] up to its path made again.
    fn take_hero(&mut self, t: u32, i: usize, chosen: ChosenHero) {
        self.buttons.move_hero = false;
        // Sleep and cast a spell drawn by the choice (`hero_select`'s button states).
        (self.buttons.left, self.buttons.off, self.buttons.sleep) = (false, false, false);
        self.path.clear();
        self.lifted = false;
        let hero = self.heroes.get(chosen.hero).copied();
        self.kingdom.selected = Selected::Hero(i);
        self.index = Some(chosen.hero);
        self.hero = hero;
        self.selected_id = self.record_index(chosen.hero);
        // The facts' reach and the hero's own marks were the staged hero's (design §4.13: the
        // engine's from M4).
        self.walked = true;
        self.kingdom.selection = Some(Status::Hero(chosen.status));
        self.path = hero
            .and_then(|h| remade(h.at, &chosen.path))
            .unwrap_or_default();
        self.lift(t, true);
        self.buttons.move_hero = self.green();
    }

    /// The kingdom's town `i` chosen (`town_select` 0x417830 with 0, 1; design §4.13): the
    /// selected hero put back and none selected, the town selected, the view centred on its
    /// place (never clamped, 0x4178BD), the town list updated to show it and the hero list
    /// (0x417953, 0x417961), move hero disabled and a path shown cleared (0x4179AF), the whole
    /// screen updated (`adventure_full_update` 0x417420: the status window built, the minimap and
    /// the view drawn); the music of the terrain at the view's middle and its ambient sounds
    /// (0x417A33, 0x417AF8); the mouse's move posted as after a hero's choice.
    fn choose_town(&mut self, t: u32, i: usize, chosen: ChosenTown) {
        self.choose_town_as(t, (Selected::Town(i), i), chosen);
    }

    /// The town `selected` chosen as [`Loop::choose_town`] chooses one, the town list showing its
    /// place `i` ([`Loop::wait_choose`]'s).
    fn choose_town_as(&mut self, t: u32, (selected, i): (Selected, usize), chosen: ChosenTown) {
        self.lifted = false;
        // Sleep and cast a spell drawn disabled by the choice (`town_select`'s button states).
        (self.buttons.left, self.buttons.off, self.buttons.sleep) = (false, false, false);
        self.hero = None;
        self.index = None;
        self.selected_id = None;
        self.kingdom.selected = selected;
        let top = &mut self.kingdom.tops[1];
        *top = top_showing(*top, i, self.kingdom.towns.len());
        let [mx, my] = self.rules.middle;
        self.view = ViewAt {
            x: i32::from(chosen.at.x) - mx,
            y: i32::from(chosen.at.y) - my,
            z: chosen.at.z,
        };
        self.buttons.move_hero = false;
        self.path.clear();
        self.kingdom.selection = Some(Status::Town(chosen.status));
        self.draw_lists();
        self.choose(t, true);
        self.draw_minimap();
        self.draw(t);
        let middle = self.middle();
        if let Some(sound) = &mut self.sound {
            sound.select(t, middle, chosen.at, true);
        }
        self.look_again();
    }

    /// The mouse's move a choice posts (`input_post_mouse_move` 0x4ECC00) with the view's
    /// column forgotten (+0xEC 0, its row kept), taken at once.
    fn look_again(&mut self) {
        let row = self.column.map_or(-1, |[_, y]| y);
        self.column = Some([0, row]);
        self.moved();
    }

    /// The mouse's move (`adventure_mouse_move` 0x40E360, on the viewer's turn; design §4.10).
    /// Over the view, with the mouse-over, when the view's column or row under the mouse changed:
    /// off the map or on a tile the viewer has not explored the arrow; else the tile's hint
    /// ([`Hover::hint`]) and its cursor ([`Hover::cursor`]). Without the mouse-over the cursor is
    /// kept (a recording's click, which the sequences follow at once by the pointer parked; a
    /// walk's end, where `walk-4` recorded the arrow it had), live the arrow. Outside the view
    /// (0x40EB7D) an edge cursor stays while the mouse lies within the edge zones' width of a
    /// side ([`Rules::keeps_edge`]), any other the arrow; then the panel's hint
    /// ([`Loop::panel_hint`]).
    fn moved(&mut self) {
        if self.rules.over_view(self.pointer) {
            // The map's heroes where the loop has them (E24 M5 T8, R2-2: a hero of the viewer's
            // that walked, chosen apart since, is no longer on its tile at the view's start).
            let at = self.heroes.iter().map(|h| h.at);
            if let Some(hover) = self.hover.as_mut().filter(|h| !h.placed(at.clone())) {
                Arc::make_mut(hover).place(at);
            }
            // The boats too (E24 M8 T9, R3-6: one built, boarded or left since the view's start).
            let boats = &self.boats;
            if let Some(hover) = self.hover.as_mut().filter(|h| !h.moored(boats)) {
                Arc::make_mut(hover).moor(boats);
            }
            match self.hover.clone() {
                Some(hover) if self.drawn.waiting => self.over_map_waiting(&hover),
                Some(hover) => self.over_map(&hover),
                None if self.live => self.map_cursor(self.rules.arrow),
                None => {}
            }
            return;
        }
        if !(self.edge_cursor() && self.rules.keeps_edge(self.pointer)) {
            self.map_cursor(self.rules.arrow);
        }
        self.panel_hint();
    }

    /// The mouse over the view's tile under it, when its column or row changed (0x40E3E6).
    fn over_map(&mut self, hover: &Hover) {
        let column = self.rules.column_at(self.pointer);
        if self.column == Some(column) {
            return;
        }
        self.column = Some(column);
        self.action = -1;
        let tile = self.rules.tile_at(self.view, self.pointer);
        if !hover.explored(tile) {
            self.map_cursor(self.rules.arrow);
            return;
        }
        // With the hot seat's host the reach is the engine's where the hero stands (E24 M5 T4a),
        // asked of it first: the move waits (not a host's that tells ways: its cursor shows its kind
        // at once, `goals`).
        if matches!(self.hosted_reach(self.now), Reached::Asked) && !self.routed() {
            return;
        }
        // Its hints read the engine's marks as the hero stands (E24 L1, design §9.15).
        let known = self.learn_marks();
        let hover = known.as_deref().unwrap_or(hover);
        let middle = column == self.rules.middle;
        let hint = hover.hint(tile, middle, self.selection());
        self.show_hint(match self.index {
            Some(_) => hint,
            None => hint.unselected(),
        });
        self.tile_cursor(self.now, hover, tile);
        // After a walk the reach is the engine's: the recording's frame at this millisecond, if
        // any (E24 M4 T2b2 part B, *provisional*; a click there is not built).
        if self.walked
            && self.cursor.frame == hover::frame::ARROW
            && let Some(&(_, frame)) = self.reached.iter().find(|&&(at, _)| at == self.now)
        {
            self.map_cursor(frame);
            self.action = -1;
        }
    }

    /// The marks and contents the host gave with the selected hero's reach where it stands the
    /// mouse-over's (E24 L1, design §9.15: the engine's view, [`Hosted::hints`]), once each; the
    /// mouse-over with them, none where it gave none.
    fn learn_marks(&mut self) -> Option<Arc<Hover>> {
        let host = self.host.as_ref()?;
        let stand = self.index.map(|index| self.stand_of(index, host));
        let learnt = Arc::clone(stand.and_then(|stand| host.hints_at(stand))?);
        let held = (self.hints.as_ref()).is_some_and(|held| Arc::ptr_eq(held, &learnt));
        if let Some(hover) = self.hover.as_mut().filter(|_| !held) {
            Arc::make_mut(hover).learn(&learnt);
            self.hints = Some(learnt);
        }
        self.hover.clone()
    }

    /// The panel's hint (`adventure_panel_hint` 0x403010): the item under the mouse, when it is
    /// not the one looked at last: none sets the arrow; its hint shown at once.
    fn panel_hint(&mut self) {
        // None while the chat edit has the focus (`adventure_panel_hint` 0x403027; E24 M8
        // T5b2c4b): not even the item looked at last.
        if self.edit.is_some() {
            return;
        }
        let (kingdom, buttons, levels) = (&self.kingdom, self.buttons, self.levels);
        let waiting = self.drawn.waiting;
        let item = self.rules.panels.at(self.pointer, |i| {
            takes(i, kingdom, buttons, levels, waiting)
        });
        if item == self.last_item {
            return;
        }
        self.last_item = item;
        if item.is_none() {
            self.map_cursor(self.rules.arrow);
        }
        let facts = self.hover.as_ref().map(|h| h.facts());
        let hint = hover::panel_hint(item, &self.kingdom, facts);
        self.show_hint(hint);
    }

    /// The status bar's text set, drawn and shown at once; none while the chat edit has the focus
    /// (`map_hint` 0x40B177; E24 M8 T5b2c4b).
    fn show_hint(&mut self, hint: Hint) {
        if self.edit.is_some() {
            return;
        }
        self.drawn.hint = hint;
        self.rehint = false;
    }

    /// The selected hero as the mouse-over reads it: on another player's turn that takes the input the
    /// walker, the current player's selection (E24 M8, design-m8 §8.69: until then under the name of
    /// the viewer's own hero chosen last).
    fn selection(&self) -> Option<Selection> {
        let id = if self.drawn.waiting {
            self.index.and_then(|index| self.record_index(index))
        } else {
            self.selected_id
        };
        let (hero, id) = (self.hero?, id?);
        let points = self
            .selected_hero()
            .and_then(|i| self.kingdom.heroes.get(i))
            .map_or(0, |h| h.points);
        Some(Selection {
            id,
            at: hero.at,
            // (One aside stands on its tile for the mouse: E24 M8, design-m8 §8.69.)
            lifted: self.lifted && self.told().is_none() || self.hidden,
            points,
        })
    }

    /// The edge scroll (`edge_scroll` 0x419820, before every message): outside the zones the
    /// scroll's time is now; inside, a step once `scroll_ms` passed since it, with the edge
    /// cursor, and the arrow when that step moved nothing (a limit).
    fn edge(&mut self, t: u32) {
        match self.rules.edge_at(self.pointer) {
            None => self.scroll_at = t,
            Some(direction) => {
                if t.saturating_sub(self.scroll_at) >= self.rules.scroll_ms
                    && !self.scroll(t, direction, true)
                    && self.edge_cursor()
                {
                    self.map_cursor(self.rules.arrow);
                }
            }
        }
    }

    /// A scroll step (`view_scroll` 0x4195C0): the scroll's time now, the edge cursor with `edge`,
    /// the corner moved and held within the limits; a corner that moved puts the lifted hero back
    /// on its tile (`adventure_hero_stop` 0x417680), draws the minimap (0x41973E, shown at once)
    /// and the view, shown at once, with the objects' step when the redraw is due. Whether it
    /// moved.
    fn scroll(&mut self, t: u32, direction: Direction, edge: bool) -> bool {
        self.scroll_at = t;
        if edge {
            self.map_cursor(self.rules.edges.saturating_add(direction.number()));
        }
        let [dx, dy] = direction.delta();
        let [mx, my] = self.rules.middle;
        let x = self
            .view
            .x
            .saturating_add(dx.saturating_mul(self.step))
            .clamp(-mx, self.last.saturating_sub(mx).max(-mx));
        let y = self
            .view
            .y
            .saturating_add(dy.saturating_mul(self.step))
            .clamp(-my, self.last.saturating_sub(my).max(-my));
        if (x, y) == (self.view.x, self.view.y) {
            return false;
        }
        self.view.x = x;
        self.view.y = y;
        self.put_back();
        self.draw_minimap();
        self.draw(t);
        self.step_objects(t);
        true
    }

    /// A direction key alone (`adventure_key_down` 0x408E97): the selected hero one step that way
    /// if it may go there (the map's side here; the engine's test from M4). A path shown is
    /// cleared first, the view drawn and shown, the objects stepped once if due (0x408F52 to
    /// 0x409002).
    fn key_step(&mut self, t: u32, direction: Direction) {
        let Some(next) = self.hero.and_then(|h| self.next(h.at, direction)) else {
            return;
        };
        self.by = By::Key;
        // Live with the hot seat's host (E24 M5 T4a): the engine's step asked first, nothing if it
        // refuses it (`hero_step_allowed`'s place).
        if self.hosted_walk(t, vec![next]) {
            return;
        }
        // Move hero (design §4.1): disabled at the step's start (0x408F0B), enabled again when the
        // step lifts a hero not lifted, whose selection makes the step's own path (`hero_select`
        // through `mobilize_hero`, `make_hero_path` with its third argument; *provisional*: as
        // the recordings show it).
        self.buttons.move_hero = !self.lifted;
        if !self.path.is_empty() {
            self.path.clear();
            self.draw(t);
            self.step_objects(t);
        }
        self.aim(Some(next));
        if self.last_unpaid() {
            self.key_unpaid(t, direction, next);
            return;
        }
        // A pile or an artifact visited from beside (E24 M4 T2a2 part B); since E24 M5 T4a a
        // record's visit from beside the map does not show too ([`Loop::node`]).
        if let Some(node) = self.node(next) {
            self.last_node(t, direction, next, node);
            return;
        }
        self.flight();
        self.walk_off(t, true, direction, next, VecDeque::new());
    }

    /// The walk to come's step sounds by whether its hero flies, as the engine's walk tells it
    /// (E24 M6 T8, R4-5: [`Move::flying`]).
    fn flight(&mut self) {
        let flying = self.record_walk().is_some_and(|w| w.flying);
        if let Some(sound) = &mut self.sound {
            sound.fly(flying);
        }
    }

    /// A click on the view (the press on its area, E24 M3 T6b1; since E24 M7 T8b by
    /// `tile_click_path` 0x40A5D0's left branch): with no hero selected on the tile's level
    /// [`Loop::unselected_click`]; with one, its own tile its hero screen, a town's body cell of
    /// the player's its selection (the mouse's move's mode 5), the path's destination the hero's
    /// walk along the path, another tile the path there shown (`make_hero_path` 0x418DD0, which
    /// draws the view). Live, a click on a tile no path leads to is only the pointer's move. With
    /// the hot seat's host (E24 M5 T4a) the paths are the engine's reach where the hero stands,
    /// asked of it first.
    fn click(&mut self, t: u32, at: [i32; 2]) -> Result<(), Unplayable> {
        let tile = self.rules.tile_at(self.view, at);
        let here = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)] == tile;
        // No hero selected, or one on another level (0x40AA25, E24 M7 T8b): a hero or a town
        // selected, the selected town's screen.
        if !self.hero.is_some_and(|h| i32::from(h.at.z) == tile[2]) {
            return self.unselected_click(t, at, tile);
        }
        // In play the selected hero's screen clicked on its tile (0x40A8F0): its notice (E24 M5
        // T4c), since E24 M6 T3c1b the hero screen hosted where the host takes it.
        // stub: MCL-STUB-7 (the screens of M6 and M7 a notice in play)
        if self.hero.is_some_and(|h| here(h.at)) {
            if let Some(place) = self.selected_hero()
                && self.host.as_ref().is_some_and(|h| h.heroes)
            {
                return self.hero_screen(t, place, Unplayable::OverView(at));
            }
            if self.notice(Notice::Hero) {
                return Ok(());
            }
        }
        self.clicked_away();
        if self.action == USE_SHIPYARD {
            return self.shipyard_click(t, tile);
        }
        // A town's body cell of the player's (the mouse's move's mode 5, `hero_move_loop` from
        // 0x40AACB: no path ends on a blocked cell, so before the reach is asked) its selection
        // (0x4084DB, `town_select`; E24 M7 T8b).
        if self.action == TOWN_BODY
            && let Some(hover) = self.hover.clone()
        {
            let own = hover.town_door(tile, self.player);
            if let Some(i) = own.and_then(|door| self.town_place(door)) {
                self.choose_own_town(t, i);
                return Ok(());
            }
            // An ally's the same (E24 M8 T10, design-m8 §8.57).
            if let Some(door) = hover.ally_door(tile, self.player) {
                return self.choose_ally(t, door);
            }
        }
        let pos = |a: &Arrow| [i32::from(a.at.x), i32::from(a.at.y), i32::from(a.at.z)];
        // A hero that cannot move is shown its path again (0x40A986); a recording's own facts do
        // not tell it.
        let again = self.walks_again() && (self.can_move_on() || !self.routed());
        let shown = self.path.last().is_some_and(|(_, a)| pos(a) == tile);
        if again && shown && !self.strayed() {
            self.walk_path(t);
            return Ok(());
        }
        // The host's path (E24 M5 T4a; past today's reach E24 M8, `goals`), asked of it first: the
        // engine's come in their order from the hero's tile (`crate::reach`: each its tiles'
        // neighbours in turn), which a path turning back beside the hero's tile needs (E24 M5 T7b: a
        // pickup from beside an object's entrance, two of its arrows the hero's neighbours;
        // `chain` finds none); the start's are `chain`'s.
        let to = self.walkable(tile);
        let path = match to.map_or(Led::Nowhere, |to| self.led(t, to)) {
            Led::Asked => {
                to.into_iter().for_each(|to| self.click_waits(to));
                return Ok(());
            }
            Led::Path(path) => Some(path),
            Led::Nowhere => None,
            Led::Unhosted => self.hero.and_then(|hero| {
                self.paths
                    .iter()
                    .filter_map(|p| chain(hero.at, p))
                    .find(|c| c.last().is_some_and(|(_, a)| pos(a) == tile))
            }),
        };
        let Some(path) = path else {
            return self.refused(Unplayable::NoPath(tile));
        };
        to.into_iter()
            .for_each(|to| self.show_path(t, to, path.clone()));
        Ok(())
    }

    /// A click on the view on the player's own turn with no hero selected on the tile's level
    /// (`tile_click_path` 0x40AA25 on, E24 M7 T8b; [`Loop::unselected_at`]): a hero of the
    /// player's standing there selected ([`Loop::choose_hero`]; the selected one its screen), the
    /// selected town's cell its town screen ([`Loop::town_screen`]), another town of the player's
    /// selected ([`Loop::choose_own_town`]); nothing else (a recording's refused, live the
    /// pointer's move). A hero whose choice the live part does not give is refused in a recording.
    fn unselected_click(&mut self, t: u32, at: [i32; 2], tile: [i32; 3]) -> Result<(), Unplayable> {
        match self.unselected_at(tile, self.player) {
            Some(Taken::Hero(i)) if self.kingdom.selected == Selected::Hero(i) => {
                self.hero_screen(t, i, Unplayable::OverView(at))
            }
            Some(Taken::Hero(i)) => {
                let Some(chosen) = self.chosen_hero(i).cloned() else {
                    return self.unbuilt(Unplayable::OverView(at));
                };
                self.keep_path();
                self.choose_hero(t, i, chosen);
                Ok(())
            }
            Some(Taken::Town(i)) => {
                self.choose_own_town(t, i);
                Ok(())
            }
            Some(Taken::Ally(door)) => self.choose_ally(t, door),
            Some(Taken::Screen(object)) => {
                self.town_screen(t, TownOpened::Map(object), Unplayable::OverView(at))
            }
            // A Shipyard of the team, its own mode with no hero selected too (0x40E636).
            None if self.action == USE_SHIPYARD => self.shipyard_click(t, tile),
            None => self.refused(Unplayable::NoPath(tile)),
        }
    }

    /// The player's town `i` selected from the map (`town_select` 0x417830 with 0, 1: from
    /// `tile_click_path` 0x40AB53 and `hero_move_loop`'s mode 5): the selected hero's path and
    /// tile kept first ([`Loop::keep_path`]), then [`Loop::choose_town`] (a town whose choice the
    /// live part gives: [`Loop::town_place`]).
    fn choose_own_town(&mut self, t: u32, i: usize) {
        let chosen = self.chosen.towns.get(i).cloned().flatten();
        chosen.into_iter().for_each(|chosen| {
            self.keep_path();
            self.choose_town(t, i, chosen);
        });
    }

    /// The town screen opened at `t` by `opened` (E24 M7 T3a, design §7.20): with a host that
    /// takes it ([`Hosted::towns`]) asked of it ([`Loop::town_asked`]) unless the host closed the
    /// one asked at `t` already; else its notice ([`Loop::screen`], `why` refused in a recording).
    fn town_screen(
        &mut self,
        t: u32,
        opened: TownOpened,
        why: Unplayable,
    ) -> Result<(), Unplayable> {
        let door = match opened {
            TownOpened::Listed(i) => self.chosen.towns.get(i).and_then(Option::as_ref),
            TownOpened::Map(_) | TownOpened::Entered(_) => None,
        };
        let door = door.map(|c| c.at);
        self.town_by(t, (opened, door), why)
    }

    /// [`Loop::town_screen`], a list's town by its entrance `door`.
    fn town_by(
        &mut self,
        t: u32,
        (opened, door): (TownOpened, Option<Pos>),
        why: Unplayable,
    ) -> Result<(), Unplayable> {
        let Some(host) = self.host.as_ref().filter(|h| h.towns) else {
            return self.screen(why, Notice::Town);
        };
        if !host.closed.contains(&t) {
            self.town_asked.get_or_insert(TownAsked {
                at: t,
                opened,
                door,
                waiting: self.drawn.waiting,
            });
        }
        Ok(())
    }

    /// The hero screen of the hero at `place` in the kingdom's list opened at `t` (E24 M6 T3c1b,
    /// design-m6 §6.11): with a host that takes it ([`Hosted::heroes`]) asked of it
    /// ([`Loop::hero_asked`]) unless the host closed the one asked at `t` already; else its notice
    /// ([`Loop::screen`], `why` refused in a recording).
    fn hero_screen(&mut self, t: u32, place: usize, why: Unplayable) -> Result<(), Unplayable> {
        let Some(host) = self.host.as_ref().filter(|h| h.heroes) else {
            return self.screen(why, Notice::Hero);
        };
        if !host.closed.contains(&t) {
            let id = self.map_hero(place).and_then(|j| self.record_index(j));
            self.hero_asked.get_or_insert(HeroAsked {
                at: t,
                place,
                id,
                waiting: self.drawn.waiting,
            });
        }
        Ok(())
    }

    /// Whether the path shown holds a green arrow, a step the hero pays today.
    fn green(&self) -> bool {
        self.path
            .iter()
            .any(|(_, a)| (1..=GREEN).contains(&a.arrow))
    }

    /// The selected hero's reach where it stands now, with a host (E24 M5 T4a, `crate::reach`):
    /// the host's, asked at `t` when it gave none for the stand yet.
    fn hosted_reach(&mut self, t: u32) -> Reached {
        let (Some(host), Some(hero)) = (&self.host, self.index) else {
            return Reached::Unhosted;
        };
        let stand = self.stand_of(hero, host);
        if let Some(reach) = host.reach(stand) {
            return Reached::Given(Arc::clone(reach));
        }
        self.reach_asked.get_or_insert((t, stand));
        Reached::Asked
    }

    /// The selected hero `hero`'s stand now (E24 M5 T4a): the walks and turns taken so far; since
    /// E24 M5 T8 (R2-1) the battles handed over whose results `host` gave.
    fn stand_of(&self, hero: usize, host: &Hosted) -> Stand {
        Stand {
            hero,
            walks: self.next_move,
            turns: self.next_turn,
            answers: self.answers_taken,
            battles: self
                .battles
                .iter()
                .filter(|&&(_, n)| host.fought(n))
                .count(),
        }
    }

    /// Whether the walk along `tiles` at `t` is the host's to answer (E24 M5 T4a): with one, a
    /// walk it refused from the same stand is nothing (played again, before a later walk it gave
    /// too; a held key's repeats against a wall), one past the engine's known walks is asked of
    /// it; the action changes nothing until it answers.
    fn hosted_walk(&mut self, t: u32, tiles: Vec<Pos>) -> bool {
        let Some(host) = self.host.as_ref().filter(|_| !tiles.is_empty()) else {
            return false;
        };
        let stand = self.stand_of(self.index.unwrap_or_default(), host);
        if host.refuses(stand, &tiles) {
            return true;
        }
        if self
            .moves
            .as_ref()
            .is_some_and(|m| self.next_move < m.len())
        {
            return false;
        }
        let tried = self.beyond_today(stand, &tiles);
        self.walk_asked.get_or_insert(WalkAsked {
            at: t,
            stand,
            tiles,
            tried,
        });
        true
    }

    /// A click the loop cannot play: refused, or live the pointer's move only.
    fn refused(&mut self, why: Unplayable) -> Result<(), Unplayable> {
        if !self.live {
            return Err(why);
        }
        self.moved();
        Ok(())
    }

    /// The path's walk (`hero_move_loop` 0x407B80): the hero lifted without centring
    /// (`mobilize_hero` with 1, 0, 0, 0x407DEC); its steps onto the path's green arrows, with no
    /// wait between them (the first red one a step the points do not pay, which ends the walk:
    /// 0x480864; the engine's move from M4); none, and the walk ends at once.
    fn walk_path(&mut self, t: u32) {
        self.by = By::Walk;
        // Live with the hot seat's host (E24 M5 T4a): the engine's walk asked first.
        let tiles = self.path_steps().iter().map(|&(_, at)| at).collect();
        if self.hosted_walk(t, tiles) {
            return;
        }
        // The input queue emptied after the lift (`mouse_hide`, 0x4EC570 at 0x407E87; M2 T6a, the
        // reviewer's R1-5): the messages behind the click are gone.
        self.flushed = true;
        // The start tile's step sound (0x407D03), then the lift (0x407DEC).
        self.flight();
        if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
            sound.walk_start(t, hero.at);
        }
        if !self.lifted {
            self.lift(t, false);
        }
        let mut steps = self.path_steps();
        // A record's walk stopped on the way (E24 M4 T6, [`Move::stops`]): the record's steps.
        if let Some(n) = self
            .record_walk()
            .filter(|w| w.halt != Some(Halt::Unpaid) && !w.beside())
            .and_then(|w| w.stops)
            .filter(|&n| n < steps.len())
        {
            steps.truncate(n.max(1));
        }
        // The first step not paid (MCL-Q189 (a)): tried all the same.
        if steps.len() == 1 && self.last_unpaid() {
            let tried = steps.pop_front();
            tried
                .into_iter()
                .for_each(|(_, next)| self.try_in_vain(t, next));
        }
        match steps.pop_front() {
            Some((direction, next)) => self.walk_off(t, false, direction, next, steps),
            // No step paid: no visit, the walk's end's request at once.
            None => {
                self.finish(t, false);
                self.before_visit(t, false);
                self.walk_end_music(t);
            }
        }
    }

    /// The path's steps a walk takes: onto its green arrows, in order, then the one it tries
    /// though the points left do not pay it ([`Loop::tried`]).
    fn path_steps(&self) -> VecDeque<(Direction, Pos)> {
        // (Arrows laid from another tile lead nowhere from here: E24 L11.)
        if self.strayed() {
            return VecDeque::new();
        }
        let green = self.path.iter().take_while(|(_, a)| a.arrow <= GREEN);
        let mut steps = self.todays(green.map(|&(d, a)| (d, a.at)).collect());
        steps.extend(self.tried(&steps));
        steps
    }

    /// A walk's start: the cursor hidden, the first step taken, its frames until the first wait (a
    /// walk that ends at once, at speed 4, has no actions waiting, and the loop's turn after it
    /// changes nothing: its idle message's edge scroll ran before the action).
    fn walk_off(
        &mut self,
        t: u32,
        key: bool,
        direction: Direction,
        next: Pos,
        rest: VecDeque<(Direction, Pos)>,
    ) {
        // A path's one step onto an object visited from beside: no step (E24 M4 T6, the
        // reviewer's R5-1; [`Loop::last_node`]).
        if !key
            && rest.is_empty()
            && let Some(node) = self.node(next)
        {
            self.last_node(t, direction, next, node);
            return;
        }
        self.cursor.shown = false;
        self.walked = true;
        self.route_begins();
        self.take_move(next);
        let mut moving = Moving {
            key,
            direction,
            last: rest.is_empty(),
            rest,
            frame: 0,
            until: t,
            ended: false,
            drawn: false,
            queued: Vec::new(),
        };
        // Its host's answer on its way (L7, [`Loop::sets_out`]): the hero sets out as it comes.
        if let Some(came) = self.sets_out().filter(|&came| came > t) {
            moving.rest.push_front((direction, next));
            moving.frame = self.pixels.len();
            (moving.ended, moving.drawn, moving.until) = (true, true, came);
            self.carry_on(t, moving);
            return;
        }
        if let Some(moving) = self.stride(t, moving, next) {
            self.carry_on(t, moving);
        }
    }

    /// A human's step onto `next` (E24 M4 T2d2, design §5.7): its start ([`Loop::mobilize`]), then
    /// by the tile's class (`hero_move_step`'s switch, 0x480D05): onto an empty boat the
    /// boarding's start, the walk held by its dissolve (none returned); from a boat onto land the
    /// landing's start; then the animation ([`Loop::animate`]). On a record (E24 M4 T4b2, design
    /// §5.15) the record's boarding or landing ([`Move::sea`]) in place of the boats and the water.
    fn stride(&mut self, t: u32, moving: Moving, next: Pos) -> Option<Moving> {
        let (direction, single) = (moving.direction, self.pixels.is_empty());
        self.mobilize(t, direction, next);
        self.step_on_record(next);
        let record = self.sea_on_record(next);
        let boat = match record {
            None => self.boat_on(next),
            Some(Some(Sea::Board(kind))) => self.boarded(next, kind),
            Some(_) => None,
        };
        if let Some(boat) = boat {
            self.board_start(t, direction, boat);
            let boarding = Boarding {
                moving,
                next,
                single,
            };
            self.lose(t, Then::Board(Box::new(boarding)));
            return None;
        }
        let landing = match record {
            None => self.landing(next, direction),
            Some(Some(Sea::Land(boat))) => Some(boat),
            Some(Some(Sea::Unfaced(_))) => {
                self.refuse(next, Unplayable::Landing);
                None
            }
            Some(_) => None,
        };
        if let Some(boat) = landing {
            self.land_start(t, direction, boat);
        }
        self.animate(t, direction, next, single);
        self.stride_drawn(t, single);
        Some(moving)
    }

    /// The one draw of a human's step at Walk Speed 4 kept for the window (E24 M8 T10), as a
    /// computer's at its speed 4 is ([`Loop::ai_animate`]): shown at once, with no wait after it.
    /// Since the last task's L7 a streamed walk's draws take their time on the map's clock
    /// ([`Loop::carry_on`]).
    fn stride_drawn(&mut self, t: u32, single: bool) {
        if single && !self.streams() {
            self.held_draw(t);
        }
    }

    /// A step's start before its tile's class (`hero_move_step` 0x4805E0): a hero not lifted (after
    /// a scroll) lifted, the view centred on it, drawn and shown (`mobilize_hero` with 0, 0, 1,
    /// 0x480914), its selection's path (`make_hero_path` from `hero_select`: a key's step's own,
    /// one arrow on `next`, the destination's, *provisional*: a step the points pay; E24 M4 T2d2,
    /// `board`'s screen at 100 shows it on the boat); the next tile's arrow zeroed (0x480B30: the
    /// next draw shows it gone).
    fn mobilize(&mut self, t: u32, direction: Direction, next: Pos) {
        if !self.lifted {
            self.lift(t, true);
            self.path = vec![(
                direction,
                Arrow {
                    at: next,
                    arrow: DESTINATION,
                },
            )];
            self.draw(t);
        }
        self.path.retain(|(_, a)| a.at != next);
    }

    /// A step's animation (`hero_walk_animation` 0x480380): the offset 0, the walking group, the
    /// facing, the hero on the next tile at once and the view centred on it (0x48041D, never
    /// clamped); at speed 4 (`single`: the hero speed's or, E24 M4 T1b2, Computer Walk Speed's)
    /// the view drawn once (0x480483), else the offset a tile back (`walk_start_offsets`
    /// 0x63D6F0) for the frames.
    fn animate(&mut self, t: u32, direction: Direction, next: Pos, single: bool) {
        let n = usize::try_from(direction.number()).unwrap_or(0);
        self.walk.offset = [0, 0];
        self.walk.group = self.rules.walk.groups.get(n).copied().unwrap_or(0);
        self.hero = self.hero.map(|_| Hero {
            at: next,
            facing: direction,
        });
        // (Aside the view stands: E24 M8, design-m8 §8.69.)
        if self.told().is_none() {
            self.centre();
        }
        if single {
            self.frame_drawn(t);
        } else {
            let [dx, dy] = direction.delta();
            self.walk.offset = [self.rules.tile * dx, self.rules.tile * dy];
        }
    }

    /// The walk from `t`: each frame when its time comes (0x4804F0: the offset less its pixels, the
    /// view drawn and shown, its end its start plus the frame's time), each step's end (0x48117A
    /// on: at the walk's last step the standing group and frame 0, 0x4811CD; the offset 0,
    /// 0x481423), the path's walk taking the actions given meanwhile (0x407F80 to 0x407FFA: up
    /// to the first key-down or button, a step, a scroll or a click, which ends it after the step;
    /// those before it dropped, those behind it waiting), the next step at once; the walk's end.
    /// One the engine's host takes step by step waits for each ([`Loop::goes`]).
    /// The walk left under way waits; one that ended gives the actions waiting for the loop's
    /// turn.
    fn carry_on(&mut self, t: u32, mut moving: Moving) -> Option<Vec<Action>> {
        loop {
            if self.pixels.is_empty() && !moving.drawn && self.streams() {
                moving.until = t.saturating_add(DRAW_MS);
            }
            moving.drawn = true;
            if t < moving.until {
                self.moving = Some(moving);
                return None;
            }
            if let Some(&pixels) = self.pixels.get(moving.frame) {
                let [dx, dy] = moving.direction.delta();
                self.walk.offset[0] -= pixels * dx;
                self.walk.offset[1] -= pixels * dy;
                self.frame_drawn(t);
                moving.frame += 1;
                moving.until = t.saturating_add(self.rules.walk.frame_ms);
                continue;
            }
            if !core::mem::replace(&mut moving.ended, true) {
                moving.last = self.step_ended(t, moving.last, moving.rest.len());
            }
            if !moving.key {
                // The messages' kinds 1, 8, 0x20 and 0x200 end the walk (0x407FA7): a key-down,
                // Ctrl's too (M2 T6a, the reviewer's R1-1), a hotkey's and Space's (E24 M3 T6b3),
                // and a button's down; the loop reads up to the first of them, taken and not
                // handled, the rest stays in the queue for the main loop (R1-2): a click's up
                // among them. A key without a binding (Ctrl alone) is the window's `Down`.
                let ends = moving.queued.iter().position(|a| a.ends_walk());
                let goes = self.goes(t, ends.is_some(), !moving.rest.is_empty());
                if goes == Goes::Waits {
                    moving.until = t.saturating_add(1);
                    self.moving = Some(moving);
                    return None;
                }
                if goes == Goes::Ends {
                    moving.rest.clear();
                }
                match ends {
                    // The engine took the next step before the message (a walk whole, a server's
                    // step on its way: L7, [`Goes::On`]), or the last one returned what is visited:
                    // the message waits with those behind it, the ones before it dropped.
                    Some(i) if goes == Goes::On || goes == Goes::Ends && self.returned() => {
                        moving.queued.drain(..i);
                    }
                    Some(i) => {
                        moving.rest.clear();
                        self.route_stopped();
                        if let Some(Action::Click(at)) = moving.queued.get(i).copied() {
                            moving.queued.drain(..i);
                            moving.queued[0] = Action::Release(at);
                        } else {
                            moving.queued.drain(..=i);
                        }
                    }
                    None => moving.queued.clear(),
                }
            }
            let mut step = moving.rest.pop_front();
            // The path's last step not paid (MCL-Q189 (a)): tried at once, then the walk's end.
            if moving.rest.is_empty() && self.last_unpaid() {
                let tried = step.take();
                tried
                    .into_iter()
                    .for_each(|(_, next)| self.try_in_vain(t, next));
            }
            let Some((direction, next)) = step else {
                self.finish(t, moving.key);
                let inside = self.inside();
                self.before_visit(t, inside);
                // A landing's dissolve (E24 M4 T2d2): the actions waiting wait for its end.
                if let Some(dissolving) = &mut self.dissolving {
                    dissolving.queued.append(&mut moving.queued);
                    return None;
                }
                // The visit of an entrance the walk ends on (`visit_and_update`, the path's
                // 0x4080E9, a key's 0x4090A9; E24 M5 T9b): its sound first; since E24 L4 after its
                // guard's visit where it has one ([`Loop::go_on`]).
                let guarded = (self.find_here()).is_some_and(|i| self.finds[i].guards());
                if !guarded {
                    self.visit_sound(t, self.hero.map(|h| h.at));
                }
                // A find on its last tile told (E24 M4 T2a2): its box empties the queue; a
                // teleporter's jump keeps it for its dissolve's end (E24 L1).
                if self.tell_find(t) {
                    moving.queued.clear();
                } else if let Some(dissolving) = &mut self.dissolving {
                    dissolving.queued.append(&mut moving.queued);
                    return None;
                } else {
                    self.walk_end_music(t);
                }
                return Some(moving.queued);
            };
            // The path's last node onto an object visited from beside: no step (E24 M4 T6, the
            // reviewer's R5-1); the input waiting behind its dissolve, emptied by its box
            // (`input_flush`), dropped by its switch.
            if !moving.key
                && moving.rest.is_empty()
                && let Some(node) = self.node(next)
            {
                self.last_node(t, direction, next, node);
                if let Some(dissolving) = &mut self.dissolving {
                    dissolving.queued.append(&mut moving.queued);
                    return None;
                }
                return self.boxed.is_some().then(Vec::new);
            }
            moving.direction = direction;
            moving.last = self.last_step(!moving.rest.is_empty());
            moving.frame = 0;
            (moving.ended, moving.drawn) = (false, false);
            moving = self.stride(t, moving, next)?;
        }
    }

    /// A step's end at `t` once its frames are over (0x48117A on), the walk's `last` or not as it
    /// began, `left` of the path's nodes after it; whether it was the last.
    fn step_ended(&mut self, t: u32, last: bool, left: usize) -> bool {
        // The points the step left (0x48118C, after its frames); none left make it the last
        // (0x481198), whatever the walk still tries.
        self.spend_by(t, true);
        let last = last || self.spent_out(left);
        if last {
            self.stand();
        }
        // The step's end's sounds (0x481216 to 0x48141B): the view's middle is the hero's.
        let middle = self.middle();
        if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
            sound.step_end(t, middle, hero.at, last, self.walk.frame);
        }
        self.walk.offset = [0, 0];
        // The guard's test after the step (`after_step_guard_check` 0x480090, from 0x48169D)
        // draws the minimap first, shown at once (0x4800A5).
        self.draw_minimap();
        // Back from the step, its hero's slot drawn and shown (`hero_list_slot` with -1, 1, 1:
        // the path's 0x407EEF, a key's 0x409069): after an event's boxes on the last tile
        // (E24 M4 T2a2 part B, [`Found::event`]).
        if !(last && self.event_due()) {
            self.draw_slot();
        }
        // A recording's visit's change in this millisecond: memory's before its box, the hero
        // list's after it (MCL-Q92 (a)).
        if self.moves.is_none() {
            self.spend(t);
        }
        last
    }

    /// The walk's end: `hero_walk_end` 0x47F7D0 (the standing group, frame 0; for a walk a
    /// message ended at 0x408002, before the path's redraw: M2 T6a, the reviewer's R1-4); the
    /// path's walk clears the path once the hero stands on its destination, else shows it again
    /// for the rest and draws the view (`make_hero_path` 0x418DD0 at 0x4080C9, with the option
    /// Show Route on, 0x698774; M2: the arrows left, as `walk-points` recorded; the engine's path
    /// from M4); then the boat's visit, if any (E24 M4 T2d2: `visit_and_update` after
    /// `hero_walk_end`, the path's 0x4080E9, a key's 0x4090A9; a landing's ends after its
    /// dissolve), and [`Loop::walk_done`].
    fn finish(&mut self, t: u32, key: bool) {
        // One of the engine's walks ends whole (E24 M4 T4a2): a step it does not take is off the
        // record (a walk a message ended).
        let mut army = None;
        let unpaid = self.walking.is_some() && self.last_unpaid();
        self.owe();
        if let (Some(moves), Some((m, k))) = (&self.moves, self.walking.take()) {
            // The battle the walk began handed over at its end (E24 M4 T5b1, design §5.20); not
            // one a find's switch hands over where the walk stopped (E24 M5 T6a live, T6e3 a
            // record's: a monster's zone entered, an event's guards, [`Loop::tell_found`]).
            if let Some(n) = moves
                .get(m)
                .and_then(|w| w.battle)
                .filter(|n| !self.switched.contains(n) && !self.fights_here(*n))
            {
                self.battles.push((t, n));
                let asked = BattleAsked {
                    at: t,
                    battle: n,
                    switch: false,
                    hidden: false,
                };
                ask_battle(self.host.as_deref(), &mut self.battle_asked, asked);
                clock::ran_through(&self.ran, self.turn_timer.as_mut(), n);
                // Live, once the host gave it, the hero's army as the engine projects it (E24 M5
                // T8, F5, R5-2: a plain cut's return; a find's fight carries its own, a record's
                // its `GameArmies` since E24 M8 T3d).
                army = self.host.as_deref().and_then(|h| h.army(n));
            }
            // A walk the record stops on the way ends there (E24 M4 T6, [`Move::stops`]), one its
            // owner stopped too (L7).
            if let Some(&left) = moves
                .get(m)
                .filter(|w| w.stops != Some(k) && w.halted() != Some(k))
                .and_then(|w| w.tiles.get(k))
            {
                self.off(left);
            }
        }
        if let Some(army) = army {
            self.army_now(army);
        }
        self.stand();
        if let Some(sound) = &mut self.sound {
            sound.walk_end(t);
        }
        // One of the engine's walks (a record's, play's): whether its hero can move on is its
        // points' ([`Loop::spend`]), tested at the walk's end whatever is left of its path, as
        // the original's (`hero_can_move` 0x4E5F30 at 0x408193, a key's at 0x40913E; E24 M5 T9b,
        // design §5.42); a boat's visit has its own tail ([`Loop::board`], [`Loop::land`]).
        let engine = self.moves.is_some() && self.aboard.is_none();
        // Short of its destination after a step not paid, on a guarded start tile too: no guard
        // attacks a hero that did not move (0x4800B8; MCL-Q189 (a)).
        if unpaid {
            self.path_due();
        } else {
            self.walked_to(self.path.is_empty());
        }
        self.route_ends();
        if !key && self.path.is_empty() {
            // On its destination the path is cleared: move hero off (design §4.1; the walk keeps
            // the state its click set until here, *provisional*: as the recordings show it).
            self.buttons.move_hero = false;
        }
        if !key && !self.path.is_empty() {
            self.draw(t);
            // The rest's path made again with its third argument (0x4080C9): move hero by its
            // green arrows. A recording's: with none left the points did not pay the next step,
            // the hero cannot move on (*provisional*), and next hero follows the kingdom
            // (0x408193 to 0x4081C4; design §4.1). The points drawn are the recording's, as the
            // last step's `spend` took them: the original's refused step set them to 0
            // (0x480864) in the step's own call chain, so its line there reads 0 (M3 T4b's
            // checks; T7b2, F1-3); nothing here sets them.
            self.buttons.move_hero = self.green();
            if self.moves.is_none() && !self.buttons.move_hero {
                if let Some(i) = self.selected_hero()
                    && let Some(hero) = self.kingdom.heroes.get_mut(i)
                {
                    hero.movable = false;
                }
                self.cannot_move_on();
            }
        }
        if engine && !key && !self.can_move_on() {
            self.cannot_move_on();
        }
        let stuck = match self.aboard.take() {
            Some(Aboard::Board(boat)) => {
                self.board(t, boat);
                self.updated(t);
                key && !self.can_move_on()
            }
            Some(Aboard::Land) => return self.land(t, key),
            None => false,
        };
        self.walk_done(t, key);
        if stuck {
            self.stuck(t);
        } else if engine && key && !self.can_move_on() {
            // A key's step's or a visit's end (after the status window, 0x4090FE): the lists
            // and Next Hero (*provisional*: the key's view redraws, [`Loop::stuck`], built for
            // a boat's visit only).
            self.cannot_move_on();
        }
    }

    /// The end of a walk's or a step's visit from beside: the step's end ([`Loop::finish`]), then
    /// a click's walk's request of the terrain's music ([`Loop::walk_end_music`]; E24 M7 T9); since
    /// E24 L1 (design §9.10) the bar with the engine's treasury in play, as at every visit's end.
    fn finish_beside(&mut self, t: u32) {
        self.finish(t, true);
        self.log_button(t);
        self.purse(t);
        self.walk_end_music(t);
    }

    /// Whether the selected hero can still move (its [`crate::live::KingdomHero::movable`]); none
    /// selected, nothing to test.
    fn can_move_on(&self) -> bool {
        self.selected_hero()
            .and_then(|i| self.kingdom.heroes.get(i))
            .is_none_or(|h| h.movable)
    }

    /// A walk's end that leaves the selected hero unable to move (`hero_can_move` 0x4E5F30 clear:
    /// the path's 0x408193, a key's 0x40913E): the hero list drawn and the whole screen shown
    /// (`hero_list_update` with −1, 1, 1: 0x4081B9, 0x409167), Next Hero by the kingdom
    /// (0x4081C4, 0x40918B).
    fn cannot_move_on(&mut self) {
        self.draw_lists();
        self.buttons.next_hero = self.kingdom.next_hero();
    }

    /// A key's step's end with the hero unable to move (`adventure_key_down` from 0x40913E, after
    /// the status window; E24 M4 T2d2, *provisional*: built after a boat's visit that leaves no
    /// points; another step's end leaves points the engine's from Part B): the step's own
    /// path cleared (`make_hero_path` with 1, 0, 0: +0x4C) and the view drawn and shown with the
    /// objects' step when due (`view_show_step`), then both lists and every item of the dialog
    /// drawn, the view again (`board`'s boat's flag at 770 a frame step on), and the whole screen
    /// shown (`hero_list_update` with −1, 1, 1, 0x409167); Next Hero by the kingdom (0x40918B).
    fn stuck(&mut self, t: u32) {
        self.draw(t);
        self.step_objects(t);
        self.draw_lists();
        self.draw(t);
        self.buttons.next_hero = self.kingdom.next_hero();
    }

    /// The walk's end after the visit: the cursor shown again where the mouse is now, by its move
    /// with its tile forgotten (`mouse_position_now` 0x50D500, its x even; `adventure_mouse_move`
    /// 0x40E360: a key's 0x4090F1, the path's 0x40812F); a key's step builds the status window
    /// again.
    fn walk_done(&mut self, t: u32, key: bool) {
        self.cursor.at = self.rules.drawn_at(self.pointer);
        self.cursor.shown = true;
        // The mouse looked at again (+0xEC -1: 0x40812F, 0x4090F1).
        self.column = None;
        self.moved();
        if key {
            // The status window built again (0x4090FE, E24 M3 T5b2).
            self.choose(t, true);
        }
    }

    /// The empty boat on `at` the selected hero on land steps onto (E24 M4 T2d2: its tile's class
    /// 8); none for a hero in a boat.
    fn boat_on(&self, at: Pos) -> Option<LiveBoat> {
        let boat = self.boats.empty.iter().find(|b| b.at == at).copied();
        boat.filter(|_| self.sailed().is_none())
    }

    /// What the record says the step onto `next` does with a boat (E24 M4 T4b2, design §5.15):
    /// the walk's [`Move::sea`] at its last step, nothing at another; none off a record (Part A's
    /// boats and water decide).
    fn sea_on_record(&self, next: Pos) -> Option<Option<Sea>> {
        let moves = self.moves.as_ref()?;
        let walk = self.walking.and_then(|(m, k)| {
            moves
                .get(m)
                .filter(|w| k + 1 == w.tiles.len() && w.tiles.get(k) == Some(&next))
        });
        Some(walk.and_then(|w| w.sea))
    }

    /// The empty boat on `next` the record's boarding takes, of its type `kind` (E24 M4 T4b2);
    /// none there: the step is off the record ([`Unplayable::Moved`]), no boarding.
    fn boarded(&mut self, next: Pos, kind: u8) -> Option<LiveBoat> {
        let boat = self.boats.empty.iter().find(|b| b.at == next).copied();
        if boat.is_none() {
            self.off(next);
        }
        boat.map(|b| LiveBoat { kind, ..b })
    }

    /// The boat the selected hero sails ([`Boats::sailed`]), if any.
    fn sailed(&self) -> Option<Boat> {
        self.index
            .and_then(|i| self.boats.sailed.get(i).copied())
            .flatten()
    }

    /// The boat a step of the selected hero's from its boat onto the land `at` puts back on its
    /// water tile, facing the step's way `direction` (E24 M4 T2d2): none at sea, none on land.
    fn landing(&self, at: Pos, direction: Direction) -> Option<LiveBoat> {
        let (Some(boat), Some(hero)) = (self.sailed(), self.hero) else {
            return None;
        };
        let facing = Facing::ALL[usize::try_from(direction.number()).unwrap_or(0) % 8];
        (!self.water(at)).then_some(LiveBoat {
            at: hero.at,
            kind: boat.kind,
            facing,
        })
    }

    /// Whether the tile `at` is water ([`Start::water`]: past its end it is).
    fn water(&self, at: Pos) -> bool {
        let side = usize::try_from(self.last).map_or(0, |last| last + 1);
        let tile = (usize::from(at.z) * side + usize::from(at.y)) * side + usize::from(at.x);
        self.water.get(tile).copied().unwrap_or(true)
    }

    /// The selected hero turned `direction`'s way.
    fn turn_to(&mut self, direction: Direction) {
        self.hero = self.hero.map(|hero| Hero {
            facing: direction,
            ..hero
        });
    }

    /// The boarding's start (`hero_move_step`'s class 8, 0x480C19 to 0x480D84; design §5.7): the
    /// hero turned the step's way (*provisional*: both recordings' heroes faced it already), its
    /// standing group and frame 0 (`hero_map_group`), the step sound stopped, no longer lifted
    /// (+0x1EC 0) but off its tile, so that nothing draws it; the boat boarded at the step's end.
    /// [`Loop::lose`] follows: the hero dissolved off the land.
    fn board_start(&mut self, t: u32, direction: Direction, boat: LiveBoat) {
        self.turn_to(direction);
        self.stand();
        if let Some(sound) = &mut self.sound {
            sound.walk_end(t);
        }
        self.lifted = false;
        self.hidden = true;
        self.aboard = Some(Aboard::Board(boat));
    }

    /// The landing's start (`hero_move_step` before the animation, 0x480949 to 0x480B0C; design
    /// §5.7): the boat put back on the hero's water tile facing the step's way (`hero_show` with
    /// class 8, 0x480A71: `boat`, aboard 0), the hero turned that way, no longer lifted but off its
    /// tile, its standing group and frame 0, the step sound stopped, the view drawn and shown at
    /// once (0x480AFE) and the objects' step when due (`view_show_step`); the land visited at the
    /// step's end.
    fn land_start(&mut self, t: u32, direction: Direction, boat: LiveBoat) {
        self.boats.empty.push(boat);
        self.turn_to(direction);
        self.lifted = false;
        self.hidden = true;
        self.stand();
        if let Some(sound) = &mut self.sound {
            sound.walk_end(t);
        }
        self.draw(t);
        self.step_objects(t);
        self.aboard = Some(Aboard::Land);
    }

    /// The boat boarded (`visit_object`'s case 8, `hero_boards_boat` 0x4A1010; design §5.7): taken
    /// off its tile (`hero_hide`), the hero in it with its type and the hero's owner's colour (the
    /// boat's captain, aboard 1), its points ([`Loop::moored`]); for a human (0x4A10D0) the boat
    /// lifted as the hero's picture: the group `boat_map_group` 0x4D9160 by the boat's own facing
    /// (+0x1B), which passes 7 and 9 mirror by the hero's, the step's way (MCL-Q35, the original's
    /// in both modes, *provisional*: `board`'s boat facing down-left shows down-right), the view
    /// drawn and shown at once with the objects' step when due (`view_draw_here`,
    /// `view_show_step` 0x4A1111). The group stays until the hero's next step.
    fn board(&mut self, t: u32, boat: LiveBoat) {
        self.boats.empty.retain(|b| b.at != boat.at);
        self.sail(Some(Boat {
            kind: boat.kind,
            colour: self.player,
        }));
        self.moored(t);
        self.walk.group = self.group(u32::from(boat.facing.number()));
        self.lifted = true;
        self.hidden = false;
        self.draw(t);
        self.step_objects(t);
    }

    /// The land stepped onto from the boat (`visit_object`'s case 3, `hero_lands_from_boat`
    /// 0x49E670; design §5.7): the hero out of its boat, its points ([`Loop::moored`]); its
    /// facing the step's way (+0x47 from +0x1F4), its standing group, lifted (+0x1F0 34, +0x1EC 1);
    /// then [`Loop::lose`]: the hero dissolved in on the land, `visit_and_update`'s redraws and the
    /// walk's end after it, a monster's attack there with it (`guard_attack`: [`Then::Landed`]).
    fn land(&mut self, t: u32, key: bool) {
        self.sail(None);
        self.moored(t);
        self.stand();
        self.lifted = true;
        self.hidden = false;
        self.lose(t, Then::Landed(key));
    }

    /// The boat the selected hero sails set ([`Boats::sailed`]: a boarded one's, none at a landing).
    fn sail(&mut self, boat: Option<Boat>) {
        if let Some(sailed) = self.index.and_then(|i| self.boats.sailed.get_mut(i)) {
            *sailed = boat;
        }
    }

    /// The selected hero's points after a boat's visit, its slot drawn and shown at once
    /// (`hero_list_slot` with −1, 1, 1): 0, so that it cannot move on, or with the Admiral's Hat
    /// what the step left at the new surface's share (`hero_boards_boat` 0x4A1010,
    /// `hero_lands_from_boat` 0x49E670). The engine tells either with its walk
    /// (ADV-SEA-002, ADV-SEA-003), taken as the step ended ([`Loop::spend`]: the original's slot
    /// shows the points before the share for no time); a recording has no Hat.
    fn moored(&mut self, t: u32) {
        if self.moves.is_none()
            && let Some(i) = self.selected_hero()
            && let Some(hero) = self.kingdom.heroes.get_mut(i)
        {
            hero.points = 0;
            hero.movable = false;
        }
        self.settle(t);
        self.draw_slot();
    }

    /// `visit_and_update` 0x4AAAA0's redraws after a boat's visit (E24 M4 T2d2, design §5.6,
    /// §5.7): the minimap at once, both lists and the resource bar ([`Loop::draw_lists`]), the
    /// status window built again (`status_window_choose` with 1, 1, 1); Move Hero and Next Hero
    /// as the kingdom and the path give them (none: Move Hero off, the hero unable to move).
    fn updated(&mut self, t: u32) {
        self.draw_minimap();
        self.draw_lists();
        self.choose(t, true);
        self.buttons = Buttons::of(&self.kingdom, &self.arrows());
    }

    /// The loop's turn after a walk at its last millisecond: the actions given during it and
    /// left in the queue (a key's step leaves all; the path's walk those behind the one that
    /// ended it) as their messages ([`Loop::give_queued`]), then the idle message unless one
    /// walks again. Where the visit's end put the hero elsewhere (E24 L1: a guard beaten on a
    /// teleporter's entrance, a hero on its exit) they wait for that dissolve's end too: the original
    /// reads no input before `hero_relocate` 0x41D930 returns.
    fn resume(&mut self, t: u32, mut queued: Vec<Action>) -> Result<(), Unplayable> {
        if let Some(dissolving) = &mut self.dissolving {
            queued.append(&mut dissolving.queued);
            dissolving.queued = queued;
            return Ok(());
        }
        if !self.give_queued(t, queued)? {
            self.idle_message(t);
        }
        Ok(())
    }

    /// The messages `queued` at `t`, each as the input queue gives it: one that empties the queue
    /// (a box opened, a path's walk at its start: 0x407E87, M2 T6a, the reviewer's R1-5) drops
    /// the rest; one that walks puts the rest in the walk's ring. Whether one walks (since E24 M5
    /// T8, F4, R4-4, a hot seat's start's too: [`Loop::hand_events`]).
    fn give_queued(&mut self, t: u32, queued: Vec<Action>) -> Result<bool, Unplayable> {
        let mut queued = queued.into_iter();
        while let Some(action) = queued.next() {
            self.act(t, action, false)?;
            if core::mem::take(&mut self.flushed) || core::mem::take(&mut self.flush) {
                queued.by_ref().for_each(drop);
            }
            if let Some(moving) = &mut self.moving {
                for action in queued {
                    wait_in(moving, action, self.rules.bugs);
                }
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The selected hero lifted off its tile (`hero_select` with b clear: +0x20C, the standing
    /// group by its facing, frame 0); with `centred` (its c) the lists drawn, the hero list
    /// scrolled to show the hero (`hero_list_update` with its place, 1, 0 and `town_list_update`
    /// with -1, 1, 0: 0x417F09, 0x417F19), the view centred on it and the minimap drawn (0x418046;
    /// the whole screen shown at once, 0x41809B).
    fn lift(&mut self, t: u32, centred: bool) {
        self.lifted = true;
        self.stand();
        if centred {
            if let Some(i) = self.selected_hero() {
                let top = &mut self.kingdom.tops[0];
                *top = top_showing(*top, i, self.kingdom.heroes.len());
            }
            self.draw_lists();
            // The status window built again (0x41800B with its c set, E24 M3 T5b2).
            self.choose(t, true);
            self.centre();
            self.draw_minimap();
        }
        // Its sounds (0x4180A0): the ambient sounds around the view's middle, restarted; the
        // music of the hero's terrain when it centred the view.
        let middle = self.middle();
        if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
            sound.select(t, middle, hero.at, centred);
        }
    }

    /// The tile at the view's middle (the corner plus the layout's middle: (9, 8)).
    fn middle(&self) -> [i32; 3] {
        let [mx, my] = self.rules.middle;
        [
            self.view.x.saturating_add(mx),
            self.view.y.saturating_add(my),
            i32::from(self.view.z),
        ]
    }

    /// The selected hero standing on its tile (not lifted).
    fn standing(&self) -> Option<Pos> {
        self.hero
            .filter(|_| !self.lifted && !self.hidden)
            .map(|h| h.at)
    }

    /// The standing group by the hero's facing and frame 0 (`hero_map_group` 0x4D9110).
    fn stand(&mut self) {
        let facing = self.hero.map_or(0, |h| h.facing.number());
        self.walk.group = self.group(facing);
        self.walk.frame = 0;
    }

    /// The group a facing draws (`hero_map_group` 0x4D9110, `boat_map_group` 0x4D9160: one table).
    fn group(&self, facing: u32) -> u32 {
        let n = usize::try_from(facing).unwrap_or(0);
        self.rules.standing.get(n).copied().unwrap_or(0)
    }

    /// The view centred on the selected hero ([`Loop::centred`]).
    fn centre(&mut self) {
        self.view = self.hero.map_or(self.view, |hero| self.centred(hero.at));
    }

    /// The view centred on the tile `at`: it less the view's middle (never clamped).
    fn centred(&self, at: Pos) -> ViewAt {
        let [mx, my] = self.rules.middle;
        ViewAt {
            x: i32::from(at.x) - mx,
            y: i32::from(at.y) - my,
            z: at.z,
        }
    }

    /// The tile one step from `at` that way, if it lies on the map.
    fn next(&self, at: Pos, direction: Direction) -> Option<Pos> {
        let [dx, dy] = direction.delta();
        let on = |v: u8, d: i32| {
            u8::try_from(i32::from(v) + d)
                .ok()
                .filter(|&v| i32::from(v) <= self.last)
        };
        match (on(at.x, dx), on(at.y, dy)) {
            (Some(x), Some(y)) => Some(Pos { x, y, z: at.z }),
            _ => None,
        }
    }

    /// The path's arrows left in memory's order.
    fn arrows(&self) -> Vec<Arrow> {
        // None of a walk that shows no path (E24 M8 T10, Show Route off).
        let shown = self.path.iter().filter(|_| self.route_shown());
        let mut arrows: Vec<Arrow> = shown.map(|&(_, a)| a).collect();
        arrows.sort_by_key(|a| (a.at.z, a.at.y, a.at.x));
        arrows
    }

    /// The selected hero's place in the kingdom's heroes, if any.
    fn selected_hero(&self) -> Option<usize> {
        match self.kingdom.selected {
            Selected::Hero(i) if i < self.kingdom.heroes.len() => Some(i),
            _ => None,
        }
    }

    /// The selected hero's points memory holds at `t` as [`Start::points`] gives them (none
    /// given: as they are); during one of the engine's walks (E24 M4 T4a2) its step's
    /// ([`Move::points`]), the walk then at its next step, and (E24 M5 T9b, design §5.42) whether
    /// the hero can still move with them: the engine's word (since E24 M6 T9,
    /// [`Move::can_move`]), else by the points left, which its drop to 0 below the cheapest step
    /// (ADV-MOV-006, the original's 0x481182) makes the same.
    fn spend(&mut self, t: u32) {
        self.spend_by(t, false);
    }

    /// [`Loop::spend`], at a step's end (`stepped`) before the visit there.
    fn spend_by(&mut self, t: u32, stepped: bool) {
        let given = match (&self.moves, self.walking) {
            (Some(moves), Some((m, k))) => {
                self.walking = Some((m, k.saturating_add(1)));
                (moves.get(m)).and_then(|w| {
                    let points = w.points.get(k).copied().flatten()?;
                    // The engine's word is the command's at its end.
                    let last = w.points[k + 1..].iter().all(Option::is_none);
                    Some((points, w.can_move.filter(|_| last)))
                })
            }
            (Some(_), None) => None,
            (None, _) => {
                let held = self.points.partition_point(|&(at, _)| at <= t);
                let last = self.points[..held].last();
                // At a step's end the step's own (a visit's of the same millisecond after it).
                let step = self
                    .points
                    .iter()
                    .find(|p| last.is_some_and(|l| p.0 == l.0));
                (if stepped { step } else { last }).map(|&(_, points)| (points, None))
            }
        };
        if let Some((points, can_move)) = given {
            self.left_with(points, can_move);
        }
    }

    /// The selected hero left with `points`; on one of the engine's walks whether it can still move
    /// with them ([`Loop::spend`]).
    fn left_with(&mut self, points: i32, can_move: Option<bool>) {
        let engine = self.moves.is_some();
        if let Some(i) = self.selected_hero()
            && let Some(hero) = self.kingdom.heroes.get_mut(i)
        {
            hero.points = points;
            if engine {
                hero.movable = can_move.unwrap_or(points > 0);
            }
        }
    }

    /// A walk's start (E24 M4 T4a2): the next of the engine's walks under way, from its first
    /// step; past the last the step onto `next` is off the record.
    fn take_move(&mut self, next: Pos) {
        let Some(moves) = &self.moves else {
            return;
        };
        let known = self.next_move < moves.len();
        self.owe_nothing();
        if known {
            self.walking = Some((self.next_move, 0));
            self.last_move = Some(self.next_move);
            self.next_move += 1;
        } else {
            self.walking = None;
            self.last_move = None;
            self.off(next);
        }
    }

    /// A human's step onto `next` during one of the engine's walks (E24 M4 T4a2, design §5.13):
    /// off the record unless it is the move's step; its tiles revealed at once, before the step's
    /// animation (`reveal_disk` at 0x48106B; *provisional*: a boarding's before its dissolve, not
    /// read), which the view's next draw shows and the minimap's at the step's end.
    fn step_on_record(&mut self, next: Pos) {
        let Some((moves, (m, k))) = self.moves.clone().zip(self.walking) else {
            return;
        };
        let walk = moves.get(m);
        if walk.and_then(|w| w.tiles.get(k)) != Some(&next) {
            self.off(next);
            return;
        }
        let revealed = walk.and_then(|w| w.revealed.get(k));
        if let Some(tiles) = revealed.filter(|tiles| !tiles.is_empty()) {
            self.explore(tiles);
        }
        // The boats told since the walk before, with its first step's reveal (E24 M4 T6, R3-3);
        // the objects it shows (E24 M5 T8, R2-10).
        if k == 0
            && let Some(w) = walk
        {
            self.put_boats(&w.boats);
            self.sight(&w.sighted);
            self.learnt_since();
        }
        self.later((m, k));
    }

    /// What the host told at `t` of the map in the viewer's own turn that no walk, answer or cast
    /// shows (E24 M8 T9, R3-1, *provisional*; [`Sighted`]: the tiles of a town taken in a battle
    /// or of a Lookout Tower, a beaten player's flags): kept with the host's facts, shown once
    /// the map waits from `t` on ([`Loop::learn_now`]).
    pub fn learn(&mut self, t: u32, told: Sighted) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).learnt.push((t, told));
    }

    /// The host's facts of the map due by `t` shown while the map waits in the viewer's own turn:
    /// the view and the minimap drawn where any changes it.
    fn learn_now(&mut self, t: u32) {
        let due = |host: &Hosted, k: usize| host.learnt.get(k).filter(|(at, _)| *at <= t).cloned();
        while self.ai.is_none()
            && self.idle()
            && let Some((_, told)) = self.host.as_deref().and_then(|h| due(h, self.learnt))
        {
            self.learnt += 1;
            if self.sight(&told) {
                self.draw(t);
                self.draw_minimap();
            }
        }
    }

    /// The host's facts told so far left: the turn's start or the walk now taken carries them
    /// ([`NextTurn::told`], [`Move::sighted`]), with what came after them.
    fn learnt_since(&mut self) {
        let now = self.now;
        let told = self.host.as_deref().map(|h| &h.learnt[..]);
        let told = told.unwrap_or_default().iter();
        self.learnt = self.learnt.max(told.filter(|(at, _)| *at <= now).count());
    }

    /// The tiles `tiles` explored (a step's reveal, an answer's): the view's next draw shows them
    /// (the minimap's at the step's end), and since E24 M5 T8 (R2-2) the mouse-over reads them
    /// explored. Whether any was not (E24 M8 T9: one explored already is left as it is).
    fn explore(&mut self, tiles: &[Pos]) -> bool {
        let new: Vec<Pos> = tiles.iter().copied().filter(|t| !self.open(*t)).collect();
        if new.is_empty() {
            return false;
        }
        if self.fogged.iter().any(|t| new.contains(t)) {
            Arc::make_mut(&mut self.fogged).retain(|t| !new.contains(t));
        }
        Arc::make_mut(&mut self.walked_tiles).extend(&new);
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).explore(&new);
        }
        self.found();
        true
    }

    /// The computer's hero whose step is taken goes out of the viewer's sight with it (`out`,
    /// [`Steps::out`]) or is in it again.
    fn stray(&mut self, out: bool) {
        let index = self.index;
        self.strayed.retain(|&i| Some(i) != index);
        self.strayed.extend(index.filter(|_| out));
    }

    /// The heroes that went out of the viewer's sight and stand on a tile it sees since are off the
    /// map (E24 L6): what they did after was not told, and one that stands there still comes with what
    /// was explored ([`Sighted::heroes`]). Never the one walking now.
    fn found(&mut self) {
        let sees = |&i: &usize| self.heroes.get(i).is_some_and(|h| self.sees(h.at));
        let strayed = self.strayed.iter().copied();
        let found: Vec<usize> = strayed
            .filter(|i| Some(*i) != self.index && sees(i))
            .collect();
        self.strayed.retain(|i| !found.contains(i));
        for index in found {
            self.gone_hero(index);
        }
    }

    /// The tiles `tiles` hidden again (E24 M8 T9, R3-1: a Cover of Darkness's), as [`Loop::explore`]
    /// opens them; whether any was explored.
    fn hide(&mut self, tiles: &[Pos]) -> bool {
        let lost: Vec<Pos> = tiles.iter().copied().filter(|t| self.open(*t)).collect();
        let (Some(hover), false) = (&mut self.hover, lost.is_empty()) else {
            return false;
        };
        Arc::make_mut(hover).hide(&lost);
        Arc::make_mut(&mut self.walked_tiles).retain(|t| !lost.contains(t));
        Arc::make_mut(&mut self.fogged).extend(&lost);
        true
    }

    /// Whether the viewer has explored `at`, by the mouse-over's facts; not known without them.
    fn open(&self, at: Pos) -> bool {
        let at = [i32::from(at.x), i32::from(at.y), i32::from(at.z)];
        self.hover.as_ref().is_some_and(|h| h.explored(at))
    }

    /// What a reveal shows of the map's objects laid over the map's (E24 M5 T8, R2-10, [`Sighted`]):
    /// the gone ones off the map, the owners' flags raised; since E24 M5 T9a (`MCL-STUB-18`
    /// lifted) the random ones drawn as what they became from the next draw, the mouse-over's
    /// class with them, and the monsters' words the mouse-over's. Since E24 M8 T9 every other told
    /// fact of [`Sighted`] too; whether any changed the map.
    fn sight(&mut self, sighted: &Sighted) -> bool {
        let mut changed = self.explore(&sighted.explored);
        changed |= self.hide(&sighted.hidden);
        let gone: Vec<usize> = (sighted.gone.iter().copied())
            .filter(|o| !self.drawn.gone.contains(o))
            .collect();
        changed |= !gone.is_empty();
        self.take_off(&gone);
        for added in &sighted.added {
            changed |= self.come(added);
        }
        for &(object, owner) in &sighted.owners {
            changed |= self.own(object, owner);
        }
        // A view shows each object newly once (`crate::engine`'s `sighted`); a town's later
        // picture (a build's, [`Loop::town_after`]; another's, E24 M8 T9) where it is another.
        for (object, drawn) in &sighted.pictures {
            let mut held = self.drawn.pictures.iter().rev();
            if held
                .find(|(o, _)| o == object)
                .is_some_and(|(_, d)| d == drawn)
            {
                continue;
            }
            changed = true;
            Arc::make_mut(&mut self.drawn.pictures).push((*object, drawn.clone()));
            if let Some(hover) = &mut self.hover {
                Arc::make_mut(hover).became(*object, drawn.class, drawn.subclass);
            }
        }
        if let Some(hover) = &mut self.hover {
            let hover = Arc::make_mut(hover);
            for &(object, word) in &sighted.words {
                hover.word(object, word);
            }
            for &(object, guards) in &sighted.guards {
                hover.guards(object, guards);
            }
        }
        let lost: Vec<usize> = (sighted.lost.iter())
            .filter_map(|&id| self.standing_hero(id))
            .collect();
        for index in lost {
            changed = true;
            self.gone_hero(index);
        }
        for seen in &sighted.heroes {
            changed |= self.shown_at(seen);
            self.see(seen);
        }
        if !(sighted.sunk.is_empty() && sighted.boats.is_empty()) {
            let before = self.boats.empty.clone();
            self.boats.empty.retain(|b| !sighted.sunk.contains(&b.at));
            self.put_boats(&sighted.boats);
            changed |= before != self.boats.empty;
        }
        changed
    }

    /// The object `added` come onto the map (E24 M8 T9, R3-7): drawn from the next draw, the
    /// mouse-over over it; whether it was not yet.
    fn come(&mut self, added: &Added) -> bool {
        if self.drawn.added.contains(&added.object) {
            return false;
        }
        Arc::make_mut(&mut self.drawn.added).push(added.object);
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).come(added);
        }
        true
    }

    /// The map hero `index` off the map (another player's: [`Loop::changed`]), the mouse-over's too
    /// (E24 M8 T9).
    fn gone_hero(&mut self, index: usize) {
        if !self.left.contains(&index) {
            self.left.push(index);
        }
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).leave(index);
        }
    }

    /// Whether [`Loop::see`] of `seen` changes the map: its hero not standing on its tile, facing as
    /// it does, in its boat (E24 M8 T9).
    fn shown_at(&self, seen: &SeenHero) -> bool {
        let facing = u32::from(seen.hero.facing.number());
        self.standing_hero(seen.id).is_none_or(|i| {
            let hero = self.heroes.get(i);
            hero.is_none_or(|h| (h.at, h.facing.number()) != (seen.hero.at, facing))
                || self.boats.sailed.get(i).copied().flatten() != seen.hero.boat
        })
    }

    /// A hero a reveal brings into sight added after the map's heroes (E24 M5 T12a, MCL-Q94 (a),
    /// *provisional*: the original draws it as the fog lifts; here from the walk's first step, under
    /// the fog until the step that lifts it, E24 M8, design-m8 §8.62): drawn from the next draw, the mouse-over's hint and cursor over it.
    /// The map hero it is, by its index (E24 M8 T5b3). Since E24 M8 T9 (R3-5, R3-6) the one of its
    /// type standing on the map taken to its tile, facing and boat (one last seen elsewhere, MCL-Q44 (b);
    /// a reveal told twice changes nothing), and another hero standing there, which left it out of
    /// the viewer's sight, off the map; without the mouse-over's facts the one standing there.
    fn see(&mut self, seen: &SeenHero) -> usize {
        let at = seen.hero.at;
        // (The one walking stands where his walk has him, not where it began: a hero hired on the tile a
        // computer's set out from took him off the map for good, E24's soak.)
        let walks = |i: usize| self.hero.filter(|_| self.index == Some(i));
        let here: Vec<usize> = (self.heroes.iter().enumerate())
            .filter(|&(i, h)| walks(i).unwrap_or(*h).at == at && !self.left.contains(&i))
            .map(|(i, _)| i)
            .collect();
        if let (None, Some(&index)) = (&self.hover, here.first()) {
            return index;
        }
        let standing = self.standing_hero(seen.id);
        for index in here.into_iter().filter(|&i| Some(i) != standing) {
            self.gone_hero(index);
        }
        let facing = usize::from(seen.hero.facing.number()) % Direction::ALL.len();
        let hero = Hero {
            at,
            facing: Direction::ALL[facing],
        };
        if let Some(index) = standing {
            self.heroes[index] = hero;
            // (In sight again: the next tile explored took him off as one still gone, E24's soak.)
            self.strayed.retain(|&i| i != index);
            // Another player's walker told elsewhere (a teleport) or turned (E24 M8 T11): it stands
            // there, chosen again for its next walk; else its old tile came back with that choice.
            if self.ai.is_some() && self.index == Some(index) {
                self.hero = Some(hero);
                self.lifted = false;
            }
            if let Some(sailed) = self.boats.sailed.get_mut(index) {
                *sailed = seen.hero.boat;
            }
            return index;
        }
        self.heroes.push(hero);
        self.boats.sailed.push(seen.hero.boat);
        Arc::make_mut(&mut self.drawn.seen).push(seen.hero);
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).see(&seen.hero, seen.id, seen.own_name);
        }
        self.heroes.len() - 1
    }

    /// The map hero of a computer's walk whose hero came into sight since the start (E24 M8 T5b3,
    /// design-m8 §8.21, [`Steps::came`], *provisional*): the one of its type standing on the map
    /// (an earlier walk's), else it added as a reveal's on the tile it came into sight on
    /// ([`Loop::see`]; the record's step into sight is then taken unseen onto that tile), as the
    /// walk begins. One the start showed too (E24 L6's review, R-l6-2): its map hero left the
    /// map where it went into the fog or a town, and stands on it again as another one, in its colours
    /// now (by the mouse-over's facts, which every computer's turn has: [`Loop::computer_playable`]).
    fn came(&mut self, came: &SeenHero) -> usize {
        match self.standing_hero(came.id) {
            Some(index) => index,
            None => self.see(came),
        }
    }

    /// The empty boats `boats` put on the map (E24 M4 T6, the reviewer's R3-3: a record's boats
    /// told after its start, [`Move::boats`], [`NextTurn::boats`], [`End::boats`]), each in place
    /// of an empty one on its tile: the view's next draw shows them.
    fn put_boats(&mut self, boats: &[LiveBoat]) {
        for &boat in boats {
            self.boats.empty.retain(|b| b.at != boat.at);
            self.boats.empty.push(boat);
        }
    }

    /// A step off the engine's record (E24 M4 T4a2): the first of the millisecond refuses it
    /// when the millisecond ends ([`Loop::run`]).
    fn off(&mut self, next: Pos) {
        self.refuse(next, Unplayable::Moved);
    }

    /// A step onto `next` the record refuses (E24 M4 T4a2; since E24 M4 T6 any refusal by the
    /// tile, `why`: R3-6's landing): the first of the millisecond refuses it when the millisecond
    /// ends ([`Loop::run`]).
    fn refuse(&mut self, next: Pos, why: fn([i32; 3]) -> Unplayable) {
        if self.off_record.is_none() {
            let at = [i32::from(next.x), i32::from(next.y), i32::from(next.z)];
            self.off_record = Some(why(at));
        }
    }

    /// The selected hero's slot drawn and shown (`hero_list_slot` 0x403560 with -1, 1, 1; design
    /// §4.5), when the list shows it: the portrait, both bars and the frame drawn, the rectangle
    /// (609, 212 + 32 i), 48 × 32 shown, which holds the movement bar and leaves out the mana bar
    /// (and the portrait's last 8 columns): the hero's points shown, its mana as last shown (the
    /// slot's hero and portrait change only by an update, which shows the whole screen; seen at
    /// E24 M4 T2d3, MCL-Q14: the original's, [`Bugs::Original`]); the client's shows its mana too.
    /// Fly's own redraw (`hero_cast_fly` 0x4E59A0) shows the same (E24 M6 T5d1: recorded,
    /// `cast-fly`'s mana bar as at 0).
    fn draw_slot(&mut self) {
        let Some(i) = self.selected_hero() else {
            return;
        };
        let top = self.kingdom.tops[0];
        let hero = self.kingdom.heroes.get(i).copied();
        let shown = i.checked_sub(top).is_some_and(|slot| slot < SLOTS);
        if let Some(hero) = hero.filter(|_| shown)
            && let Some(drawn) = self.drawn.kingdom.heroes.get(i)
        {
            // The client's fix of MCL-Q14 (the user, 2026-10-31; E24 M4 T2d3, design §5.8): the
            // slot shown whole, its mana bar too (a cast's cost).
            let mana = match self.rules.bugs {
                Bugs::Original => drawn.mana,
                Bugs::Fixed => hero.mana,
            };
            if (drawn.points, drawn.mana) != (hero.points, mana)
                && let Some(slot) = Arc::make_mut(&mut self.drawn.kingdom).heroes.get_mut(i)
            {
                slot.points = hero.points;
                slot.mana = mana;
            }
        }
    }

    /// `visit_and_update` 0x4AAAA0's redraws after a human's visit (`visit_object` returned; E24
    /// M5's follow-up, design §5.55): the minimap drawn and shown (`minimap_redraw` with 1, 0x4AAB07);
    /// both lists rebuilt and every item of the dialog drawn but not shown (`hero_list_update` and
    /// `town_list_update` with −1, 1, 0), so the hint on the screen kept (memory's lists drawn at
    /// the next whole screen's show); the quest log's button set and shown (`quest_log_state` with
    /// 1); the cast's and sleep's set by the selected hero, drawn at the next show (their states the
    /// same hero's); the status window built again and shown (`status_window_choose` with 1, 1, 1);
    /// the resource bar drawn and shown (`resource_bar_update` with 1, 1): since E24 L1 (design
    /// §9.10) the engine's treasury in play, whatever the visit told. Then the music asked for again
    /// where it stands closed (0x4AAB70, E24 L11: [`Sound::visit_end`]).
    fn visit_redraws(&mut self, t: u32) {
        self.draw_minimap();
        self.log_button(t);
        self.choose(t, true);
        if !self.purse(t) {
            self.draw_bar();
        }
        if let Some(sound) = &mut self.sound {
            sound.visit_end(t);
        }
    }

    /// Both lists drawn as memory holds them, shown with the whole screen (`hero_list_update`
    /// 0x4032E0, `town_list_update` 0x403420 with their redraws: every item of the dialog drawn).
    fn draw_lists(&mut self) {
        if *self.drawn.kingdom != self.kingdom {
            self.drawn.kingdom = Arc::new(self.kingdom.clone());
        }
        // Every item drawn (`dialog_redraw` 0x5FF020 with the whole range): the chat's edit 38,
        // drawn after the status bar over its box, paints its picture with no text over the
        // hint (`edit_draw` 0x5BB400; E24 M3 T6b1, design §4.13). Memory keeps the hint and the
        // item looked at last: only another item's or the map's next hint shows a text again.
        // The client draws the mouse's item's hint again at the turn's end (MCL-Q22).
        match self.rules.bugs {
            Bugs::Original => self.drawn.hint = Hint::Empty,
            Bugs::Fixed => self.rehint = true,
        }
    }

    /// The view drawn and shown: at the objects' step and the palettes now, the walk's offset, the
    /// hero and the arrows; the minimap as last drawn (`drawn.minimap`, which only
    /// [`Loop::draw_minimap`] writes); then the status window chosen (0x40F861,
    /// E24 M3 T5b2).
    fn draw(&mut self, t: u32) {
        // A hot seat's cover draws the view from the map's corner (E24 M5 T5, design §5.31:
        // `view_draw_here` 0x40F870 with 1), the view's corner kept.
        let view = match self.covered {
            Some(_) => ViewAt {
                x: 0,
                y: 0,
                ..self.view
            },
            None => self.view,
        };
        // A walk aside keeps its frame until its next (the view drawn meanwhile: E24 M8).
        let aside = self.lifted && self.told().is_some();
        let stands = aside
            && self.drawn.aside
            && (self.drawn.offset, self.drawn.hero) == (self.walk.offset, self.hero);
        let lifted = match self.drawn.lifted.filter(|_| stands) {
            Some(shown) => Some(shown),
            None => self.lifted.then_some([self.walk.group, self.walk.frame]),
        };
        self.drawn = Draw {
            view,
            frames: self.steps,
            cycles: self.ticks.saturating_sub(1),
            offset: self.walk.offset,
            aside,
            hero: self.hero,
            lifted,
            path: self.arrows(),
            minimap: self.drawn.minimap.clone(),
            kingdom: Arc::clone(&self.drawn.kingdom),
            hint: self.drawn.hint.clone(),
            selected: self.index,
            pressed: core::mem::take(&mut self.drawn.pressed),
            message: self.drawn.message.take(),
            described: self.drawn.described.take(),
            computer: self.drawn.computer,
            waiting: self.drawn.waiting,
            replaying: self.drawn.replaying,
            started: self.drawn.started,
            heroes: if *self.drawn.heroes == self.heroes {
                Arc::clone(&self.drawn.heroes)
            } else {
                Arc::new(self.heroes.clone())
            },
            seen: Arc::clone(&self.drawn.seen),
            gone: Arc::clone(&self.drawn.gone),
            dissolve: None,
            fading: self.fade_drawn(t),
            revealed: self.drawn.revealed,
            attacking: self.drawn.attacking,
            owners: Arc::clone(&self.owners),
            pictures: Arc::clone(&self.drawn.pictures),
            hidden: self.hidden,
            boats: if *self.drawn.boats == self.boats {
                Arc::clone(&self.drawn.boats)
            } else {
                Arc::new(self.boats.clone())
            },
            walked: Arc::clone(&self.walked_tiles),
            fogged: Arc::clone(&self.fogged),
            added: Arc::clone(&self.drawn.added),
            switch: None,
            left: self.left.clone(),
            cover: self.covered,
            seat: self.seat_shown,
            // The chat over the view (E24 M5 T5 part five: `view_draw_chat` 0x40F833).
            chat: self.chat_draw(t),
            edit: self.edit.clone(),
            gate: self.drawn.gate.take(),
            shipyard: self.drawn.shipyard.take(),
            clip: self.drawn.clip.take(),
            under: self.drawn.under.take(),
        };
        self.choose(t, false);
    }

    /// The status window chosen (`status_window_choose` 0x415DE0; design §4.8, §4.9): a kind
    /// asked whose end has come back to the selection's (0); then the kind asked built (1 the
    /// date's, 2 the kingdom's, 6 a pile's: E24 M4 T2a2) or for 0 the selection's window (the hero's, else the town's, else
    /// the date's), drawn and shown at once. Without `force` (a view's draw, 0x40F861) the kind
    /// shown builds nothing, but the date's steps its frame ([`Loop::date_window`]); with it (a
    /// hero's selection 0x41800B, a key's step 0x4090FE) the window is built again. A window the
    /// live part does not give (none shown, or the selection's unknown) is left as it is.
    fn choose(&mut self, t: u32, force: bool) {
        // A computer player's turn shows kind 5, which its own steps draw (E24 M4 T1b2).
        if self.kingdom.status.is_none() || self.ai.is_some() {
            return;
        }
        if self.asked != 0 && t >= self.end {
            self.asked = 0;
        }
        let shown = self.kingdom.status.as_ref().map(Status::kind);
        // The kind asked compared first, its window cloned only when it is built (T7b2, F1-5:
        // an unforced draw of the kind shown builds nothing).
        let builds = |kind: u8| force || shown != Some(kind);
        let selection = self.kingdom.selection.as_ref().or_else(|| {
            self.kingdom
                .status
                .as_ref()
                .filter(|s| matches!(s, Status::Hero(_) | Status::Town(_)))
        });
        let window = match (self.asked, self.kingdom.selected, selection) {
            (1, _, _) | (0, Selected::None, _) => None,
            (2, _, _) => match &self.realm {
                Some(realm) => Some(builds(2).then(|| Status::Kingdom(realm.clone()))),
                None => return,
            },
            // A pile's kind 6 (E24 M4 T2a2 part B).
            (KIND_FOUND, _, _) => match &self.found {
                Some(found) => Some(builds(KIND_FOUND).then(|| Status::Found(found.clone()))),
                None => return,
            },
            (0, Selected::Hero(_), Some(s @ Status::Hero(_)))
            | (0, Selected::Town(_) | Selected::Ally(..), Some(s @ Status::Town(_))) => {
                Some(builds(s.kind()).then(|| s.clone()))
            }
            _ => return,
        };
        let (next, built) = match window {
            None => {
                let date = match self.kingdom.status {
                    Some(Status::Date(date)) if !force => Some(date),
                    _ => None,
                };
                // A forced build of the date's window already shown (a selection, a key's step)
                // sounds the day again in the original's profile alone (MCL-Q90 (b), E24 M5
                // T10a: a sound slip, fixed as the drawing's are).
                let again = force && matches!(self.kingdom.status, Some(Status::Date(_)));
                let sounds = !again || self.rules.bugs == Bugs::Original;
                (self.date_window(t, date, sounds), date.is_none())
            }
            Some(next) => {
                let built = next.is_some();
                (next, built)
            }
        };
        // A window built anew drops the old one's items, a press they held with them (E24 M3
        // T6b2: `status_panel_set` 0x402C10).
        if built {
            self.status_held = false;
        }
        if let Some(status) = next.filter(|s| self.kingdom.status.as_ref() != Some(s)) {
            // The selection's window kept as another takes its place (E24 M3 T6b2: a click's),
            // for the chooser's kind 0 to build again.
            let selection = |s: &Status| matches!(s, Status::Hero(_) | Status::Town(_));
            if self.kingdom.selection.is_none()
                && !selection(&status)
                && self.kingdom.status.as_ref().is_some_and(selection)
            {
                self.kingdom.selection.clone_from(&self.kingdom.status);
            }
            self.kingdom.status = Some(status.clone());
            Arc::make_mut(&mut self.drawn.kingdom).status = Some(status);
        } else if built && self.drawn.kingdom.status != self.kingdom.status {
            // Built again with what changed under it since it was drawn (a cast's cost,
            // [`Loop::spend_mana`]).
            Arc::make_mut(&mut self.drawn.kingdom)
                .status
                .clone_from(&self.kingdom.status);
        }
    }

    /// The date's window (E24 M3 T5b2, design §4.9): the one `shown` its frame stepped once the
    /// tables' step has passed since its last step and while it is short of its picture's last
    /// (`status_date_update` 0x4511A0: the frame drawn and its rectangle shown at once); else
    /// built at its first frame (0x450DD0), the day's playing its sound where it `sounds`.
    fn date_window(&mut self, t: u32, shown: Option<DateStatus>, sounds: bool) -> Option<Status> {
        let shows = self.rules.date.shows(self.kingdom.date);
        if let Some(date) = shown {
            let next = date.frame.saturating_add(1);
            if next >= shows.frames || t.saturating_sub(self.stepped) < self.rules.date.step {
                return None;
            }
            self.stepped = t;
            return Some(Status::Date(DateStatus { frame: next }));
        }
        self.stepped = t;
        if !shows.week
            && sounds
            && let Some(sound) = &mut self.sound
        {
            sound.effect(t, &self.rules.date.sound);
        }
        Some(Status::Date(DateStatus { frame: 0 }))
    }

    /// A walk's frame drawn: pass 9 steps the lifted hero's frame after it (0x47FF6D); with none
    /// lifted it does not run (E24 M4 T2d2: a boarding's and a landing's step keep frame 0).
    fn frame_drawn(&mut self, t: u32) {
        self.draw(t);
        if !self.lifted {
            return;
        }
        self.walk.frame = (self.walk.frame + 1)
            .checked_rem(self.rules.walk.frames)
            .unwrap_or(0);
        // At the frame's wrap to 0 the queued step sound (0x47FF88).
        if self.walk.frame == 0
            && let Some(sound) = &mut self.sound
        {
            sound.wrap(t);
        }
    }

    /// The objects' step after a redraw (0x408B26, `view_show_step` 0x40F270): once the clock has
    /// reached the deadline, +0x100 grows by one and the deadline moves on by the larger of the
    /// step and its lateness (a late one to the clock: the next idle message redraws again).
    fn step_objects(&mut self, t: u32) {
        if t >= self.frame_at {
            self.steps = self.steps.saturating_add(1);
            let late = t - self.frame_at;
            self.frame_at = self
                .frame_at
                .saturating_add(self.rules.frame_ms.max(late).max(1));
        }
    }

    /// Whether the cursor is one of the edge cursors.
    fn edge_cursor(&self) -> bool {
        (self.rules.edges..self.rules.edges.saturating_add(DIRECTIONS)).contains(&self.cursor.frame)
    }
}

/// The button an open box shows pressed, if any.
fn pressed(open: &Open) -> Option<u16> {
    open.message
        .shown
        .states
        .iter()
        .find(|(_, s)| s.pressed)
        .map(|(&id, _)| id)
}

/// A box's key's name, which its key's release matches ([`Open::key`]).
const fn key_name(key: Key) -> &'static str {
    match key {
        Key::Ok => "Return",
        Key::Cancel => "Escape",
    }
}

/// Whether the dialog's item `id` is a button (`def_button_message`'s): the buttons 3 to 12 and
/// the lists' arrows.
const fn is_button(id: u16) -> bool {
    matches!(id, 3..=14 | 30 | 31)
}

/// The list and slot of a list's item (`adventure_click`'s table 0x409A44): a hero list's
/// selection frame (false; over its portrait, which the original's table names too, and taking
/// the mouse in every slot: the portrait is never the item under it), a town list's picture
/// (true); none for another item (the bars take no click).
const fn list_slot(id: u16) -> Option<(bool, usize)> {
    match id {
        39..=43 => Some((false, (id - 39) as usize)),
        32..=36 => Some((true, (id - 32) as usize)),
        _ => None,
    }
}

/// A path's arrows in its order from the hero's tile, each with the step onto it: each the one
/// arrow left that neighbours the last on its level; `None` when one has none or several.
#[must_use]
pub fn chain(from: Pos, arrows: &[Arrow]) -> Option<Vec<(Direction, Arrow)>> {
    let mut left = arrows.to_vec();
    let mut at = from;
    let mut out = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let near: Vec<(usize, Direction)> = left
            .iter()
            .enumerate()
            .filter_map(|(i, a)| Direction::between(at, a.at).map(|d| (i, d)))
            .collect();
        let [(i, direction)] = near[..] else {
            return None;
        };
        let arrow = left.remove(i);
        out.push((direction, arrow));
        at = arrow.at;
    }
    Some(out)
}

/// A path's arrows in the order given from the hero's tile `from`, each with the step onto it (E24
/// M5 T7b: the engine's reach, [`crate::reach::Reach::paths`], whose paths come in order, where
/// [`chain`] finds two neighbours when a path turns back beside its start); `None` when one is no
/// neighbour of the last on its level.
#[must_use]
pub fn in_order(from: Pos, arrows: &[Arrow]) -> Option<Vec<(Direction, Arrow)>> {
    let mut at = from;
    arrows
        .iter()
        .map(|&arrow| {
            let direction = Direction::between(at, arrow.at)?;
            at = arrow.at;
            Some((direction, arrow))
        })
        .collect()
}

/// A chosen hero's path made again from its tile `from` (E24 M5 T8, R2-3; the original's from
/// its destination, `hero_select` 0x417FE2): in its order where that walks from `from` to the
/// destination's arrow (a path the loop kept, [`Loop::keep_path`]: the engine's turning back
/// beside its start, which [`chain`] cannot order), else [`chain`]'s (a staged one, in memory's
/// order).
fn remade(from: Pos, arrows: &[Arrow]) -> Option<Vec<(Direction, Arrow)>> {
    in_order(from, arrows)
        .filter(|path| path.last().is_some_and(|(_, a)| a.arrow == DESTINATION))
        .or_else(|| chain(from, arrows))
}

/// The arrows of a path the hero walks whole today from `from` along `tiles` (E24 M4 T4a2,
/// design §5.12, *provisional*: a record's `MoveHero`, which the engine walks whole that day,
/// ADV-MOV-006): each tile it passes `table` (`path_arrow_frames` 0x6782AC: by the step into it
/// plus 8 × the step out of it, [`Direction::number`]) plus 2, the destination
/// [`DESTINATION`]; all green (`make_hero_path` 0x418DD0's red twin is for a step the points do
/// not pay). `None` when two tiles in a row are no neighbours on one level, or the table holds
/// no arrow for a pair of steps.
#[must_use]
pub fn arrows(table: &[u8], from: Pos, tiles: &[Pos]) -> Option<Vec<Arrow>> {
    let mut at = from;
    let mut steps = Vec::with_capacity(tiles.len());
    for &tile in tiles {
        steps.push((Direction::between(at, tile)?, tile));
        at = tile;
    }
    steps
        .iter()
        .enumerate()
        .map(|(i, &(into, tile))| {
            let arrow = match steps.get(i + 1) {
                None => DESTINATION,
                Some(&(out, _)) => {
                    let n = into.number() + 8 * out.number();
                    let frame = table.get(usize::try_from(n).unwrap_or(usize::MAX))?;
                    u16::from(*frame) + 2
                }
            };
            Some(Arrow { at: tile, arrow })
        })
        .collect()
}

/// A sequence played: the state after each millisecond from 0 to `until`, the actions at their
/// milliseconds (from 1; one at 0 or after `until` is not played).
///
/// # Errors
/// The millisecond of the first action the loop cannot play yet, and why.
pub fn play(
    rules: Rules,
    start: &Start,
    actions: &BTreeMap<u32, Vec<Action>>,
    until: u32,
) -> Result<Vec<State>, (u32, Unplayable)> {
    play_held(rules, start, actions, until).map(|(states, _)| states)
}

/// The states each millisecond showed before its last, by millisecond (E24 M4 T1b2: [`play_held`]).
pub type Held = BTreeMap<u32, Vec<State>>;

/// [`play`] with the states each millisecond showed before its last (E24 M4 T1b2: a computer's
/// single draws at speed 4, [`Loop::take_held`]), by millisecond where there are any.
///
/// # Errors
/// As [`play`].
pub fn play_held(
    rules: Rules,
    start: &Start,
    actions: &BTreeMap<u32, Vec<Action>>,
    until: u32,
) -> Result<(Vec<State>, Held), (u32, Unplayable)> {
    let mut l = Loop::start(rules, start).map_err(|why| (0, why))?;
    let mut states = Vec::with_capacity(usize::try_from(until).unwrap_or(0).saturating_add(1));
    let mut held = BTreeMap::new();
    states.push(l.state(0));
    for t in 1..=until {
        let given = actions.get(&t).map_or(&[][..], Vec::as_slice);
        l.run(t, given).map_err(|why| (t, why))?;
        let shown = l.take_held();
        if !shown.is_empty() {
            held.insert(t, shown);
        }
        states.push(l.state(t));
    }
    Ok((states, held))
}

/// The cues a sequence gave, with their milliseconds, in order ([`play_heard`]).
pub type Heard = Vec<(u32, Cue)>;

/// [`play`] with the sound's cues given, with their milliseconds, in order (E24 M5 T5: a sound
/// run's samples compared, `timelines/<id>-sounds.txt`).
///
/// # Errors
/// As [`play`].
pub fn play_heard(
    rules: Rules,
    start: &Start,
    actions: &BTreeMap<u32, Vec<Action>>,
    until: u32,
) -> Result<(Vec<State>, Heard), (u32, Unplayable)> {
    let mut l = Loop::start(rules, start).map_err(|why| (0, why))?;
    let mut states = Vec::with_capacity(usize::try_from(until).unwrap_or(0).saturating_add(1));
    states.push(l.state(0));
    let mut cues = l.take_cues();
    for t in 1..=until {
        let given = actions.get(&t).map_or(&[][..], Vec::as_slice);
        l.run(t, given).map_err(|why| (t, why))?;
        states.push(l.state(t));
        cues.extend(l.take_cues());
    }
    Ok((states, cues))
}

/// The timeline's lines (design §3.2): at 0 the view, the objects, the cycles, the cursor, the
/// buttons (move hero's and next hero's states, 1 enabled; E24 M3 T2a) and the selected hero's
/// points (E24 M3 T4b; none without one), then each one where it changed, in that order within a
/// millisecond; after 0 the walk's (§3.5) where
/// they changed: the selected hero, the walk's drawing, since E24 M4 T1a the date and the current
/// player, since T1b2 another player's turn's window, the path's arrows; and a `screen` line
/// where `screens` gives the box the screen changed in (never at 0, whose screen is always kept).
#[must_use]
pub fn lines(states: &[State], screens: &BTreeMap<u32, [i32; 4]>) -> Vec<String> {
    let mut out = Vec::new();
    let mut last: Option<&State> = None;
    // The last points written: a state without a selected hero writes none and keeps them (E24
    // M3 T6b1: a town chosen, then a hero of the same points, writes no line).
    let mut points_written = None;
    for s in states {
        let changed = |f: fn(&State) -> String| last.is_none_or(|l| f(l) != f(s));
        let view = |s: &State| format!("view {} {} {}", s.view.x, s.view.y, s.view.z);
        let objects = |s: &State| format!("objects {}", s.objects);
        let cycles = |s: &State| format!("cycles {} {}", s.cycles, s.cycles);
        let cursor = |s: &State| {
            format!(
                "cursor {} {} {} {}",
                s.cursor.kind, s.cursor.frame, s.cursor.at[0], s.cursor.at[1]
            )
        };
        let buttons = |s: &State| {
            let b = s.buttons;
            format!(
                "buttons {} {}",
                u8::from(b.move_hero),
                u8::from(b.next_hero)
            )
        };
        for f in [view, objects, cycles, cursor, buttons] {
            if changed(f) {
                out.push(format!("{} {}", s.t, f(s)));
            }
        }
        if let Some(points) = s.points.filter(|p| points_written != Some(*p)) {
            out.push(format!("{} points {points}", s.t));
            points_written = Some(points);
        }
        if let Some(l) = last {
            if s.hero != l.hero {
                // None selected (a town chosen): the line without numbers.
                out.push(s.hero.map_or_else(
                    || format!("{} hero", s.t),
                    |h| {
                        let (at, facing) = (h.at, h.facing.number());
                        format!("{} hero {} {} {} {facing}", s.t, at.x, at.y, at.z)
                    },
                ));
            }
            if s.walk != l.walk {
                let Walk {
                    group,
                    frame,
                    offset,
                } = s.walk;
                let [x, y] = offset;
                out.push(format!("{} walk {group} {frame} {x} {y}", s.t));
            }
            // The date and the current player where they change (E24 M4 T1a).
            if s.date != l.date {
                let Date { month, week, day } = s.date;
                out.push(format!("{} date {month} {week} {day}", s.t));
            }
            if s.player != l.player {
                out.push(format!("{} player {}", s.t, s.player));
            }
            // Another player's turn's window where its frames change, the line alone once another
            // kind shows (E24 M4 T1b2).
            if s.other != l.other {
                out.push(s.other.map_or_else(
                    || format!("{} other", s.t),
                    |[crest, sand, glass]| format!("{} other {crest} {sand} {glass}", s.t),
                ));
            }
            // The spell book where it opens and leaves (E24 M4 T2d3).
            if s.book != l.book {
                out.push(format!("{} book {}", s.t, u8::from(s.book)));
            }
            // A hot seat's colour shown and its turn's clock where they change (E24 M5 T5: the
            // timer's pause never set, `<started> 0`).
            if let (Some(shown), Some(was)) = (s.shown, l.shown)
                && shown != was
            {
                out.push(format!("{} shown {shown}", s.t));
            }
            if let (Some(timer), Some(was)) = (s.timer, l.timer)
                && timer != was
            {
                out.push(format!("{} timer {} 0", s.t, u8::from(timer)));
            }
            // The screen chat where it changes, then the warning given (E24 M5 T5 part five).
            if let (Some(chat), Some(was)) = (&s.chat, &l.chat)
                && chat != was
            {
                let drawn: String = chat.iter().map(|d| format!(" {d}")).collect();
                out.push(format!("{} chat {}{drawn}", s.t, chat.len()));
            }
            if let Some(next) = s.warning {
                out.push(format!("{} warning {next}", s.t));
            }
            if s.arrows != l.arrows {
                let arrows: String = s
                    .arrows
                    .iter()
                    .map(|a| format!(" {},{},{},{}", a.at.x, a.at.y, a.at.z, a.arrow))
                    .collect();
                out.push(format!("{} arrows{arrows}", s.t));
            }
        }
        // The battle shown whole (E24 M4 T5b2): its winner.
        if let Some(winner) = s.battle {
            out.push(format!("{} battle {winner}", s.t));
        }
        if s.t > 0
            && let Some([x0, y0, x1, y1]) = screens.get(&s.t)
        {
            out.push(format!("{} screen {x0},{y0},{x1},{y1}", s.t));
        }
        last = Some(s);
    }
    out
}

/// The box two frames differ in outside the `masked` rectangles (left, top, right, bottom, the last
/// two exclusive), as the timeline's `screen` lines give it (the harness's `changed_box` over the
/// screen outside the panels' mask, `clients/map/masks.toml`; E24 M3 T2a: the whole screen but the
/// mask); `None` when nothing there differs. Frames of other sizes differ in all of `after`.
#[must_use]
pub fn changed(before: &Screen, after: &Screen, masked: &[[i32; 4]]) -> Option<[i32; 4]> {
    let [right, bottom] = [after.width(), after.height()].map(|v| i32::try_from(v).unwrap_or(0));
    if (before.width(), before.height()) != (after.width(), after.height()) {
        return Some([0, 0, right, bottom]);
    }
    let hidden = |x: i32, y: i32| {
        masked
            .iter()
            .any(|&[x0, y0, x1, y1]| (x0..x1).contains(&x) && (y0..y1).contains(&y))
    };
    let mut found: Option<[i32; 4]> = None;
    for y in 0..bottom {
        for x in 0..right {
            let (x64, y64) = (i64::from(x), i64::from(y));
            if before.pixel(x64, y64) != after.pixel(x64, y64) && !hidden(x, y) {
                let [x0, y0, x1, y1] = found.unwrap_or([x, y, x + 1, y + 1]);
                found = Some([x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)]);
            }
        }
    }
    found
}

mod aftermath;
use aftermath::{Aftermath, Fallen};
pub use aftermath::{Wake, chooses_twice};
mod aside;
mod before;
mod chat;
pub use chat::sent;
mod clip;
mod clock;
mod defend;
mod enter;
mod given;
mod goals;
use goals::{Goals, Led};
mod hand;
mod hidden;
mod hold;
mod kingdom;
pub use kingdom::KingdomAsked;
mod leaps;
mod learnt;
mod minimap;
mod missed;
mod notices;
mod options;
pub use options::Options;
mod opened;
mod popups;
pub mod screens;
mod shipyards;
mod sounding;
mod streamed;
use streamed::Goes;
pub use streamed::{DRAW_MS, Later, StepAsked, Streamed};
mod towns;
mod turned;
mod unpaid;

#[cfg(test)]
pub(crate) mod tests;
