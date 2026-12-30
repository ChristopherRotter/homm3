//! The Multiplayer dialog and the dialogs over it taking their inputs (E27 M2 T7; its stage 2
//! under TCP/IP: E24 M8 T7c; `docs/epics/E27-design.md` §2.6, §2.7, §16,
//! `docs/epics/E24-design-m8.md` §8.40, §8.46): one dialog over New Game's or Load Game's menu as
//! that menu left the screen (`multiplayer_dialog_run` 0x4F0590), the hot seat's names
//! (`hot_seat_run` 0x511D40), the Host dialog and Search's over it ([`form`]).
//!
//! - **Stage 1** (`multiplayer_dialog_init` 0x50E050, `multiplayer_stage_types` 0x50EFC0): its
//!   picture, the six connection types, Cancel, the player's name (an edit with the focus,
//!   `h3_ui::edit`, the setting `Network Default Name`, empty without one), the status line and
//!   the map's picture over the list. The name is kept as the setting (E24 M8 T7e, §8.52) where a
//!   connection type, Hot Seat, Host or Join takes it ([`Multiplayer::take_name`]), and the next
//!   opening shows it ([`Multiplayer::with_name`]); Cancel keeps none (`edit-keys`' `reopened`).
//!   Hot Seat opens the hot seat's names; IPX, Modem, Direct Connect and Online show the network's
//!   notice (`CLT-STUB-6`, decision 10: a box of style 1 in the client's own words; Online never
//!   ends the client); Cancel and Escape end the dialog (0x7801).
//! - **Stage 2** (`multiplayer_stage_sessions` 0x50EEF0, `multiplayer_tcp_start` 0x5113F0): TCP/IP,
//!   New Game's and since E24 M8 (design-m8 §8.63) Load Game's, function for function the same
//!   (0x4EF03F: [`Multiplayer::loads`] says which to the network): the types and the map's picture gone, Host, Join and Search, the headings and
//!   the server's games ([`sessions`]) shown, the address's line once the network is open: the
//!   server's address in the client's own words (MCL-Q122 (b)), each time (MCL-Q123 (b)). In the
//!   original's profile its words are GENRLTXT 460's, and the item is made once a dialog and hidden
//!   with stage 1, never shown again (*recorded*, `net-stages`' `second`). Cancel and Escape go
//!   back to stage 1.
//! - **What enables the buttons** (`multiplayer_session_list_draw` 0x50F0F0, at a stage's change,
//!   at each key the name takes, at each refresh): without a name nothing but Search, Online and
//!   Cancel, so stage 1's types (but Online) are disabled once a name was removed or after a stage
//!   2 without one, though not at the opening (*recorded*, `net-stages`: MCL-Q124, as the
//!   original's); Host with a name; Join with a name and an open selected row. Host and Join wait
//!   for the network too (the client's: nothing here blocks on it).
//! - **The network** is the caller's: the dialog asks ([`Ask`], [`Multiplayer::take_ask`]) and is
//!   told ([`Told`], [`Multiplayer::told`]). A failure shows the original's box ([`Failure`]) over
//!   stage 2, which stays: nothing at Search's address (GENRLTXT 463), a join refused (456, on a
//!   server Search found with a second box saying why, [`Reason`]: E24 M8 T10, §8.58), no
//!   connection (459: the original's ends the dialog, its own machine's network missing; a server
//!   that is down leaves Search to name another, MCL-Q128, *provisional*), a game not opened
//!   (Join's box and reason: MCL-Q127 (b); in the original's profile the dialog ends with no box,
//!   *recorded*, `net-host`'s `open-refused`). A game hosted or joined ends it
//!   ([`Ended::Network`]).
//! - **The wait** (E24 M8 T7e, the client's: the user's hand test): while the network owes an answer
//!   (the first connection, Host, Join, Search) longer than [`PATIENCE`] the cursor is the
//!   hourglass ([`Multiplayer::busy`]), as the original's is while Search looks, until the answer
//!   or the failure's box; every item goes on taking its presses meanwhile.
//! - **Search** asks for the server at the typed address, for this run: its games are then the
//!   list's. The original joins the first session it finds there; a server holds many, so the
//!   player picks (MCL-Q126, *provisional*).
//! - **Typing** (E27 M2 T7b, decision 39; CLT-Q127 (b)): in the client's profile the edit with
//!   the focus takes the window's text input ([`Multiplayer::typed`]: what the keyboard prints)
//!   and its own keys and the ring as the shell's key table's commands (`Command::Edit`,
//!   `Command::Ring`, asked in [`Multiplayer::contexts`]' order). In the original's profile the
//!   edits take each key's scan code (`h3_ui::edit::Edit::key`) and no text.
//! - **The hover** (`dialog_mouse_move` 0x5FF6E0): a move puts the hint of the item under the
//!   mouse (`dialog_item_at` 0x5FF3E0: the last in order whose box holds it; a button disabled by
//!   0x20 kept) in the status line when that item changes, none when it has none (the picture, the
//!   edits' outside the dialogs, the rows, the map). A button the mouse holds runs its own loop:
//!   its moves change no hint (`mp-new`'s `hot-left`). In the original's profile a key's click
//!   leaves the line as it is until the pointer moves (*recorded*, `net-stages`' `escaped`:
//!   CLT-Q101, decision 20: the client's redraws it).
//! - **A right press** (`dialog_right_click` 0x5FF790): the item's right-click text, else its
//!   hint, in a popup of style 4 while the right button is held; none for an item with neither.
//! - **A press** on a DEF button: its own loop (`h3_ui::input`), its sample; the command at the
//!   release over it. A press on an edit gives it the focus (0x5BB287); on a row, its game
//!   selected at the release; on the scroll bar, its own (`h3_ui::scrollbar`).
//!
//! The texts (the hints, the popups, the boxes, the titles) come laid out from the caller
//! ([`Texts`]); the dialogs from the shell's layout ([`Dialogs`]). *Not built* (design §16,
//! §8.46): the CD notice (Hot Seat then absent), the deletion of a transfer's file, Join's
//! password dialog (no game asks one: MCL-Q116).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

use alloc::vec;

use h3_assets::fnt::Font;
use h3_render::Bugs;
use h3_ui::edit::{Edit, Scan};
use h3_ui::input::Input;
use h3_ui::ui::{Dialog, Draw, Item, Shown, State};

use super::keys::Command;
use super::keys::Context;
use super::menu::{Did, Kind, Menu};
use super::{Ended, Game};
use crate::message::{MessageBox, Open, Outcome};

pub mod form;
pub mod sessions;

pub use form::{Form, Which};
pub use sessions::{Row, Sessions, SessionsLook, sessions_names};

/// How long the network may owe an answer before the cursor shows it (ms; *provisional*).
pub const PATIENCE: u32 = 250;
/// Online (101).
pub const ONLINE: u16 = 101;
/// Hot Seat (102).
pub const HOT_SEAT: u16 = 102;
/// TCP/IP (104).
pub const TCP_IP: u16 = 104;
/// The network modes but Online: IPX, TCP/IP, Modem, Direct Connect (103 to 106).
pub const NETWORK: [u16; 4] = [103, TCP_IP, 105, 106];
/// Host (107: stage 2).
pub const HOST: u16 = 107;
/// Join (108: stage 2).
pub const JOIN: u16 = 108;
/// Search (109: stage 2 under TCP/IP).
pub const SEARCH: u16 = 109;
/// The list's headings (127 and 128: GENRLTXT 41 and 42).
pub const HEADINGS: [u16; 2] = [127, 128];
/// The map's picture over the list (129: stage 1).
pub const MAP: u16 = 129;
/// Cancel (124: Escape).
pub const CANCEL: u16 = 124;
/// The player's name, an edit (125).
pub const NAME: u16 = 125;
/// The status line (123).
pub const STATUS: u16 = 123;
/// The hot seat's title (517: GENRLTXT 447).
pub const TITLE: u16 = 517;
/// The hot seat's eight name edits, in their ring's order (509 to 516).
pub const NAMES: [u16; 8] = [509, 510, 511, 512, 513, 514, 515, 516];
/// The hot seat's OK (519: Enter).
pub const OK: u16 = 519;
/// The hot seat's Cancel (520: Escape).
pub const HOT_SEAT_CANCEL: u16 = 520;
/// The hot seat's status line (518).
pub const HOT_SEAT_STATUS: u16 = 518;
/// The Multiplayer dialog's items with a hint and a right press's help, by id, with their names
/// in the key catalogue (`shell.multiplayer.hint.<name>`, `shell.multiplayer.help.<name>`:
/// `Help.txt`'s record 264 + id − 100; the picture's and the status line's records are empty).
pub const TEXTED: [(u16, &str); 11] = [
    (ONLINE, "online"),
    (HOT_SEAT, "hot-seat"),
    (103, "ipx"),
    (TCP_IP, "tcp-ip"),
    (105, "modem"),
    (106, "direct-connect"),
    (HOST, "host"),
    (JOIN, "join"),
    (SEARCH, "search"),
    (sessions::BAR, "scroll-bar"),
    (CANCEL, "cancel"),
];

/// The hot seat's items with a hint and help, by id, with their names in the key catalogue
/// (`shell.hot-seat.hint.<name>`, `shell.hot-seat.help.<name>`: the edits `Help.txt` 559, OK 560
/// and Cancel 561, the last two's help their hint, their right-click texts empty).
pub const HOT_SEAT_TEXTED: [(u16, &str); 10] = [
    (509, "name"),
    (510, "name"),
    (511, "name"),
    (512, "name"),
    (513, "name"),
    (514, "name"),
    (515, "name"),
    (516, "name"),
    (OK, "ok"),
    (HOT_SEAT_CANCEL, "cancel"),
];

/// The Host dialog's and Search's items with a hint and help, by id, with their names in the key
/// catalogue (`shell.multiplayer.host.hint.<name>`, `shell.multiplayer.host.help.<name>`: the
/// session's name `Help.txt` 562, the password 563, Search's address 565, OK 560, Cancel 561,
/// every help its hint, their right-click texts empty).
pub const HOST_TEXTED: [(u16, &str); 5] = [
    (form::SESSION, "session"),
    (form::PASSWORD, "password"),
    (form::ADDRESS, "address"),
    (form::HOST_OK, "ok"),
    (form::HOST_CANCEL, "cancel"),
];

/// The status lines' background colour (`text_item_create`'s 0x20: an entry of `game.pal`,
/// black), filling their boxes before their text (`text_item_draw` 0x5BC5F0).
pub const STATUS_BACKGROUND: u32 = 0x20;

/// The dialogs' edits' font.
pub const EDIT_FONT: &str = "smalfont.fnt";

/// An edit's room with its terminator (`H3DlgEdit::Create`'s 21 in both dialogs: 20 letters).
pub const LIMIT: usize = 21;

/// A failure's box of the original's (`message_box` style 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Failure {
    /// No connection to the server, or it was lost (GENRLTXT 459).
    Connection,
    /// Nothing answers at Search's address (GENRLTXT 463).
    NotFound,
    /// A join refused, or a game not opened (GENRLTXT 456).
    Refused,
}

impl Failure {
    /// Every one, with its name in the key catalogue (`shell.multiplayer.failure.<name>`).
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Connection, "connection"),
        (Self::NotFound, "not-found"),
        (Self::Refused, "refused"),
    ];
}

/// Why the server refused a join or a game, as the second box says it in the client's words (E24 M8 T10,
/// design-m8 §8.58): the original's Search shows its network library's text for the error there
/// (`multiplayer_search` 0x511660, `dplay_error_text` 0x497C50), which no error of a server has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// The game is gone, or begun without this player.
    Gone,
    /// Every place is taken.
    Full,
    /// The player's name is none the server takes.
    Name,
    /// The server takes known accounts alone.
    Account,
    /// The seat of a game begun cannot be taken again.
    Seat,
    /// The server takes nobody now.
    Closed,
    /// The game stopped, nobody left in it: it is loaded from a save (E24 M8, design-m8 §8.63).
    Stopped,
    /// The server keeps no saved games ([`Told::Saveless`]).
    Saves,
    /// The server has as many games as it takes, or as many of this player's address.
    Games,
    /// The server takes no game of a player's own (no rules for hosts' maps).
    Hosts,
    /// Any other.
    Other,
}

impl Reason {
    /// Every one, with its name in the key catalogue (`shell.multiplayer.reason.<name>`).
    pub const ALL: [(Self, &'static str); 11] = [
        (Self::Gone, "gone"),
        (Self::Full, "full"),
        (Self::Name, "name"),
        (Self::Account, "account"),
        (Self::Seat, "seat"),
        (Self::Closed, "closed"),
        (Self::Stopped, "stopped"),
        (Self::Saves, "saves"),
        (Self::Games, "games"),
        (Self::Hosts, "hosts"),
        (Self::Other, "other"),
    ];
}

/// The dialogs' texts, laid out by the caller: the user's tables' (the hints, the right-click
/// help, the titles, the failures) and the client's (the network's notice).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    /// Each item's hint by id, every dialog's (`Help.txt`'s first column: the Multiplayer dialog's
    /// record 264 + id − 100 for 100 to 124, the others' 559 to 565); none for an item without
    /// one.
    pub hints: BTreeMap<u16, String>,
    /// Each item's right press's popup by id (style 4: its right-click text, else its hint).
    pub help: BTreeMap<u16, MessageBox>,
    /// The network modes' notice (`CLT-STUB-6`, style 1).
    pub network: MessageBox,
    /// The hot seat's title (GENRLTXT 447).
    pub title: String,
    /// The address's line around the address, two lines there: the client's own words (MCL-Q122
    /// (b)), GENRLTXT 460 in the original's profile.
    pub address: [String; 2],
    /// Stage 2's headings (GENRLTXT 41, 42).
    pub headings: [String; 2],
    /// What a running game's row says around its name (the client's own: MCL-Q196 (b), E24 M8's
    /// third look).
    pub running: [String; 2],
    /// The Host dialog's labels (`Help.txt` 564's hint, GENRLTXT 454).
    pub host_labels: [String; 2],
    /// Search's labels (GENRLTXT 179, 462).
    pub search_labels: [String; 2],
    /// The session's name the Host dialog opens with (GENRLTXT 453).
    pub session: String,
    /// The failures' boxes.
    pub failures: BTreeMap<Failure, MessageBox>,
    /// Why a join or a game was refused: the box after its failure's.
    pub reasons: BTreeMap<Reason, MessageBox>,
    /// The edits' font (`smalfont.fnt`), its metrics alone: what the dialogs' edits hold.
    pub edit_font: Font,
}

/// The dialogs, from the shell's layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialogs {
    /// The Multiplayer dialog with both stages' items.
    pub multiplayer: Dialog,
    /// Stage 2's list.
    pub sessions: SessionsLook,
    /// The hot seat's names.
    pub hot_seat: Dialog,
    /// The Host dialog, Search's too.
    pub host: Dialog,
}

/// What the dialog asks of the network (E24 M8 T7c), taken by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// Stage 2 opened: the server dialed, its games listed each second.
    Open,
    /// A game in setup opened: the player's name and the game's (the password typed left out:
    /// MCL-Q116).
    Host {
        /// The player's name.
        player: String,
        /// The game's name.
        game: String,
    },
    /// The game `game` joined.
    Join {
        /// The player's name.
        player: String,
        /// The game's id.
        game: u32,
    },
    /// The server at `address` instead, for this run.
    Search {
        /// The address as typed.
        address: String,
    },
    /// Stage 2 left: the network closed.
    Close,
}

/// What the network answers (E24 M8 T7c), told by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// The network is open, or again after a failure: Host and Join may ask; the address its line
    /// shows (none: no line).
    Opened(Option<String>),
    /// The server's games.
    Games(Vec<Row>),
    /// A failure's box, the network closed until it is told open again.
    Failed(Failure),
    /// A join refused: its failure's box ([`Failure::Refused`]), then why, where that is said.
    Refused(Option<Reason>),
    /// No server is known to open the network at: the dialog waits for Search.
    Unnamed,
    /// The game in setup not opened: a join refused's boxes, the network closed until it is told
    /// open again (MCL-Q127 (b)); in the original's profile the dialog ends with no box.
    NotHosted(Option<Reason>),
    /// No load hosted: the server keeps no saves ([`Reason::Saves`]'s box alone; E24 M8, the
    /// client's own), the network closed until it is told open again.
    Saveless,
    /// A game hosted or joined: the dialog ends ([`Ended::Network`]).
    Entered,
}

/// What is open over the Multiplayer dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Over {
    Nothing,
    /// An item's help popup, while the right button is held.
    Help(u16),
    /// The network's notice.
    Notice(Box<Open>),
    /// A failure's box, and the one after it.
    Failed(Box<Open>, Option<Box<Open>>),
    /// The hot seat's names, the Host dialog or Search's.
    Form(Box<Form>),
}

/// A dialog's items, state, input and hover: what both dialogs share.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    dialog: Dialog,
    shown: Shown,
    input: Input,
    /// The item under the mouse at the last move (`+0x4C`): its hint in the status line.
    hovered: Option<u16>,
    /// The status line's id.
    status: u16,
    bugs: Bugs,
}

impl Part {
    fn new(dialog: Dialog, status: u16, bugs: Bugs) -> Self {
        let mut shown = Shown::default();
        shown.texts.insert(status, String::new());
        Self {
            dialog,
            shown,
            input: Input::new(bugs),
            hovered: None,
            status,
            bugs,
        }
    }

    /// Lets go of what holds a button down, without its click (a box opened over the dialog).
    fn let_go(&mut self) {
        for state in self.shown.states.values_mut() {
            state.pressed = false;
        }
        self.input = Input::new(self.bugs);
    }

    /// The item under the mouse at `point` (`dialog_item_at` 0x5FF3E0): the last in order whose
    /// box holds it, not hidden (the texts' `flags` argument 8, their +0x14, is not the state
    /// the search tests: drawn in their own colour, `mp-new`, `hotseat-names`). Not
    /// `h3_ui::ui::Dialog::item_taking`, which skips a disabled item: the hot seat's OK disabled
    /// (`dialog_item_enable`'s 0x20) keeps its hint and popup here, as recorded (design §16.2;
    /// M2's review compared the two over both dialogs, the only difference that OK).
    fn item_at(&self, point: [i32; 2]) -> Option<u16> {
        let [x, y] = [
            point[0] - self.dialog.place[0],
            point[1] - self.dialog.place[1],
        ];
        self.dialog
            .items
            .iter()
            .rev()
            .find(|item| {
                let id = item.id();
                !self.shown.state(id).hidden
                    && item.area().is_some_and(|([left, top], [w, h])| {
                        (left..left.saturating_add(w)).contains(&x)
                            && (top..top.saturating_add(h)).contains(&y)
                    })
            })
            .map(Item::id)
    }

    /// A move to `point` (`dialog_mouse_move` 0x5FF6E0): on a change of the item under it, that
    /// item's hint, else none, in the status line. Whether anything changed.
    fn hover(&mut self, point: [i32; 2], hints: &BTreeMap<u16, String>) -> bool {
        let now = self.item_at(point);
        if now == self.hovered {
            return false;
        }
        self.hovered = now;
        let hint = now
            .and_then(|id| hints.get(&id))
            .cloned()
            .unwrap_or_default();
        let changed = self.shown.texts.get(&self.status) != Some(&hint);
        self.shown.texts.insert(self.status, hint);
        changed
    }

    /// The dialog's draw list as it is, its edits drawn as edits, its status line's box filled
    /// before its text.
    fn draws<'a>(
        &self,
        players: &str,
        edits: impl IntoIterator<Item = (u16, &'a Edit)>,
    ) -> Vec<Draw> {
        let mut draws = Vec::new();
        for draw in self.dialog.draws(&self.shown, players) {
            if let Draw::Label { item, x, y, .. } = &draw
                && item.id == self.status
            {
                draws.push(Draw::Fill {
                    rect: [*x, *y, item.size[0], item.size[1]],
                    palette: item.font_palette.clone(),
                    entry: STATUS_BACKGROUND,
                });
            }
            draws.push(draw);
        }
        for (id, edit) in edits {
            edit.place(id, &mut draws);
        }
        draws
    }

    /// The help a right press at `point` asks for: the item there, if it has a popup and the
    /// mouse holds no button.
    fn help_at(&self, point: [i32; 2], help: &BTreeMap<u16, MessageBox>) -> Option<u16> {
        if self.input.holds_button() {
            return None;
        }
        self.item_at(point).filter(|id| help.contains_key(id))
    }
}

/// The state of the item `id` of `shown`, disabled or not (`dialog_item_enable` 0x5FE940).
fn set_disabled(shown: &mut Shown, id: u16, disabled: bool) {
    let state = shown.state(id);
    shown.states.insert(id, State { disabled, ..state });
}

/// Whether the item `id` is stage 1's alone (`multiplayer_stage_sessions` hides it; the map's
/// picture covers stage 2's there).
fn of_types(id: u16) -> bool {
    [ONLINE, HOT_SEAT, MAP].contains(&id) || NETWORK.contains(&id)
}

/// Whether the item `id` is stage 2's alone (`multiplayer_stage_types` hides it, or the map's
/// picture covers it: the rows' and the scroll bar's).
fn of_sessions(id: u16) -> bool {
    [HOST, JOIN, SEARCH].contains(&id)
        || HEADINGS.contains(&id)
        || (sessions::ROW..=sessions::BAR).contains(&id)
}

/// The Multiplayer dialog on the screen, on either stage, and what is open over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Multiplayer {
    /// The dialog with the shown stage's items.
    part: Part,
    dialogs: Dialogs,
    name: Edit,
    /// The setting's name, as each opening shows it.
    default_name: String,
    /// The name taken as the setting and not handed to the caller yet.
    taken: Option<String>,
    /// The game type menu as it left the screen.
    under: Option<Box<Menu>>,
    /// Stage 2's list, while it shows.
    sessions: Option<Sessions>,
    /// The address's line was made (item 126: once a stage 2; once a dialog in the original's
    /// profile).
    line: bool,
    texts: Texts,
    over: Over,
    pointer: [i32; 2],
    bugs: Bugs,
    /// The hot seat's names once its OK ended the dialog.
    names: Vec<String>,
    /// What the network was asked, until the caller takes it.
    asks: VecDeque<Ask>,
    /// Whether the network owes an answer, since when (the caller's clock, its first reading), and
    /// whether that is longer than [`PATIENCE`].
    owed: bool,
    since: Option<u32>,
    late: bool,
}

impl Multiplayer {
    /// The dialog as it opens (stage 1, the name's edit empty with the focus), from the layout's
    /// `dialogs`, its texts `texts`, over no menu yet, in the profile `bugs`.
    #[must_use]
    pub fn new(dialogs: Dialogs, texts: Texts, bugs: Bugs) -> Self {
        let mut name = Edit::new("", LIMIT);
        name.set_focus(true);
        let mut part = Part::new(staged(&dialogs.multiplayer, false), STATUS, bugs);
        part.shown
            .texts
            .extend(HEADINGS.into_iter().zip(texts.headings.iter().cloned()));
        Self {
            part,
            dialogs,
            name,
            default_name: String::new(),
            taken: None,
            under: None,
            sessions: None,
            line: false,
            texts,
            over: Over::Nothing,
            pointer: [0, 0],
            bugs,
            names: Vec::new(),
            asks: VecDeque::new(),
            owed: false,
            since: None,
            late: false,
        }
    }

    /// The dialog opened anew over `under` (the game type menu as it ended), the pointer at
    /// `pointer`.
    #[must_use]
    pub fn opened(&self, under: Menu, pointer: [i32; 2]) -> Self {
        let mut opened = Self::new(self.dialogs.clone(), self.texts.clone(), self.bugs);
        opened.default_name.clone_from(&self.default_name);
        opened.name.set_text(&self.default_name);
        opened.under = Some(Box::new(under));
        opened.pointer = pointer;
        opened
    }

    /// The dialog whose openings show `name` (E24 M8 T7e: the original's setting `Network Default
    /// Name`), as much of it as the edit holds.
    #[must_use]
    pub fn with_name(mut self, name: &str) -> Self {
        self.default_name = name.chars().take(LIMIT - 1).collect();
        self
    }

    /// The name a connection type, Hot Seat, Host or Join took since the last call, for the setting;
    /// none for the setting's own or an empty one.
    pub fn take_name(&mut self) -> Option<String> {
        let taken = self.taken.take();
        taken.filter(|name| !name.is_empty() && *name != self.default_name)
    }

    /// The menu under the dialog.
    #[must_use]
    pub fn under(&self) -> Option<&Menu> {
        self.under.as_deref()
    }

    /// The player's name as the edit holds it.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.text()
    }

    /// The hot seat's names, once its OK ended the dialog (empty before).
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// The dialog with edits open over this one, if any.
    #[must_use]
    pub fn form(&self) -> Option<&Form> {
        match &self.over {
            Over::Form(f) => Some(f),
            _ => None,
        }
    }

    /// The hot seat's names, while they are open.
    #[must_use]
    pub fn hot_seat(&self) -> Option<&Form> {
        self.form().filter(|f| f.which() == Which::HotSeat)
    }

    /// Stage 2's list, while the dialog is on it (E24 M8 T7c).
    #[must_use]
    pub const fn sessions(&self) -> Option<&Sessions> {
        self.sessions.as_ref()
    }

    /// Whether the button `id` shows and is enabled.
    #[must_use]
    pub fn enabled(&self, id: u16) -> bool {
        self.part.dialog.item(id).is_some() && !self.part.shown.state(id).disabled
    }

    /// What the dialog asks of the network next, once each (E24 M8 T7c).
    pub fn take_ask(&mut self) -> Option<Ask> {
        self.asks.pop_front()
    }

    /// The caller's clock is `now` (ms): the network's answer may be late by now, or come. Whether
    /// the cursor changed.
    pub fn clock(&mut self, now: u32) -> Did {
        let before = self.busy();
        self.since = self.owed.then(|| self.since.unwrap_or(now));
        self.late = (self.since).is_some_and(|since| now.wrapping_sub(since) >= PATIENCE);
        Did {
            changed: self.busy() != before,
            ..Did::default()
        }
    }

    /// Whether the cursor is the hourglass: the network's answer is late, no box over the dialog
    /// waits for the player.
    #[must_use]
    pub const fn busy(&self) -> bool {
        self.late && !matches!(self.over, Over::Notice(_) | Over::Failed(..))
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.part
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }

    /// Whether the network's notice is open (the client's stub: not the original's screen).
    #[must_use]
    pub const fn noticing(&self) -> bool {
        matches!(self.over, Over::Notice(_))
    }

    /// The original's box over the dialog, while one shows (a failure's: E24 M8 T7c).
    #[must_use]
    pub fn question(&self) -> Option<&Open> {
        match &self.over {
            Over::Failed(open, _) => Some(open),
            _ => None,
        }
    }

    /// Where the dialog takes its keys: itself, the dialog over it, or the box.
    #[must_use]
    pub fn context(&self) -> Context {
        match &self.over {
            Over::Notice(_) | Over::Failed(..) => Context::Question,
            Over::Form(f) => f.context(),
            Over::Nothing | Over::Help(_) => Context::Multiplayer,
        }
    }

    /// Whether an edit with the focus takes the window's text input (E27 M2 T7b): in the client's
    /// profile, the name's with nothing over the dialog, a dialog's focused one with no popup
    /// over it.
    #[must_use]
    pub fn typing(&self) -> bool {
        self.bugs == Bugs::Fixed
            && match &self.over {
                Over::Nothing => true,
                Over::Form(f) => f.help.is_none(),
                Over::Help(_) | Over::Notice(_) | Over::Failed(..) => false,
            }
    }

    /// Where a key down is asked for its command, in order (E27 M2 T7b): an edit's own keys
    /// while one types ([`Multiplayer::typing`]), then [`Multiplayer::context`], then a dialog's
    /// ring of edits.
    #[must_use]
    pub fn contexts(&self) -> Vec<Context> {
        match (self.typing(), &self.over) {
            (true, Over::Form(f)) => vec![Context::Edit, f.context(), Context::Ring],
            (true, _) => vec![Context::Edit, self.context()],
            (false, _) => vec![self.context()],
        }
    }

    /// A character the window's text input typed (E27 M2 T7b, the client's profile): to the edit
    /// with the focus while one types (a dialog's OK, or the buttons, then checked).
    pub fn typed(&mut self, c: char) -> Did {
        if !self.typing() {
            return Did::default();
        }
        let changed = match &mut self.over {
            Over::Form(f) => f.typed(c, &self.texts.edit_font),
            _ => {
                let before = self.name.clone();
                self.name.typed(c);
                self.check();
                self.name != before
            }
        };
        Did {
            changed,
            ..Did::default()
        }
    }

    /// Whether the cursor shows (a help popup hides it).
    #[must_use]
    pub fn cursor(&self) -> bool {
        match &self.over {
            Over::Help(_) => false,
            Over::Form(f) => f.help.is_none(),
            _ => true,
        }
    }

    /// The dialogs' draw list: the Multiplayer dialog's with stage 2's list, then the dialog over
    /// it with its shadow when one is open (the menu under them is the caller's:
    /// [`Multiplayer::under`]).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let mut draws = self.part.draws(players, [(NAME, &self.name)]);
        if let Some(sessions) = &self.sessions {
            let words = (&self.texts.running, &self.texts.edit_font);
            draws.extend(sessions.draws(self.part.dialog.place, words));
        }
        if let Over::Form(f) = &self.over {
            draws.extend(f.draws(players));
        }
        draws
    }

    /// The box open over the dialogs, if any: a help popup, the notice or a failure's.
    #[must_use]
    pub fn box_draws(&self, players: &str) -> Vec<Draw> {
        let message = match &self.over {
            Over::Help(id) => self.texts.help.get(id),
            Over::Notice(open) | Over::Failed(open, _) => Some(&open.message),
            Over::Form(f) => f.help.and_then(|id| self.texts.help.get(&id)),
            Over::Nothing => None,
        };
        message
            .map(|m| m.dialog.draws(&m.shown, players))
            .unwrap_or_default()
    }

    /// The buttons enabled as the stage, the name and the list have them
    /// (`multiplayer_session_list_draw` 0x50F0F0).
    fn check(&mut self) {
        let named = !self.name.text().is_empty();
        let shown = &mut self.part.shown;
        match &self.sessions {
            None => {
                for id in [HOT_SEAT].into_iter().chain(NETWORK) {
                    set_disabled(shown, id, !named);
                }
            }
            Some(s) => {
                let joins = s.selected().is_some_and(|row| row.open);
                set_disabled(shown, HOST, !(named && s.open));
                set_disabled(shown, JOIN, !(named && s.open && joins));
            }
        }
    }

    /// The dialog on stage 2 (`true`: its list empty, the network asked for) or stage 1.
    fn stage(&mut self, sessions: bool) {
        self.part.dialog = staged(&self.dialogs.multiplayer, sessions);
        self.line &= self.bugs == Bugs::Original;
        self.sessions =
            sessions.then(|| Sessions::new(self.dialogs.sessions.clone(), self.part.bugs));
        self.asks
            .push_back(if sessions { Ask::Open } else { Ask::Close });
        self.owes(sessions);
        self.check();
    }

    /// The network owes an answer from now on, or no more.
    const fn owes(&mut self, owed: bool) {
        self.owed = owed;
        self.since = None;
        self.late = false;
    }

    /// The network's answer (E24 M8 T7c): nothing on stage 1 (an answer to a dialog that left
    /// stage 2 since).
    pub fn told(&mut self, told: Told) -> Did {
        if !matches!(told, Told::Games(_)) {
            self.owes(false);
        }
        let Some(sessions) = &mut self.sessions else {
            return Did::default();
        };
        match told {
            Told::Unnamed => return Did::default(),
            Told::Opened(address) => {
                sessions.open = true;
                self.address_line(address);
            }
            Told::Games(rows) => {
                if !sessions.set_rows(rows) {
                    return Did::default();
                }
            }
            Told::Failed(failure) => {
                sessions.close();
                self.failed(failure, None);
            }
            Told::NotHosted(_) if self.bugs == Bugs::Original => {
                return Did {
                    ended: Some(Ended::Multiplayer(false)),
                    ..Did::default()
                };
            }
            Told::Refused(reason) | Told::NotHosted(reason) => {
                sessions.close();
                self.failed(Failure::Refused, reason);
            }
            Told::Saveless => {
                sessions.close();
                let why = self.texts.reasons.get(&Reason::Saves).cloned();
                self.over = why.map_or(Over::Nothing, |why| {
                    Over::Failed(Box::new(Open::new(why)), None)
                });
            }
            Told::Entered => {
                return Did {
                    ended: Some(Ended::Network),
                    ..Did::default()
                };
            }
        }
        self.check();
        Did::CHANGED
    }

    /// The box of `failure` over the dialog; behind it the one saying `reason`.
    fn failed(&mut self, failure: Failure, reason: Option<Reason>) {
        self.part.let_go();
        let open = |message: &MessageBox| Box::new(Open::new(message.clone()));
        if let Some(message) = self.texts.failures.get(&failure) {
            let why = reason.and_then(|reason| self.texts.reasons.get(&reason));
            self.over = Over::Failed(open(message), why.map(open));
        }
    }

    /// The address's line (item 126): made the first time the network opens on this stage 2, its
    /// text the server's after a search; hidden with stage 1 and made again with the next (MCL-Q123
    /// (b)), never in the original's profile.
    fn address_line(&mut self, address: Option<String>) {
        let Some(address) = address else { return };
        let line = &self.dialogs.sessions.address;
        if !self.line {
            self.line = true;
            self.part.dialog.items.push(Item::Label(line.clone()));
        }
        let [before, after] = &self.texts.address;
        let text = [before.as_str(), &address, after].concat();
        self.part.shown.texts.insert(line.id, text);
    }

    /// The point `point` of the screen from the dialog's corner.
    const fn inside(&self, point: [i32; 2]) -> [i32; 2] {
        let [x, y] = self.part.dialog.place;
        [point[0] - x, point[1] - y]
    }

    /// Whether the mouse holds the list's scroll bar.
    fn bar_held(&self) -> bool {
        self.sessions.as_ref().is_some_and(|s| s.bar.held())
    }

    /// The mouse moved to `point`.
    pub fn moved(&mut self, point: [i32; 2]) -> Did {
        self.pointer = point;
        let inside = self.inside(point);
        let hints = &self.texts.hints;
        match &mut self.over {
            Over::Help(_) => Did::default(),
            Over::Notice(open) | Over::Failed(open, _) => Did::of_box(open.moved(point)),
            Over::Form(f) if f.help.is_some() => Did::default(),
            Over::Form(f) => moved(&mut f.part, point, hints),
            Over::Nothing => {
                if let Some(s) = self.sessions.as_mut().filter(|s| s.bar.held()) {
                    s.bar.moved(inside);
                    return Did::CHANGED;
                }
                moved(&mut self.part, point, hints)
            }
        }
    }

    /// The left button pressed at `point`.
    pub fn press(&mut self, point: [i32; 2]) -> Did {
        self.pointer = point;
        let inside = self.inside(point);
        match &mut self.over {
            Over::Help(_) => self.close_help(),
            Over::Notice(open) | Over::Failed(open, _) => Did::box_press(open.press(point)),
            Over::Form(f) => {
                if f.help.take().is_some() || f.press_edit(point) {
                    return Did::CHANGED;
                }
                Did::held(f.part.input.press(&f.part.dialog, &mut f.part.shown, point))
            }
            Over::Nothing => {
                if let Some(s) = &mut self.sessions {
                    if s.bar.contains(inside) {
                        s.bar.press(inside);
                        return Did::CHANGED;
                    }
                    if s.press(self.part.item_at(point)) {
                        return Did::default();
                    }
                }
                let part = &mut self.part;
                Did::held(part.input.press(&part.dialog, &mut part.shown, point))
            }
        }
    }

    /// The left button released.
    pub fn release(&mut self) -> Did {
        let at = self.part.item_at(self.pointer);
        match &mut self.over {
            Over::Help(_) => self.close_help(),
            Over::Notice(open) | Over::Failed(open, _) => {
                let outcome = open.release();
                self.answered(outcome)
            }
            Over::Form(f) if f.help.is_some() => {
                f.help = None;
                Did::CHANGED
            }
            Over::Form(f) => {
                let did = f.part.input.release(&mut f.part.shown);
                self.clicked(did.changed, did.clicked, true)
            }
            Over::Nothing => {
                if let Some(s) = &mut self.sessions {
                    if s.bar.held() {
                        s.bar.release();
                        return self.clicked(true, None, true);
                    }
                    if let Some(taken) = s.release(at, self.bugs == Bugs::Original) {
                        self.check();
                        return self.clicked(taken, None, true);
                    }
                }
                let did = self.part.input.release(&mut self.part.shown);
                self.clicked(did.changed, did.clicked, true)
            }
        }
    }

    /// The right button pressed at `point`: an item's help.
    pub fn right(&mut self, point: [i32; 2]) -> Did {
        self.pointer = point;
        let held = self.bar_held();
        let help = &self.texts.help;
        match &mut self.over {
            Over::Nothing if !held => match self.part.help_at(point, help) {
                Some(id) => {
                    self.over = Over::Help(id);
                    Did::CHANGED
                }
                None => Did::default(),
            },
            Over::Form(f) if f.help.is_none() => match f.part.help_at(point, help) {
                Some(id) => {
                    f.help = Some(id);
                    Did::CHANGED
                }
                None => Did::default(),
            },
            _ => Did::default(),
        }
    }

    /// The right button released: the help popup closed; a button the mouse holds released as by
    /// the left button.
    pub fn right_release(&mut self) -> Did {
        match &mut self.over {
            Over::Help(_) => self.close_help(),
            Over::Notice(open) | Over::Failed(open, _) => {
                if !open.holds_mouse() {
                    return Did::default();
                }
                let outcome = open.release();
                self.answered(outcome)
            }
            Over::Form(f) if f.help.is_some() => {
                f.help = None;
                Did::CHANGED
            }
            Over::Form(f) => {
                let did = f.part.input.right_release(&mut f.part.shown);
                self.clicked(did.changed, did.clicked, true)
            }
            Over::Nothing => {
                let did = self.part.input.right_release(&mut self.part.shown);
                self.clicked(did.changed, did.clicked, true)
            }
        }
    }

    /// A key down: `scan` as the original reads it, `command` the key table's for it in
    /// [`Multiplayer::contexts`], `by` its name (whose release clicks). The focused edit takes it
    /// first (by `scan` in the original's profile, by `command` in the client's); a key it leaves
    /// presses its hotkey's button.
    pub fn key(&mut self, scan: Option<Scan>, command: Option<Command>, by: &str) -> Did {
        match &mut self.over {
            Over::Help(_) => Did::default(),
            Over::Notice(open) | Over::Failed(open, _) => match command {
                Some(Command::Message(key)) => Did::box_press(open.key(key, by)),
                _ => Did::default(),
            },
            Over::Form(f) if f.help.is_some() => Did::default(),
            Over::Form(f) => {
                if f.takes_key(scan, command, &self.texts.edit_font) {
                    return Did::CHANGED;
                }
                match f.button_of(command) {
                    Some(id) => Did::held(f.part.input.key(&mut f.part.shown, id, by)),
                    None => Did::default(),
                }
            }
            Over::Nothing => {
                // The name's edit (`multiplayer_name_key` 0x50ED60: Enter is not its; a key it
                // takes draws the list and the buttons again).
                let taken = match (self.bugs, command) {
                    (Bugs::Original, _) => scan.is_some_and(|s| self.name.key(s)),
                    (Bugs::Fixed, Some(Command::Edit(caret))) => self.name.caret_key(caret),
                    (Bugs::Fixed, _) => false,
                };
                if taken {
                    self.check();
                    return Did::CHANGED;
                }
                match command {
                    Some(Command::Dialog(CANCEL)) => {
                        Did::held(self.part.input.key(&mut self.part.shown, CANCEL, by))
                    }
                    _ => Did::default(),
                }
            }
        }
    }

    /// The key `by` released.
    pub fn key_up(&mut self, by: &str) -> Did {
        match &mut self.over {
            // The popup takes the release: the button the key held goes without its click.
            Over::Help(_) => {
                let did = self.part.input.let_go(&mut self.part.shown, Some(by));
                Did {
                    changed: did.changed,
                    ..Did::default()
                }
            }
            Over::Notice(open) | Over::Failed(open, _) => {
                let outcome = open.key_up(by);
                self.answered(outcome)
            }
            Over::Form(f) if f.help.is_some() => {
                let did = f.part.input.let_go(&mut f.part.shown, Some(by));
                Did {
                    changed: did.changed,
                    ..Did::default()
                }
            }
            Over::Form(f) => {
                let did = f.part.input.key_up(&mut f.part.shown, by);
                self.clicked(did.changed, did.clicked, false)
            }
            Over::Nothing => {
                let did = self.part.input.key_up(&mut self.part.shown, by);
                self.clicked(did.changed, did.clicked, false)
            }
        }
    }

    /// A hold ended (`changed`: something shows otherwise) with the click `clicked`, if any: its
    /// command; then the dialog on top takes the pointer's place as a move (*recorded*: `mp-new`'s
    /// `*-left`, the status line cleared after a release off a button over the map;
    /// `hotseat-cancel`'s `cancelled`), after a key's click (`mouse` false) in the client's
    /// profile alone (CLT-Q101, decision 20; *recorded*: `net-stages`' `escaped`).
    fn clicked(&mut self, changed: bool, clicked: Option<u16>, mouse: bool) -> Did {
        let mut did = Did {
            changed,
            ..Did::default()
        };
        let mut takes = mouse || self.bugs == Bugs::Fixed;
        if let Some(id) = clicked {
            did.ended = match &self.over {
                Over::Form(f) if id == f.ok() => {
                    let form = f.clone();
                    // The original waits for the network's answer before its dialog takes a move
                    // (*recorded*: `net-search`'s `not-found`).
                    takes &= self.bugs == Bugs::Fixed;
                    self.accepted(&form)
                }
                // A dialog's other button, its Cancel.
                Over::Form(_) => {
                    self.over = Over::Nothing;
                    None
                }
                _ => self.command(id),
            };
            if did.ended.is_some() {
                return did;
            }
            did.changed = true;
        }
        if takes {
            did.changed |= self.hover();
        }
        did
    }

    /// A button's command (`multiplayer_dialog_click` 0x50F4E0).
    fn command(&mut self, id: u16) -> Option<Ended> {
        if [HOT_SEAT, HOST, JOIN].contains(&id) || NETWORK.contains(&id) {
            self.taken = Some(String::from(self.name.text()));
        }
        match id {
            CANCEL if self.sessions.is_some() => self.stage(false),
            CANCEL => return Some(Ended::Multiplayer(false)),
            HOT_SEAT => self.open_form(Which::HotSeat),
            TCP_IP => self.stage(true),
            HOST => self.open_form(Which::Host),
            SEARCH => self.open_form(Which::Search),
            JOIN => {
                let game = self
                    .sessions
                    .as_ref()
                    .and_then(|s| Some(s.selected()?.game));
                if let Some(game) = game {
                    let player = String::from(self.name.text());
                    self.ask(Ask::Join { player, game });
                }
            }
            // stub: CLT-STUB-6 (the network modes, E28): every other button of stage 1.
            _ => self.over = Over::Notice(Box::new(Open::new(self.texts.network.clone()))),
        }
        None
    }

    /// Whether it is Load Game's: its Host opens the lobby in the load mode (E24 M8, design-m8
    /// §8.63).
    #[must_use]
    pub fn loads(&self) -> bool {
        self.under().map(Menu::kind) == Some(Kind::GameType(Game::Load))
    }

    /// Asks the network and waits for its answer: Host and Join disabled until then.
    fn ask(&mut self, ask: Ask) {
        self.asks.push_back(ask);
        self.owes(true);
        self.sessions.iter_mut().for_each(|s| s.open = false);
        self.check();
    }

    /// The dialog `which` opened over this one.
    fn open_form(&mut self, which: Which) {
        let dialog = match which {
            Which::HotSeat => &self.dialogs.hot_seat,
            Which::Host | Which::Search => &self.dialogs.host,
        };
        let form = Form::new(which, dialog.clone(), self.name(), &self.texts, self.bugs);
        self.over = Over::Form(Box::new(form));
    }

    /// The OK of the dialog `form` over this one: the hot seat's names (`hot_seat_names_store`
    /// 0x512470) end this one too; the Host dialog's session and Search's address are asked of
    /// the network.
    fn accepted(&mut self, form: &Form) -> Option<Ended> {
        self.over = Over::Nothing;
        match form.which() {
            Which::HotSeat => {
                self.names = form.names();
                return Some(Ended::Multiplayer(true));
            }
            Which::Host => self.ask(Ask::Host {
                player: String::from(self.name.text()),
                game: String::from(form.first()),
            }),
            Which::Search => {
                self.sessions.iter_mut().for_each(|s| {
                    s.set_rows(Vec::new());
                });
                self.ask(Ask::Search {
                    address: String::from(form.first()),
                });
            }
        }
        None
    }

    /// The dialog on top takes the pointer's place as a move: whether its status line changed.
    fn hover(&mut self) -> bool {
        let (pointer, hints) = (self.pointer, &self.texts.hints);
        match &mut self.over {
            Over::Nothing => self.part.hover(pointer, hints),
            Over::Form(f) => f.part.hover(pointer, hints),
            Over::Help(_) | Over::Notice(_) | Over::Failed(..) => false,
        }
    }

    /// The notice or a failure's box after an input: its OK closes it (the box after it, if one is
    /// due, opens at once), the status line then the
    /// hint under the pointer (decision 20's redraw at a change, CLT-Q101; *recorded*:
    /// `net-search`'s `box-closed`).
    fn answered(&mut self, outcome: Outcome) -> Did {
        match outcome {
            Outcome::Nothing => Did::default(),
            Outcome::Changed => Did::CHANGED,
            Outcome::Closed(_) => {
                self.over = match core::mem::replace(&mut self.over, Over::Nothing) {
                    Over::Failed(_, Some(next)) => Over::Failed(next, None),
                    _ => Over::Nothing,
                };
                self.part.hovered = None;
                self.hover();
                Did::CHANGED
            }
        }
    }

    /// The help popup closed.
    fn close_help(&mut self) -> Did {
        self.over = Over::Nothing;
        Did::CHANGED
    }
}

/// The Multiplayer dialog `whole` with the items of stage 2 (`sessions`) or stage 1 alone: the
/// shared input finds its buttons by their boxes, which the two stages share.
fn staged(whole: &Dialog, sessions: bool) -> Dialog {
    let other = if sessions { of_types } else { of_sessions };
    Dialog {
        items: whole
            .items
            .iter()
            .filter(|item| !other(item.id()))
            .cloned()
            .collect(),
        ..whole.clone()
    }
}

/// A move to `point` over `part`: a button the mouse holds follows it (its sample as it comes
/// back), else the hover.
fn moved(part: &mut Part, point: [i32; 2], hints: &BTreeMap<u16, String>) -> Did {
    if part.input.holds_button() {
        return Did::held(part.input.moved(&part.dialog, &mut part.shown, point));
    }
    Did {
        changed: part.hover(point, hints),
        ..Did::default()
    }
}

#[cfg(test)]
pub(crate) mod tests;
