//! The recruit dialog on the adventure map (E24 M6 T2a, `docs/epics/E24-design-m6.md` §6.4: the
//! hire dialog `H3RecruitMgr` 0x54FEA0, which `h3_ui::recruit` draws and runs): what it shows of
//! the engine's open hire (`Decision::Hire`, GAM-DEC-008; [`of`]: each creature's card by the
//! battle's asset tables, the game's rules and the catalogue, its count and cost from the view, the
//! viewer's treasury, whether it is read-only) and the dialog open ([`open`]: its place its own,
//! the viewing player's colours). One builder for every source the engine names (`HireSeen`): a
//! dwelling or a Refugee Camp on the map, a War Machine Factory, a town's dwelling (the town
//! screen's, M7) and its Portal of Summoning.
//!
//! Since E24 M6 T2b the dialog's answers are the engine's (the purchase read, 0x550AF2 to
//! 0x550E1B): [`Open`] runs it with what shows over it ([`Child`]), each input answering what its
//! host does next ([`Answer`]):
//!
//! - **Recruit** with an amount: the engine's `HireAnswer::Buy` of the card's creature
//!   ([`Answer::Command`]); the host sends it and gives the dialog the engine's view after it
//!   ([`Open::after`]): the engine's no-room refusal (`HireReject::NoRoom`: the original's
//!   `army_can_take` 0x44AC50 found no slot) shows its box over the dialog, nothing bought
//!   ([`Opening::NoRoom`]: GENRLTXT 426 by the creature's singular for one, its plural else; a
//!   town's dwelling's GENRLTXT 18, `recruit_dialog_init_town`'s +0x9C); taken, a source of one
//!   creature closes (the engine closes the decision, as the original's +0x60 test), a source of
//!   several stays open, given the counts and the treasury again (`h3_ui::recruit::Open::again`).
//!   The original's close of a source of one creature by Recruit with no amount (0x550B04) is
//!   not built: Recruit is disabled without an amount and takes no key then (recorded,
//!   `enter-none`), so nothing reaches it.
//! - **Cancel**: the engine's `HireAnswer::Close`.
//! - **A card's creature dialog** (`creature_type_dialog_create` 0x5F4210 at
//!   [`creature::TYPE_AT`]): the selected card's left press runs it modally (its OK), any card's
//!   right press holds it while the button is ([`Opening::Creature`], `creature::open_type`).
//! - **A war machine** (a War Machine Factory's, creature flag 0x40): the original gives the
//!   machine's artifact (`hero_give_artifact` 0x4E3070, the engine's `AddArtifact`) after testing
//!   the backpack's count with the amount against 64 (GENRLTXT 327 above it), which the engine
//!   does not test (MCL-Q203): its refusal of a machine would show the no-room box.
//! - **Read-only** (+0x4C, `dwelling_offer_hire` 0x4ABA50): a source another player owns (an
//!   ally's dwelling, ADV-DWL-004; a town of another player's) as the view tells its owner.
//! - **The frame's town** is the creature's by the rules; the original's neutral frame for the
//!   four elementals in a game of RoE's version (`map_kind` 0, `recruit_card_create` 0x54FBD7) is
//!   an RoE campaign's alone, as the split dialog's.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    Answer as WireAnswer, Decision, GameCommand, GameObservation, GameReject, Hire, HireAnswer,
    HireCreature, HireReject, HireSeen,
};
use h3_render::Bugs;
use h3_ui::edit::{Caret, ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Key, MessageBox, MessageLayout, Outcome, Style};
use h3_ui::recruit::{self as ui, Card, Hints, Labels, Recruit, RecruitLayout};
use h3_ui::stats::{Memory, Modal, StatsLayout};
use h3_ui::text::Args;

use crate::creature::{self, Sources};

/// The catalogue's keys the dialog shows (`clients/text/keys.toml`): its title (the executable's
/// "%s %s" with GENRLTXT 17 and the plural), its labels (GENRLTXT 347, 466, 17, 467), the
/// buttons' hints (`Help.txt` 553 to 555) and the no-room boxes (GENRLTXT 426, 18).
pub const KEYS: [&str; 10] = [
    TITLE,
    RECRUIT,
    COST,
    AVAILABLE,
    TOTAL,
    HINT_MAX,
    HINT_RECRUIT,
    HINT_CANCEL,
    NO_ROOM,
    NO_ROOM_GARRISON,
];

/// The title's key (`recruit`, `creature`).
const TITLE: &str = "map.recruit.title";
/// "Recruit" (GENRLTXT 17): the title's first word and the amount's label.
const RECRUIT: &str = "map.recruit.recruit";
/// "Cost Per Troop" (GENRLTXT 347).
const COST: &str = "map.recruit.cost";
/// "Available" (GENRLTXT 466).
const AVAILABLE: &str = "map.recruit.available";
/// "Total Cost" (GENRLTXT 467).
const TOTAL: &str = "map.recruit.total";
/// The buttons' hints.
const HINT_MAX: &str = "map.recruit.hint.max";
const HINT_RECRUIT: &str = "map.recruit.hint.recruit";
const HINT_CANCEL: &str = "map.recruit.hint.cancel";
/// The army has no room (GENRLTXT 426, `creature`: the singular for one, the plural else).
const NO_ROOM: &str = "map.recruit.no-room";
/// The garrison has no room (GENRLTXT 18): a town's dwelling's (+0x9C).
const NO_ROOM_GARRISON: &str = "map.recruit.no-room-garrison";

/// The engine's open hire in `view`, none without one.
#[must_use]
pub fn hire(view: &GameObservation) -> Option<&Hire> {
    match &view.decision {
        Some(Decision::Hire { hire }) => Some(hire),
        _ => None,
    }
}

/// Whether `hire`'s source is another player's in `view` (the original's +0x4C: Recruit, Max and
/// the bar disabled): a map object's owner, a town's.
fn read_only(view: &GameObservation, hire: &Hire) -> bool {
    let owner = match hire.source {
        HireSeen::Object {
            object_type,
            anchor,
        } => view
            .adventure
            .objects
            .iter()
            .find(|o| o.object_type == object_type && o.anchor == anchor)
            .and_then(|o| o.owner),
        HireSeen::Town { town, .. } | HireSeen::Portal { town } => view
            .towns
            .iter()
            .find(|t| t.town == town)
            .and_then(|t| t.owner),
    };
    owner.is_some_and(|o| o != view.viewer)
}

/// The original number of creature `creature` (a content handle) by the battle's asset tables.
fn original(sources: &Sources<'_>, creature: u16) -> Option<u16> {
    let key = sources.manifest.keys.creatures.get(usize::from(creature))?;
    Some(sources.tables.creatures.get(key)?.original)
}

/// The card of `sold` (its creature's DEF and original number by the battle's asset tables, its
/// town by the rules, its plural by the catalogue), none when the tables or the rules lack it.
fn card(sources: &Sources<'_>, sold: &HireCreature) -> Option<Card> {
    let key = sources
        .manifest
        .keys
        .creatures
        .get(usize::from(sold.creature))?;
    let entry = sources.tables.creatures.get(key)?;
    let info = sources
        .rules
        .core()
        .creature(Handle::from_raw(sold.creature))?;
    let name = creature::plural(sources.catalogue, entry.original);
    let word = sources.catalogue.text(RECRUIT, &Args::new());
    let mut cost = [0_u32; 7];
    for amount in &sold.cost {
        if let Some(slot) = cost.get_mut(usize::from(amount.resource)) {
            *slot = amount.amount;
        }
    }
    Some(Card {
        title: sources.catalogue.text(
            TITLE,
            &Args::new().text("recruit", &word).text("creature", &name),
        ),
        def: entry.def.clone(),
        town: info.faction.and_then(|f| u8::try_from(f.index()).ok()),
        count: sold.count,
        cost,
    })
}

/// What the recruit dialog shows of `hire` in `view`: a card per creature it sells (in its
/// order), the viewer's treasury, read-only for another player's source; none when the tables or
/// the rules lack a creature.
#[must_use]
pub fn of(sources: &Sources<'_>, view: &GameObservation, hire: &Hire) -> Option<Recruit> {
    let cards = hire
        .creatures
        .iter()
        .map(|sold| card(sources, sold))
        .collect::<Option<Vec<Card>>>()?;
    let mut resources = [0_u32; 7];
    for (slot, &have) in resources.iter_mut().zip(&view.treasury) {
        *slot = have;
    }
    Some(Recruit {
        cards,
        resources,
        read_only: read_only(view, hire),
    })
}

/// The labels' and the hints' texts from the catalogue.
fn texts(sources: &Sources<'_>) -> (Labels, Hints) {
    let text = |key: &str| sources.catalogue.text(key, &Args::new());
    (
        Labels {
            cost: text(COST),
            available: text(AVAILABLE),
            amount: text(RECRUIT),
            total: text(TOTAL),
        },
        Hints {
            max: text(HINT_MAX),
            recruit: text(HINT_RECRUIT),
            cancel: text(HINT_CANCEL),
        },
    )
}

/// Whether the session's `refusal` of a purchase (the wire's `GameReject`, as its text reads) is
/// the engine's no-room one (`HireReject::NoRoom`: ADV-ARM-007, the original's `army_can_take`).
#[must_use]
pub fn no_room(refusal: &str) -> bool {
    let reject = GameReject::Hire {
        error: HireReject::NoRoom {},
    };
    refusal == format!("{reject:?}")
}

/// What the host opens over the dialog, laid out and given back with [`Open::give`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// Card `card`'s creature type's dialog at [`creature::TYPE_AT`] (`creature::open_type`): run
    /// modally (the selected card's left press), or `held` while the right button is.
    Creature {
        /// The card.
        card: usize,
        /// Held (the right press's).
        held: bool,
    },
    /// The no-room box of the purchase the engine refused ([`no_room_box`]).
    NoRoom,
}

/// What shows over the dialog while it runs (an [`Opening`] laid out by the host): every input
/// is its until it closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    /// A card's creature type's dialog run modally (its OK).
    Creature(Modal),
    /// A card's creature type's dialog held by the right button.
    Held(Modal),
    /// The no-room box (its OK).
    Box(message::Open),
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
    /// Lay this description (its text and picture) out as a popup and give it back
    /// ([`Open::describe`]): a right press over the creature's dialog run modally.
    Described(String, Option<message::Picture>),
    /// The engine's answer the host sends (a purchase, the close), then gives the dialog the
    /// engine's view and the refusal ([`Open::after`]).
    Command(GameCommand),
}

/// What the engine's view after a command left of the dialog ([`Open::after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Still open, shown again (a source of several creatures after a purchase, a refusal).
    Shown,
    /// The no-room box to open over it ([`Opening::NoRoom`]).
    NoRoom,
    /// Closed (the engine's decision closed: the close, a source of one creature's purchase).
    Closed,
}

/// The recruit dialog open on the map: the dialog, the hire it answers, what shows over it, the
/// amount of the purchase last asked (the no-room box's) and the creature dialogs' memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The dialog, its host's to drive (`h3_ui::recruit::Open`).
    pub dialog: ui::Open,
    /// The hire it shows.
    pub hire: Hire,
    child: Option<Child>,
    asked: u32,
    memory: Memory,
}

/// The dialog [`of`] shows of the engine's open hire in `view`, laid out with `layout` at its own
/// place ([`ui::PLACE`]) in the colours of `player` (the viewing player's), the creature dialogs
/// it opens remembering in `memory` (their profile). None without an open hire, or as [`of`].
#[must_use]
pub fn open(
    sources: &Sources<'_>,
    view: &GameObservation,
    (layout, player): (&RecruitLayout, u8),
    memory: Memory,
) -> Option<Open> {
    let hire = hire(view)?;
    let recruit = of(sources, view, hire)?;
    Some(open_of(sources, (hire, recruit), (layout, player), memory))
}

/// The dialog of a town's `hire` on another player's turn (E24 M8 T5b2c3b, design-m8 §8.25:
/// `recruit_dialog_show` 0x54FEA0 and `recruit_dialog_select` 0x5503A0 disable Recruit, Max and
/// the bar in a network game for a current player not human at this machine), no decision of
/// the engine's open: read-only as another player's source ([`of`]), laid out as [`open`]. The
/// hire is the host's, from the town's view (`crate::town::played::hire`).
#[must_use]
pub fn open_waiting(
    sources: &Sources<'_>,
    (view, hire): (&GameObservation, &Hire),
    (layout, player): (&RecruitLayout, u8),
    memory: Memory,
) -> Option<Open> {
    let recruit = Recruit {
        read_only: true,
        ..of(sources, view, hire)?
    };
    Some(open_of(sources, (hire, recruit), (layout, player), memory))
}

/// The dialog of `hire` showing `recruit`, laid out as [`open`] says.
fn open_of(
    sources: &Sources<'_>,
    (hire, recruit): (&Hire, Recruit),
    (layout, player): (&RecruitLayout, u8),
    memory: Memory,
) -> Open {
    let (labels, hints) = texts(sources);
    let window = ui::layout(layout, &recruit, &labels, (ui::PLACE, player));
    Open {
        dialog: ui::Open::new(
            window,
            &recruit,
            (layout.bar.clone(), memory.bugs()),
            (hints, &layout.font_palette),
        ),
        hire: hire.clone(),
        child: None,
        asked: 0,
        memory,
    }
}

/// The no-room box of `open`'s last purchase asked (GENRLTXT 426 by its creature's singular for an
/// amount of one, its plural else, a quoted line; a town's dwelling's GENRLTXT 18) laid out as a
/// box of style 1 (`message_box` 0x4F6570, an OK) with the message box's `layout` and fonts
/// (`medium`, `small`), framed in the colours of `player`, in the profile `bugs`. None when the
/// tables lack the creature.
#[must_use]
pub fn no_room_box(
    open: &Open,
    sources: &Sources<'_>,
    (layout, fonts): (&MessageLayout, (&Font, &Font)),
    (player, bugs): (u8, Bugs),
) -> Option<MessageBox> {
    let text = if matches!(open.hire.source, HireSeen::Town { .. }) {
        sources.catalogue.text(NO_ROOM_GARRISON, &Args::new())
    } else {
        let sold = open.hire.creatures.get(open.dialog.selected())?;
        let number = original(sources, sold.creature)?;
        let name = if open.asked == 1 {
            sources
                .catalogue
                .text(&format!("creature.{number}"), &Args::new().count(1))
        } else {
            creature::plural(sources.catalogue, number)
        };
        sources
            .catalogue
            .text(NO_ROOM, &Args::new().text("creature", &name))
    };
    Some(message::layout(
        layout,
        fonts,
        &text,
        Style::Ok,
        None,
        (player, bugs),
    ))
}

/// What a child of `opening` needs: the game's sources, the creature dialog's layout and its
/// descriptions' pictures' sizes, the message box's layout and fonts, the viewing player.
#[derive(Debug, Clone, Copy)]
pub struct Kit<'a> {
    /// The game's sources.
    pub sources: &'a Sources<'a>,
    /// The creature dialog's layout.
    pub stats: &'a StatsLayout,
    /// The pictures' sizes of morale's and luck's descriptions (the layout's `morale_described`
    /// and `luck_described`).
    pub sizes: [[i32; 2]; 2],
    /// The message box's layout.
    pub message: &'a MessageLayout,
    /// The message box's fonts (`medium`, `small`).
    pub fonts: (&'a Font, &'a Font),
    /// The viewing player (the colours).
    pub player: u8,
}

/// The child of `opening` over `open` laid out with `kit`: a card's creature type's dialog at
/// [`creature::TYPE_AT`] (modal or held), the no-room box; none when it does not lay out (the
/// rules or the tables lack the creature).
#[must_use]
pub fn child(open: &mut Open, kit: &Kit<'_>, opening: Opening) -> Option<Child> {
    match opening {
        Opening::Creature { card, held } => {
            let sold = open.hire.creatures.get(card)?;
            let modal = creature::open_type(
                kit.sources,
                (sold.creature, !held),
                (kit.stats, creature::TYPE_AT, kit.player, kit.sizes),
                &mut open.memory,
            )?;
            Some(if held {
                Child::Held(modal)
            } else {
                Child::Creature(modal)
            })
        }
        Opening::NoRoom => no_room_box(
            open,
            kit.sources,
            (kit.message, kit.fonts),
            (kit.player, open.memory.bugs()),
        )
        .map(|b| Child::Box(message::Open::new(b))),
    }
}

impl Open {
    /// What shows over the dialog, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows over the dialog, to change what it draws.
    pub const fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the dialog
    /// until it closes (none: nothing shows).
    pub fn give(&mut self, child: Option<Child>) -> Answer {
        self.child = child;
        Answer::Changed
    }

    /// The engine's view `view` after the host sent the [`Answer::Command`] and the session's
    /// `refused` text (none: taken): the no-room refusal asks its box (the dialog as it was), a
    /// purchase taken with the hire still open shows the dialog again from the view (its counts,
    /// its treasury, the amount 0), another refusal leaves it as it was; the hire closed closes it.
    pub fn after(
        &mut self,
        sources: &Sources<'_>,
        view: &GameObservation,
        refused: Option<&str>,
    ) -> After {
        if refused.is_some_and(no_room) {
            return After::NoRoom;
        }
        let Some(hire) = hire(view) else {
            return After::Closed;
        };
        if refused.is_none()
            && let Some(recruit) = of(sources, view, hire)
        {
            self.dialog.again(&recruit);
            self.hire = hire.clone();
        }
        After::Shown
    }

    /// The dialog's `answer` as its host's: Recruit the purchase of the amount (above 0: Recruit
    /// is disabled without one, its key too), Cancel the close, a card's creature dialog asked.
    fn answer(&mut self, answer: ui::Answer) -> Answer {
        let close = || GameCommand::Answer {
            answer: WireAnswer::Hire {
                answer: HireAnswer::Close {},
            },
        };
        match answer {
            ui::Answer::Nothing => Answer::Nothing,
            ui::Answer::Changed => Answer::Changed,
            ui::Answer::Recruit { card, amount } => {
                self.asked = amount;
                self.hire
                    .creatures
                    .get(card)
                    .map_or(Answer::Nothing, |sold| {
                        Answer::Command(GameCommand::Answer {
                            answer: WireAnswer::Hire {
                                answer: HireAnswer::Buy {
                                    creature: sold.creature,
                                    amount,
                                },
                            },
                        })
                    })
            }
            ui::Answer::Cancel => Answer::Command(close()),
            ui::Answer::Creature { card, held } => Answer::Open(Opening::Creature { card, held }),
        }
    }

    /// What shows over the dialog closed by `outcome` (its OK's).
    fn child_outcome(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(_) => {
                self.child = None;
                Answer::Changed
            }
        }
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// `h3_ui::press`): the dialog's Max, Recruit and Cancel (none for a disabled one: Recruit at
    /// the amount 0), then what shows over it (the creature dialog's OK, the no-room box's OK),
    /// taken. Its host takes them after each input: a window over it goes at its button's
    /// release.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.dialog.sounds();
        match &mut self.child {
            Some(Child::Creature(modal)) => sounds.extend(modal.sounds()),
            Some(Child::Box(open)) => sounds.extend(open.sounds()),
            Some(Child::Held(_)) | None => {}
        }
        sounds
    }

    /// The mouse moved to `point`: over what shows over the dialog, its own (the creature
    /// dialog's button and status line, the box's button); else the dialog's button or bar held
    /// follows it, and its status line the item under it. Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2]) -> bool {
        match &mut self.child {
            Some(Child::Creature(modal)) => {
                let button = modal.moved(point) != Outcome::Nothing;
                modal.hover(&mut self.memory, point) || button
            }
            Some(Child::Held(_)) => false,
            Some(Child::Box(open)) => open.moved(point) != Outcome::Nothing,
            None => {
                let hovered = self.dialog.hover(point);
                let answer = self.dialog.moved(point);
                hovered || answer != ui::Answer::Nothing
            }
        }
    }

    /// The left button pressed at `point`: what shows over the dialog takes it; else the dialog's
    /// (a card's creature dialog asked).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        match &mut self.child {
            Some(Child::Creature(modal)) => {
                let outcome = modal.press(point);
                self.child_outcome(outcome)
            }
            Some(Child::Held(_)) => self.right_release(),
            Some(Child::Box(open)) => {
                let outcome = open.press(point);
                self.child_outcome(outcome)
            }
            None => {
                let answer = self.dialog.press(point);
                self.answer(answer)
            }
        }
    }

    /// The left button released: what shows over the dialog takes it; else the dialog's (its
    /// button held clicks: Recruit's purchase, Cancel's close).
    pub fn release(&mut self) -> Answer {
        match &mut self.child {
            Some(Child::Creature(modal)) => {
                let outcome = modal.release();
                self.child_outcome(outcome)
            }
            Some(Child::Held(_)) => self.right_release(),
            Some(Child::Box(open)) => {
                let outcome = open.release();
                self.child_outcome(outcome)
            }
            None => {
                let answer = self.dialog.release();
                self.answer(answer)
            }
        }
    }

    /// The right button pressed at `point`: on a card its creature dialog held; over the creature
    /// dialog run modally the description of the item there (E24 M6 T9, design §6.49); nothing
    /// under another window.
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        match &self.child {
            None => {
                let answer = self.dialog.right_press(point);
                self.answer(answer)
            }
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

    /// The right button released: the creature dialog it held closes, or the description over the
    /// one that runs; so does a left press or release under it, the click dropped
    /// (`popup_run_held` 0x602A40, design §6.52). A button the mouse holds clicks as at the left's
    /// release (design §6.63).
    pub fn right_release(&mut self) -> Answer {
        match &mut self.child {
            None if self.dialog.window.holds_mouse() => self.release(),
            Some(Child::Box(open)) if open.holds_mouse() => self.release(),
            Some(Child::Held(_)) => {
                self.child = None;
                Answer::Changed
            }
            Some(Child::Creature(modal)) => {
                let outcome = modal.right_release();
                self.child_outcome(outcome)
            }
            _ => Answer::Nothing,
        }
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter
    /// and Escape the OK's of what shows over the dialog (the creature dialog's OK takes both);
    /// else the dialog's (its edit's, Max's M, Recruit's Enter, Cancel's Escape).
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        let key = match scan.code {
            RETURN => Some(Key::Ok),
            ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        match &mut self.child {
            Some(Child::Creature(modal)) => match key {
                Some(_) => {
                    let outcome = modal.key(by);
                    self.child_outcome(outcome)
                }
                None => Answer::Nothing,
            },
            Some(Child::Box(open)) => match key {
                Some(key) => {
                    let outcome = open.key(key, by);
                    self.child_outcome(outcome)
                }
                None => Answer::Nothing,
            },
            Some(Child::Held(_)) => Answer::Nothing,
            None => {
                let answer = self.dialog.key(scan, by);
                self.answer(answer)
            }
        }
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        match &mut self.child {
            Some(Child::Creature(modal)) => {
                let outcome = modal.key_up(by);
                self.child_outcome(outcome)
            }
            Some(Child::Box(open)) => {
                let outcome = open.key_up(by);
                self.child_outcome(outcome)
            }
            // The key's button let go without its click (CLT-Q39 (b)).
            Some(Child::Held(_)) => {
                let answer = self.dialog.let_go(by);
                self.answer(answer)
            }
            None => {
                let answer = self.dialog.key_up(by);
                self.answer(answer)
            }
        }
    }

    /// A character typed into the dialog's edit (nothing while something shows over it).
    pub fn typed(&mut self, c: char) -> Answer {
        if self.child.is_some() {
            return Answer::Nothing;
        }
        let answer = self.dialog.typed(c);
        self.answer(answer)
    }

    /// One of the edit's own keys (nothing while something shows over the dialog).
    pub fn caret_key(&mut self, caret: Caret) -> Answer {
        if self.child.is_some() {
            return Answer::Nothing;
        }
        let answer = self.dialog.caret_key(caret);
        self.answer(answer)
    }

    /// The draw list: the dialog's (in `players`' colours), then what shows over it.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<h3_ui::ui::Draw> {
        let mut draws = self.dialog.draws(players);
        match &self.child {
            Some(Child::Creature(modal) | Child::Held(modal)) => {
                for message in modal.boxes() {
                    draws.extend(message.dialog.draws(&message.shown, players));
                }
            }
            Some(Child::Box(open)) => {
                let message = &open.message;
                draws.extend(message.dialog.draws(&message.shown, players));
            }
            None => {}
        }
        draws
    }

    /// The boxes shown, the dialog's first, then what shows over it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.dialog.window.message.dialog.place;
        let [w, h] = ui::SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        let over: Vec<&MessageBox> = match &self.child {
            Some(Child::Creature(modal) | Child::Held(modal)) => modal.boxes().collect(),
            Some(Child::Box(open)) => alloc::vec![&open.message],
            None => Vec::new(),
        };
        for message in over {
            let [x, y] = message.dialog.place;
            let [w, h] = message.dialog.shadow.unwrap_or_default();
            boxes.push([x, y, w, h]);
        }
        boxes
    }
}

/// The status line's text of what shows: the creature dialog's over the dialog, else the
/// dialog's own.
#[must_use]
pub fn status(open: &Open) -> String {
    let message = match &open.child {
        Some(Child::Creature(modal) | Child::Held(modal)) => &modal.open.message,
        _ => &open.dialog.window.message,
    };
    message
        .shown
        .texts
        .get(&ui::STATUS)
        .cloned()
        .unwrap_or_default()
}
