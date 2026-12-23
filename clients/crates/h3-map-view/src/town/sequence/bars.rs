//! The bars' moves on the town screen (E24 M7 T3b, `docs/epics/E24-design-m7.md` §7.22):
//! `town_garrison_click` 0x5D4C10's modes in the hover's mode, read whole (E09 T21, T62; M6 T1c2;
//! T3b the heroes'), each asked of the host before it is played ([`Screen::ask`]):
//!
//! - **A portrait** (the crest's 100, the upper portrait's 122 and its frame 123, the lower's 124
//!   and 125): with nothing or a stack selected its select (mode 0: "Select %s (in garrison)",
//!   "(visiting)"; "Empty" with no hero, no mode), with a portrait selected `town_hero_hover`
//!   0x5C7250 (`garrison::Hints::heroes`: the hero screen 4, the visitor in 7, the garrison hero
//!   out 8, the swap 9). A portrait's select replaces a stack's and disables Split (0x5D4CA2).
//! - **The moves** (a stack's merge 2 and move or swap 3, the heroes' 7, 8, 9; Space's 9): the
//!   host's command, then its facts after it taken as a switch's (the view kept) or, for the
//!   heroes', a refusal's OK box (GENRLTXT 276, 19, 20: `town_hero_in_click` 0x5D5150 and
//!   `town_hero_out_click` 0x5D5220, `message_box` style 1 centred) given by the host
//!   ([`Screen::refuse`]); then the click's end (0x5D509F: nothing selected, the split mode off,
//!   both bars drawn again, Split disabled) and the hover again at the click's point
//!   (`town_screen_proc` 0x5D420F, the click's message): a box's at its close.
//! - **The windows** (the creature dialog of mode 1 at (119, 20) with its Dismiss for a bar
//!   without a hero or an army of more than one stack, 0x5D4D28; the split dialog of mode 5 at
//!   (177, 20), the split mode off at its opening): the host's to lay out, draw and drive (M6's
//!   `crate::creature`, `crate::split`; [`Window`]), the screen marking it shown with the town's
//!   procedure held (no frame step) and the mouse's point kept; the command it answers (the
//!   split's OK, the dismissal's yes) asked of the host as a move's, its facts after given; its
//!   close ([`Screen::window_closed`]) the click's end, its question's box ([`Screen::window_asks`])
//!   the box's cursor, the creature dialog's idle tick (`h3_ui::stats::STEP_MS`, 0x5F4FFE: the
//!   frames' deadline `frame_deadline` 0x698998, shared, set 100 ms on at its opening and moved on
//!   by its ticks: recorded, `castle-dismiss`'s `600 due 700`; its creature stepped and drawn by
//!   the host when that deadline moves, `dialog_creature_step` 0x4EB060: E24 M7 T6d4, design-m7
//!   §7.54), the cursor the creature dialog sets ([`Screen::window_cursor`]:
//!   `crdeflt.def`'s frame 1 over an item, 0 elsewhere, `h3_ui::stats::Modal::cursor`) kept after
//!   it (recorded: `castle-dismiss`).
//! - **The hero screen** (mode 4; E24 M7 T6d3, design-m7 §7.52): asked of the host, which lays
//!   out M6's screen of the bar's hero at (64, 7) without Dismiss (`hero_screen_no_dismiss`) and
//!   drives it (its notice in play until T6d4); the screen marks it shown ([`Window::Hero`]) with
//!   the town's procedure held and its frames' deadline kept (no tick: recorded, `hero-screen`'s
//!   step due at 750 not run), its close ([`Screen::window_closed`], the facts after the moves
//!   made in it given) the click's end and the hover at the click's point as the creature
//!   dialog's, the overdue step at once.
//! - **The right presses** (`town_screen_bars_right` 0x5D4060, T6d3): a portrait's frame (123,
//!   125) with its bar's hero holds the hero's quick view ([`Ask::Quick`], [`Window::Quick`]), a
//!   slot holding a stack its creature dialog with the town ([`Ask::Held`], [`Window::Held`]),
//!   both the host's to lay out, the mouse hidden, no tick; the rest of the bars (a portrait, an
//!   empty slot, a frame without its hero, the crest) nothing. The release: the town again, its
//!   overdue step at once, no hover (the press's ran), the selection kept.
//!
//! The owner tests are the hovers' (since E24 M7 T4d2, design-m7 §7.30: an ally's town's upper
//! bar another player's, `Screen::bar_hover`, `garrison::Hints::heroes`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::GameCommand;

use super::{Cursor, DEFAULT, Input, Key, Popup, Screen, Shows, Unmodelled, drawn_at};
use crate::garrison::{Bar, Mode};
use crate::town::hover::Under;
use crate::town::transformer::Step;

/// The upper bar's crest (`crest58.def`), shown without a garrison hero.
const CREST: u16 = 0x64;

/// The heroes' moves (`TownCommand::Heroes`: TWN-ROW-002 to -004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heroes {
    /// The visitor into the garrison (mode 7, `Enter`).
    Enter,
    /// The garrison hero out onto the entrance (mode 8, `Leave`).
    Leave,
    /// The two swapped (mode 9 and Space, `Swap`).
    Swap,
}

/// What an input asks of the host before the screen plays it (E24 M7 T3b): the engine's command
/// whose facts after it the host gives ([`Screen::give`]; a heroes' refusal [`Screen::refuse`]),
/// a window the host lays out and drives ([`Window`]), the hero screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// A stack moved onto a slot (modes 2 and 3: merged, moved or swapped; the engine's `Move`).
    Move {
        /// The selected stack's bar and slot.
        from: (Bar, u8),
        /// The target's.
        to: (Bar, u8),
    },
    /// The heroes' move.
    Heroes(Heroes),
    /// The split dialog of the selected stack onto the target (mode 5).
    Split {
        /// The selected stack's bar and slot.
        from: (Bar, u8),
        /// The target's.
        to: (Bar, u8),
    },
    /// The creature dialog of a stack (mode 1), its Dismiss offered or not.
    View {
        /// The stack's bar and slot.
        at: (Bar, u8),
        /// The Dismiss offered.
        dismiss: bool,
    },
    /// The hero screen of the bar's hero (mode 4).
    Hero(Bar),
    /// The quick view of the bar's hero held by the right button (E24 M7 T6d3: its portrait's
    /// frame pressed).
    Quick(Bar),
    /// The creature dialog of a bar's stack (its bar and slot) held by the right button, with the
    /// town (E24 M7 T6d3).
    Held((Bar, u8)),
    /// A window's command (the split dialog's OK, the creature dialog's dismissal).
    Command(GameCommand),
    /// The hall's facts of the town ([`Screen::give_hall`]): a left click on its hall's building
    /// (E24 M7 T4c2).
    Hall,
    /// A building built (its original id): Build's click in its dialog over the hall, the engine's
    /// command; the facts after it given as a move's (E24 M7 T4c2).
    Build(u8),
    /// The fort's facts of the town ([`Screen::give_window`]): a left click on its Fort, Citadel
    /// or Castle (E24 M7 T5c2).
    Fort,
    /// The guild's facts of the town and the book's offer ([`Screen::give_window`]): a left click
    /// on its Mage Guild (E24 M7 T5c2).
    Guild,
    /// The hire of a building (its original id: a dwelling, a horde, the Portal of Summoning): a
    /// left click on it in the view, a press on a fort's row; the host's recruit dialog
    /// ([`Window::Hire`], E24 M7 T5c2).
    Hire(u8),
    /// The spell book bought: the book's offer's Yes (the engine's `BuySpellBook`, E24 M7 T5c2);
    /// the guild opens after it.
    BuyBook,
    /// The Blacksmith's facts of the building (its original id: the Blacksmith, a Stronghold's
    /// Ballista Yard) for the visitor ([`Screen::give_window`]): a left click on it (E24 M7 T6a3).
    Smith(u8),
    /// The building's war machine bought for the visitor: Buy in the Blacksmith's dialog (the
    /// engine's `BuyWarMachine`, E24 M7 T6a3).
    BuyMachine(u8),
    /// The Skeleton Transformer's facts ([`Screen::give_window`]) for the army of the bar it is
    /// given: a left click on it (E24 M7 T6a3).
    Transformer(Bar),
    /// A creature type's dialog of the creature (its original number) over the Transformer: held
    /// by the right button, else modal (its OK); the host's ([`Window::Type`], E24 M7 T6a3).
    CreatureType {
        /// The creature.
        creature: u16,
        /// Held by the right button.
        held: bool,
    },
    /// The Shipyard's boat dialog (E24 M7 T6e1, design-m7 §7.65: `town_screen_proc`'s case 6,
    /// 0x5D36B4): a left click on its Shipyard; the host's ([`Window::Shipyard`], M6's
    /// `h3_ui::shipyard` with the town's faction), its Build the engine's `TownCommand::BuildBoat`.
    Shipyard,
    /// The Magic University's dialog for the hero of the bar given (E24 M7 T6e1: a Conflux's 21,
    /// `town_university_open` 0x5D2DA0, the student [`Screen::student`]'s): the engine's
    /// `TownCommand::University`, the host's dialog of its decision ([`Window::University`]).
    University(Bar),
    /// The tavern dialog of the town (E24 M7 T6e2, design-m7 §7.69: a left click on its Tavern 5
    /// or a Castle's Brotherhood of the Sword 22, `town_tavern_click` 0x5D82B0): the host's
    /// (M6's `h3_ui::tavern` with the town's visitor, [`Window::Tavern`]), its Recruit the
    /// engine's `TownCommand::Hire`.
    Tavern,
    /// The town list of the Castle Gate (E24 M7 T6e4, design-m7 §7.78: an Inferno's 22 with a
    /// visitor, `town_castle_gate` 0x5D8480): the host's (M6's `h3_ui::town_gate` with
    /// `Caller::CastleGate`, [`Window::Gate`]), its OK the engine's `TownCommand::CastleGate`, the
    /// facts after it the town's the visitor went to.
    Gate,
    /// The market's window on the screen it opens (E24 M7 T6e3, design-m7 §7.73: a left click on
    /// the Marketplace 14, the Artifact Merchants 17 or the Freelancer's Guild 21; the host's, M6's
    /// `h3_ui::market` of the engine's `TownCommand::Market`, [`Window::Market`]).
    Market(h3_ui::market::Screen),
    /// The Skeleton Transformer's work, asked at its Cancel's click when the given army changed
    /// (E24 M7 T6a4, design-m7 §7.40): the engine's commands on the army of the bar it was given
    /// (its holding army is no state of the game: [`crate::town::transformer::Transformer::work`]),
    /// the facts after them given as a move's.
    Transform {
        /// The bar whose army it was given.
        bar: Bar,
        /// The engine's commands, in order.
        steps: Vec<Step>,
    },
}

/// A window over the screen, the host's (E24 M7 T3b): M6's dialogs a click opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// The creature dialog (mode 1).
    Creature,
    /// The split dialog (mode 5).
    Split,
    /// The recruit dialog of a hire (E24 M7 T5c2): over the town screen or the fort's window.
    Hire,
    /// A creature type's dialog over the Skeleton Transformer, modal (E24 M7 T6a3), its clock
    /// the creature dialog's (E24 M7 T9: recorded, `transformer-right`).
    Type,
    /// A creature dialog held by the right button (no tick, the mouse hidden): a creature type's
    /// over the Skeleton Transformer (E24 M7 T6a3), a bar's stack's with the town over the town
    /// screen (T6d3).
    Held,
    /// The hero screen of a bar's hero (mode 4, E24 M7 T6d3): modal, no tick (the town's frames'
    /// deadline kept).
    Hero,
    /// The quick view of a bar's hero held by the right button (E24 M7 T6d3): no tick, the mouse
    /// hidden.
    Quick,
    /// A hero's level-up's dialog between the visit's boxes (E24 M7 T6d3, design-m7 §7.53:
    /// `level_up_dialog` 0x4F8880 at the Academy of Battle Scholars' experience): modal, no tick
    /// (the town's frames' deadline kept), its offer chosen then its OK.
    LevelUp,
    /// The Shipyard's boat dialog (E24 M7 T6e1, design-m7 §7.65): its boat stepped on the town's
    /// frames' deadline as the creature dialog's idle tick moves it (100 ms, kept at its opening),
    /// the town's Exit set aside while it runs (0x200/5 with 0x4008).
    Shipyard,
    /// The Magic University's dialog (E24 M7 T6e1): modal, no tick (the town's frames' deadline
    /// kept); what shows over it the host's to tell ([`Screen::window_top`]).
    University,
    /// The tavern dialog (E24 M7 T6e2, design-m7 §7.69): modal, no tick (the town's frames'
    /// deadline kept: recorded, `tavern-visitor`), its clip the host's; what shows over it the
    /// host's to tell ([`Screen::window_top`]: an offer's held hero screen, the Thieves' Guild).
    Tavern,
    /// The Castle Gate's town list (E24 M7 T6e4, design-m7 §7.78): modal, no tick (the town's
    /// frames' deadline kept), no cursor of its own.
    Gate,
    /// The market's window (E24 M7 T6e3, design-m7 §7.73): modal, no tick (the town's frames'
    /// deadline kept); what shows over it the host's to tell ([`Screen::window_top`]: a held
    /// creature dialog or artifact's box, GENRLTXT 22's OK box).
    Market,
}

impl Window {
    /// Its kind as a timeline's `top` names it (`h3adv.screen_kind`).
    pub(super) const fn top(self) -> &'static str {
        match self {
            Self::Creature | Self::Type | Self::Held => "creature",
            Self::Split | Self::Hire => "split",
            Self::Hero => "hero",
            Self::Quick => "other",
            Self::LevelUp => "level_up",
            Self::Shipyard => "boat",
            Self::University => "university",
            Self::Tavern => "tavern",
            Self::Gate => "gate",
            Self::Market => "market",
        }
    }
}

/// The bar whose portrait (or the upper's crest) is item `id`, if one is (`town_screen_hover`'s
/// switch 0x5C7977: 100 and 122 to 123 the upper, 124 to 125 the lower).
#[must_use]
pub(super) fn portrait_of(id: u16) -> Option<Bar> {
    let (upper, lower) = (Bar::Upper.ids(), Bar::Lower.ids());
    if id == CREST || id == upper.portrait || id == upper.portrait_frame {
        Some(Bar::Upper)
    } else if id == lower.portrait || id == lower.portrait_frame {
        Some(Bar::Lower)
    } else {
        None
    }
}

impl Screen<'_> {
    /// What playing `input` now asks of the host first (the module's documentation): a window's
    /// command it would answer; a click's move, window or hero screen in the mode its hover at
    /// the click's point sets; Space's swap with both heroes; none for anything else.
    #[must_use]
    pub fn ask(&self, input: Input) -> Option<Ask> {
        // A button's click asks at its release over it, any other press at once (E24 M7 T9,
        // [`super::held`]); while one is held nothing else asks.
        if let Some((button, point)) = self.clicks(input) {
            if self.popup.is_some() {
                let yes = self.offer && button == h3_ui::message::YES;
                return yes.then_some(Ask::BuyBook);
            }
            return self.asked(Input::Click(point));
        }
        match input {
            _ if self.held.is_some() => None,
            Input::Press(point) if self.button_at(point).is_none() => {
                self.asked(Input::Click(point))
            }
            Input::Press(_) => None,
            _ => self.asked(input),
        }
    }

    /// What `input` asks, a press or a click on what acts at once given as a click.
    fn asked(&self, input: Input) -> Option<Ask> {
        // The book's offer's Yes at Enter's release (E24 M7 T5c2).
        if self.offer
            && input == Input::KeyUp(Key::Return)
            && self
                .popup
                .as_ref()
                .is_some_and(|p| p.ok && matches!(p.shows, Shows::Ask { .. }))
        {
            return Some(Ask::BuyBook);
        }
        if self.window.is_some()
            || self.popup.is_some()
            || self.switch.is_some()
            || self.show.is_some()
        {
            return None;
        }
        if let Some(open) = &self.hall {
            return super::hall::ask(open, input);
        }
        if let Some(opened) = &self.opened {
            return super::windows::ask(opened, input);
        }
        match input {
            Input::Click(point) => self.ask_click(point),
            Input::RightPress(point) => match self.under(point) {
                Under::Item(item) => self.right_held(item),
                Under::View | Under::Nothing => None,
            },
            Input::KeyUp(Key::Space) => {
                (self.both() && !self.waiting).then_some(Ask::Heroes(Heroes::Swap))
            }
            _ => None,
        }
    }

    /// A click's ask at `point` (`town_garrison_click` in the mode its hover sets there).
    fn ask_click(&self, point: [i32; 2]) -> Option<Ask> {
        let item = match self.under(point) {
            Under::Item(item) => item,
            Under::View => {
                if self.hall_at(point).is_some() {
                    return Some(Ask::Hall);
                }
                let building = self.opening.town.map.building(point)?;
                return self.windows_at(building).map(|(_, ask)| ask);
            }
            Under::Nothing => return None,
        };
        if let Some(target) = crate::garrison::slot_of(item) {
            let selected = self.selected?;
            let mode = self.bar_hover(target).1;
            if self.held(mode) {
                return None;
            }
            return match mode {
                Mode::Merge | Mode::Move => Some(Ask::Move {
                    from: selected,
                    to: target,
                }),
                Mode::Split => Some(Ask::Split {
                    from: selected,
                    to: target,
                }),
                Mode::View => Some(Ask::View {
                    at: target,
                    dismiss: self.dismissed(target.0),
                }),
                _ => None,
            };
        }
        let bar = portrait_of(item)?;
        let mode = self.portrait_hover(bar).1;
        if self.held(mode) {
            return None;
        }
        match mode {
            Mode::Hero => Some(Ask::Hero(bar)),
            Mode::In => Some(Ask::Heroes(Heroes::Enter)),
            Mode::Out => Some(Ask::Heroes(Heroes::Leave)),
            Mode::Swap => Some(Ask::Heroes(Heroes::Swap)),
            _ => None,
        }
    }

    /// What a right press on the bars' item `item` holds over the screen
    /// (`town_screen_bars_right` 0x5D4060, E24 M7 T6d3): a slot holding a stack its creature
    /// dialog with the town, a portrait's frame (123, 125) with its bar's hero that hero's quick
    /// view; none for the rest (a portrait, an empty slot, a frame without its hero, the crest,
    /// another item).
    fn right_held(&self, item: u16) -> Option<Ask> {
        if let Some(target) = crate::garrison::slot_of(item) {
            return self.stack(target).map(|_| Ask::Held(target));
        }
        let facts = &self.opening.town.facts;
        [
            (Bar::Upper, facts.garrison.hero),
            (Bar::Lower, facts.visitor.hero),
        ]
        .into_iter()
        .find(|(bar, hero)| bar.ids().portrait_frame == item && hero.is_some())
        .map(|(bar, _)| Ask::Quick(bar))
    }

    /// A right press on the bars' item `item` at `t` (E24 M7 T6d3, [`Self::right_held`]): the
    /// window it holds shown (the host's), the town's procedure held; else nothing.
    pub(super) fn bar_right(&mut self, t: u32, item: u16) {
        let window = match self.right_held(item) {
            Some(Ask::Quick(_)) => Window::Quick,
            Some(_) => Window::Held,
            None => return,
        };
        self.window = Some(window);
        self.line("top", String::from(window.top()));
        self.changed(t);
    }

    /// Whether a click in `mode` would change the bars, which nothing does on another player's
    /// turn (E24 M8 T5b2c3b): `town_garrison_click`'s modes 2, 3, 5, 7, 8 and 9 each test the turn
    /// (0x5D4DBA, 0x5D4E69, 0x5D4F43, 0x5D4FC5, 0x5D4FF1, 0x5D5032) and return at once, no click's
    /// end. Tested ahead of each `match` on the mode: a guard on an arm whose pattern a later arm
    /// shares leaves a region the coverage gate never counts.
    fn held(&self, mode: Mode) -> bool {
        self.waiting
            && matches!(
                mode,
                Mode::Merge | Mode::Move | Mode::Split | Mode::In | Mode::Out | Mode::Swap
            )
    }

    /// Whether the creature dialog of a stack of `bar` offers its Dismiss (the town screen's flag
    /// 0, 0x5D4D28): a bar without a hero (the town's own garrison), or an army of more than one
    /// stack.
    fn dismissed(&self, bar: Bar) -> bool {
        let facts = &self.opening.town.facts;
        let side = match bar {
            Bar::Upper => facts.garrison,
            Bar::Lower => facts.visitor,
        };
        let stacks = side
            .army
            .unwrap_or_default()
            .iter()
            .filter(|[creature, _]| *creature >= 0)
            .count();
        side.hero.is_none() || stacks > 1
    }

    /// Whether both heroes stand (Space's test, 0x5D4A7F).
    pub(super) fn both(&self) -> bool {
        let facts = &self.opening.town.facts;
        facts.garrison.hero.is_some() && facts.visitor.hero.is_some()
    }

    /// The next heroes' move refused with an OK box of `text` (E24 M7 T3b: the host's, from the
    /// engine's refusal in play, from the sequence in a recording): no facts taken for it.
    pub fn refuse(&mut self, text: String) {
        self.refusals.push_back(text);
    }

    /// The window over the screen, if one shows.
    #[must_use]
    pub const fn window(&self) -> Option<Window> {
        self.window
    }

    /// The window's question at `t` shown (`on`: the creature dialog's Dismiss's, a message box:
    /// the box's cursor, `message_box`'s) or gone (the window the topmost again, the cursor before
    /// the box restored: the host's [`Self::window_cursor`]).
    ///
    /// The dialog's idle tick waits while the question shows and runs when it goes (E24 M7 T6d3,
    /// recorded: `castle-upgrade`'s No at 810 the tick due at 800).
    ///
    /// The cursor before the question back at its close (`message_box` restores it; recorded,
    /// `castle-upgrade`'s Angels at 1610: the frame 1 the Pikemen's dialog left, their dialog
    /// having set none), its No's or its Yes's ([`Self::window_closed`]).
    pub fn window_asks(&mut self, t: u32, on: bool) {
        if on {
            self.asking = Some(self.cursor);
            self.line("top", String::from("message"));
            self.box_cursor(t, 0);
        } else {
            self.unask(t);
            self.line("top", String::from("creature"));
            self.changed(t);
            self.window_tick(t);
        }
    }

    /// The window's question gone at `t`: the cursor it found back at the mouse; nothing when
    /// none was asked.
    fn unask(&mut self, t: u32) {
        let Some(before) = self.asking.take() else {
            return;
        };
        (self.cursor.kind, self.cursor.frame) = (before.kind, before.frame);
        self.cursor_line(t);
    }

    /// The default cursor's frame the window set at `t` (the creature dialog's, `mouse_set_cursor`
    /// with the type 0: kept after it closes).
    ///
    /// The cursor stays where the mouse's poll last drew it (`mouse_set_cursor` sets its type
    /// alone; recorded, `castle-upgrade`'s disabled Upgrade clicked at 2100: the frame 0 at the
    /// stack's point, the poll's move at 2112), unlike a box's.
    pub fn window_cursor(&mut self, t: u32, frame: u32) {
        if (self.cursor.kind, self.cursor.frame) != (DEFAULT, frame) {
            self.cursor.kind = DEFAULT;
            self.cursor.frame = frame;
            self.cursor_line(t);
        }
    }

    /// The window changed at `t` (its draw the host's): the screen drawn again.
    pub fn window_changed(&mut self, t: u32) {
        self.changed(t);
    }

    /// What shows topmost over the screen at `t`, as the host's window tells it (E24 M7 T6e1,
    /// design-m7 §7.65: the Magic University's dialog `university`, its purchase's page
    /// `university_buy`, a box or a held popup over it `message`): the timeline's `top`, the
    /// screen drawn again; a box's default cursor (frame 0, `message_box`'s) from its opening to
    /// its close, the cursor before it back then (recorded, `university`'s refused slot and right
    /// press). Nothing without a window.
    pub fn window_top(&mut self, t: u32, top: &str) {
        if self.window.is_none() {
            return;
        }
        if top == "message" {
            if self.asking.is_none() {
                self.asking = Some(self.cursor);
                self.box_cursor(t, 0);
            }
        } else {
            self.unask(t);
        }
        self.line("top", String::from(top));
        self.changed(t);
    }

    /// The window closed at `t` (the screen's millisecond now), its command taken (`took`: its
    /// facts after given, [`Screen::give`]; the hero screen's: a move made in it) or not: the town
    /// the topmost again (the cursor as the window left it), the click's end, the hover again
    /// (`town_screen_proc` 0x5D420F with its message: after the creature dialog and the hero
    /// screen at the click's point, after the split dialog at no item, the status bar emptied:
    /// recorded, `castle-dismiss`, `hero-screen`, `castle-split-bars`; the message the split
    /// dialog's last, *provisional*, not read), then the frame steps due (the town's procedure
    /// runs again at once). A right press's held window (E24 M7 T6d3): the town again and its
    /// steps due, no click's end and no hover.
    ///
    /// # Errors
    /// Its command taken without the facts after it.
    ///
    /// A level-up's dialog (E24 M7 T6d3): the visit's next step at once, else the town again and
    /// its steps due (no click's end, no hover: recorded, `dungeon-levels`).
    pub fn window_closed(&mut self, t: u32, took: bool) -> Result<(), Unmodelled> {
        let Some(window) = self.window else {
            return Ok(());
        };
        self.unask(t);
        if window == Window::LevelUp {
            self.window = None;
            self.line("top", String::from("town"));
            self.changed(t);
            if !self.visit_next(t) {
                self.step_due(t);
            }
            return Ok(());
        }
        // Over the Transformer (E24 M7 T6a3): the Transformer again.
        if window == Window::Type || (window == Window::Held && self.opened.is_some()) {
            self.window = None;
            self.line("top", String::from("transformer"));
            self.changed(t);
            return Ok(());
        }
        if window == Window::Hire {
            self.window = None;
            return self.hire_closed(t, took);
        }
        // The market's (E24 M7 T6e3): the click's end at its close.
        if window == Window::Market {
            return self.market_closed(t, took);
        }
        // The Shipyard's boat dialog and the Magic University's (E24 M7 T6e1, design-m7 §7.65):
        // the town the topmost again and nothing more of the click (their cases end at 0x5D4217:
        // no click's end); a close by the mouse's button the hover where it moved (the button's
        // message reaches the screen after the close; by a key none: recorded); Build's boat the
        // ship's show ([`Self::ship_show`]: the facts after it the host's). The University's
        // purchases change nothing the screen draws but the resource bar, the host's.
        // The tavern dialog's the same (E24 M7 T6e2, design-m7 §7.70: `town_tavern_click` returns
        // to the case's `town_screen_refresh` and 0x5D4217; recorded, `tavern-visitor`'s Cancel),
        // its Recruit the hired hero's dissolve into the lower bar first ([`Self::hire_show`]).
        if matches!(
            window,
            Window::Shipyard | Window::University | Window::Tavern
        ) {
            self.window = None;
            self.line("top", String::from("town"));
            self.changed(t);
            if window == Window::Shipyard && took {
                return self.ship_show(t);
            }
            if window == Window::Tavern {
                if took {
                    return self.hire_show(t);
                }
                // `town_screen_proc`'s `town_screen_refresh` after the case (0x5D36A8,
                // 0x5D3B61): the view drawn again (recorded, `tavern-visitor`'s counters).
                self.draw_view();
            }
            if self.window_click {
                self.hover_moved(t);
            }
            // The town's procedure again: a step overdue under the University runs at once
            // (recorded, `university`'s OK at 2 200); the Shipyard's boat kept the deadline on.
            self.step_due(t);
            return Ok(());
        }
        if window == Window::Gate {
            return self.gate_closed(t, took);
        }
        if took {
            self.take_after(t, "a window's command")?;
        }
        self.window = None;
        self.line("top", String::from("town"));
        // A right press's (E24 M7 T6d3): the town drawn again, no hover (the press's ran), the
        // selection kept.
        if matches!(window, Window::Quick | Window::Held) {
            self.changed(t);
            self.step_due(t);
            return Ok(());
        }
        self.end_click(t);
        match (window, self.ending.take()) {
            (Window::Creature | Window::Hero, Some(point)) => self.hover(t, point),
            _ => {
                self.mode = Mode::None;
                self.hover_none(t);
            }
        }
        self.step_due(t);
        Ok(())
    }

    /// The hover over the portrait of `bar` (`town_screen_hover`'s cases 0x5C797E, 0x5C7A65): with
    /// a portrait selected `town_hero_hover` (none without the selected portrait's hero); else the
    /// select of its hero (mode 0; the text the panel's, `hover::item_text`) or nothing without
    /// one. The text none: the panel's. The visitor's asks `town_hero_hover` only of the viewing
    /// player's own (0x5C7A83: the lower bar's owner; E24 M7 T9, recorded, `ally-hero`): an ally's
    /// is ever the select, so its portrait opens no hero screen, where the upper bar's opens an
    /// ally's garrison hero's (0x5C797E tests no owner).
    pub(super) fn portrait_hover(&self, bar: Bar) -> (Option<String>, Mode) {
        let facts = &self.opening.town.facts;
        let foreign = bar == Bar::Lower && facts.visitor_ally;
        if let Some(selected) = self.portrait.filter(|_| !foreign) {
            let heroes = (facts.garrison.hero, facts.visitor.hero);
            // The two heroes not one owner's (E24 M7 T8, R3-3: an ally's visitor too).
            let allied = facts.ally || facts.visitor_ally;
            return match self.hints.heroes((selected, bar), heroes, allied) {
                Some((text, mode)) => (Some(text), mode),
                None => (None, Mode::None),
            };
        }
        let hero = match bar {
            Bar::Upper => facts.garrison.hero,
            Bar::Lower => facts.visitor.hero,
        };
        (
            None,
            if hero.is_some() {
                Mode::Select
            } else {
                Mode::None
            },
        )
    }

    /// A left click on a bar slot in the hover's mode: the select (the stack selected, a portrait
    /// unselected, its frame shown, Split enabled), then the hover again at `point`; a move
    /// ([`Self::moved`]); a window ([`Self::open_window`]); a refusal or nothing does nothing.
    pub(super) fn bar_click(
        &mut self,
        t: u32,
        item: u16,
        point: [i32; 2],
    ) -> Result<(), Unmodelled> {
        // On another player's turn (E24 M8 T5b2c3b) a move or a split nothing, the selection
        // kept ([`Self::held`]).
        if self.held(self.mode) {
            return Ok(());
        }
        match self.mode {
            Mode::Select => {
                self.selected = crate::garrison::slot_of(item);
                self.portrait = None;
                self.changed(t);
                self.hover(t, point);
                Ok(())
            }
            Mode::Merge | Mode::Move => self.moved(t, point, false),
            Mode::View | Mode::Split => {
                self.open_window(t, point);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// A left click on a portrait in the hover's mode: its select (the portrait selected, a stack
    /// unselected, Split disabled), then the hover again; the heroes' moves ([`Self::moved`]);
    /// the hero screen ([`Self::open_window`], E24 M7 T6d3); nothing else.
    pub(super) fn portrait_click(
        &mut self,
        t: u32,
        item: u16,
        point: [i32; 2],
    ) -> Result<(), Unmodelled> {
        // On another player's turn (E24 M8 T5b2c3b) the heroes' moves nothing ([`Self::held`]).
        if self.held(self.mode) {
            return Ok(());
        }
        match self.mode {
            Mode::Select => {
                self.portrait = portrait_of(item);
                self.selected = None;
                self.changed(t);
                self.hover(t, point);
                Ok(())
            }
            Mode::In | Mode::Out | Mode::Swap => self.moved(t, point, true),
            Mode::Hero => {
                self.open_window(t, point);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// A move at `t` clicked at `point` (the heroes' when `heroes`): refused with the host's box
    /// (a heroes' move only: the click's end at its close), else the facts after it taken, the
    /// click's end and the hover again at the click's point.
    fn moved(&mut self, t: u32, point: [i32; 2], heroes: bool) -> Result<(), Unmodelled> {
        if heroes && let Some(text) = self.refusals.pop_front() {
            self.ending = Some(point);
            self.show(t, Popup::centred(false, text));
            return Ok(());
        }
        self.take_after(t, "a bar's move")?;
        self.end_click(t);
        self.hover(t, point);
        Ok(())
    }

    /// The facts after a change at `t` taken from the host's ([`Screen::give`]), the screen's view
    /// and click map kept (a move's or Space's: the same town).
    pub(super) fn take_after(&mut self, t: u32, what: &str) -> Result<(), Unmodelled> {
        let mut next = self.after.pop_front().ok_or_else(|| Unmodelled {
            at: t,
            what: format!("{what} without the facts after it"),
            window: None,
        })?;
        let town = &mut self.opening.town;
        core::mem::swap(&mut next.view, &mut town.view);
        core::mem::swap(&mut next.map, &mut town.map);
        *town = next;
        self.taken += 1;
        Ok(())
    }

    /// The click's end at `t` (0x5D509F): nothing selected, the split mode off, both bars drawn
    /// again (their frames by [`Self::over`]), Split disabled.
    pub(super) fn end_click(&mut self, t: u32) {
        self.moved_over = None;
        self.selected = None;
        self.portrait = None;
        if self.split {
            self.split = false;
            self.line("split", String::from("0"));
        }
        self.changed(t);
    }

    /// The window a click at `point` in mode 1, 4 or 5 opens at `t` (the host's to lay out: it
    /// asked it first, [`Ask::View`], [`Ask::Hero`], [`Ask::Split`]): shown, the town's procedure
    /// held; the split dialog with the split mode off.
    fn open_window(&mut self, t: u32, point: [i32; 2]) {
        let window = match self.mode {
            Mode::Split => {
                // The split mode is on (the town's only way to mode 5: Shift is the army dialog's).
                self.split = false;
                self.line("split", String::from("0"));
                Window::Split
            }
            Mode::Hero => Window::Hero,
            _ => Window::Creature,
        };
        self.window = Some(window);
        self.ending = Some(point);
        // The creature dialog's idle tick takes the frames' deadline (its period on from now).
        if window == Window::Creature {
            self.deadline = t + h3_ui::stats::STEP_MS;
            self.line("due", format!("{}", self.deadline));
        }
        self.line("top", String::from(window.top()));
        self.changed(t);
    }

    /// The creature dialog's idle ticks due by `t` (its procedure's, 0x5F4FFE): the frames'
    /// deadline moved on by its period, or by the lateness when that is more (as the town's).
    pub(super) fn window_tick(&mut self, t: u32) {
        while t >= self.deadline {
            self.deadline += (t - self.deadline).max(h3_ui::stats::STEP_MS);
            self.line("due", format!("{}", self.deadline));
        }
    }

    /// The mouse's cursor at `t` the default type's (`crdeflt.def`) frame `frame`.
    fn box_cursor(&mut self, t: u32, frame: u32) {
        self.cursor = Cursor {
            kind: DEFAULT,
            frame,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
    }
}

#[cfg(test)]
mod tests;
