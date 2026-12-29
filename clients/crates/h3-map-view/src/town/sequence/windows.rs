//! The fort's window, the Mage Guild and a dwelling's hire over the town screen (E24 M7 T5c2;
//! `docs/epics/E24-design-m7.md` §7.31 to §7.34): a left click on a building of the view opens
//! what `town_screen_proc` 0x5D3572 opens for it, with the host's facts ([`Ask`], [`Given`]):
//!
//! - **The fort's window** (the Fort, the Citadel, the Castle, 7 to 9: `fort_dialog_create`,
//!   [`Fort`]), at once (no fade): the frames' deadline (`frame_deadline` 0x698998, shared) set
//!   100 ms on, then its **frame clock** (`fort_dialog_proc` at each message: once the clock passes
//!   the deadline, the deadline moved on by 100 ms or the lateness, every row's creature stepped
//!   (`dialog_creature_step`, the window's +0x68 to +0x84 in order, the groups drawn from the
//!   game's one generator, [`Screen::seed`]) and the window drawn); its hover; a row's press, left
//!   or right, its hire ([`Ask::Hire`]: M6's recruit dialog, the host's [`Window::Hire`], whose
//!   ticks move the shared deadline on while the fort's procedure waits), the row's count again
//!   after a purchase; Exit by a click or at its keys' release.
//! - **The Mage Guild** (0 to 4: `mage_guild_open`, [`Guild`]): the spell book's offer first for
//!   a hero without one ([`Book`]: a question, Yes the host's `BuySpellBook` ([`Ask::BuyBook`]) and
//!   the window, No nothing; too little gold an OK box, nothing); the window at once, its hover, a
//!   spell's press its box (its description with its picture, an OK box; held for the right
//!   button), the Aurora's GENRLTXT 715, Exit by a click or at its keys' release. No clock.
//! - **A dwelling's hire** (30 to 43, a horde; since E24 M7 T8b a Dungeon's Portal of Summoning
//!   holding a creature): the hire at once ([`Ask::Hire`], the host's [`Window::Hire`]).
//!
//! A window's end (`town_screen_refresh` after it): the town the topmost, the view drawn once, the
//! town's hover at the mouse where it moved since its last, the frame steps due at once (the
//! guild's and the offer's late ones: they hold no clock). *Provisional* (M7's review list): the
//! kit's and the facts' shapes.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::RangeInclusive;

use h3_ui::stats::Steps;
use h3_ui::text::Args;
use h3_ui::ui::Dialog;

use super::{ADVENTURE, ARROW, drawn_at};
use super::{Ask, Cursor, DEFAULT, Input, Key, Picture, Popup, Screen, Shows, Unmodelled, Window};
use crate::finds::{ARTIFACT, SPELL};
use crate::garrison::Bar;
use crate::town::dwelling::TownCreatures;
use crate::town::fort::{self, Fort, FortLayout, Row};
use crate::town::guild::{self, Guild, GuildLayout, LEVELS};
use crate::town::smith::{self, SmithLayout};
use crate::town::transformer::{self, TransformerLayout};

use super::services::{self, SmithFacts, SmithOpen, TransformerFacts, TransformerOpen};

/// The Fort, the Citadel and the Castle: a left click on one opens the fort's window.
const FORTS: RangeInclusive<u8> = 7..=9;
/// The Mage Guilds' five levels: a left click on one opens the guild.
const GUILDS: RangeInclusive<u8> = 0..=4;
/// The dwellings, the seven and their upgrades: a left click on one opens its hire.
const DWELLINGS: RangeInclusive<u8> = 30..=43;
/// The fort's frame clock's period (`fort_dialog_proc`, §7.31).
pub const FORT_STEP_MS: u32 = 100;
/// The string catalogue's keys of the book's offer (`clients/text/keys.toml`): GENRLTXT 215's
/// question and 214's OK box.
pub const KEYS: [&str; 2] = ["map.town.guild-book", "map.town.guild-book-poor"];
/// The spell book (artifact 0): the offer's picture (`message_box_picture` type 8, subtype 0).
const SPELL_BOOK: i32 = 0;

/// What the windows are laid out from (E24 M7 T5c2): the town layout's `[fort]` and `[guild]`,
/// the faction's hall icons' DEF (the fort's rows' pictures), the kingdom's resource bar (over
/// either window); given at the opening (none: a click on these buildings is not modelled, play's
/// notice `MCL-STUB-7`).
#[derive(Debug, Clone, Copy)]
pub struct WindowKit<'a> {
    /// The fort's window's layout.
    pub fort: &'a FortLayout,
    /// The guild's layout.
    pub guild: &'a GuildLayout,
    /// The faction's hall icons' DEF.
    pub icons: &'a str,
    /// The kingdom's resource bar (`[kingdom_bar]`).
    pub kingdom: &'a Dialog,
    /// The Blacksmith's dialog's layout (E24 M7 T6a3).
    pub smith: &'a SmithLayout,
    /// The Skeleton Transformer's dialog's layout (E24 M7 T6a3).
    pub transformer: &'a TransformerLayout,
    /// What a creature's number adds to give its frame in `twcrport.def` (the town layout's).
    pub creature_frame: u32,
}

/// The fort's facts of a town, owned: the host's ([`Ask::Fort`]: the engine's rows), each row's
/// creature's DEF's frames by group (its steps').
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FortFacts {
    /// The town's faction.
    pub faction: u8,
    /// The viewing player.
    pub viewer: u8,
    /// The buildings standing (the title's).
    pub standing: Vec<u8>,
    /// The rows ([`fort::rows`]).
    pub rows: Vec<Row>,
    /// Each row's creature's DEF's frame count by group.
    pub frames: Vec<BTreeMap<u32, u32>>,
}

impl FortFacts {
    /// The facts lent.
    #[must_use]
    pub fn facts(&self) -> fort::Facts<'_> {
        fort::Facts {
            faction: self.faction,
            viewer: self.viewer,
            standing: &self.standing,
            rows: &self.rows,
        }
    }
}

/// The guild's facts of a town, owned: the host's ([`Ask::Guild`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuildFacts {
    /// The town's faction.
    pub faction: u8,
    /// The viewing player.
    pub viewer: u8,
    /// Each level's slots ([`guild::slots`]).
    pub slots: [u8; LEVELS],
    /// Each level's spells shown.
    pub spells: Vec<Vec<u16>>,
    /// The Aurora Borealis ever built.
    pub aurora: bool,
}

impl GuildFacts {
    /// The facts lent.
    #[must_use]
    pub fn facts(&self) -> guild::Facts<'_> {
        guild::Facts {
            faction: self.faction,
            viewer: self.viewer,
            slots: self.slots,
            spells: &self.spells,
            aurora: self.aurora,
        }
    }
}

/// The spell book's offer before the guild (§7.31's way in: a human player's hero, the visitor
/// else the garrison hero, without a spell book).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Book {
    /// GENRLTXT 215, a question with the book's picture: Yes the book and the window, No nothing.
    Offered,
    /// GENRLTXT 214 below 500 gold, an OK box with the book's picture: no window.
    Poor,
}

/// What the host gives for the window a click asked ([`Screen::give_window`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Given {
    /// The fort's facts (at its opening, and again after a hire's purchase: the row's count).
    Fort(FortFacts),
    /// The guild's facts and the book's offer before it, if one is made.
    Guild(GuildFacts, Option<Book>),
    /// The Blacksmith's facts (E24 M7 T6a3).
    Smith(SmithFacts),
    /// The Skeleton Transformer's facts (E24 M7 T6a3).
    Transformer(TransformerFacts),
}

/// The fort's window open over the screen.
#[derive(Debug)]
pub(super) struct FortOpen<'a> {
    kit: WindowKit<'a>,
    /// The window.
    pub(super) fort: Fort,
    facts: FortFacts,
    /// Each row's creature's steps.
    steps: Vec<Steps>,
    /// The rows' counts set again by a purchase, drawn at the next step (the window is drawn
    /// whole only then: recorded, `fort-hire`'s count at the hire's close the old one).
    counts: Option<Vec<Row>>,
    /// Exit held by its key (it acts at the release).
    held: Option<u16>,
}

/// The guild open over the screen.
#[derive(Debug)]
pub(super) struct GuildOpen<'a> {
    kit: WindowKit<'a>,
    /// The window.
    pub(super) guild: Guild,
    facts: GuildFacts,
    held: Option<u16>,
}

/// A window open over the screen.
#[derive(Debug)]
pub(super) enum Opened<'a> {
    /// The fort's.
    Fort(Box<FortOpen<'a>>),
    /// The guild's.
    Guild(Box<GuildOpen<'a>>),
    /// The Blacksmith's (E24 M7 T6a3).
    Smith(Box<SmithOpen<'a>>),
    /// The Skeleton Transformer's (E24 M7 T6a3).
    Transformer(Box<TransformerOpen<'a>>),
}

/// What a window over the screen shows, for its host to draw: the dialog and its items' state, the
/// kingdom bar under the window's corner.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'s> {
    /// The window's dialog.
    pub dialog: &'s Dialog,
    /// What its items show.
    pub shown: &'s h3_ui::ui::Shown,
    /// The kingdom bar's layout.
    pub kingdom: &'s Dialog,
    /// Whether it covers the screen (the fort's, the guild's: the kingdom bar under its corner);
    /// else it stands over the town screen (the Blacksmith's, E24 M7 T6a3).
    pub whole: bool,
}

/// The open window's items' state and the button its key holds (it acts at the release).
pub(super) fn held_of<'o>(
    opened: &'o mut Opened<'_>,
) -> (&'o mut h3_ui::ui::Shown, &'o mut Option<u16>) {
    match opened {
        Opened::Fort(open) => (&mut open.fort.shown, &mut open.held),
        Opened::Guild(open) => (&mut open.guild.shown, &mut open.held),
        Opened::Smith(open) => (&mut open.smith.shown, &mut open.held),
        Opened::Transformer(open) => (&mut open.transformer.shown, &mut open.held),
    }
}

/// The button Enter or Escape (`escape`) presses over `opened`: the fort's and the guild's Exit;
/// the Blacksmith's Buy for Enter (none while it is disabled), its Cancel for Escape.
fn key_button(opened: &Opened<'_>, escape: bool) -> Option<u16> {
    match opened {
        Opened::Smith(open) => services::smith_key(open, escape),
        Opened::Fort(_) | Opened::Guild(_) => Some(fort::id::EXIT),
        Opened::Transformer(_) => None,
    }
}

/// The button under `point` over `opened` that ends it (the fort's and the guild's Exit, the
/// Blacksmith's Buy and Cancel, the Transformer's Cancel), none.
fn ending_at(opened: &Opened<'_>, point: [i32; 2]) -> Option<u16> {
    match opened {
        Opened::Fort(open) => open.fort.under(open.kit.kingdom, point),
        Opened::Guild(open) => open.guild.under(open.kit.kingdom, point),
        Opened::Smith(open) => open.smith.under(point),
        Opened::Transformer(open) => open.transformer.button_at(point),
    }
    .filter(|&item| {
        matches!(
            item,
            fort::id::EXIT | smith::id::BUY | smith::id::CANCEL | transformer::id::CANCEL
        )
    })
}

/// The kind of `opened` as the timelines' `top` names it.
const fn top_of(opened: &Opened<'_>) -> &'static str {
    match opened {
        Opened::Fort(_) => "fort",
        Opened::Guild(_) => "guild",
        Opened::Smith(_) => "smith",
        Opened::Transformer(_) => "transformer",
    }
}

/// The fort's Exit `disabled` or not (the hire's run).
fn exit_disabled(shown: &mut h3_ui::ui::Shown, disabled: bool) {
    shown.states.entry(fort::id::EXIT).or_default().disabled = disabled;
}

/// What a click on `building` of the view of a town of the faction's `creatures` asks with the
/// windows' art given (none: not modelled here): the fort's facts, the guild's, a dwelling's or a
/// horde's hire (a horde of `creatures.hordes`: (horde, creature index)); since E24 M7 T6a3 the
/// Blacksmith's with a `visitor` (none without: its box, [`super::Screen::left_box`]) and the
/// Skeleton Transformer's for the army of the bar `given`, since T8 (R2-4) each by the record's
/// roles (`creatures.smiths`, `creatures.transformer`). The forts, the guilds and the dwellings
/// stay the original's ids (`town_screen_proc`'s cases), the same in every faction: the town
/// table's pieces are by them.
pub(super) fn view_ask(
    building: u8,
    (visitor, given): (bool, Bar),
    creatures: &TownCreatures,
) -> Option<Ask> {
    if smith::sells(creatures, building) {
        visitor.then_some(Ask::Smith(building))
    } else if creatures.transformer == Some(building) {
        Some(Ask::Transformer(given))
    } else if FORTS.contains(&building) {
        Some(Ask::Fort)
    } else if GUILDS.contains(&building) {
        Some(Ask::Guild)
    } else if DWELLINGS.contains(&building) || creatures.hordes.iter().any(|&(h, _)| h == building)
    {
        Some(Ask::Hire(building))
    } else {
        None
    }
}

/// What `input` asks over the open window: a fort's row's press (left or right) its hire.
pub(super) fn ask(opened: &Opened<'_>, input: Input) -> Option<Ask> {
    if let Opened::Smith(open) = opened {
        return services::smith_ask(open, input);
    }
    if let Opened::Transformer(open) = opened {
        return services::transformer_ask(open, input);
    }
    let Opened::Fort(open) = opened else {
        return None;
    };
    let (Input::Click(point) | Input::RightPress(point)) = input else {
        return None;
    };
    let k = open
        .fort
        .hires((open.kit.kingdom, point), &open.facts.facts())?;
    open.facts.rows.get(k).map(|row| Ask::Hire(row.building))
}

impl<'a> Screen<'a> {
    /// The fort's or the guild's facts the host gave (its answer to [`Ask::Fort`], [`Ask::Guild`];
    /// after a hire's purchase over the fort the fort's again): the next click opens with them, or
    /// the open fort shows its rows' counts again.
    pub fn give_window(&mut self, given: Given) {
        // On another player's turn (E24 M8 T5b2c3b, `mage_guild_open` 0x5CE5E6: a human current
        // player's alone) no book is offered.
        self.given = Some(match given {
            Given::Guild(facts, Some(_)) if self.waiting => Given::Guild(facts, None),
            given => given,
        });
    }

    /// The windows' art of the town a switch shows given (E24 M7 T5d1: play's, its faction's; none:
    /// a click on these buildings not modelled, as [`super::Opening::windows`]'s).
    pub fn give_windows_kit(&mut self, kit: Option<WindowKit<'a>>) {
        self.opening.windows = kit;
    }

    /// A creature type's dialog ran modally at `t` over the hire (E24 M6 T9, design-m6 §6.57:
    /// `creature_dialog_run` 0x5F47F3 sets the shared frames' deadline 100 ms on).
    pub fn creature_ran(&mut self, t: u32) {
        self.deadline = t + h3_ui::stats::STEP_MS;
        self.line("due", format!("{}", self.deadline));
    }

    /// Whether a window whose own loop runs no procedure of the hire's dialog shows over it at `t`,
    /// as its host tells it (`on`: the no-room box, a creature dialog held, a description over the
    /// one that runs: `message_box`, `popup_run_held` 0x602A40; E24 M7 §7.105): the shared frames'
    /// deadline stands until it goes, the tick then overdue at once, as over the map
    /// (`crate::recruit`'s host) and after a question ([`Self::window_asks`]).
    pub fn hire_covered(&mut self, t: u32, on: bool) {
        if core::mem::replace(&mut self.over_hire, on) && !on {
            self.window_tick(t);
        }
    }

    /// The original's generator's state the windows draw from (E24 M7 T5c2: the fort's rows'
    /// groups, `rand()`'s): a recording's searched from its draws, play's the viewer's own.
    pub fn seed(&mut self, state: u32) {
        self.generator = state;
    }

    /// The generator's state now.
    #[must_use]
    pub const fn generator(&self) -> u32 {
        self.generator
    }

    /// The frames' deadline now (`frame_deadline`: a hire's host steps its cards when it moves).
    #[must_use]
    pub const fn deadline(&self) -> u32 {
        self.deadline
    }

    /// The window open over the screen, for its host to draw; none without one.
    #[must_use]
    pub fn window_open(&self) -> Option<Shown<'_>> {
        self.opened.as_ref().map(|opened| match opened {
            Opened::Fort(open) => Shown {
                dialog: &open.fort.dialog,
                shown: &open.fort.shown,
                kingdom: open.kit.kingdom,
                whole: true,
            },
            Opened::Guild(open) => Shown {
                dialog: &open.guild.dialog,
                shown: &open.guild.shown,
                kingdom: open.kit.kingdom,
                whole: true,
            },
            Opened::Smith(open) => Shown {
                dialog: &open.smith.dialog,
                shown: &open.smith.shown,
                kingdom: open.kit.kingdom,
                whole: false,
            },
            Opened::Transformer(open) => Shown {
                dialog: &open.transformer.dialog,
                shown: &open.transformer.shown,
                kingdom: open.kit.kingdom,
                whole: false,
            },
        })
    }

    /// What a click on `building` opens with the windows' art, the art given: since E24 M7 T8b a
    /// Dungeon's Portal of Summoning that holds a creature its hire, as a dwelling's
    /// (`town_screen_proc` 0x5D3BDC: `town_portal_hire` 0x5D2950, `recruit_dialog_init` over the
    /// garrison's army with the Portal's creature and count, then `town_screen_refresh` 0x5D3BE3;
    /// the fort's row's hire of it the same, design-m7 §7.36); an empty one's box is
    /// [`Screen::left_box`]'s.
    pub(super) fn windows_at(&self, building: u8) -> Option<(WindowKit<'a>, Ask)> {
        let facts = &self.opening.town.facts;
        let kit = self.opening.windows?;
        if facts.faction == super::DUNGEON && building == super::PORTAL && facts.portal.is_some() {
            return Some((kit, Ask::Hire(building)));
        }
        // Since E24 M7 T6e1 (design-m7 §7.65) the Shipyard's boat dialog (case 6, 0x5D36B4: no
        // owner, hero or spot test; the engine's 64 boats are no limit, ADV-QUIRK-32, so GENRLTXT
        // 52's box never shows) and a Conflux's Magic University for its student (none: its
        // description's box, [`Screen::left_box`]).
        if building == super::SHIPYARD {
            return Some((kit, Ask::Shipyard));
        }
        if facts.faction == super::CONFLUX && building == super::UNIVERSITY {
            return self.student().map(|bar| (kit, Ask::University(bar)));
        }
        // Since E24 M7 T6e2 (design-m7 §7.69) the tavern dialog: the Tavern of every faction and
        // a Castle's Brotherhood of the Sword (no owner, hero or turn test before it).
        if building == super::TAVERN
            || (facts.faction == super::CASTLE && building == super::BROTHERHOOD)
        {
            return Some((kit, Ask::Tavern));
        }
        // Since E24 M7 T6e4 (design-m7 §7.78) an Inferno's Castle Gate with a visitor (none: its
        // box, [`Screen::left_box`]).
        if super::gate::sends(facts, building) {
            return Some((kit, Ask::Gate));
        }
        // Since E24 M7 T6e3 (design-m7 §7.73) the market's window at the Marketplace, the Artifact
        // Merchants and the Freelancer's Guild ([`Screen::market_at`]).
        if let Some(page) = self.market_at(building) {
            return Some((kit, Ask::Market(page)));
        }
        let visitor = facts.visitor.hero.is_some();
        let given = self.transformer_bar();
        view_ask(building, (visitor, given), facts.creatures).map(|ask| (kit, ask))
    }

    /// A left click at `t` on `building` of the view (the click's hover and press run first): the
    /// fort's window, the guild (or the book's offer before it) with the host's facts, a hire the
    /// host's window ([`Self::open_hire`]).
    pub(super) fn open_view(
        &mut self,
        t: u32,
        (kit, ask): (WindowKit<'a>, Ask),
    ) -> Result<(), Unmodelled> {
        match (ask, self.given.take()) {
            (Ask::Fort, Some(Given::Fort(facts))) => {
                self.open_fort(t, kit, facts);
                Ok(())
            }
            (Ask::Guild, Some(Given::Guild(facts, None))) => {
                self.open_guild(t, kit, facts);
                Ok(())
            }
            (Ask::Guild, Some(Given::Guild(facts, Some(book)))) => {
                let (key, asks) = match book {
                    Book::Offered => (KEYS[0], true),
                    Book::Poor => (KEYS[1], false),
                };
                let text = self.opening.texts.text(key, &Args::new());
                let picture = Some(Picture::Of(ARTIFACT, SPELL_BOOK));
                let shows = if asks {
                    Shows::Ask {
                        text,
                        picture,
                        no: false,
                    }
                } else {
                    Shows::Message {
                        text,
                        picture,
                        at: [-1, -1],
                    }
                };
                // The guild waits for Yes (its facts kept); the poor box's OK opens nothing.
                if asks {
                    self.given = Some(Given::Guild(facts, None));
                }
                self.offer = true;
                self.show(
                    t,
                    Popup {
                        held: false,
                        shows,
                        ok: false,
                    },
                );
                Ok(())
            }
            (Ask::Hire(_), _) => {
                self.open_hire(t);
                Ok(())
            }
            (Ask::Shipyard, _) => {
                self.open_service(t, Window::Shipyard);
                Ok(())
            }
            (Ask::University(_), _) => {
                self.open_service(t, Window::University);
                Ok(())
            }
            (Ask::Tavern, _) => {
                self.open_service(t, Window::Tavern);
                Ok(())
            }
            (Ask::Gate, _) => {
                self.open_service(t, Window::Gate);
                Ok(())
            }
            (Ask::Market(_), _) => {
                self.open_market(t);
                Ok(())
            }
            (Ask::Smith(_), Some(Given::Smith(facts))) => {
                self.open_smith(t, kit, facts);
                Ok(())
            }
            (Ask::Transformer(_), Some(Given::Transformer(facts))) => {
                self.open_transformer(t, kit, facts);
                Ok(())
            }
            _ => Err(Unmodelled {
                at: t,
                what: String::from("a window without its facts"),
                window: None,
            }),
        }
    }

    /// The book's offer gone at `t` (its OK, Yes or No released): Yes the guild with the facts it
    /// kept; else nothing opened, the town screen refreshed (`town_screen_refresh` after
    /// `mage_guild_open`) and its hover at the mouse where it moved.
    pub(super) fn offer_gone(&mut self, t: u32, yes: bool) {
        self.offer = false;
        self.popup = None;
        if yes
            && let (Some(kit), Some(Given::Guild(facts, None))) =
                (self.opening.windows, self.given.take())
        {
            self.open_guild(t, kit, facts);
            return;
        }
        self.given = None;
        self.line("top", String::from("town"));
        self.cursor = Cursor {
            kind: ADVENTURE,
            frame: ARROW,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
        self.draw_view();
        self.hover_moved(t);
    }

    /// The fort's window of `facts` opened at `t` with `kit` (`fort_dialog_create`, shown at once):
    /// the deadline 100 ms on, each row's creature standing (group 2, frame 0).
    fn open_fort(&mut self, t: u32, kit: WindowKit<'a>, facts: FortFacts) {
        let fort = Fort::open(kit.fort, kit.icons, &facts.facts(), self.opening.texts);
        let steps = facts
            .frames
            .iter()
            .map(|frames| Steps::new(frames.clone(), false, 0))
            .collect();
        self.opened = Some(Opened::Fort(Box::new(FortOpen {
            kit,
            fort,
            facts,
            steps,
            counts: None,
            held: None,
        })));
        self.line("top", String::from("fort"));
        self.deadline = t + FORT_STEP_MS;
        self.line("due", format!("{}", self.deadline));
        self.creatures_seen();
        self.changed(t);
    }

    /// The guild of `facts` opened at `t` with `kit` (`mage_guild_open`, shown at once), the
    /// cursor the arrow at the mouse (after the offer's box).
    fn open_guild(&mut self, t: u32, kit: WindowKit<'a>, facts: GuildFacts) {
        let guild = Guild::open(kit.guild, &facts.facts());
        self.opened = Some(Opened::Guild(Box::new(GuildOpen {
            kit,
            guild,
            facts,
            held: None,
        })));
        self.line("top", String::from("guild"));
        if self.cursor.kind == DEFAULT {
            self.cursor = Cursor {
                kind: ADVENTURE,
                frame: ARROW,
                at: drawn_at(self.opening.bugs, self.pointer),
            };
            self.cursor_line(t);
        }
        self.changed(t);
    }

    /// The Shipyard's boat dialog or the Magic University's (`window`) opened at `t` over the
    /// screen (E24 M7 T6e1, design-m7 §7.65): the host's, the town's procedure held, its frames'
    /// deadline kept (the boat steps on it, [`Self::window_tick`]: recorded, `shipyard-build`'s
    /// steps at the town's deadline, then every 100 ms), the cursor kept (neither sets one).
    pub(super) fn open_service(&mut self, t: u32, window: Window) {
        self.window = Some(window);
        self.line("top", String::from(window.top()));
        self.changed(t);
    }

    /// The Magic University's student (`town_university_open` 0x5D2DA0): the garrison hero when
    /// the upper bar's selection stands ([`Self::upper_chosen`]), else the visitor, else the
    /// garrison hero; none without a hero. Of another player's hero none (T6E-4, design-m7 §7.99):
    /// the original teaches an ally's too, the engine the viewer's own alone (E10 decision 24), so
    /// the viewer's own hero is taken where one is, else the description's box shows.
    pub(super) fn student(&self) -> Option<Bar> {
        self.own_bar(self.opening.town.facts.garrison.hero.is_some())
    }

    /// The bar the University and the Transformer serve, one rule in the original (0x5D2DA0,
    /// 0x5D2F90): the visitor's, else the upper (when it has what they serve: `upper`), the upper
    /// one's while its selection stands; a bar of another player's never (T6E-4, design-m7 §7.99),
    /// none without one of the viewer's own. The three trades' is the visitor alone
    /// ([`Self::served`]).
    pub(super) fn own_bar(&self, upper: bool) -> Option<Bar> {
        let facts = &self.opening.town.facts;
        let upper = upper && !facts.foreign(Bar::Upper);
        if self.served() && !(upper && self.upper_chosen()) {
            Some(Bar::Lower)
        } else {
            upper.then_some(Bar::Upper)
        }
    }

    /// Whether the upper bar's selection stands: a stack's or the portrait's, whichever slot (the
    /// screen's +0x12C equal to +0x11C, its slot +0x130 not read: 0x5D2E10 to 0x5D2E22 the
    /// University's, 0x5D2FF0 to 0x5D3005 the Transformer's; T6E-1).
    pub(super) fn upper_chosen(&self) -> bool {
        self.selected.is_some_and(|(bar, _)| bar == Bar::Upper) || self.portrait == Some(Bar::Upper)
    }

    /// A hire opened at `t` (the host's dialog, [`Window::Hire`]): over the town screen or the
    /// fort's window, its tick the frames' deadline's from 100 ms on, the default cursor (frame 0)
    /// where the cursor is drawn.
    pub(super) fn open_hire(&mut self, t: u32) {
        self.window = Some(Window::Hire);
        self.over_hire = false;
        self.deadline = t + h3_ui::stats::STEP_MS;
        self.line("due", format!("{}", self.deadline));
        self.line("top", String::from("hire"));
        if (self.cursor.kind, self.cursor.frame) != (DEFAULT, 0) {
            self.cursor = Cursor {
                kind: DEFAULT,
                frame: 0,
                at: self.cursor.at,
            };
            self.cursor_line(t);
        }
        self.changed(t);
    }

    /// The hire closed at `t`, its purchase taken (`took`: the host gave the facts after it): over
    /// the fort the fort again with the row's count from the host's fort facts and the town's facts
    /// after it taken under it; over the town screen the town the topmost, its facts after it, the
    /// view drawn again (`town_screen_refresh`) and its hover at the mouse where it moved; the frame
    /// steps due.
    pub(super) fn hire_closed(&mut self, t: u32, took: bool) -> Result<(), Unmodelled> {
        if took {
            self.take_after(t, "a hire's purchase")?;
        }
        if let Some(Opened::Fort(mut open)) = self.opened.take() {
            if took && let Some(Given::Fort(facts)) = self.given.take() {
                open.counts = Some(facts.rows.clone());
                open.facts.rows = facts.rows;
            }
            exit_disabled(&mut open.fort.shown, false);
            // The fort's hover at the mouse after the hire (recorded: `fort-right`'s Close at a
            // row's area named its creature at once).
            let mut opened = Opened::Fort(open);
            self.window_hover(t, &mut opened, self.pointer);
            self.opened = Some(opened);
            self.line("top", String::from("fort"));
            self.changed(t);
            self.creatures_seen();
            return Ok(());
        }
        self.line("top", String::from("town"));
        self.draw_view();
        self.hover_moved(t);
        self.step_due(t);
        Ok(())
    }

    /// The fort's frame steps due by `t` (its procedure's, at each message and each millisecond):
    /// the deadline moved on by 100 ms or by the lateness, each row's creature stepped from the
    /// shared generator in the rows' order, the window drawn.
    pub(super) fn fort_due(&mut self, t: u32) {
        let Some(Opened::Fort(open)) = &mut self.opened else {
            return;
        };
        let mut stepped = false;
        if t >= self.deadline
            && let Some(rows) = open.counts.take()
        {
            for (k, row) in rows.iter().enumerate() {
                open.fort.count_again(k, row, self.opening.texts);
            }
        }
        while t >= self.deadline {
            self.deadline += (t - self.deadline).max(FORT_STEP_MS);
            for (k, steps) in open.steps.iter_mut().enumerate() {
                steps.step_with(&mut self.generator);
                open.fort.show_creature(k, [steps.group, steps.frame]);
            }
            stepped = true;
        }
        if stepped {
            self.line("due", format!("{}", self.deadline));
            self.changed(t);
        }
    }

    /// The fort's rows' creatures, `group frame` by row (the recordings' `creatures`), told where
    /// they changed since last told while the fort's window is the topmost (the recordings read
    /// them only then: a step in the millisecond a hire opens shows at its close).
    pub(super) fn creatures_seen(&mut self) {
        let Some(Opened::Fort(open)) = &self.opened else {
            return;
        };
        if self.window.is_some() || self.popup.is_some() {
            return;
        }
        let value = open
            .steps
            .iter()
            .map(|s| format!("{} {}", s.group, s.frame))
            .collect::<Vec<_>>()
            .join(" ");
        let told = self
            .lines
            .iter()
            .rev()
            .find(|(_, kind, _)| kind == "creatures")
            .map(|(_, _, v)| v.as_str());
        if told != Some(value.as_str()) {
            self.line("creatures", value);
        }
    }

    /// An input at `t` over the open window (`fort_dialog_proc`, `mage_guild_dialog_proc`): the
    /// mouse's moves its hover; a click its hover first, then Exit the window's end, a fort's row
    /// its hire (asked first: [`ask`]), a guild's spell its box; a right press on a fort's row its
    /// hire, on a guild's spell its held box, its release the box gone; Enter or Escape Exit
    /// pressed, the window's end at the release, over a box its OK. The rest is not modelled.
    pub(super) fn window_input(
        &mut self,
        t: u32,
        input: Input,
        mut opened: Opened<'a>,
    ) -> Result<(), Unmodelled> {
        let refused = |what: &str| Unmodelled {
            at: t,
            what: String::from(what),
            window: None,
        };
        if let Input::Pointer(point)
        | Input::Click(point)
        | Input::Press(point)
        | Input::Release(point)
        | Input::RightPress(point)
        | Input::RightRelease(point) = input
        {
            self.pointer = point;
        }
        // A guild's box over it (since E24 M7 T5d1 play's notice over either; since T6a3 the
        // Blacksmith's machine's held box): its release or its OK's key closes it.
        if let Some(popup) = &self.popup {
            let (held, ok) = (popup.held, popup.ok);
            let top = top_of(&opened);
            match input {
                Input::RightRelease(_) if held => self.window_box_gone(t, top),
                // The right button beside a box's picture does nothing, as over the town (E24 L12).
                Input::Pointer(_)
                | Input::Click(_)
                | Input::Press(_)
                | Input::Release(_)
                | Input::RightPress(_)
                | Input::RightRelease(_) => {}
                Input::KeyDown(Key::Return | Key::Escape) if !held => {
                    if !ok {
                        self.samples.press();
                    }
                    self.popup = self.popup.take().map(|p| Popup { ok: true, ..p });
                    self.changed(t);
                }
                Input::KeyUp(Key::Return | Key::Escape) if ok => self.window_box_gone(t, top),
                _ => {
                    self.opened = Some(opened);
                    return Err(refused("that input over the window's box"));
                }
            }
            self.opened = Some(opened);
            return Ok(());
        }
        let ends: Option<u16> = match input {
            Input::Pointer(point) => {
                self.window_hover(t, &mut opened, point);
                None
            }
            Input::KeyDown(key @ (Key::Return | Key::Escape)) => {
                if let Some(button) = key_button(&opened, key == Key::Escape) {
                    let (shown, held) = held_of(&mut opened);
                    if held.is_none() {
                        self.samples.press();
                    }
                    *held = Some(button);
                    shown.states.entry(button).or_default().pressed = true;
                    self.changed(t);
                }
                None
            }
            Input::KeyUp(Key::Return | Key::Escape) => {
                if let Some(button) = held_of(&mut opened).1.take() {
                    return self.window_button(t, opened, (button, false));
                }
                None
            }
            // A press on a button is its hold's ([`super::held`], E24 M7 T9): here the rest's.
            Input::Click(point) | Input::Press(point) => {
                self.window_hover(t, &mut opened, point);
                let ending = ending_at(&opened, point);
                if ending.is_none() {
                    self.window_press(t, &mut opened, point, false);
                }
                ending
            }
            Input::RightPress(point) => {
                // The mouse moves there first: its hover (recorded: `fort-right`'s status text).
                self.window_hover(t, &mut opened, point);
                self.window_press(t, &mut opened, point, true);
                None
            }
            // The release of a press that acted at once, a right press's that showed nothing (the
            // Transformer's empty slot).
            Input::Release(_) | Input::RightRelease(_) => None,
            _ => {
                self.opened = Some(opened);
                return Err(refused("that input over the window"));
            }
        };
        // Over the fort a hire's Exit disabled while it runs (state 14, drawn so by the step of the
        // press's message: recorded, `fort-right`'s 600).
        if self.window == Some(Window::Hire)
            && let Opened::Fort(open) = &mut opened
        {
            exit_disabled(&mut open.fort.shown, true);
        }
        match ends {
            Some(button) => self.window_button(t, opened, (button, true)),
            None => {
                self.opened = Some(opened);
                Ok(())
            }
        }
    }

    /// The window's `button` acted at `t` (`clicked`: by a click, else at its key's release): the
    /// fort's and the guild's Exit their end; the Blacksmith's Cancel its end, Buy its end and the
    /// purchase's box; the Transformer's Cancel its end.
    ///
    /// # Errors
    /// The Transformer's given army changed without the facts after it.
    fn window_button(
        &mut self,
        t: u32,
        opened: Opened<'a>,
        (button, clicked): (u16, bool),
    ) -> Result<(), Unmodelled> {
        match opened {
            Opened::Smith(open) => self.smith_end(t, &open, (button == smith::id::BUY, clicked)),
            Opened::Fort(_) | Opened::Guild(_) => self.window_end(t, clicked),
            Opened::Transformer(open) => return self.transformer_end(t, open),
        }
        Ok(())
    }

    /// The hover at `point` at `t` over `opened`: the screen changed when its status text did.
    pub(super) fn window_hover(&mut self, t: u32, opened: &mut Opened<'a>, point: [i32; 2]) {
        let texts = self.opening.texts;
        let changed = match opened {
            Opened::Fort(open) => {
                let facts = open.facts.facts();
                open.fort.hover((open.kit.kingdom, point), &facts, texts)
            }
            Opened::Guild(open) => {
                let facts = open.facts.facts();
                open.guild.hover((open.kit.kingdom, point), &facts, texts)
            }
            Opened::Smith(open) => open.smith.hover(point, &open.facts.machine, texts),
            Opened::Transformer(open) => open.transformer.hover(point, texts),
        };
        if changed {
            self.changed(t);
        }
    }

    /// A press at `point` at `t` over `opened` (`right`: the right button's): a fort's row's hire
    /// (the host's, asked first: [`ask`]); a guild's slot its box (an OK box, held for the right
    /// button: the spell's description with its picture, the Aurora's text); nothing else.
    fn window_press(&mut self, t: u32, opened: &mut Opened<'a>, point: [i32; 2], right: bool) {
        match opened {
            Opened::Fort(open) => {
                if open
                    .fort
                    .hires((open.kit.kingdom, point), &open.facts.facts())
                    .is_some()
                {
                    self.open_hire(t);
                }
            }
            Opened::Guild(open) => {
                let facts = open.facts.facts();
                let texts = self.opening.texts;
                let shows = match open.guild.press((open.kit.kingdom, point), &facts) {
                    Some(guild::Shows::Aurora) => Shows::Message {
                        text: guild::aurora_text(facts.faction, texts),
                        picture: None,
                        at: [-1, -1],
                    },
                    Some(guild::Shows::Spell(n)) => Shows::Message {
                        text: texts.text(&format!("spell-text.{n}"), &Args::new().context("none")),
                        picture: Some(Picture::Of(SPELL, i32::from(n))),
                        at: [-1, -1],
                    },
                    None => return,
                };
                self.window_box(
                    t,
                    Popup {
                        held: right,
                        shows,
                        ok: false,
                    },
                );
            }
            Opened::Smith(open) => {
                if let Some(popup) = services::smith_press(open, point, right, self.opening.texts) {
                    self.window_box(t, popup);
                }
            }
            Opened::Transformer(open) => self.transformer_press(t, open, point, right),
        }
    }

    /// The guild's box shown at `t`: the message box the topmost, its cursor (none while held).
    pub(super) fn window_box(&mut self, t: u32, popup: Popup) {
        self.put_box(popup);
        self.line("top", String::from("message"));
        self.cursor = Cursor {
            kind: DEFAULT,
            frame: 0,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
    }

    /// The box over the window gone at `t` (the guild's; since E24 M7 T5d1 play's notice over
    /// either; since T6a3 the Blacksmith's), `top` the window's kind: the window the topmost, the
    /// arrow at the mouse.
    fn window_box_gone(&mut self, t: u32, top: &str) {
        self.popup = None;
        self.line("top", String::from(top));
        self.cursor = Cursor {
            kind: ADVENTURE,
            frame: ARROW,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
    }

    /// The window's end at `t` (its Exit; `clicked`: by a click, else by its key): the town the
    /// topmost, the view drawn again (`town_screen_refresh`), after a click the town's hover at the
    /// mouse where it moved since its last (recorded: `fort-exit`'s and `guild-exit`'s status bar
    /// emptied over the town's Exit; after Enter none, `fort-portal`'s mouse over a building
    /// left it unhovered and the opening click's text shown); the frame steps due follow in the
    /// millisecond's clock.
    fn window_end(&mut self, t: u32, clicked: bool) {
        self.opened = None;
        self.given = None;
        self.line("top", String::from("town"));
        self.draw_view();
        if clicked {
            self.hover_moved(t);
        }
        self.changed(t);
    }
}

#[cfg(test)]
mod tests;
