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
//! quick view ([`super::quick`]) and a dwelling's popup ([`super::dwelling`]); a selection, Split's
//! mode, the switches and Space (T2c3) are refused as [`Unmodelled`].
//! *Provisional* (M7's review list): the inputs' and the lines' shapes.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_render::Bugs;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Draw, Item};

use super::describe::{self, Press};
use super::growth::{self, Growth};
use super::hover::{self, ClickMap, Facts, Under};
use super::panel::{CELLS, LIST_SLOTS, id};
use super::{Buildings, STEP_MS, View};

/// The load's first draw of the town: 150 ms after the click, the map faded out (§7.9, §7.13).
pub const LOAD: u32 = 150;
/// The fade in's second step (the screen at ½).
const HALF: u32 = 200;
/// The fade in's end and the procedure's first run: the busy cursor off, the first frame step.
pub const SHOWN: u32 = 250;

/// The cursor's DEF type in the timelines while a box is open (the mouse manager's type 0,
/// `crdeflt.def`: `message_box` sets its frame 0, design §7.13).
pub const DEFAULT: u32 = 0;
/// The cursor's DEF type in the timelines on the town screen (the mouse manager's type 1,
/// `cradvntr.def`).
pub const ADVENTURE: u32 = 1;

/// The string catalogue's keys the boxes show texts by (`clients/text/keys.toml`; the growth box's
/// are [`growth::KEYS`]).
pub const KEYS: [&str; 2] = ["map.town.resource-help", "map.town.list-help"];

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
    /// The quick view of the town at this place of the town list (`town_quick_view_create`
    /// 0x530120).
    Quick(usize),
    /// The popup of the dwelling of the town's creature at this index (`dwelling_popup_town`
    /// 0x551750).
    Dwelling(u8),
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
        matches!(self.shows, Shows::Message { .. })
    }
}

/// What the screen's opening gives the model.
#[derive(Debug)]
pub struct Opening<'a> {
    /// The town's view as loaded (its counters 0).
    pub view: View,
    /// The town's buildings.
    pub town: Buildings<'a>,
    /// The click map of the view.
    pub map: ClickMap,
    /// The option Town Outlines.
    pub outlines: bool,
    /// The mouse's point at the opening.
    pub pointer: [i32; 2],
    /// The mouse poll's period (the map's `poll_ms`).
    pub poll_ms: u32,
    /// The original's drawing bugs reproduced: the cursor's x rounded down to even (E17 design
    /// §9.9, as the map's `timeline::Rules::drawn_at`).
    pub bugs: Bugs,
    /// The panel's dialog (its items' areas).
    pub panel: &'a Dialog,
    /// The resource bar's dialog.
    pub bar: &'a Dialog,
    /// The screen player's towns' count.
    pub towns: usize,
    /// The shown town's place in the town list (`town_screen_list_place` 0x6AAA50), none for a
    /// town not in it.
    pub place: Option<usize>,
    /// The hover's facts (its `top` the list's at the opening).
    pub facts: Facts<'a>,
    /// Each cell's growth box (the eighth's and a hidden one's none).
    pub growths: &'a [Option<Growth>],
    /// The Mystic Pond's draw of the week ([amount, resource]: the Rampart's Mystic Pond's and
    /// Fountain of Fortune's description boxes).
    pub pond: [i32; 2],
    /// The string catalogue.
    pub texts: &'a Catalogue,
}

/// The town screen at a millisecond.
#[derive(Debug)]
pub struct Screen<'a> {
    opening: Opening<'a>,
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
    /// The panel's button held down by the left button (a town list's arrow: state 7), none.
    pub pressed: Option<u16>,
    /// The box over the screen, none.
    pub popup: Option<Popup>,
    /// The town list's top (the dialog's +0x4C).
    pub top: usize,
    /// The mouse's point.
    pointer: [i32; 2],
    /// The cursor as drawn.
    pub cursor: Cursor,
    /// The millisecond the screen ended, if it did.
    pub closed: Option<u32>,
    /// The numbers the timelines hold, in order: (ms, kind, value).
    lines: Vec<(u32, String, String)>,
    /// The milliseconds at which what the screen shows changed.
    changes: Vec<u32>,
}

impl<'a> Screen<'a> {
    /// The screen as `town_screen_init` 0x5C63C0 leaves it at the click (0): the pieces loaded,
    /// the deadline 150, no building hovered, the busy cursor at the mouse; the status bar empty
    /// (the opening's "Town Screen" is gone before the load's draw: design §7.16).
    #[must_use]
    pub fn open(opening: Opening<'a>) -> Self {
        let pointer = opening.pointer;
        let top = opening.facts.top;
        let at = drawn_at(opening.bugs, pointer);
        let mut screen = Self {
            opening,
            now: 0,
            deadline: LOAD,
            drawn: Vec::new(),
            hovered: None,
            status: String::new(),
            exit_pressed: false,
            pressed: None,
            popup: None,
            top,
            pointer,
            cursor: Cursor {
                kind: ADVENTURE,
                frame: BUSY,
                at,
            },
            closed: None,
            lines: Vec::new(),
            changes: Vec::new(),
        };
        screen.line("due", format!("{}", LOAD));
        screen.line("counters", screen.counters());
        screen.line("shown", screen.shown());
        screen.line("hovered", String::from("-1"));
        screen.list_line();
        screen.cursor_line(0);
        screen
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
        match self.now {
            t if t < LOAD => None,
            t if t < HALF => Some(2),
            t if t < SHOWN => Some(1),
            _ => Some(0),
        }
    }

    /// Plays every millisecond up to `until` (inclusive), the `inputs` at theirs: the mouse poll
    /// first (it reads the mouse as it was before the millisecond's inputs), then the inputs in
    /// order, each a message whose handling comes before the frame step it lets run (a key's
    /// release that ends the screen at the deadline's millisecond leaves the step undone:
    /// `castle-return`), then the clock. Stops at the screen's end.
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
            for timed in inputs.iter().filter(|i| i.at == t) {
                self.input(t, timed.input)?;
                if self.closed.is_some() {
                    return Ok(());
                }
            }
            // A box or a button held runs its own loop: the town's procedure waits (design §7.17).
            if self.popup.is_none() && self.pressed.is_none() {
                self.clock(t);
            }
        }
        Ok(())
    }

    /// The load's draw at 150, the fade's steps, the busy cursor's end at 250 and the frame
    /// steps from it (`town_screen_frame_step` 0x5D33B1: the deadline moved on by 150 ms, or by
    /// the lateness when that is more).
    fn clock(&mut self, t: u32) {
        if t == LOAD {
            self.line("top", String::from("town"));
            self.draw_view();
        }
        if t == HALF {
            self.changed(t);
        }
        if t == SHOWN {
            self.cursor.frame = ARROW;
            self.cursor_line(t);
        }
        while t >= SHOWN && t >= self.deadline {
            self.deadline += (t - self.deadline).max(STEP_MS);
            self.line("due", format!("{}", self.deadline));
            self.draw_view();
        }
    }

    /// A draw of the view: its pieces stepped, the hovered building's outline with the option.
    fn draw_view(&mut self) {
        let outlined = self.hovered.filter(|_| self.opening.outlines);
        self.drawn = self.opening.view.step_outlined(self.opening.town, outlined);
        self.line("counters", self.counters());
    }

    /// An input at `t`.
    fn input(&mut self, t: u32, input: Input) -> Result<(), Unmodelled> {
        let unmodelled = |what: &str| Unmodelled {
            at: t,
            what: String::from(what),
        };
        match input {
            Input::Pointer(point) => {
                self.pointer = point;
                self.hover(t, point);
            }
            Input::Click(point) => {
                self.pointer = point;
                self.hover(t, point);
                if self.under(point) != Under::Item(id::EXIT) {
                    return Err(unmodelled("a left click there"));
                }
                self.close(t);
            }
            Input::Press(point) => {
                self.pointer = point;
                self.hover(t, point);
                self.pressed_on(t);
                match self.under(point) {
                    Under::Item(item @ (id::UP | id::DOWN)) if self.arrow_enabled(item) => {
                        self.pressed = Some(item);
                        self.changed(t);
                    }
                    Under::Item(item) if (AMOUNTS..=LAST_AREA).contains(&item) => {
                        let text = self.resource_help(item);
                        self.show(t, Popup::centred(false, text));
                    }
                    _ => return Err(unmodelled("a left press there")),
                }
            }
            Input::Release(point) => {
                self.pointer = point;
                match self.pressed.take() {
                    Some(item) => {
                        self.changed(t);
                        if self.under(point) == Under::Item(item) {
                            self.scroll(item);
                        }
                    }
                    // An OK box takes the release of the press that showed it.
                    None if self.popup.is_some() => {}
                    None => return Err(unmodelled("a left release")),
                }
            }
            Input::RightPress(point) => {
                self.pointer = point;
                self.hover(t, point);
                let building = self.hovered;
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
            Input::KeyDown(Key::Return) if self.popup.as_ref().is_some_and(|p| !p.held) => {
                self.popup = self.popup.take().map(|p| Popup { ok: true, ..p });
                self.changed(t);
            }
            Input::KeyUp(Key::Return) if self.popup.as_ref().is_some_and(|p| p.ok) => {
                self.hide(t);
            }
            Input::KeyDown(Key::Return | Key::Escape) if self.popup.is_none() => {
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
            Input::KeyDown(_) | Input::KeyUp(_) => return Err(unmodelled("Up, Down or Space")),
        }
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
        let standing = self.opening.town.standing;
        [10, 11, 12]
            .into_iter()
            .find(|b| standing.contains(b))
            .unwrap_or(13)
    }

    /// The fort's icon's building: the first of the Fort, the Citadel and the Castle standing,
    /// none without (0x5D44C9: nothing shows).
    fn fort(&self) -> Option<u8> {
        let standing = self.opening.town.standing;
        [7, 8, 9].into_iter().find(|b| standing.contains(b))
    }

    /// The description box of `building` (`town_building_description` with its title and extras,
    /// `message_box` style 4 centred, the building's picture).
    fn describe(&self, building: u8) -> Popup {
        let o = &self.opening;
        let faction = o.facts.faction;
        Popup {
            held: true,
            shows: Shows::Message {
                text: describe::text(faction, building, o.pond, o.texts),
                picture: Some(Picture::Building(building)),
                at: [-1, -1],
            },
            ok: false,
        }
    }

    /// What a right press on `building` of the view shows ([`describe::press`]): its description
    /// box, a dwelling's popup of a creature the town has, or nothing.
    fn building_popup(&self, building: u8) -> Option<Popup> {
        let o = &self.opening;
        match describe::press(o.facts.faction, building, &o.facts.creatures.hordes)? {
            Press::Describe(b) => Some(self.describe(b)),
            Press::Dwelling(index) => o.facts.creatures.at(index).map(|_| Popup {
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
        let text = growth::text(&growth, self.opening.facts.faction, self.opening.texts);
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
        self.popup = Some(popup);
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
        if !held {
            self.hover(t, self.pointer);
        }
    }

    /// The screen ended at `t` (`town_screen_done`: the map's on top).
    fn close(&mut self, t: u32) {
        self.closed = Some(t);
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

    /// The hover at `point` (the move's message), the list's slots by its top now.
    fn hover(&mut self, t: u32, point: [i32; 2]) {
        let under = self.under(point);
        let o = &self.opening;
        let facts = Facts {
            top: self.top,
            ..o.facts
        };
        let hovered = hover::hover(under, &o.map, &facts, point, o.texts);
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

    /// A cursor line at `t` (the screen changed).
    fn cursor_line(&mut self, t: u32) {
        let [x, y] = self.cursor.at;
        let value = format!("{} {} {x} {y}", self.cursor.kind, self.cursor.frame);
        self.line("cursor", value);
        self.changed(t);
    }

    /// The list's line: its top and the shown town's place (−1 none).
    fn list_line(&mut self) {
        let place = self
            .opening
            .place
            .and_then(|p| i64::try_from(p).ok())
            .unwrap_or(-1);
        self.line("list", format!("{} {place}", self.top));
    }

    /// The pieces' counters as the timelines list them.
    fn counters(&self) -> String {
        numbers(self.opening.view.pieces.iter().map(|p| p.counter))
    }

    /// The pieces' shown flags as the timelines list them.
    fn shown(&self) -> String {
        numbers(self.opening.view.pieces.iter().map(|p| u32::from(p.shown)))
    }

    /// A line at now; a line from the load on changes the screen but `due`'s and `top`'s.
    fn line(&mut self, kind: &str, value: String) {
        let t = self.now;
        if t >= LOAD && kind != "due" && kind != "top" {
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
pub const KINDS: [&str; 8] = [
    "due",
    "counters",
    "shown",
    "hovered",
    "list",
    "cursor",
    "top",
    "item 30720",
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
