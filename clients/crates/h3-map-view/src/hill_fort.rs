//! A Hill Fort's window (E24 M6 T6e, `docs/epics/E24-design-m6.md` §6.41:
//! `hill_fort_dialog_create` 0x4E75F0, which `h3_ui::hill_fort` draws and runs): what it shows of
//! the engine's open Hill Fort (`Decision::HillFort`, GAM-DEC-013; [`of`]: the visiting hero's
//! stacks by slot with the upgrade's price and state the engine gives each, the sum and the
//! whole's state, the hero's portrait, its texts through the catalogue) and the window open
//! ([`open`]: centred, the viewing player's colours).
//!
//! The window's answers are the engine's: [`Open`] runs it with what shows over it ([`Child`]),
//! each input answering what its host does next ([`Answer`]):
//!
//! - **A row's button** with its upgrade affordable: the engine's `HillFortAnswer::Upgrade` of the
//!   slot; **All** with the whole affordable: `All` ([`Answer::Command`]); the host sends it and
//!   gives the window the engine's view after it ([`Open::after`]): the rows again (the
//!   original's `hill_fort_rows` 0x4E7EB0 after each click). The engine tests the price again
//!   where the original does not (its states are the only bound): no difference, the view's states
//!   are of the same treasury.
//! - **OK:** the engine's `HillFortAnswer::Leave`: the decision closed, the window with it.
//! - **A click without an upgrade or without its price**, and the hero's portrait's left press: the
//!   text in an OK box over the window ([`Opening::Told`]); the portrait's right press its popup
//!   ([`Opening::Popup`]).
//! - **A creature's portrait or count pressed**: the creature's own dialog
//!   (`creature_type_dialog_create` 0x5F4210, centred by `dialog_place`: [`CREATURE_AT`]), modal by
//!   the left button, held by the right one ([`Opening::Creature`], `crate::creature::open_type`).
//! - **The press samples** (`h3_ui::press`): the window's buttons' and those of what shows over it
//!   ([`Open::sounds`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, Decision, GameCommand, GameObservation, HillFortAnswer,
    HillFortRow, HillFortState, HillFortWindow,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::hill_fort::{self as ui, HillFort, HillFortLayout, Price, Row, Standing, Texts};
use h3_ui::message::{self, Key, MessageBox, MessageLayout, Outcome, Style};
use h3_ui::stats::{Memory, Modal, StatsLayout};
use h3_ui::text::Args;

use crate::creature::{self, Sources};

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`): "Free",
/// "N/A" (GENRLTXT 345, 346), a row's click without an upgrade and without its price (314, 315),
/// All's (316, 317), All's hint (433), a row's button's hint (319). The title is the object's name
/// (`object.35`), the hero's hint the hero screen's portrait's (16, `crate::hero`'s).
pub const KEYS: [&str; 8] = [
    FREE,
    NONE,
    TOLD_NONE,
    TOLD_DEAR,
    TOLD_ALL_NONE,
    TOLD_ALL_DEAR,
    HINT_ALL,
    HINT_UPGRADE,
];
const TITLE: &str = "object.35";
const FREE: &str = "map.hill-fort.free";
const NONE: &str = "map.hill-fort.none";
const TOLD_NONE: &str = "map.hill-fort.told.none";
const TOLD_DEAR: &str = "map.hill-fort.told.dear";
const TOLD_ALL_NONE: &str = "map.hill-fort.told.all-none";
const TOLD_ALL_DEAR: &str = "map.hill-fort.told.all-dear";
const HINT_ALL: &str = "map.hill-fort.hint.all";
const HINT_UPGRADE: &str = "map.hill-fort.hint.upgrade";
const HINT_HERO: &str = "map.hero.hint.portrait";

/// The creature's dialog's place over the window (`dialog_place` 0x5FF240 with −1, −1 at
/// 0x4E87E8: its 298 × 311 centred).
pub const CREATURE_AT: [i32; 2] = [251, 144];

/// The engine's open Hill Fort in `view`.
#[must_use]
pub const fn window(view: &GameObservation) -> Option<&HillFortWindow> {
    match &view.decision {
        Some(Decision::HillFort { fort }) => Some(fort),
        _ => None,
    }
}

/// The window's state of the engine's `state`.
#[must_use]
pub const fn standing(state: HillFortState) -> Standing {
    match state {
        HillFortState::NoUpgrade {} => Standing::NoUpgrade,
        HillFortState::Affordable {} => Standing::Affordable,
        HillFortState::TooDear {} => Standing::TooDear,
    }
}

/// The amounts of `price` by resource (the engine's handles the original's numbers).
#[must_use]
pub fn amounts(price: &[Amount]) -> [u32; ui::RESOURCES] {
    let mut by = [0_u32; ui::RESOURCES];
    for a in price {
        if let Some(held) = by.get_mut(usize::from(a.resource)) {
            *held = held.saturating_add(a.amount);
        }
    }
    by
}

/// What `row` shows of its price (`hill_fort_rows` 0x4E7FBB to 0x4E811E): "N/A" without an
/// upgrade, "Free" for one without a price, else the gold and the last of the other resources it
/// has.
#[must_use]
pub fn price(row: &HillFortRow) -> Price {
    if row.upgrade.is_none() {
        return Price::None;
    }
    if row.price.is_empty() {
        return Price::Free;
    }
    let by = amounts(&row.price);
    let second = (0..ui::GOLD_RESOURCE)
        .zip(by)
        .rfind(|(_, amount)| *amount != 0);
    Price::Costs {
        gold: by[usize::from(ui::GOLD_RESOURCE)],
        second,
    }
}

/// What the window shows of the engine's open Hill Fort in `view`, its creatures, class and texts
/// by `sources`, the hero's portrait among `portraits` (the large ones by its look's portrait,
/// else by its type). None without one, for a hero the view does not give, or for a creature or
/// class the tables or rules lack.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    portraits: &[String],
) -> Option<(HillFort, Texts)> {
    let fort = window(view)?;
    let texts = sources.catalogue;
    let info = view.heroes.iter().find(|h| h.id == fort.hero)?;
    let look = view.hero_looks.of(info.id, info.hero_type);
    let portrait = portraits
        .get((look.portrait).map_or(usize::from(info.hero_type), usize::from))?
        .clone();
    let mut rows: [Option<Row>; ui::SLOTS] = Default::default();
    for row in &fort.rows {
        let key = (sources.manifest.keys.creatures).get(usize::from(row.creature))?;
        let creature = sources.tables.creatures.get(key)?.original;
        let plural = creature::plural(texts, creature);
        *rows.get_mut(usize::from(row.slot))? = Some(Row {
            creature,
            count: row.count,
            price: price(row),
            standing: standing(row.state),
            upgrade: texts.text(HINT_UPGRADE, &Args::new().text("creature", &plural)),
            plural,
        });
    }
    let name = look
        .name
        .unwrap_or_else(|| texts.text(&format!("hero.{}", info.hero_type), &Args::new()));
    let kind = sources
        .rules
        .core()
        .hero_type(Handle::from_raw(info.hero_type))?;
    let class = texts.text(&format!("hero-class.{}", kind.class.index()), &Args::new());
    let plain = |key: &str| texts.text(key, &Args::new());
    let shown = Texts {
        title: plain(TITLE),
        free: plain(FREE),
        none: plain(NONE),
        hero: texts.text(
            HINT_HERO,
            &Args::new().text("hero", &name).text("class", &class),
        ),
        all: plain(HINT_ALL),
        row_told: [plain(TOLD_NONE), plain(TOLD_DEAR)],
        all_told: [plain(TOLD_ALL_NONE), plain(TOLD_ALL_DEAR)],
    };
    let shows = HillFort {
        portrait,
        rows,
        sum: amounts(&fort.all),
        standing: standing(fort.all_state),
    };
    Some((shows, shown))
}

/// What the host lays out over the window ([`child`]) and gives back with [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A text in a box of style 1 (an OK, no picture, centred).
    Told(String),
    /// A text in a popup (style 4, held while the right button is).
    Popup(String),
    /// The creature's dialog of slot `slot`'s stack: modal, or `held` by the right button.
    Creature {
        /// The slot.
        slot: usize,
        /// The right button's.
        held: bool,
    },
}

/// What shows over the window while it runs: every input is its until it closes.
#[derive(Debug, Clone, PartialEq)]
pub enum Child {
    /// A told text's box (its OK).
    Box(message::Open),
    /// A popup held by the right button.
    Popup(MessageBox),
    /// A creature's dialog run modally (its OK).
    Creature(Modal),
    /// A creature's dialog held by the right button.
    Held(Modal),
}

impl Child {
    /// The window it shows.
    #[must_use]
    pub const fn message(&self) -> &MessageBox {
        match self {
            Self::Box(open) => &open.message,
            Self::Popup(message) => message,
            Self::Creature(modal) | Self::Held(modal) => &modal.open.message,
        }
    }

    /// The boxes it shows: its window, then a description held over the creature's dialog.
    pub fn boxes(&self) -> impl Iterator<Item = &MessageBox> {
        let described = match self {
            Self::Creature(modal) => modal.popup.as_ref(),
            Self::Box(_) | Self::Popup(_) | Self::Held(_) => None,
        };
        core::iter::once(self.message()).chain(described)
    }

    /// Whether the right button holds it.
    #[must_use]
    pub const fn held(&self) -> bool {
        matches!(self, Self::Popup(_) | Self::Held(_))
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
    /// The engine's answer the host sends (an upgrade, all, the leave), then gives the window
    /// the engine's view ([`Open::after`]).
    Command(GameCommand),
}

/// What the engine's view after a command left of the window ([`Open::after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Still open: the rows again.
    Shown,
    /// Closed (the engine's decision closed).
    Closed,
}

/// The Hill Fort's window open: the window, what shows over it and the creature dialogs' memory.
#[derive(Debug, Clone)]
pub struct Open {
    /// The window, its host's to drive (`h3_ui::hill_fort::Open`).
    pub dialog: ui::Open,
    /// The creatures' handles by slot (the creature dialogs').
    creatures: [Option<u16>; ui::SLOTS],
    child: Option<Child>,
    memory: Memory,
    /// The mouse as the inputs left it.
    mouse: [i32; 2],
    /// Whether the last input was a key's: a key's close or answer moves no mouse, so the status
    /// line stays until it moves (E24 M6 T9, recorded: the Hill Fort's `creature-enter`, the
    /// Altar's `creature-described`, the University's `refused-enter`).
    keyed: bool,
}

/// The stacks' creatures' handles by slot of the engine's `fort`.
fn creatures(fort: &HillFortWindow) -> [Option<u16>; ui::SLOTS] {
    core::array::from_fn(|slot| {
        (fort.rows.iter())
            .find(|r| usize::from(r.slot) == slot)
            .map(|r| r.creature)
    })
}

/// The window of the engine's open Hill Fort in `view` laid out with `layout`, centred, in the
/// colours of `player` (the viewing player's), `hovered` the item the last window left entered,
/// in the profile `bugs` (the original's three oddities: MCL-Q229 to MCL-Q231), the creature
/// dialogs it opens remembering in `memory` (their own profile). None as [`of`].
#[must_use]
pub fn open(
    (sources, portraits): (&Sources<'_>, &[String]),
    view: &GameObservation,
    (layout, player): (&HillFortLayout, u8),
    (hovered, bugs): (Option<u16>, Bugs),
    memory: Memory,
) -> Option<Open> {
    let (fort, texts) = of(sources, view, portraits)?;
    let place = (ui::PLACE, player);
    Some(Open {
        dialog: ui::Open::new(layout, (&fort, &texts), place, (hovered, bugs)),
        creatures: window(view).map(creatures).unwrap_or_default(),
        child: None,
        memory,
        mouse: [0, 0],
        keyed: false,
    })
}

/// What a child is laid out with: the game's sources, the creature dialog's layout and its
/// descriptions' pictures' sizes, the message box's layout and fonts (`medium`, `small`), the
/// viewing player.
#[derive(Debug, Clone, Copy)]
pub struct Kit<'a> {
    /// The game's sources.
    pub sources: &'a Sources<'a>,
    /// The creature dialog's layout.
    pub stats: &'a StatsLayout,
    /// The morale's and the luck's descriptions' pictures' sizes.
    pub sizes: [[i32; 2]; 2],
    /// The message box's layout.
    pub message: &'a MessageLayout,
    /// Its fonts.
    pub fonts: (&'a Font, &'a Font),
    /// The viewing player.
    pub player: u8,
}

/// The child of `opening` over `open` laid out with `kit`; none when it does not lay out (no
/// stack in the slot, a creature the rules or the tables lack).
#[must_use]
pub fn child(open: &mut Open, kit: &Kit<'_>, opening: &Opening) -> Option<Child> {
    let bugs = open.memory.bugs();
    let laid = |text: &str, style: Style| {
        let framed = (kit.player, bugs);
        message::layout(kit.message, kit.fonts, text, style, None, framed)
    };
    Some(match opening {
        Opening::Told(text) => Child::Box(message::Open::new(laid(text, Style::Ok))),
        Opening::Popup(text) => Child::Popup(laid(text, Style::Popup)),
        Opening::Creature { slot, held } => {
            let creature = open.creatures.get(*slot).copied().flatten()?;
            let modal = creature::open_type(
                kit.sources,
                (creature, !held),
                (kit.stats, CREATURE_AT, kit.player, kit.sizes),
                &mut open.memory,
            )?;
            if *held {
                Child::Held(modal)
            } else {
                Child::Creature(modal)
            }
        }
    })
}

impl Open {
    /// What shows over the window, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows over the window, to change what it draws.
    pub const fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the window
    /// until it closes (none: nothing shows).
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        self.child = child;
        Answer::Changed
    }

    /// The engine's view `view` after the host sent the [`Answer::Command`] (taken or refused
    /// alike): the Hill Fort still open shows its rows again by `sources`, the hero's portrait
    /// among `portraits`; closed, the window closes.
    pub fn after(
        &mut self,
        (sources, portraits): (&Sources<'_>, &[String]),
        view: &GameObservation,
    ) -> After {
        let Some(fort) = window(view) else {
            return After::Closed;
        };
        if let Some((shows, _)) = of(sources, view, portraits) {
            self.creatures = creatures(fort);
            self.dialog.again(&shows);
        }
        self.hover_again();
        After::Shown
    }

    /// The window's `answer` as its host's.
    fn answer(answer: ui::Answer) -> Answer {
        let command = |answer: HillFortAnswer| {
            Answer::Command(GameCommand::Answer {
                answer: WireAnswer::HillFort { answer },
            })
        };
        match answer {
            ui::Answer::Nothing => Answer::Nothing,
            ui::Answer::Changed => Answer::Changed,
            ui::Answer::Told(text) => Answer::Open(Opening::Told(text)),
            ui::Answer::Popup(text) => Answer::Open(Opening::Popup(text)),
            ui::Answer::Creature { slot, held } => Answer::Open(Opening::Creature { slot, held }),
            ui::Answer::Upgrade(slot) => command(HillFortAnswer::Upgrade {
                slot: u8::try_from(slot).unwrap_or(u8::MAX),
            }),
            ui::Answer::All => command(HillFortAnswer::All {}),
            ui::Answer::Leave => command(HillFortAnswer::Leave {}),
        }
    }

    /// The status line written for the item under the mouse after a close or an answer the mouse
    /// gave ([`Self::keyed`]: none after a key's).
    fn hover_again(&mut self) {
        if !self.keyed {
            self.dialog.hover(self.mouse);
        }
    }

    /// What shows over the window closed by `outcome` (its OK's), the mouse then over the window.
    fn child_outcome(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) => {
                self.child = None;
                self.hover_again();
                Answer::Changed
            }
        }
    }

    /// The press samples its buttons started since they were last taken (`h3_ui::press`): the
    /// window's, then its child's OK's, taken. Its host takes them after each input: a child goes
    /// at its button's release.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.dialog.sounds();
        match &mut self.child {
            Some(Child::Box(open)) => sounds.extend(open.sounds()),
            Some(Child::Creature(modal)) => sounds.extend(modal.sounds()),
            Some(Child::Popup(_) | Child::Held(_)) | None => {}
        }
        sounds
    }

    /// The mouse moved to `point`: over what shows over the window, its own (the box's button, the
    /// creature dialog's button and status line); else the window's status line names the item
    /// under it and its button held follows it. Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2]) -> bool {
        (self.mouse, self.keyed) = (point, false);
        match &mut self.child {
            Some(Child::Box(open)) => open.moved(point) != Outcome::Nothing,
            Some(Child::Creature(modal)) => {
                let button = modal.moved(point) != Outcome::Nothing;
                modal.hover(&mut self.memory, point) || button
            }
            Some(Child::Popup(_) | Child::Held(_)) => false,
            None => {
                let hovered = self.dialog.hover(point);
                let answer = self.dialog.moved(point);
                hovered || answer != ui::Answer::Nothing
            }
        }
    }

    /// The left button pressed at `point`: its child's, else the window's.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        let outcome = match &mut self.child {
            Some(Child::Box(open)) => open.press(point),
            Some(Child::Creature(modal)) => modal.press(point),
            Some(Child::Popup(_) | Child::Held(_)) => return self.right_release(),
            None => return Self::answer(self.dialog.press(point)),
        };
        self.child_outcome(outcome)
    }

    /// The left button released: its child's, else the window's (a button's click).
    pub fn release(&mut self) -> Answer {
        self.keyed = false;
        let outcome = match &mut self.child {
            Some(Child::Box(open)) => open.release(),
            Some(Child::Creature(modal)) => modal.release(),
            Some(Child::Popup(_) | Child::Held(_)) => return self.right_release(),
            None => return Self::answer(self.dialog.release()),
        };
        self.child_outcome(outcome)
    }

    /// The right button pressed at `point`: the hero's popup or a creature's dialog held; over the
    /// creature's dialog run modally the description of the item there (E24 M6 T9, design §6.49);
    /// nothing under another window.
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        (self.mouse, self.keyed) = (point, false);
        match &self.child {
            None => Self::answer(self.dialog.right_press(point)),
            Some(Child::Creature(modal)) => match modal.describe(point) {
                Some((text, picture)) => Answer::Described(text, picture),
                None => Answer::Nothing,
            },
            Some(_) => Answer::Nothing,
        }
    }

    /// The description `popup` laid out by the host for [`Answer::Described`], held over the
    /// creature's dialog until an input ends it ([`Modal::held_input`]).
    pub fn describe(&mut self, popup: MessageBox) -> Answer {
        if let Some(Child::Creature(modal)) = &mut self.child {
            modal.hold(popup);
        }
        Answer::Changed
    }

    /// The right button released: what it held closes, or the description over the creature's
    /// dialog (so does a left press or release under it, the click dropped: `popup_run_held`
    /// 0x602A40, design §6.52); else a button the mouse holds ends its loop, a box's OK too (design
    /// §6.63).
    pub fn right_release(&mut self) -> Answer {
        match &mut self.child {
            Some(Child::Box(open)) if open.holds_mouse() => self.release(),
            Some(Child::Creature(modal)) => {
                let outcome = modal.right_release();
                self.child_outcome(outcome)
            }
            Some(child) if child.held() => {
                self.child = None;
                Answer::Changed
            }
            Some(_) => Answer::Nothing,
            None => Self::answer(self.dialog.right_release()),
        }
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): its
    /// child's (a box's OK takes Enter alone, `message_box_build` 0x4F6EFD; a creature's
    /// dialog's Enter and Escape); else the window's (OK's, a slot's 1 to 7, All's A).
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        self.keyed = true;
        let key = match scan.code {
            RETURN => Some(Key::Ok),
            ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        let outcome = match (&mut self.child, key) {
            (None, _) => return Self::answer(self.dialog.key(scan.code, by)),
            (Some(Child::Box(open)), Some(key)) => open.key(key, by),
            (Some(Child::Creature(modal)), Some(_)) => modal.key(by),
            (Some(_), _) => return Answer::Nothing,
        };
        self.child_outcome(outcome)
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        self.keyed = true;
        let outcome = match &mut self.child {
            Some(Child::Box(open)) => open.key_up(by),
            Some(Child::Creature(modal)) => modal.key_up(by),
            // The key's button let go without its click (CLT-Q39 (b)).
            Some(Child::Popup(_) | Child::Held(_)) => {
                return Self::answer(self.dialog.let_go(by));
            }
            None => return Self::answer(self.dialog.key_up(by)),
        };
        self.child_outcome(outcome)
    }

    /// The draw list: the window's (in `players`' colours), then what shows over it.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<h3_ui::ui::Draw> {
        let mut draws = self.dialog.draws(players);
        for message in self.child.iter().flat_map(Child::boxes) {
            draws.extend(message.dialog.draws(&message.shown, players));
        }
        draws
    }

    /// The boxes shown, the window's first, then what shows over it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.dialog.window.dialog.place;
        let [w, h] = ui::SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        for message in self.child.iter().flat_map(Child::boxes) {
            let [x, y] = message.dialog.place;
            let [w, h] = message.dialog.shadow.unwrap_or_default();
            boxes.push([x, y, w, h]);
        }
        boxes
    }

    /// The status line's text of what shows: the creature dialog's over the window, else the
    /// window's own.
    #[must_use]
    pub fn status(&self) -> String {
        match &self.child {
            Some(Child::Creature(modal) | Child::Held(modal)) => (modal.open.message.shown.texts)
                .get(&h3_ui::stats::STATUS)
                .cloned()
                .unwrap_or_default(),
            _ => self.dialog.status().into(),
        }
    }
}
