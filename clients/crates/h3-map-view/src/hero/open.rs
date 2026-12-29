//! The hero screen's inputs (E24 M6 T3b2a to T3c1; design §6.7 to §6.10): the screen on the map
//! with its buttons' input, the army's selection and the split mode (`hero_screen_selected_slot`
//! 0x697738, `hero_screen_split_mode` 0x698A44), and what shows over it.
//!
//! The original's rules (`hero_screen_proc` 0x4DD2D0, T3c1 read its left press and its buttons'
//! clicks but the artifacts'):
//! - **A mouse move** over another item than at the last ([`Open::moved`]): the status line its
//!   text ([`super::hint_selected`] with the selection).
//! - **A press** (0x200/12, 0x200/14): every one makes the next move write the line again. The
//!   right button's box held while it is ([`super::pressed`]: a question modal). The left
//!   button's: a button there goes down (its click at the release); an army slot (0x4DD962):
//!   nothing selected, a stack selected (its frame, Split enabled, the hover again); the selected
//!   one again its creature dialog, modal, its Dismiss offered for more than one stack, the split
//!   mode off; another slot in the split mode or with Shift held, empty or of the same creature,
//!   the split dialog of both slots (neither flag), the split mode off; else a merge, move or
//!   swap (the engine's `Move`, which does each; the split mode **kept**, as the original keeps
//!   it). Every one of these ends with nothing selected, the frames drawn again, Split disabled
//!   and the hover again. A kingdom row with nothing selected (0x4DE358): that hero's screen. Any
//!   other item its OK box ([`super::pressed`]).
//! - **A click** (0x200/13, the left button released over a button; after it, by the mouse, the
//!   hover again over what is under it, *provisional*): Loose and Tight the
//!   formation, Tactics the flag toggled (the engine's commands; the refresh after them keeps the
//!   selection and disables Split, as `hero_screen_refresh` does), Split the split mode on (the
//!   frames drawn), Dismiss its question (GENRLTXT 23, a yes/no box centred) whose yes closes the
//!   screen with the dismissal (`hero_screen_show` 0x4E19B0: `hero_leave_game` after the close),
//!   Exit the close. The hotkeys: L, T, B, D, Q, Enter and Escape (Exit's).
//! - **The frames** (`hero_screen_army` 0x4D97F0): an empty slot's shown in the split mode alone;
//!   the selected slot's shown out of it alone; in it every slot's of the selected creature but
//!   the selected one's.
//!
//! - **An artifact held on the cursor** (T3c2a, design §6.12; `held_artifact` 0x698A88): a worn
//!   artifact's left press but the Spell Book's and the Catapult's, or a backpack place's, picks
//!   it up ([`Held`]: the screen then the hero's without it, the host's copy); the positions that
//!   take it lit (frame 144 over the layer under them); the hover writes nothing; a worn
//!   position's left press drops it where it goes (the position's artifact held after it: a
//!   swap), a backpack place's inserts it there or shows the backpack's refusal; the arrows rotate
//!   the backpack (the engine's move of one artifact). Every other press but the army's, the
//!   kingdom's right one and the buttons' takes nothing while it is held; the host gives it back
//!   at the close (`hero_screen_destroy` 0x4E1550: `hero_give_artifact`).
//!
//! - **SoD's combinations** (T3c2b1, design §6.13): a worn artifact's right press asks its
//!   question ([`super::pressed`]), whose yes is the engine's `Assemble` or `Disassemble` at the
//!   position; a drop on a worn position that completes a combination asks its assembly once per
//!   player and combination (`combination_prompt_after_equip` 0x4DC100: centred, over the screen
//!   as before the drop), the drop's move sent at the answer and the assembly after it at a yes;
//!   a combination dropped is remembered without a question. The memory (the player record's
//!   bits +0xE8) is the host's, per session ([`Open::with_combinations`]).
//!
//! - **The Spell Book** (E24 M6 T5c1, design §6.21; [`Open::with_spell_book`]): its left press
//!   opens the spell book over the screen (`spell_book_dialog` with the kind 2: the bookmark last
//!   taken, `crate::book`), modal, its answer ignored; the book's boxes over it. The book's memory
//!   (0x684B40) is the host's, per session ([`Open::book_memory`]); in play since T5c2 (design
//!   §6.22) shared with the cast button's book.
//!
//! **The Quest Log** (E24 L9): the quest log of the hero's owner over the screen
//! ([`Opening::Quests`], `h3_ui::quest_log`), every input its own until its OK.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    ArmyCommand, ArtifactAt, ArtifactPlace, Formation, GameCommand, GameObservation, Manage,
};
use h3_render::Bugs;
use h3_ui::book::{Memory as BookMemory, Opener};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Key, MessageBox, Outcome, Style};
use h3_ui::quest_log;
use h3_ui::split::Answer as SplitAnswer;
use h3_ui::stats::{Memory, StatsLayout};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Draw, Item};

use super::{
    Ask, BACKPACK, BOOK_AT, BOX_DISMISS, BOX_FULL, BOX_LARGE, CATAPULT_AT, DISMISS, Dropped, EXIT,
    FRAMES, LAST_FRAME, LEFT, LIST, LIST_FRAME, LOOSE, MANA, MANA_TEXT, PLACES, PORTRAIT,
    POSITIONS, Pressed, QUESTS, RIGHT, Refusal, SIZE, SLOTS, SPLIT, STATUS, Screen, TACTICS, TIGHT,
    Told, UNDER, WORN, assembly, hint_selected, pressed, quick_view,
};
use crate::book::{self, Book};
use crate::creature::{self, Asks, At, HERO_SCREEN, Sources};
use crate::engine::Creatures;
use crate::split::{self, Shared};
use crate::status::StatusArt;

/// The hotkeys' scan codes (set 1): L Loose, T Tight, B Tactics, D Dismiss, Q the Quest Log
/// (`hero_screen_create` 0x4DE710's buttons).
const KEY_L: u8 = 0x26;
const KEY_T: u8 = 0x14;
const KEY_B: u8 = 0x30;
const KEY_D: u8 = 0x20;
const KEY_Q: u8 = 0x10;

/// What the host opens over the screen (a press's or a click's), laid out and given back with
/// [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A box of this style: a left press's OK box, a right press's held one (`Style::Popup`), a
    /// question (`Style::OkCancel`, modal by either button).
    Told(Told, Style),
    /// The creature dialog of the stack at this slot at [`HERO_SCREEN`] (`creature_dialog`
    /// 0x4C6C50 from 0x4DDA3F): run modally with its Dismiss offered as `dismiss` says (the left
    /// press on the selected stack) and a specialist's Upgrade (`creature::specialty`; E24 M6,
    /// design-m6 §6.71), or `held` while the right button is (no buttons).
    Creature {
        /// The slot.
        slot: u8,
        /// Its Dismiss offered.
        dismiss: bool,
        /// Held (the right press's).
        held: bool,
    },
    /// The split dialog of the selected stack and the target (`split_dialog` 0x449E90 from
    /// 0x4DDB72, neither flag).
    Split(Shared),
    /// The listed hero at this place in its quick view, held at [`super::QUICK_AT`].
    Quick(usize),
    /// The spell book of the screen's hero (its Spell Book's left press, E24 M6 T5c1): the host
    /// asks the engine for its book's facts and opens it over the screen ([`Open::open_book`]).
    Book,
    /// The quest log of the hero's owner (Quest Log's click, 0x4DD5BB: `quest_log_open` 0x52E430 with
    /// the hero's +0x22; E24 L9): the viewer's, or an ally's garrison hero's owner's as its town's
    /// answer tells it (MCL-Q331 (b), `town::played::lay_in`).
    Quests,
}

/// What shows over the screen (an [`Opening`] laid out by the host): every input is its until it
/// closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    /// An OK box or a question, modal.
    Told(message::Open),
    /// A box, the creature dialog or a quick view held by the right button: drawn until its
    /// release.
    Held(MessageBox),
    /// The creature dialog run modally (with its Dismiss's question).
    Creature(Box<creature::Open>),
    /// The split dialog.
    Split(Box<split::Open>),
    /// The quest log.
    Quests(Box<quest_log::Open>),
}

/// What an input did to the screen, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The screen changed: draw it again.
    Changed,
    /// Open this over the screen: the host lays it out and gives it back ([`Open::give`]).
    Open(Opening),
    /// The creature dialog's description under a right press (its text and picture; E24 M6 T6h,
    /// design §6.49): the host lays it out as a popup (style 4) and gives it back
    /// ([`Open::describe`]).
    Described(String, Option<message::Picture>),
    /// The engine's command the host sends (a move, a split or a stack's dismissal; the
    /// formation; the tactics flag; an artifact's move, a combination's assembly or
    /// disassembly), then gives the screen the engine's view again ([`Open::refresh`]) whether
    /// the engine took it or not.
    Command(GameCommand),
    /// The engine's commands the host sends in order (a drop's move and the assembly its
    /// question's yes asked, T3c2b1), then gives the screen the engine's view once.
    Commands(Vec<GameCommand>),
    /// The artifact held on the cursor changed without a command (one picked up, or put back
    /// where it was): the host lays out the screen again, without the one held now
    /// ([`Open::held`]), and gives it ([`Open::refresh`]).
    Refresh,
    /// The listed hero at this place: the host shows its screen ([`Open::show`]).
    Hero(usize),
    /// Dismiss's yes: the host closes the screen, then sends the hero's dismissal
    /// (`hero_screen_show` 0x4E19B0).
    Dismiss,
    /// Exit: the host closes the screen.
    Exit,
}

/// The engine's commands of the artifacts' `moves`, in order.
pub(crate) fn moves(moves: [Option<(ArtifactAt, ArtifactAt)>; 2]) -> Vec<GameCommand> {
    let moves = moves.into_iter().flatten();
    moves
        .map(|(from, to)| GameCommand::Manage {
            manage: Manage::Artifact { from, to },
        })
        .collect()
}

/// What a question's answer does (the hero screen's and, since E24 M6 T4b2b, the meeting's: each
/// command names its hero).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// Nothing.
    Nothing,
    /// The hero's dismissal at its yes.
    Dismiss,
    /// At its yes the engine's assembly of the part at this hero's (engine's) position (a right
    /// press's question, 0x4DDDED, 0x5AF684: `hero_build_combination`).
    Assemble(u16, u16),
    /// At its yes the engine's disassembly of the combination at this hero's position (a right
    /// press's question, 0x4DDCDF, 0x5AF64F).
    Disassemble(u16, u16),
    /// A drop's question (0x4DC100): the drop's move from the held artifact's place to the
    /// position (none: back where it was off) sent at either answer, the assembly of the part at
    /// that hero's position after it at its yes.
    Dropped {
        /// The move of the position's artifact out of the way before it (E24 M6 T9: the
        /// meeting's, [`Screen::lifts`]).
        lifted: Option<(ArtifactAt, ArtifactAt)>,
        /// The drop's move.
        moved: Option<(ArtifactAt, ArtifactAt)>,
        /// The hero dropped on.
        hero: u16,
        /// The position.
        at: u16,
    },
    /// A drop's question where what lay there stays in hand (E24 M6 T9, HER-ART-009: the
    /// meeting's, `meeting::Open::steps`): at its yes the assembly is a step of the held artifact's,
    /// taken from `from`, after the drop.
    InHand {
        /// Where the first of them was taken from.
        from: ArtifactAt,
        /// The hero dropped on.
        hero: u16,
        /// The position.
        at: u16,
    },
}

impl Asked {
    /// The engine's commands the question's answer (`yes` or no) sends: a combination's assembly
    /// or disassembly at its yes; a drop's move at either, the assembly after it at its yes
    /// (empty: the drop put the artifact back); none for any other answer (a dismissal's yes is
    /// the screen's own).
    pub(crate) fn commands(self, yes: bool) -> Option<Vec<GameCommand>> {
        let manage = |manage| GameCommand::Manage { manage };
        match self {
            Self::Assemble(hero, at) if yes => Some(vec![manage(Manage::Assemble { hero, at })]),
            Self::Disassemble(hero, at) if yes => {
                Some(vec![manage(Manage::Disassemble { hero, at })])
            }
            Self::Dropped { hero, at, .. } => {
                let mut commands = self.pending();
                if yes {
                    commands.push(manage(Manage::Assemble { hero, at }));
                }
                Some(commands)
            }
            _ => None,
        }
    }

    /// The drop's moves the question waits for, none for any other question.
    pub(crate) fn pending(self) -> Vec<GameCommand> {
        match self {
            Self::Dropped { lifted, moved, .. } => moves([lifted, moved]),
            _ => Vec::new(),
        }
    }
}

/// The artifact held on the mouse's cursor (`held_artifact` 0x698A88; T3c2a, design §6.12): off the
/// hero in the original (`hero_remove_artifact` 0x4E2BD0), at its place in the engine, whose moves
/// stay whole (HER-ART-005): the screen shows the hero without it (the host's copy, the engine's
/// `GameState::artifact_off`) and each drop is one move from that place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    /// Its number (the cursor's `artifact.def` frame).
    pub artifact: u32,
    /// A Spell Scroll's spell.
    pub spell: Option<u16>,
    /// Where the engine keeps it.
    pub place: ArtifactPlace,
    /// The worn position (the original's order) it is off, none for the backpack: a drop there
    /// puts it back, which the engine never saw leave.
    pub at: Option<usize>,
}

impl Held {
    /// The artifact at worn position `p` (the original's order) of `screen` picked up (a left
    /// press, 0x4DDEE7, the meeting's 0x5AF795): none for an empty or a locked position.
    #[must_use]
    pub fn worn(screen: &Screen, p: usize) -> Option<Self> {
        let artifact = screen.artifacts.get(p).copied().flatten()?;
        Some(Self {
            artifact,
            spell: screen.scrolls.get(p).copied().flatten(),
            place: ArtifactPlace::Worn {
                position: screen.positions.get(p).copied().unwrap_or(u16::MAX),
            },
            at: Some(p),
        })
    }

    /// The artifact at backpack place `k` of `screen` picked up (0x4DE06B, the meeting's
    /// 0x5AFA9D): none for an empty place.
    #[must_use]
    pub fn carried(screen: &Screen, k: usize) -> Option<Self> {
        let &artifact = screen.backpack.get(k)?;
        Some(Self {
            artifact,
            spell: screen.backpack_scrolls.get(k).copied().flatten(),
            place: ArtifactPlace::Backpack {
                index: u16::try_from(k).unwrap_or(u16::MAX),
            },
            at: None,
        })
    }

    /// The artifact at worn position `p` of `screen` held after this one was dropped there (the
    /// swap through the cursor, 0x4DDFDE, the meeting's 0x5AF94B): in the engine at this one's
    /// place, where the move sends it back; none for an empty position.
    #[must_use]
    pub fn swapped(self, screen: &Screen, p: usize) -> Option<Self> {
        let artifact = screen.artifacts.get(p).copied().flatten()?;
        Some(Self {
            artifact,
            spell: screen.scrolls.get(p).copied().flatten(),
            ..self
        })
    }

    /// Its index in the backpack it is off, none when it is off a worn position.
    #[must_use]
    pub fn carried_at(&self) -> Option<usize> {
        match self.place {
            ArtifactPlace::Backpack { index } => Some(usize::from(index)),
            ArtifactPlace::Worn { .. } => None,
        }
    }
}

/// The backpack rotated by an arrow (the hero screen's 77 and 78, 0x4DD46E and 0x4DD4E2; the
/// meeting's 99 to 102, `hero_backpack_last_first` 0x4DBDB0 and `hero_backpack_first_last`
/// 0x4DBE10: the last filled entry first, or the first last) as the engine's move of one artifact
/// within it, for a backpack of `carried` shown (one held off it, `off` its index in the
/// engine's, not counted): the engine's source and target indices and the held one's index after
/// the move.
#[must_use]
pub(crate) fn rotation(
    carried: usize,
    off: Option<usize>,
    last_first: bool,
) -> (usize, usize, Option<usize>) {
    let (from, to) = if last_first {
        (carried - 1, 0)
    } else {
        (0, carried - 1)
    };
    // The shown backpack's index `c` in the engine's (the held one still there).
    let engine = |c: usize| c + usize::from(off.is_some_and(|h| c >= h));
    let source = engine(from);
    match off {
        Some(h) => {
            let left = h - usize::from(source < h);
            let target = if to <= left { to } else { to + 1 };
            (source, target, Some(left + usize::from(target <= left)))
        }
        None => (source, to, None),
    }
}

/// Whether an army slot holding `creature` shows the selection's frame (`hero_screen_army`
/// 0x4D97F0, the meeting's `swap_army_frames` 0x5AEDC0): an empty one in the split mode alone;
/// the selected one (`selected`) out of it alone; in it every other of the selected creature
/// (`chosen`).
#[must_use]
pub(crate) fn framed(
    creature: Option<u16>,
    selected: bool,
    chosen: Option<u16>,
    split: bool,
) -> bool {
    match creature {
        None => split,
        Some(_) if selected => !split,
        Some(c) => split && chosen == Some(c),
    }
}

/// What a press on a slot holding `target` does with the stack of `chosen` selected (the hero
/// screen's 0x4DD962, the meeting's `swap_army_click` 0x5AF40B): the selected slot again
/// (`same`) its view; in the split mode or with Shift (`split`) an empty slot or one of the same
/// creature the split dialog; else a move (a merge, a move or a swap).
#[must_use]
pub(crate) fn army_click(
    same: bool,
    target: Option<u16>,
    chosen: Option<u16>,
    split: bool,
) -> ArmyClick {
    if same {
        ArmyClick::View
    } else if split && (target.is_none() || target == chosen) {
        ArmyClick::Split
    } else {
        ArmyClick::Move
    }
}

/// What a press on an army slot does with a stack selected ([`army_click`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArmyClick {
    /// The selected stack's creature dialog.
    View,
    /// The split dialog of the selected stack and the slot.
    Split,
    /// The selected stack moved onto the slot.
    Move,
}

/// The combination a drop asks the assembly of (`combination_prompt_after_equip` 0x4DC100, design
/// §6.13) by what it does there (`dropped`, [`Screen::dropped`]'s), `remembered` the player's
/// memory: a combination dropped remembered, nothing asked; a part completing its combination
/// asked once, then remembered; none else.
pub(crate) fn asked_after(dropped: Option<Dropped>, remembered: &mut BTreeSet<u32>) -> Option<u32> {
    match dropped {
        Some(Dropped::Whole(whole)) => {
            remembered.insert(whole);
            None
        }
        Some(Dropped::Completes(whole)) if remembered.insert(whole) => Some(whole),
        _ => None,
    }
}

/// The backpack's `refusal` of artifact `artifact` as its box says it (`backpack_refusal_text`
/// 0x4E2ED0: GENRLTXT 153, else 154 with its name), centred.
#[must_use]
pub(crate) fn refused(refusal: Refusal, artifact: u32, texts: &Catalogue) -> Told {
    let text = match refusal {
        Refusal::Full => texts.text(BOX_FULL, &Args::new()),
        Refusal::Large => {
            let name = texts
                .known(&alloc::format!("artifact.{artifact}"), &Args::new())
                .unwrap_or_default();
            texts.text(BOX_LARGE, &Args::new().text("artifact", &name))
        }
    };
    Told::plain(text)
}

/// The screen on the map: its window and buttons' input, what it shows, the item under the mouse
/// at the last move (the window manager's +0x3C), the selected slot and the split mode, what
/// shows over it and the item a click's end hovers again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The laid-out screen ([`super::layout`]) and its buttons' input.
    pub window: message::Open,
    /// What it shows ([`super::of`]).
    pub screen: Screen,
    last: Option<Option<u16>>,
    selected: Option<u8>,
    split: bool,
    child: Option<Child>,
    asked: Asked,
    after: Option<Option<u16>>,
    point: [i32; 2],
    again: bool,
    memory: Memory,
    held: Option<Held>,
    artifacts: bool,
    moved: bool,
    combinations: BTreeSet<u32>,
    book: Option<Box<Book>>,
    book_memory: BookMemory,
    spell_book: bool,
}

impl Open {
    /// The screen `window` showing `screen`, no mouse move yet, nothing selected, the split mode
    /// off (`hero_screen_show` 0x4E183F); the creature dialogs it opens remembering in `memory`.
    #[must_use]
    pub fn new(window: MessageBox, screen: Screen, memory: Memory) -> Self {
        Self {
            window: message::Open::new(window),
            screen,
            last: None,
            selected: None,
            split: false,
            child: None,
            asked: Asked::Nothing,
            after: None,
            point: [-1, -1],
            again: false,
            memory,
            held: None,
            artifacts: false,
            moved: false,
            combinations: BTreeSet::new(),
            book: None,
            book_memory: BookMemory::default(),
            spell_book: false,
        }
    }

    /// The screen whose Spell Book's left press opens the spell book over it (E24 M6 T5c1: the
    /// viewer's; play's since T5c2), the book remembering its bookmark, tab and page in `memory`
    /// (the host's per session).
    #[must_use]
    pub const fn with_spell_book(mut self, memory: BookMemory) -> Self {
        self.spell_book = true;
        self.book_memory = memory;
        self
    }

    /// The spell book's memory after the inputs, for the host to keep.
    #[must_use]
    pub const fn book_memory(&self) -> BookMemory {
        self.book_memory
    }

    /// The spell book over the screen, if it shows.
    #[must_use]
    pub fn book(&self) -> Option<&Book> {
        self.book.as_deref()
    }

    /// The same, for its host's clock (E24 M6 T9: its turns' clips).
    pub fn book_mut(&mut self) -> Option<&mut Book> {
        self.book.as_deref_mut()
    }

    /// The clip of the spell book's turn stopped by a key down ([`Book::stop`]): whether one played.
    pub fn stop_turn(&mut self) -> bool {
        self.book_mut()
            .is_some_and(|book| book.stop() != book::Answer::Nothing)
    }

    /// The spell book of `facts` (the engine's, asked at an [`Opening::Book`]) opened over the
    /// screen by its Spell Book (the kind 2: [`Opener::HeroScreen`]) from `layout` in player
    /// `player`'s colours; none (no facts) opens nothing.
    pub fn open_book(
        &mut self,
        facts: Option<book::Facts>,
        (layout, texts): (&h3_ui::book::BookLayout, &Catalogue),
        player: u8,
    ) -> Answer {
        let Some(facts) = facts else {
            return Answer::Nothing;
        };
        let opened = Book::open(
            &mut self.book_memory,
            facts,
            (layout, texts),
            (Opener::HeroScreen, player),
        );
        self.book = Some(Box::new(opened));
        Answer::Changed
    }

    /// The book's `answer` as the screen's: its close (or a cast, which the hero screen's book
    /// never gives) takes it away, its box is the host's to lay out.
    fn book_answer(&mut self, answer: book::Answer) -> Answer {
        match answer {
            book::Answer::Nothing => Answer::Nothing,
            book::Answer::Changed => Answer::Changed,
            book::Answer::Closed | book::Answer::Cast(_) => {
                self.book = None;
                Answer::Changed
            }
            book::Answer::Open(told, style) => Answer::Open(Opening::Told(told, style)),
        }
    }

    /// The screen of a player whose questions after a drop were asked of these combinations, or
    /// who equipped them (T3c2b1, design §6.13: the original's player record bits +0xE8, the
    /// host's per session): their question is not asked again.
    #[must_use]
    pub fn with_combinations(mut self, combinations: BTreeSet<u32>) -> Self {
        self.combinations = combinations;
        self
    }

    /// The drop's moves a question waits for (T3c2b1: `combination_prompt_after_equip` asks after
    /// the original's equip, so its hero wears the artifact while the question shows): the
    /// engine's commands sent at the answer, none while no drop's question shows.
    #[must_use]
    pub fn pending(&self) -> Vec<GameCommand> {
        self.asked.pending()
    }

    /// The combinations the player was asked of after a drop or equipped, these included
    /// ([`Self::with_combinations`]): the host keeps them for the player's next screen.
    #[must_use]
    pub const fn combinations(&self) -> &BTreeSet<u32> {
        &self.combinations
    }

    /// The screen with the artifacts' moves (T3c2a: a worn or carried artifact picked up onto the
    /// cursor, dropped, the backpack's arrows): its host reads the engine for the hero without
    /// the held artifact ([`Answer::Refresh`]) and gives it back at the close. Without them (a
    /// session that reads no such hero) those presses and clicks take nothing but the Catapult's box.
    #[must_use]
    pub const fn with_artifact_moves(mut self) -> Self {
        self.artifacts = true;
        self
    }

    /// The artifact held on the cursor, if any (T3c2a): the screen the host lays out is the
    /// hero's without it.
    #[must_use]
    pub const fn held(&self) -> Option<&Held> {
        self.held.as_ref()
    }

    /// The cursor's `artifact.def` frame while an artifact is held (`mouse_set_cursor` with type
    /// 4, 0x4DDF41) and nothing shows over the screen (a box's modal loop draws the default
    /// cursor, observed: `held-full`), else none (the default cursor, 0x4DDFD4).
    #[must_use]
    pub fn cursor(&self) -> Option<u32> {
        self.held
            .filter(|_| self.child.is_none())
            .map(|held| held.artifact)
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

    /// The memory the creature dialogs it opens use.
    pub const fn memory(&mut self) -> &mut Memory {
        &mut self.memory
    }

    /// The selected slot and the split mode.
    #[must_use]
    pub const fn selection(&self) -> (Option<u8>, bool) {
        (self.selected, self.split)
    }

    /// The item a mouse move at `point` on the screen names (`dialog_item_message` 0x5FE4F0's
    /// type 4: the newest whose area holds it and whose state has the flag 2): the last in the
    /// executable's order whose area holds it, a hidden one (the refresh's flag 4: an empty worn
    /// position, an army slot's frame) and a disabled one (0x1000: Dismiss, Tactics, Split, the
    /// backpack's arrows) too. The kingdom's rows past its heroes lose the flag 2
    /// (`hero_screen_list_slot` 0x4E1600): the background under them shows the same nothing.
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

    /// The status line's text over item `id` with the selection (`hero_screen_hover` 0x4DB660).
    fn hover(&mut self, id: Option<u16>, texts: &Catalogue) {
        // An artifact held: the hover writes nothing (0x4DB666).
        if self.held.is_some() {
            return;
        }
        let selected = self.selected.map(|s| (s, self.split));
        let text = hint_selected(&self.screen, id, selected, texts);
        self.window.message.shown.texts.insert(STATUS, text);
    }

    /// The mouse moved to `point`: over what shows over the screen, its own; else a button the
    /// mouse holds follows it; else over another item than at the last move, the status line
    /// takes that item's text (items 114 and 115 drawn again). Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        self.point = point;
        if let Some(book) = &mut self.book {
            return book.moved(&mut self.book_memory, texts, point);
        }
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
        self.hover(now, texts);
        true
    }

    /// A button pressed at `point`, the right (`right`) or the left, Shift held or not: what
    /// shows over the screen takes the left; else the right one's box ([`pressed`]); else a
    /// button there goes down, an army slot's select, view, move or split, a kingdom row its
    /// hero's screen, any other item its OK box. As every 0x200 message (0x4DD3BC), it makes the
    /// next mouse move write the status line again, over the same item too.
    pub fn press(
        &mut self,
        point: [i32; 2],
        (right, shift): (bool, bool),
        texts: &Catalogue,
    ) -> Answer {
        self.last = None;
        self.point = point;
        if let Some(book) = &mut self.book {
            let answer = book.press(&mut self.book_memory, texts, (point, right));
            return self.book_answer(answer);
        }
        if let Some(child) = &mut self.child {
            if right {
                return described(child, point, Answer::Described, Answer::Nothing);
            }
            let done = child.press(point);
            return self.done(done, texts);
        }
        if self.window.holds_mouse() {
            return Answer::Nothing;
        }
        let Some(id) = self.item_at(point) else {
            return Answer::Nothing;
        };
        if right {
            // An artifact held: the army's, the kingdom's and the buttons' right presses alone
            // show their boxes (every other case tests it first, 0x4DD5EA to 0x4DE4FC).
            let shows = matches!(id, FRAMES..=LAST_FRAME | LIST..LIST_FRAME | LOOSE..=DISMISS);
            if self.held.is_some() && !shows {
                return Answer::Nothing;
            }
            // On another player's turn a worn combination asks nothing (MCL-Q103 (a), the user:
            // the original's asks, 0x4DDC13 testing no turn): its description alone.
            let asking;
            let screen = if self.screen.waiting {
                asking = Screen {
                    asks: [None; POSITIONS],
                    ..self.screen.clone()
                };
                &asking
            } else {
                &self.screen
            };
            return match pressed(screen, id, true, texts) {
                Some(Pressed::Told(told)) => {
                    let style = if told.asks {
                        Style::OkCancel
                    } else {
                        Style::Popup
                    };
                    self.asked = self.right_asked(id);
                    Answer::Open(Opening::Told(told, style))
                }
                Some(Pressed::Creature(slot)) => Answer::Open(Opening::Creature {
                    slot,
                    dismiss: false,
                    held: true,
                }),
                Some(Pressed::Quick(k)) => Answer::Open(Opening::Quick(k)),
                None => Answer::Nothing,
            };
        }
        if self.window.message.dialog.button_at(point).is_some() {
            return match self.window.press(point) {
                Outcome::Nothing => Answer::Nothing,
                _ => Answer::Changed,
            };
        }
        match id {
            WORN..UNDER => self.worn_press(usize::from(id - WORN), texts),
            BACKPACK..PORTRAIT => self.backpack_press(usize::from(id - BACKPACK), texts),
            FRAMES..=LAST_FRAME => self.army_press(id, shift, texts),
            LIST..LIST_FRAME => {
                let k = usize::from(id - LIST);
                // Nothing selected and no artifact held (0x4DE358, 0x4DE369).
                if self.selected.is_none() && self.held.is_none() && k < self.screen.heroes.len() {
                    Answer::Hero(k)
                } else {
                    Answer::Nothing
                }
            }
            _ if self.held.is_some() => Answer::Nothing,
            // The left button's boxes are OK boxes (a question is a right press's).
            _ => match pressed(&self.screen, id, false, texts) {
                Some(Pressed::Told(told)) => {
                    self.asked = Asked::Nothing;
                    Answer::Open(Opening::Told(told, Style::Ok))
                }
                _ => Answer::Nothing,
            },
        }
    }

    /// What the yes of a right press's question on item `id` does (0x4DDC13 to 0x4DDDF8): on a
    /// worn position with a question ([`Screen::asks`]) the engine's disassembly or assembly at
    /// its position; nothing for any other.
    fn right_asked(&self, id: u16) -> Asked {
        if self.screen.waiting {
            return Asked::Nothing;
        }
        let p = usize::from(id.wrapping_sub(WORN));
        let position = self.screen.positions.get(p).copied().unwrap_or(u16::MAX);
        let hero = self.screen.hero;
        match self.screen.asks.get(p).copied().flatten() {
            Some(Ask::Disassemble) => Asked::Disassemble(hero, position),
            Some(Ask::Assemble(_)) => Asked::Assemble(hero, position),
            None => Asked::Nothing,
        }
    }

    /// The left press on worn position `p` (the original's order; 0x4DDBCD): with an artifact
    /// held, its drop ([`Self::drop_worn`]); else the Spell Book's book (E24 M6 T5c1, with
    /// [`Self::with_spell_book`]: [`Opening::Book`]; without it nothing) and the Catapult's box
    /// ([`pressed`]); any other artifact picked up onto the cursor, off the hero
    /// (0x4DDEE7: `hero_remove_artifact`, the facts and the positions drawn again, the cursor the
    /// artifact's frame); an empty or a locked position nothing.
    fn worn_press(&mut self, p: usize, texts: &Catalogue) -> Answer {
        if let Some(held) = self.held {
            return self.drop_worn(held, p, texts);
        }
        let Some(held) = Held::worn(&self.screen, p) else {
            return Answer::Nothing;
        };
        if p == BOOK_AT && self.spell_book {
            return Answer::Open(Opening::Book);
        }
        if p == CATAPULT_AT || p == BOOK_AT || !self.moves_artifacts() {
            return match pressed(
                &self.screen,
                WORN + u16::try_from(p).unwrap_or(0),
                false,
                texts,
            ) {
                Some(Pressed::Told(told)) => {
                    self.asked = Asked::Nothing;
                    Answer::Open(Opening::Told(told, Style::Ok))
                }
                _ => Answer::Nothing,
            };
        }
        self.held = Some(held);
        self.artifact_changed();
        Answer::Refresh
    }

    /// The held artifact dropped on worn position `p` (0x4DDF4B): nothing where it does not go
    /// (`hero_can_replace_artifact` 0x4E2840: [`Screen::lit`]); back where it was off, no command;
    /// else the engine's move from its place, the position's artifact going back there, which the
    /// original holds on the cursor instead (a swap: 0x4DDFDE) and so this screen does. In SoD
    /// (0x4DDF92, 0x4DE010: `combination_prompt_after_equip` 0x4DC100, design §6.13) a
    /// combination dropped is remembered; a part that completes its combination there, when the
    /// player was not asked of it yet, asks its assembly first ([`assembly`], remembered), the
    /// screen under the box as before the drop: the move goes at the answer
    /// ([`Self::box_closed`]).
    fn drop_worn(&mut self, held: Held, p: usize, texts: &Catalogue) -> Answer {
        if !self.screen.lit.get(p).copied().unwrap_or_default() {
            return Answer::Nothing;
        }
        let position = self.screen.positions.get(p).copied().unwrap_or(u16::MAX);
        let moved = (held.at != Some(p)).then_some((held.place, ArtifactPlace::Worn { position }));
        self.held = moved.and_then(|_| held.swapped(&self.screen, p));
        self.artifact_changed();
        let dropped = self.screen.dropped.get(p).copied().flatten();
        if let Some(whole) = asked_after(dropped, &mut self.combinations) {
            let hero = self.screen.hero;
            let at = |place| ArtifactAt { hero, place };
            self.asked = Asked::Dropped {
                lifted: None,
                moved: moved.map(|(from, to)| (at(from), at(to))),
                hero,
                at: position,
            };
            return Answer::Open(Opening::Told(assembly(texts, whole), Style::OkCancel));
        }
        match moved {
            Some((from, to)) => self.artifact_move(from, to),
            None => Answer::Refresh,
        }
    }

    /// The left press on backpack place `k` (0x4DE06B): with an artifact held, its drop
    /// ([`Self::drop_backpack`]); else the place's artifact picked up, off the backpack (the
    /// later ones move down, 0x4DE16F); an empty place nothing.
    fn backpack_press(&mut self, k: usize, texts: &Catalogue) -> Answer {
        if let Some(held) = self.held {
            return self.drop_backpack(held, k, texts);
        }
        if !self.moves_artifacts() {
            return Answer::Nothing;
        }
        let Some(held) = Held::carried(&self.screen, k) else {
            return Answer::Nothing;
        };
        self.held = Some(held);
        self.artifact_changed();
        Answer::Refresh
    }

    /// The held artifact dropped on backpack place `k` (0x4DE22A: `hero_give_backpack_artifact`
    /// at the place): a backpack that refuses it shows why in an OK box, the artifact still held
    /// (`backpack_refusal_text` 0x4E2ED0: [`Screen::refusal`]); else the engine's move into the
    /// backpack at the place, past its end at its end (the engine's backpack keeps no gaps:
    /// MCL-Q205), the cursor the default. Back where it was off, no command.
    fn drop_backpack(&mut self, held: Held, k: usize, texts: &Catalogue) -> Answer {
        if let Some(refusal) = self.screen.refusal {
            self.asked = Asked::Nothing;
            return Answer::Open(Opening::Told(
                refused(refusal, held.artifact, texts),
                Style::Ok,
            ));
        }
        self.held = None;
        let index = u16::try_from(k.min(self.screen.carried)).unwrap_or(u16::MAX);
        let to = ArtifactPlace::Backpack { index };
        if held.place == to {
            self.artifact_changed();
            return Answer::Refresh;
        }
        self.artifact_move(held.place, to)
    }

    /// The backpack rotated by an arrow (0x4DD46E: 77, the last first; 0x4DD4E2: 78, the first
    /// last) as the engine's move of one artifact within it, in the backpack the screen shows:
    /// with an artifact held off the backpack its index in the engine's moved past the rotated
    /// one where that moves before it.
    fn rotate(&mut self, last_first: bool) -> Answer {
        let n = self.screen.carried;
        if n <= PLACES || !self.moves_artifacts() {
            return Answer::Nothing;
        }
        let off = self.held.and_then(|held| held.carried_at());
        let (source, target, after) = rotation(n, off, last_first);
        if let (Some(held), Some(index)) = (&mut self.held, after) {
            held.place = ArtifactPlace::Backpack {
                index: u16::try_from(index).unwrap_or(u16::MAX),
            };
        }
        let place = |index: usize| ArtifactPlace::Backpack {
            index: u16::try_from(index).unwrap_or(u16::MAX),
        };
        self.artifact_move(place(source), place(target))
    }

    /// An artifact picked up, dropped or moved: the screen given again keeps the spell points'
    /// text ([`Self::refresh`]) and hovers again over the item under the mouse, which writes
    /// nothing while an artifact is held (observed: `held-swap-done`, the text of the dropped
    /// artifact's position after the drop; *provisional*: the system's mouse move at the button's
    /// release, as after a button's click, §6.10).
    fn artifact_changed(&mut self) {
        self.moved = true;
        self.again = true;
    }

    /// The engine refused an artifact's move of the screen's (the turn's time ran out before it;
    /// E24 M6 T8, R2-8): every artifact is where the engine has it, so none is held any more, the
    /// one a swap took off its position too; its host gives the screen again from the engine's
    /// view.
    pub fn move_refused(&mut self) {
        self.held = None;
        self.artifact_changed();
    }

    /// The engine's move of the shown hero's artifact at `from` to `to` (`Manage::Artifact`).
    fn artifact_move(&mut self, from: ArtifactPlace, to: ArtifactPlace) -> Answer {
        self.artifact_changed();
        let hero = self.screen.hero;
        Answer::Command(GameCommand::Manage {
            manage: Manage::Artifact {
                from: ArtifactAt { hero, place: from },
                to: ArtifactAt { hero, place: to },
            },
        })
    }

    /// Whether the screen takes the artifacts' moves ([`Self::with_artifact_moves`]): none on
    /// another player's turn (`hero_screen_proc` 0x4DDEDA, 0x4DE162: a human current player's
    /// pick-ups alone; E24 M8 T5b2c3a).
    const fn moves_artifacts(&self) -> bool {
        self.artifacts && !self.screen.waiting
    }

    /// The left press on army slot item `id` (0x4DD962), Shift held or not: nothing on another
    /// player's turn (E24 M8 T5b2c3a: the slots disabled by `hero_screen_refresh` 0x4E2107;
    /// *provisional*: the state 0x20 the refresh sets is read by the buttons' handler, the
    /// slots' frames' own not read).
    fn army_press(&mut self, id: u16, shift: bool, texts: &Catalogue) -> Answer {
        if self.screen.waiting {
            return Answer::Nothing;
        }
        let slot = u8::try_from(id - FRAMES).unwrap_or(u8::MAX);
        let stack = |s: u8| self.screen.army.get(usize::from(s)).copied().flatten();
        let Some(selected) = self.selected else {
            if stack(slot).is_some() {
                self.selected = Some(slot);
                self.frames();
                self.window
                    .message
                    .shown
                    .states
                    .entry(SPLIT)
                    .or_default()
                    .disabled = false;
            }
            // The hover again (0x4DDA77).
            self.hover(Some(id), texts);
            return Answer::Changed;
        };
        self.after = Some(Some(id));
        let creature = |s: u8| stack(s).map(|(c, _)| c);
        let click = army_click(
            selected == slot,
            creature(slot),
            creature(selected),
            self.split || shift,
        );
        match click {
            ArmyClick::View => {
                self.split = false;
                let stacks = self.screen.army.iter().flatten().count();
                Answer::Open(Opening::Creature {
                    slot,
                    dismiss: stacks > 1,
                    held: false,
                })
            }
            ArmyClick::Split => {
                self.split = false;
                Answer::Open(Opening::Split(Shared::from((
                    self.screen.hero,
                    selected,
                    slot,
                ))))
            }
            ArmyClick::Move => {
                let at = |s: u8| At::from((self.screen.hero, s)).slot();
                Answer::Command(GameCommand::Manage {
                    manage: Manage::Army {
                        command: ArmyCommand::Move {
                            from: at(selected),
                            to: at(slot),
                        },
                    },
                })
            }
        }
    }

    /// The left button released: what shows over the screen takes it; else the button it held
    /// clicks ([`Self::clicked`]).
    pub fn release(&mut self, texts: &Catalogue) -> Answer {
        if let Some(book) = &mut self.book {
            let answer = book.release();
            return self.book_answer(answer);
        }
        if let Some(child) = &mut self.child {
            let done = child.release();
            return self.done(done, texts);
        }
        let held = self.window.holds_mouse();
        let outcome = self.window.release();
        let answer = self.window_answer(outcome, texts);
        // The mouse's click on a button: the hover again over what is under it once the click
        // is done (observed, the recording `tactics-off`; the move's source not read, presumably
        // the system's at the button's release of the mouse); the same with the button let go off
        // it (E24 M6 T9, design-m6 §6.59: `press-over-another`).
        if held && !matches!(outcome, Outcome::Closed(_)) {
            self.hover_point(texts);
            return Answer::Changed;
        }
        if matches!(outcome, Outcome::Closed(_)) {
            match answer {
                Answer::Command(_) => self.again = true,
                Answer::Changed | Answer::Nothing => self.hover_point(texts),
                _ => {}
            }
        }
        answer
    }

    /// The hover again over the item under the mouse's last point.
    fn hover_point(&mut self, texts: &Catalogue) {
        let id = self.item_at(self.point);
        self.last = Some(id);
        self.hover(id, texts);
    }

    /// The description `popup` laid out by the host for [`Answer::Described`], held over the
    /// creature dialog.
    pub fn describe(&mut self, popup: MessageBox) -> Answer {
        (self.child.iter_mut()).for_each(|child| child.hold(popup.clone()));
        Answer::Changed
    }

    /// The right button released: the box or dialog it held closes (the book's box over the book),
    /// or the description held over the creature dialog; so does a left press or release under it,
    /// the click dropped (`popup_run_held` 0x602A40, design §6.52). A button the mouse holds, the
    /// screen's or one over it, clicks as at the left's release (its own loop ends at either:
    /// `def_button_message` 0x456338 to 0x45644B; CLT-Q72 (a), design §6.63).
    pub fn right_release(&mut self, texts: &Catalogue) -> Answer {
        let held = match &self.child {
            Some(child) => child.holds_mouse(),
            None => self.window.holds_mouse(),
        };
        if held && self.book.is_none() {
            return self.release(texts);
        }
        if let Some(book) = &mut self.book {
            let answer = book.right_release();
            return self.book_answer(answer);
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

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): the
    /// split dialog's; Enter the OK's and Escape the Cancel's of a box or the creature dialog over
    /// the screen; else a button's hotkey goes down (L, T, B, D, Q; Enter and Escape Exit's).
    pub fn key(&mut self, scan: Scan, by: &str, texts: &Catalogue) -> Answer {
        if let Some(book) = &mut self.book {
            let answer = book.key(&mut self.book_memory, texts, (scan.code, by));
            return self.book_answer(answer);
        }
        if let Some(child) = &mut self.child {
            let done = child.key(scan, by);
            return self.done(done, texts);
        }
        let id = match scan.code {
            RETURN | ESCAPE => EXIT,
            KEY_L => LOOSE,
            KEY_T => TIGHT,
            KEY_B => TACTICS,
            KEY_D => DISMISS,
            KEY_Q => QUESTS,
            _ => return Answer::Nothing,
        };
        match self.window.key_on(id, by) {
            Outcome::Nothing => Answer::Nothing,
            _ => Answer::Changed,
        }
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str, texts: &Catalogue) -> Answer {
        if let Some(book) = &mut self.book {
            let answer = book.key_up(by);
            return self.book_answer(answer);
        }
        if let Some(child) = &mut self.child {
            let done = child.key_up(by);
            if matches!(done, Done::LetGo) {
                let outcome = self.window.let_go(Some(by));
                return self.window_answer(outcome, texts);
            }
            return self.done(done, texts);
        }
        let outcome = self.window.key_up(by);
        self.window_answer(outcome, texts)
    }

    /// A character typed (the window's text input): the split dialog's focused edit's.
    pub fn typed(&mut self, c: char, texts: &Catalogue) -> Answer {
        match &mut self.child {
            Some(child) => {
                let done = child.typed(c);
                self.done(done, texts)
            }
            None => Answer::Nothing,
        }
    }

    /// The screen's own button's `outcome`: its click ([`Self::clicked`]).
    fn window_answer(&mut self, outcome: Outcome, texts: &Catalogue) -> Answer {
        match outcome {
            Outcome::Closed(id) => self.clicked(id, texts),
            Outcome::Changed => Answer::Changed,
            Outcome::Nothing => Answer::Nothing,
        }
    }

    /// Button `id` clicked (0x4DD403's switch; Exit by the dialog's own procedure).
    fn clicked(&mut self, id: u16, texts: &Catalogue) -> Answer {
        let hero = self.screen.hero;
        let manage = |manage: Manage| Answer::Command(GameCommand::Manage { manage });
        match id {
            LOOSE | TIGHT => {
                let tight = id == TIGHT;
                if tight == self.screen.tight {
                    // The same formation: the refresh shows nothing new but Split disabled (and
                    // the spell points an artifact's move left as they were).
                    self.disable_split();
                    self.mana_drawn(texts);
                    return Answer::Changed;
                }
                let formation = if tight {
                    Formation::Tight
                } else {
                    Formation::Loose
                };
                manage(Manage::Formation { hero, formation })
            }
            TACTICS => manage(Manage::Tactics {
                hero,
                on: !self.screen.tactics,
            }),
            SPLIT => {
                self.split = true;
                self.frames();
                Answer::Changed
            }
            LEFT | RIGHT => self.rotate(id == LEFT),
            DISMISS => {
                self.asked = Asked::Dismiss;
                Answer::Open(Opening::Told(
                    Told::plain(texts.text(BOX_DISMISS, &Args::new())),
                    Style::OkCancel,
                ))
            }
            EXIT => Answer::Exit,
            // The Quest Log ([`QUESTS`]), the last button.
            _ => Answer::Open(Opening::Quests),
        }
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the screen
    /// until it closes; none (it did not lay out) ends the press at once, as one closed. Over the
    /// spell book, the book's box (an OK box or a held one) over the book.
    pub fn give(&mut self, child: Option<Child>, texts: &Catalogue) -> Answer {
        if let Some(book) = &mut self.book {
            let answer = match child {
                Some(Child::Told(open)) => book.give(Some(open.message), Style::Ok),
                Some(Child::Held(held)) => book.give(Some(held), Style::Popup),
                _ => book::Answer::Nothing,
            };
            return self.book_answer(answer);
        }
        match child {
            Some(child) => self.child = Some(child),
            None => self.close_child(texts),
        }
        Answer::Changed
    }

    /// What shows over the screen `done` with an input: a box's close ends the press, a
    /// question's answer doing what it asked ([`Self::box_closed`]); the creature dialog's close
    /// ends the press (nothing selected after it), its dismissal is the engine's command; the
    /// split dialog's OK its command, or the press's end when it has none.
    fn done(&mut self, done: Done, texts: &Catalogue) -> Answer {
        match done {
            Done::Nothing | Done::LetGo => Answer::Nothing,
            Done::Changed => Answer::Changed,
            Done::Ended => self.right_release(texts),
            Done::Closed(id) => self.box_closed(id),
            Done::Viewed => {
                self.child = None;
                // The refresh after it (0x4DDA57): the spell points drawn again too.
                self.mana_drawn(texts);
                self.pending_end(texts);
                Answer::Changed
            }
            Done::Command(command) => {
                self.child = None;
                Answer::Command(command)
            }
            Done::Split(command) => {
                self.child = None;
                match command {
                    Some(command) => Answer::Command(command),
                    None => {
                        self.pending_end(texts);
                        Answer::Changed
                    }
                }
            }
        }
    }

    /// A box closed by its button `id`: a question's answer does what it asked. A combination's
    /// yes is the engine's command, the original's spell points' text kept across it
    /// (`hero_screen_redraw_stats` after it, [`Self::refresh`]); a drop's question sends the
    /// drop's move at either answer and the assembly after it at a yes (a drop back where the
    /// artifact was off moves nothing: the assembly alone, or the screen laid out again).
    fn box_closed(&mut self, id: u16) -> Answer {
        self.child = None;
        let asked = core::mem::replace(&mut self.asked, Asked::Nothing);
        let yes = id == message::YES;
        if asked == Asked::Dismiss {
            return if yes {
                Answer::Dismiss
            } else {
                Answer::Changed
            };
        }
        let Some(mut commands) = asked.commands(yes) else {
            return Answer::Changed;
        };
        self.moved = true;
        match commands.len() {
            0 => Answer::Refresh,
            1 => commands.pop().map_or(Answer::Refresh, Answer::Command),
            _ => Answer::Commands(commands),
        }
    }

    /// What shows over the screen gone without a command: the press's end when one waits.
    fn close_child(&mut self, texts: &Catalogue) {
        self.child = None;
        self.pending_end(texts);
    }

    /// The press's end when a press on the army waits for it: nothing selected, the frames
    /// drawn again, Split disabled (0x4DDB77 to 0x4DDBC8, the refresh after the view's dialog),
    /// the hover again over the item pressed (0x4DDA77).
    fn pending_end(&mut self, texts: &Catalogue) {
        if let Some(after) = self.after.take() {
            self.selected = None;
            self.frames();
            self.disable_split();
            self.hover(after, texts);
        }
    }

    /// The screen after the host's command (an [`Answer::Command`]): `window` laid out again
    /// from the engine's view and `screen` what it shows now, the status line kept; then the
    /// press's end when one waits (nothing selected, Split disabled, the hover again over its
    /// item), else the selection's frames as they were (the refresh keeps them, Split disabled:
    /// `hero_screen_refresh` 0x4E2194; an artifact's change is no refresh and keeps Split as it was:
    /// `hero_screen_redraw_stats` 0x4E16D0, read again at E24 M6 T8, R2-9).
    pub fn refresh(&mut self, window: MessageBox, screen: Screen, texts: &Catalogue) {
        let status = self.status().into();
        // An artifact's move draws the primary skills, morale, luck and the positions again
        // (`hero_screen_redraw_stats` 0x4E16D0, `hero_screen_worn`), not the spell points: their
        // text keeps its most until the next refresh (`hero_screen_refresh` 0x4E1A50). In the
        // client's profile it is drawn again with them (MCL-Q206 (b)).
        let moved = core::mem::take(&mut self.moved);
        let stale = moved && self.memory.bugs() == Bugs::Original;
        let shown = &self.window.message.shown;
        let mana = shown.texts.get(&MANA_TEXT).filter(|_| stale).cloned();
        let split = moved && !shown.state(SPLIT).disabled;
        self.window = message::Open::new(window);
        // The same hero's: its biography as the host told it (E24 L5).
        let biography = self.screen.map_biography.take();
        self.screen = Screen {
            map_biography: biography,
            ..screen
        };
        self.window.message.shown.texts.insert(STATUS, status);
        if let Some(mana) = mana {
            self.window.message.shown.texts.insert(MANA_TEXT, mana);
        }
        if self.selected.is_some_and(|s| {
            self.screen
                .army
                .get(usize::from(s))
                .copied()
                .flatten()
                .is_none()
        }) {
            self.selected = None;
        }
        self.frames();
        if split {
            let states = &mut self.window.message.shown.states;
            states.entry(SPLIT).or_default().disabled = false;
        }
        if let Some(after) = self.after.take() {
            self.selected = None;
            self.frames();
            self.hover(after, texts);
        } else if core::mem::take(&mut self.again) {
            self.hover_point(texts);
        }
    }

    /// Another hero's screen (a kingdom row's [`Answer::Hero`]): `window` and `screen` its,
    /// laid out by the host; the split mode kept (0x4DE38F to 0x4DE3CE changes only the hero),
    /// the status line kept.
    pub fn show(&mut self, window: MessageBox, screen: Screen) {
        let status = self.status().into();
        self.window = message::Open::new(window);
        self.screen = screen;
        self.window.message.shown.texts.insert(STATUS, status);
        self.frames();
    }

    /// The spell points' text drawn again from the screen (`hero_screen_refresh` 0x4E1A50: after
    /// an artifact's move it kept its most, [`Self::refresh`]).
    fn mana_drawn(&mut self, texts: &Catalogue) {
        let [mana, most] = self.screen.mana;
        let text = texts.text(
            MANA,
            &Args::new()
                .number("mana", i64::from(mana))
                .number("most", i64::from(most)),
        );
        self.window.message.shown.texts.insert(MANA_TEXT, text);
    }

    /// Split disabled (0x200/5 with 0x4008).
    fn disable_split(&mut self) {
        self.window
            .message
            .shown
            .states
            .entry(SPLIT)
            .or_default()
            .disabled = true;
    }

    /// The army's selection frames (`hero_screen_army` 0x4D97F0).
    fn frames(&mut self) {
        let creature = |s: usize| self.screen.army.get(s).copied().flatten().map(|(c, _)| c);
        let selected = self.selected.map(usize::from);
        let chosen = selected.and_then(creature);
        let states = &mut self.window.message.shown.states;
        for s in 0..SLOTS {
            let shown = framed(creature(s), selected == Some(s), chosen, self.split);
            let id = FRAMES + u16::try_from(s).unwrap_or(u16::MAX);
            states.entry(id).or_default().hidden = !shown;
        }
    }

    /// The draw list of the screen and what shows over it, the player's colours from `players`.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        if let Some(child) = &self.child {
            draws.extend(child.draws(players));
        }
        if let Some(book) = &self.book {
            draws.extend(book.draws(players));
        }
        draws
    }

    /// The boxes shown, the screen's first, then each over it (`[x, y, width, height]`): what a
    /// recording compares.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.window.message.dialog.place;
        let [w, h] = SIZE;
        let mut boxes = vec![[x, y, w, h]];
        if let Some(child) = &self.child {
            boxes.extend(child.boxes());
        }
        if let Some(book) = &self.book {
            boxes.extend(book.boxes());
        }
        boxes
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// `h3_ui::press`): the screen's own (Exit, Dismiss, the quests, Split, …; none for a disabled
    /// one), then what shows over it ([`Child::sounds`], the spell book's box's), taken. Its host
    /// takes them after each input: a window over it goes at its button's release.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.window.sounds();
        sounds.extend(self.child.iter_mut().flat_map(Child::sounds));
        let book = self.book.as_deref_mut().map(Book::sounds);
        sounds.extend(book.unwrap_or_default());
        sounds
    }
}

/// What an input did to what shows over a screen ([`Child`]'s inputs; the hero screen's and,
/// since E24 M6 T4b2b, the meeting's): the screen acts on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// Nothing.
    Nothing,
    /// It changed: draw it again.
    Changed,
    /// A box closed by its button of this id (a question's yes `message::YES`).
    Closed(u16),
    /// The creature dialog closed without a command.
    Viewed,
    /// The creature dialog's question said yes (the dismissal's, since E24 M6 a specialist's
    /// Upgrade's): the engine's command.
    Command(GameCommand),
    /// The split dialog's OK (its command, none when its counts are as before) or Cancel (none).
    Split(Option<GameCommand>),
    /// A left press or release under a held one: it goes, the click dropped (`popup_run_held`
    /// 0x602A40, design §6.52).
    Ended,
    /// A key up under a held one: the screen's own button the key holds is let go without its
    /// click (CLT-Q39 (b)).
    LetGo,
}

/// A box's `outcome` as done.
const fn boxed(outcome: Outcome) -> Done {
    match outcome {
        Outcome::Nothing => Done::Nothing,
        Outcome::Changed => Done::Changed,
        Outcome::Closed(id) => Done::Closed(id),
    }
}

/// The creature dialog's `answer` as done.
fn viewed(answer: creature::Answer) -> Done {
    match answer {
        creature::Answer::Nothing => Done::Nothing,
        creature::Answer::Changed => Done::Changed,
        creature::Answer::Closed(_) => Done::Viewed,
        creature::Answer::Command(command) => Done::Command(command),
    }
}

/// The quest log's `answer` as done: its OK's click closes it as a box's does.
const fn logged(answer: quest_log::Answer) -> Done {
    match answer {
        quest_log::Answer::Nothing => Done::Nothing,
        quest_log::Answer::Changed => Done::Changed,
        quest_log::Answer::Closed => Done::Closed(quest_log::OK),
    }
}

/// The split dialog `open`'s `answer` as done: its OK's counts the engine's command (none when
/// they are as before), its Cancel none.
fn split(open: &split::Open, answer: SplitAnswer) -> Done {
    match answer {
        SplitAnswer::Nothing => Done::Nothing,
        SplitAnswer::Changed => Done::Changed,
        SplitAnswer::Ok(after) => Done::Split(open.command(after)),
        SplitAnswer::Cancel => Done::Split(None),
    }
}

/// What a right press at `point` over `child` answers its screen's host (E24 M6 T6h, design
/// §6.49): the creature dialog's description there by `as_described`, a box's picture's text (E24
/// L12, `choice_frame_popup` 0x4F0B20), else `nothing`.
pub(crate) fn described<A>(
    child: &Child,
    point: [i32; 2],
    as_described: impl FnOnce(String, Option<message::Picture>) -> A,
    nothing: A,
) -> A {
    let described = match child {
        Child::Creature(open) => open.describe(point),
        Child::Told(open) => open.help(point).map(|text| (text.into(), None)),
        _ => None,
    };
    described.map_or(nothing, |(text, picture)| as_described(text, picture))
}

impl Child {
    /// The description `popup` held over the creature dialog or a box (nothing over another window).
    pub fn hold(&mut self, popup: MessageBox) {
        match self {
            Self::Creature(open) => open.hold(popup),
            Self::Told(open) => open.hold(popup),
            _ => {}
        }
    }

    /// Whether the mouse holds one of its buttons down (its own loop).
    #[must_use]
    pub fn holds_mouse(&self) -> bool {
        match self {
            Self::Told(open) => open.holds_mouse(),
            Self::Creature(open) => open.holds_mouse(),
            Self::Split(open) => open.dialog.window.holds_mouse(),
            Self::Quests(open) => open.holds_mouse(),
            Self::Held(_) => false,
        }
    }

    /// The right button released: the creature dialog's or a box's held description closes.
    pub fn right_release(&mut self) -> Done {
        match self {
            Self::Creature(open) => viewed(open.right_release()),
            Self::Told(open) => boxed(open.right_release()),
            _ => Done::Nothing,
        }
    }

    /// Whether the right button holds something over the screen (a held one, or the creature
    /// dialog's or a box's description): the cursor hidden (`popup_run_held` 0x602A40).
    #[must_use]
    pub fn holds(&self) -> bool {
        match self {
            Self::Held(_) => true,
            Self::Creature(open) => open.describes(),
            Self::Told(open) => open.describes(),
            Self::Split(_) | Self::Quests(_) => false,
        }
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// `h3_ui::press`): a box's, the creature dialog's and its question's, the split dialog's OK
    /// and Cancel; a held one has none.
    pub fn sounds(&mut self) -> Vec<String> {
        match self {
            Self::Told(open) => open.sounds(),
            Self::Creature(open) => open.sounds(),
            Self::Split(open) => open.dialog.sounds(),
            Self::Quests(open) => open.sounds(),
            Self::Held(_) => Vec::new(),
        }
    }

    /// The left button pressed at `point` (it ends a held one).
    pub fn press(&mut self, point: [i32; 2]) -> Done {
        match self {
            Self::Told(open) => boxed(open.press(point)),
            Self::Creature(open) => viewed(open.press(point)),
            Self::Split(open) => {
                let answer = open.dialog.press(point);
                split(open, answer)
            }
            Self::Quests(open) => logged(open.press(point)),
            Self::Held(_) => Done::Ended,
        }
    }

    /// The left button released (it ends a held one).
    pub fn release(&mut self) -> Done {
        match self {
            Self::Told(open) => boxed(open.release()),
            Self::Creature(open) => viewed(open.release()),
            Self::Split(open) => {
                let answer = open.dialog.release();
                split(open, answer)
            }
            Self::Quests(open) => logged(open.release()),
            Self::Held(_) => Done::Ended,
        }
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): the
    /// split dialog's own; Enter the OK's and Escape the Cancel's of a box or the creature
    /// dialog.
    pub fn key(&mut self, scan: Scan, by: &str) -> Done {
        let key = match scan.code {
            RETURN => Some(Key::Ok),
            ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        match (self, key) {
            (Self::Split(open), _) => {
                let answer = open.dialog.key(scan, by);
                split(open, answer)
            }
            (Self::Told(open), Some(key)) => boxed(open.key(key, by)),
            (Self::Creature(open), Some(key)) => viewed(open.key(key, by)),
            (Self::Quests(open), Some(key)) => logged(open.key(key, by)),
            _ => Done::Nothing,
        }
    }

    /// The key `by` released: the button it held clicks (under a held one [`Done::LetGo`]).
    pub fn key_up(&mut self, by: &str) -> Done {
        match self {
            Self::Told(open) => boxed(open.key_up(by)),
            Self::Creature(open) => viewed(open.key_up(by)),
            Self::Split(open) => {
                let answer = open.dialog.key_up(by);
                split(open, answer)
            }
            Self::Quests(open) => logged(open.key_up(by)),
            Self::Held(_) => Done::LetGo,
        }
    }

    /// A character typed: the split dialog's focused edit's.
    pub fn typed(&mut self, c: char) -> Done {
        match self {
            Self::Split(open) => {
                let answer = open.dialog.typed(c);
                split(open, answer)
            }
            _ => Done::Nothing,
        }
    }

    /// The mouse moved to `point` (a held one takes nothing; the creature dialog's status line
    /// with `memory`, the screen's): whether anything changed.
    pub fn moved(&mut self, point: [i32; 2], memory: &mut Memory) -> bool {
        match self {
            Self::Told(open) => open.moved(point) != Outcome::Nothing,
            Self::Held(_) => false,
            Self::Creature(open) => {
                let button = open.moved(point) != creature::Answer::Nothing;
                open.hover(memory, point) || button
            }
            Self::Split(open) => {
                let button = open.dialog.moved(point) != SplitAnswer::Nothing;
                open.dialog.hover(point) || button
            }
            Self::Quests(open) => open.moved(point) != quest_log::Answer::Nothing,
        }
    }

    /// Its draw list (a creature dialog's with what shows over it), the player's colours from
    /// `players` (the meeting's too, T4b2a).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let boxed = |m: &MessageBox| m.dialog.draws(&m.shown, players);
        match self {
            Self::Told(open) => open.boxes().flat_map(boxed).collect(),
            Self::Held(held) => boxed(held),
            Self::Creature(open) => open.boxes().flat_map(boxed).collect(),
            Self::Split(open) => open.dialog.draws(players),
            Self::Quests(open) => open.draws(players),
        }
    }

    /// Its boxes (`[x, y, width, height]`, each by its shadow's size): a creature dialog's
    /// question and held description after it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let rect = |m: &MessageBox| {
            let [x, y] = m.dialog.place;
            let [w, h] = m.dialog.shadow.unwrap_or_default();
            [x, y, w, h]
        };
        match self {
            Self::Told(open) => open.boxes().map(rect).collect(),
            Self::Held(held) => vec![rect(held)],
            Self::Creature(open) => open.boxes().map(rect).collect(),
            Self::Split(open) => vec![rect(&open.dialog.window.message)],
            // No shadow: its own place and size.
            Self::Quests(_) => {
                let ([x, y], [w, h]) = (quest_log::PLACE, quest_log::SIZE);
                vec![[x, y, w, h]]
            }
        }
    }
}

/// What a child of an [`Opening`] needs that the screen does not hold: the game's sources, the
/// creature dialog's and the split dialog's layouts, the quick view's, the boxes' layout (fonts
/// and pictures: the host's), the viewing player.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    /// The game's sources.
    pub sources: &'a Sources<'a>,
    /// The creature dialog's layout.
    pub stats: &'a StatsLayout,
    /// The pictures' sizes of morale's and luck's descriptions.
    pub sizes: [[i32; 2]; 2],
    /// The Dismiss's question of the creature dialog laid out (`creature::question`).
    pub question: &'a MessageBox,
    /// The question of an Upgrade it offers laid out (`creature::upgrade_question`, its price's
    /// pictures decoded by the host); none when a picture is not.
    pub upgrade: Asks<'a>,
    /// The split dialog's layout.
    pub split: &'a h3_ui::split::SplitLayout,
    /// The quest log's layout.
    pub quests: &'a quest_log::QuestLogLayout,
    /// The quick view's dialog (the layout's `hero_quick_view`) and the status window's art.
    pub quick: (&'a Dialog, &'a StatusArt),
    /// A box laid out by its style (its fonts and picture decoded by the host); none when its
    /// picture is not built.
    pub told: &'a dyn Fn(&Told, Style) -> Option<MessageBox>,
    /// The viewing player (the colours).
    pub player: u8,
}

impl Kit<'_> {
    /// The quest log `view` holds, open in the profile `bugs` (E24 L9: the hero screen's and the
    /// meeting's).
    pub(crate) fn log(&self, view: &GameObservation, bugs: Bugs) -> Child {
        let creatures = Creatures::new(self.sources.rules);
        let (texts, looks) = (self.sources.catalogue, &view.hero_looks);
        let rows = crate::quest_log::rows(texts, &view.quests, looks, &creatures);
        Child::Quests(Box::new(quest_log::Open::new(self.quests, rows, bugs)))
    }
}

impl core::fmt::Debug for Kit<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Kit")
            .field("player", &self.player)
            .finish_non_exhaustive()
    }
}

/// The box `laid` open, a right press on its picture (`picture`: its type and subtype) telling what it
/// is (E24 L12, `crate::popup::pictures`).
pub(crate) fn helped(
    laid: MessageBox,
    texts: &Catalogue,
    picture: Option<(u32, i32)>,
) -> message::Open {
    let help = |(kind, subtype)| crate::popup::pictures::told(texts, kind, subtype);
    let helps = picture.map(|picture| help(picture).map(|told| told.text));
    message::Open::new(laid).with_helps(helps)
}

/// The child of `opening` over `open` laid out from `view` with `kit`: a box (modal, or held for
/// a right press's popup), the creature dialog at [`HERO_SCREEN`] (modal or held), the split
/// dialog at its own place, a quick view held; none when it does not lay out.
#[must_use]
pub fn child(
    open: &mut Open,
    kit: &Kit<'_>,
    view: &GameObservation,
    opening: Opening,
) -> Option<Child> {
    let hero = open.screen.hero;
    match opening {
        Opening::Told(told, style) => {
            let laid = (kit.told)(&told, style)?;
            Some(if style == Style::Popup {
                Child::Held(laid)
            } else {
                Child::Told(helped(laid, kit.sources.catalogue, told.picture))
            })
        }
        Opening::Creature {
            slot,
            dismiss,
            held,
        } => {
            // In its hero's owner's colours (`creature_dialog_create` 0x5F3CE6): an ally's its own
            // (E24 M7 T9; the meeting's recorded, `ally-rpress-army`).
            let player = open.screen.owner;
            let dialog = creature::open_away(
                kit.sources,
                view,
                ((hero, slot).into(), !held, (dismiss && !held, true)),
                (kit.stats, HERO_SCREEN, player, kit.sizes),
                (kit.question.clone(), kit.upgrade),
                open.memory(),
            )?;
            Some(if held {
                Child::Held(dialog.modal.open.message)
            } else {
                Child::Creature(Box::new(dialog))
            })
        }
        Opening::Split(shared) => split::open(
            kit.sources,
            view,
            shared,
            (kit.split, kit.player, open.memory().bugs()),
        )
        .map(|open| Child::Split(Box::new(open))),
        // The book is the host's to open with the engine's facts (`Open::open_book`).
        Opening::Book => None,
        Opening::Quests => Some(kit.log(view, open.memory().bugs())),
        Opening::Quick(k) => {
            let quick = open.screen.quick.get(k)?;
            let (dialog, art) = kit.quick;
            Some(Child::Held(MessageBox {
                dialog: dialog.clone(),
                shown: quick_view(art, quick, kit.sources.catalogue),
            }))
        }
    }
}
