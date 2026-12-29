//! The hero screen hosted in play (E24 M6 T3c1b, `docs/epics/E24-design-m6.md` §6.11;
//! `MCL-STUB-7` narrowed): the viewer's hero's screen (`hero_screen_show` 0x4E1800) drawn from
//! the engine's view over the map as a hosted dialog (`crate::dialogs::host`, the map still under
//! it) in place of its notice: asked of the host by the selected hero's slot in the hero list or
//! the selected hero clicked on the map (`h3_map_view::timeline::Loop::hero_asked`), or opened
//! over the army dialog by its portrait (`crate::army_play`, without Dismiss: the original's
//! `hero_screen_no_dismiss`). On T3c1a's model (`h3_map_view::hero::Open`, design §6.10): each of
//! its commands the session's management command (`Session::manage`) with the screen given the
//! engine's view again (`Open::refresh`; TRAPS, "A hosted window reads the engine's projection"),
//! the windows it opens laid out over it (`h3_map_view::hero::child`: a box, the creature dialog,
//! the split dialog, a listed hero's quick view), a kingdom row another hero's screen
//! (`Open::show`); Exit (Enter, Escape) closes it, and Dismiss's yes closes it and then plays the
//! engine's `Dismiss` (`hero_screen_show` 0x4E19C2, `hero_leave_game`), the host telling the map
//! the hero gone (`h3_map_view::reach::TownAfter::dismissed`).
//!
//! - **No freeze for loading content** (the epic's decision): the screen's fonts and the pictures
//!   it shows are decoded as it opens, before its first frame; a window over it decodes its own as
//!   it opens, before it is drawn.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, the left button's
//!   press and release (Shift as the keys left it), the right button's (`Key::RightButton`),
//!   Enter, Escape, Backspace and the hotkeys L, T, B, D and Q as the original's scan codes, typed
//!   characters into the split dialog's edit (the window's text input on while it shows).
//! - **The cursor** (`dialogs::host`'s arrow): the default cursor's under a box or the creature
//!   dialog's question, none under a held popup.
//! - **A visitor's Dismiss** (§6.6): the host names the viewer's heroes standing on a town's
//!   entrance at the opening (`h3_map_view::town::played::visiting`): the screen's moves move no
//!   hero on the map.
//! - **The artifacts' moves** (E24 M6 T3c2b2, design §6.14; `MCL-STUB-105` lifted): with a session
//!   that reads them (`Session::artifact_moves`) a worn or carried artifact is picked up onto the
//!   cursor, dropped, swapped and refused as `h3-map-view hero` plays them (T3c2a, §6.12), the
//!   screen drawn from the session's reads while one is held (`Session::artifact_held`: the
//!   host's answer to `GameQuery::Held`), each drop one management command (a drop's question in SoD
//!   asked once per player and combination, T3c2b1: the session keeps the player's memory,
//!   `Session::combinations`, `remember`); at the close (Exit's, and before Dismiss's dismissal)
//!   a held artifact stays where it was picked up, but in the original's profile, which gives it
//!   back by the engine's move (E24 M6 T9, design §6.57). The cursor is the held artifact's
//!   (`mouse_set_cursor(artifact, 4)`, [`HeroScreen::artifact`]) while nothing shows over the
//!   screen.
//!
//! - **The Spell Book** (E24 M6 T5c2, design-m6 §6.22; `MCL-STUB-104` lifted): its left press
//!   asks the session for the hero's book (`Session::book`, without waiting: a server's answer
//!   polled at the host's passes, a press or a key before it drops it) and opens it over the
//!   screen (`hero::Open::open_book`, the kind 2), modal, its keys the window's table's
//!   (`crate::book_play::scan`), its cursor the book's; the book's memory the session's
//!   (`Session::book_memory`, shared with the cast button's book), given back at the screen's
//!   close (`keep_book`). Since E24 M6 T9 (design-m6 §6.58) its turns play their clips as the cast
//!   button's (`crate::page_turn`).
//!
//! *Provisional* (the agent's): an engine's refusal of a move is told in play's report and the
//! screen drawn again from the view as it is; the session's error closes the screen (told). The
//! screen opens and closes without a fade, as the army dialog (not recorded in play).

use h3_formats::lod::LodArchive;
use h3_map_view::art::MapArt;
use h3_map_view::batch::Batch;
use h3_map_view::book::{Book, Over};
use h3_map_view::creature::{self, Sources};
use h3_map_view::finds::Gain;
use h3_map_view::hero::{self, Answer, Child, Held, Kit, Open, Opening, Portraits};
use h3_map_view::keys::Keys;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::played;
use h3_protocol::wire::game::{AllyHero, GameCommand, GameManifest, GameObservation, Manage};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::book::Memory as BookMemory;
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::creature::popup;
use crate::creature_steps::Clock;
use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Hands, Input, Telling};
use crate::hero::BoxParts;
use crate::page_turn::Turns;
use crate::paint::Painter;
use crate::window::Session;

/// The keys the screen takes by the original's scan codes: Enter, Escape (Exit's), Backspace (the
/// split dialog's edit) and the hotkeys L (Loose), T (Tight), B (Tactics), D (Dismiss), Q (the
/// Quest Log) (design §6.6).
fn scan_of(key: Key) -> Option<u8> {
    Some(match key {
        Key::Return => RETURN,
        Key::Escape => ESCAPE,
        Key::BackSpace => BACKSPACE,
        Key::L => 0x26,
        Key::T => 0x14,
        Key::B => 0x30,
        Key::D => 0x20,
        Key::Q => 0x10,
        _ => return None,
    })
}

/// What the hosted screen is laid out and drawn with: the map client's layout and archives, the
/// battle's asset tables, the view's art (the portraits, a find's picture, the quick view's), the
/// catalogue, the game's manifest, the viewer's heroes on a town's entrance (their Dismiss off),
/// the map's kind (SoD's or before), whether Dismiss is off for every hero (the army dialog's
/// portrait), the viewer's colour, the profile and whether the screen shows on another player's
/// turn (E24 M8 T5b2c3a, design-m8 §8.25: [`hero::Screen::waiting`]); since E24 M6 T5c2 the
/// window's table of keys (the spell book's, `crate::book_play::scan`).
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub art: &'a ViewArt,
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub visitors: &'a [u16],
    pub sod: bool,
    pub no_dismiss: bool,
    pub player: u8,
    pub bugs: Bugs,
    pub waiting: bool,
    pub keys: &'a Keys,
}

impl<'a> Fixed<'a> {
    /// What the boxes over the screen are laid out from.
    pub(crate) const fn parts(&self) -> BoxParts<'a> {
        (
            self.archives,
            &self.layout.message,
            self.art,
            self.catalogue,
        )
    }
}

/// What a specialist's Upgrade `command` will cost the viewer (E24 M6, design-m6 §6.71): the map's
/// resource bar less its price, told as the engine takes it (`Dialog::enlisted`; the original draws
/// the bar again only at the window's close, a slip as a boat's from afar: MCL-Q287 (b)); nothing for
/// another command and in the original's profile.
pub(crate) fn price_of(s: &dyn Session, command: &GameCommand, bugs: Bugs) -> Option<Gain> {
    let GameCommand::Manage {
        manage: Manage::Upgrade { hero, slot, .. },
    } = *command
    else {
        return None;
    };
    let view = s.view().filter(|_| bugs == Bugs::Fixed)?;
    let upgrade = creature::specialty(s.rules(), &view, (hero, slot).into())?;
    let mut gain = Gain::default();
    for (resource, amount) in upgrade.price {
        *gain.resources.get_mut(usize::from(resource))? = -i32::try_from(amount).ok()?;
    }
    Some(gain)
}

/// The viewer's heroes of `view` on a town's entrance by the map's art `map`, whose screens disable
/// Dismiss whoever opened them ([`Fixed::visitors`]; `hero_screen_refresh` tests the tile of each
/// hero it shows, 0x4E1A6B to 0x4E1A7A).
pub(crate) fn visitors(view: &GameObservation, map: &MapArt) -> Vec<u16> {
    (view.adventure.heroes.iter())
        .filter(|h| h.owner == view.adventure.viewer)
        .filter(|h| played::visiting(view, map, h.id))
        .map(|h| h.id)
        .collect()
}

/// The sources of `fixed` and the session's rules.
fn sources<'b>(fixed: &'b Fixed<'_>, s: &'b dyn Session) -> Sources<'b> {
    Sources {
        manifest: fixed.manifest,
        rules: s.rules(),
        tables: fixed.tables,
        catalogue: fixed.catalogue,
    }
}

/// The session's view now, with the ally's hero `ally` its town's answer tells laid in (E24 M7 T9:
/// [`h3_map_view::town::played::lay_in`]).
fn view(s: &dyn Session, ally: Option<&Ally>) -> Result<GameObservation, String> {
    let mut view = s.view().ok_or("the session gives no view")?;
    if let Some((town, ally)) = ally {
        played::lay_in(&mut view, *town, ally);
    }
    Ok(view)
}

/// The session's reads of hero `hero` with its artifact `held` on the cursor
/// (`Session::artifact_held`): its view as if the artifact were off the hero.
fn without(s: &dyn Session, hero: u16, held: &Held) -> Result<crate::held::Read, String> {
    s.artifact_held((hero, hero), held, &[]).ok_or_else(|| {
        format!(
            "the session reads no hero {hero} without its artifact at {:?}",
            held.place
        )
    })
}

/// `named`, a window opened over a hero screen or the meeting, with the quests it lists when it is
/// the quest log (E24 L9).
pub(crate) fn quests_named(named: String, child: Option<&Child>) -> String {
    match child {
        Some(Child::Quests(log)) => format!("{named} ({})", log.quests().len()),
        _ => named,
    }
}

/// An ally's hero on the bars of the town, as the town's screen told it (E24 M7 T9, design-m7
/// §7.93; TWN-VEW-009).
pub(crate) type Ally = (u16, AllyHero);

/// The screen of hero `hero` in the session's view and its window laid out (the module's
/// documentation); with the artifact `held` on the cursor (T3c2b2, design §6.14) the session's
/// reads of the engine (`Session::artifact_held`): the hero without it, the positions that take
/// it lit, the backpack's refusal and, in SoD, what a drop does on each position. The ally's hero
/// `ally` (E24 M7 T9) is shown as its town's answer tells it, every change of it disabled as on
/// another player's turn (`hero_screen_refresh` 0x4E2107's): the engine refuses them all
/// (GAM-TEM-003; `MCL-QUIRK-200`, MCL-Q330 (a): the original's screen tests the current player
/// alone).
fn shown(
    fixed: &Fixed<'_>,
    s: &dyn Session,
    (hero, ally): (u16, Option<&Ally>),
    held: Option<&Held>,
) -> Result<(hero::Screen, MessageBox), String> {
    let sources = sources(fixed, s);
    let portraits = Portraits {
        large: &fixed.art.status.portraits,
        small: &fixed.art.lists.portraits,
    };
    let visiting = fixed.no_dismiss || fixed.visitors.contains(&hero);
    let (view, read) = match held {
        Some(held) => {
            let read = without(s, hero, held)?;
            (read.view, Some((read.takes, read.refusal, held)))
        }
        None => (view(s, ally)?, None),
    };
    let mut screen = hero::of(
        &sources,
        &view,
        hero,
        (&fixed.layout.hero, portraits, visiting),
    )
    .ok_or_else(|| format!("no hero screen of hero {hero} in the view"))?;
    // Every row of the list over a meeting, an army dialog or a garrison's exchange takes its
    // hero's changes, as the engine does (GAM-MAN-001; E24 M6 T9, design §6.60).
    // An ally's garrison hero's none: an exploit of the original's screen (`MCL-QUIRK-200`).
    screen.waiting = fixed.waiting || ally.is_some_and(|(_, ally)| ally.hero == hero);
    if !fixed.sod {
        // The combinations' questions are SoD's (the game's +0x1F698 from 2 on, 0x4DDC13): before
        // it a worn combination's or part's right press its description alone (E24 M6 T8, R2-4).
        screen.asks = [None; hero::POSITIONS];
    }
    if let Some((takes, refusal, held)) = read {
        screen.lit = crate::held::lit(&takes, held, &screen.positions);
        screen.refusal = refusal;
        if fixed.sod {
            screen.dropped = hero::dropped(&sources, &screen.artifacts, held.artifact);
        }
    }
    let window = hero::layout(
        &fixed.layout.hero,
        &screen,
        (fixed.player, fixed.sod),
        fixed.catalogue,
    );
    Ok((screen, window))
}

/// The hero screen of one hero at a time: what it is drawn with, the screen and its windows, the
/// assets it decoded, the creature dialog's question and the descriptions' pictures' sizes, Shift
/// and the mouse as the inputs left them (Ctrl too, the spell book's keys), the hero shown, whether
/// the spell book's facts are asked, whether its drawing changed, whether it closed and the hero
/// the engine dismissed at its close, whether a command was played in it (E24 M7 T6d4: the town
/// screen's facts after it at its close), its creature dialog's creature's clock, the lines it tells
/// play's report, the press samples its
/// inputs started not taken yet (E24 M7 T8b: taken from the model after each input, so a window
/// closed by a later one keeps its press's).
pub(crate) struct HeroScreen<'a> {
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    question: MessageBox,
    sizes: [[i32; 2]; 2],
    hands: Hands,
    hero: u16,
    /// The ally's hero it was opened on (E24 M7 T9), none for the viewer's own.
    ally: Option<Ally>,
    book_asked: bool,
    /// The biography the map gives the hero shown is asked and has not come (E24 L5).
    biography_asked: bool,
    /// Its spell book's turns' clips (E24 M6 T9, `crate::page_turn`).
    turns: Turns,
    changed: bool,
    /// What the last Upgrade made cost, not told yet (E24 M6, `price_of`).
    paid: Option<Gain>,
    closed: bool,
    dismissed: Option<u16>,
    moved: bool,
    creature: Clock,
    lines: Vec<String>,
    heard: Vec<String>,
}

impl<'a> HeroScreen<'a> {
    /// The screen of the viewer's hero `hero` in the session's view, laid out with `fixed` and its
    /// assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no screen of the hero in it, or an asset that does not decode.
    pub(crate) fn open(s: &dyn Session, fixed: Fixed<'a>, hero: u16) -> Result<Self, String> {
        Self::open_told(s, fixed, hero, None)
    }

    /// [`Self::open`], for an ally's hero on a town's bars with what the town's answer tells of it
    /// (`ally`: E24 M7 T9, design-m7 §7.93; none the viewer's own).
    ///
    /// # Errors
    /// As [`Self::open`]'s.
    pub(crate) fn open_told(
        s: &dyn Session,
        fixed: Fixed<'a>,
        hero: u16,
        ally: Option<Ally>,
    ) -> Result<Self, String> {
        let mut batch = Batch::default();
        let layout = fixed.layout;
        let described = [&layout.stats.morale_described, &layout.stats.luck_described];
        for name in [&layout.message.font, &layout.message.caption_font]
            .into_iter()
            .chain(described)
        {
            decode(&mut batch, fixed.archives, name)?;
        }
        let sizes = described.map(|d| {
            batch.sprite(&d.to_ascii_uppercase()).map_or([0, 0], |s| {
                [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
            })
        });
        let question = {
            let font = |n: &str| {
                batch
                    .font(&n.to_ascii_uppercase())
                    .ok_or_else(|| format!("{n}: not decoded"))
            };
            let fonts = (
                font(&layout.message.font)?,
                font(&layout.message.caption_font)?,
            );
            creature::question(
                &layout.message,
                fonts,
                fixed.catalogue,
                (fixed.player, fixed.bugs),
            )
        };
        let (screen, window) = shown(&fixed, s, (hero, ally.as_ref()), None)?;
        // The Spell Book's book with the session's memory (E24 M6 T5c2, design-m6 §6.22).
        let book = s
            .book_memory()
            .unwrap_or_else(|| BookMemory::new(fixed.bugs));
        let mut open = Open::new(window, screen, Memory::new(fixed.bugs))
            .with_combinations(s.combinations())
            .with_spell_book(book);
        if s.artifact_moves() {
            open = open.with_artifact_moves();
        }
        let mut opened = Self {
            fixed,
            open,
            batch,
            question,
            sizes,
            hands: Hands::default(),
            hero,
            ally,
            book_asked: false,
            biography_asked: true,
            turns: Turns::default(),
            changed: true,
            paid: None,
            closed: false,
            dismissed: None,
            moved: false,
            creature: Clock::default(),
            lines: vec![format!("the hero screen of hero {hero} opened")],
            heard: Vec::new(),
        };
        opened.decode_shown()?;
        Ok(opened)
    }

    /// The mouse and the modifiers as the window that opens it over itself had them (E24 M6 T8,
    /// R3-7): a press before any move is at the mouse, with the Shift held.
    pub(crate) const fn handed(mut self, hands: Hands) -> Self {
        self.hands = hands;
        self
    }

    /// The assets of what the screen shows decoded (a window over it as it opens).
    fn decode_shown(&mut self) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        decoded::draws(
            &mut self.batch,
            self.fixed.archives,
            &draws,
            self.fixed.bugs,
        )
    }

    /// `answer` played through at the host's `now`: a window laid out over the screen and its
    /// assets decoded, a command played by the session and the screen given the engine's view
    /// again, another hero's screen shown, the close (Dismiss's with the engine's dismissal).
    fn play(&mut self, s: &mut dyn Session, mut answer: Answer, now: u64) -> Result<(), String> {
        let texts = self.fixed.catalogue;
        loop {
            answer = match answer {
                Answer::Nothing => return Ok(()),
                Answer::Changed => {
                    self.changed = true;
                    return Ok(());
                }
                // The Spell Book's press (E24 M6 T5c2): the book's facts asked of the session.
                Answer::Open(Opening::Book) => {
                    self.book_asked = true;
                    return self.ask_book(s);
                }
                // An artifact picked up or put back (T3c2b2): the hero without the held one.
                Answer::Refresh => {
                    let shows = (self.hero, self.ally.as_ref());
                    let (screen, window) = shown(&self.fixed, &*s, shows, self.open.held())?;
                    self.open.refresh(window, screen, texts);
                    self.decode_shown()?;
                    self.changed = true;
                    return Ok(());
                }
                Answer::Open(opening) => {
                    // The hero without the artifact held (E24 M6 T8, R2-7: `hero_remove_artifact`
                    // at the pick-up): its creature dialog's numbers without it.
                    let view = match self.open.held() {
                        Some(held) => without(&*s, self.hero, held)?.view,
                        None => view(s, self.ally.as_ref())?,
                    };
                    let fixed = self.fixed;
                    let sources = sources(&fixed, &*s);
                    let parts = fixed.parts();
                    let whose = (fixed.player, fixed.bugs);
                    let told = |told: &hero::Told, style: Style| {
                        crate::hero::told_box(parts, (told, style), whose)
                    };
                    let asks = |upgrade: &creature::Upgrade| {
                        crate::hero::upgrade_box(parts, upgrade, whose).ok()
                    };
                    let kit = Kit {
                        sources: &sources,
                        stats: &fixed.layout.stats,
                        sizes: self.sizes,
                        question: &self.question,
                        upgrade: &asks,
                        split: &fixed.layout.split,
                        quests: &fixed.layout.quest_log,
                        quick: (&fixed.layout.hero_quick_view, &fixed.art.status),
                        told: &told,
                        player: fixed.player,
                    };
                    let named = format!("{opening:?}");
                    let child = hero::child(&mut self.open, &kit, &view, opening);
                    let named = quests_named(named, child.as_ref());
                    self.lines.push(format!(
                        "the hero screen opened {named}{}",
                        if child.is_some() {
                            ""
                        } else {
                            ": not laid out"
                        }
                    ));
                    let answer = self.open.give(child, texts);
                    self.decode_shown()?;
                    self.changed = true;
                    answer
                }
                Answer::Command(command) => {
                    self.managed(s, vec![command], now)?;
                    return Ok(());
                }
                // A drop's move and its question's assembly (T3c2b1), played in order.
                Answer::Commands(commands) => {
                    self.managed(s, commands, now)?;
                    return Ok(());
                }
                Answer::Described(text, picture) => {
                    let popup = popup(
                        &self.batch,
                        &self.fixed.layout.message,
                        (text, picture),
                        (self.fixed.player, self.fixed.bugs),
                    )?;
                    let over = match self.open.child() {
                        Some(Child::Told(_)) => "a box's picture's text held",
                        _ => "the creature dialog's description held",
                    };
                    self.lines.push(over.into());
                    let answer = self.open.describe(popup);
                    self.decode_shown()?;
                    answer
                }
                Answer::Hero(k) => {
                    let hero = *self
                        .open
                        .screen
                        .heroes
                        .get(k)
                        .ok_or_else(|| format!("no hero listed at row {k}"))?;
                    // An ally's hero's facts are its own screen's alone (R-l9-1: the Quest Log's owner
                    // is the shown hero's, 0x4DD5B6); no row leads back to it.
                    self.ally = self.ally.take().filter(|(_, ally)| ally.hero == hero);
                    let shows = (hero, self.ally.as_ref());
                    let (screen, window) = shown(&self.fixed, &*s, shows, None)?;
                    self.hero = hero;
                    self.book_asked = false;
                    self.biography_asked = true;
                    self.open.show(window, screen);
                    self.lines
                        .push(format!("the hero screen shows hero {hero}"));
                    self.decode_shown()?;
                    self.changed = true;
                    return Ok(());
                }
                Answer::Exit => {
                    self.closed = true;
                    self.changed = true;
                    self.give_back(s, now)?;
                    self.lines.push("the hero screen closed".into());
                    return Ok(());
                }
                Answer::Dismiss => {
                    self.closed = true;
                    self.changed = true;
                    self.give_back(s, now)?;
                    let manage = Manage::Dismiss { hero: self.hero };
                    match s.manage(now, GameCommand::Manage { manage })? {
                        None => {
                            self.dismissed = Some(self.hero);
                            self.lines.push(format!(
                                "the hero screen closed, hero {} dismissed",
                                self.hero
                            ));
                        }
                        Some(why) => self.lines.push(format!(
                            "the hero screen closed, hero {}'s dismissal refused: {why}",
                            self.hero
                        )),
                    }
                    return Ok(());
                }
            };
        }
    }

    /// The biography the map gives the hero shown, asked of the session (E24 L5, GAM-HER-008): the
    /// portrait's box's text before every other from then on; nothing while it has not come
    /// (asked again at the host's next pass, [`HeroScreen::tick`]).
    fn ask_biography(&mut self, s: &mut dyn Session) -> Result<(), String> {
        if !self.biography_asked {
            return Ok(());
        }
        if let Some(told) = s.biography(self.hero)? {
            self.biography_asked = false;
            self.open.screen.map_biography = told;
        }
        Ok(())
    }

    /// The Spell Book's book asked of the session (E24 M6 T5c2, design-m6 §6.22): opened over the
    /// screen with the engine's facts (the kind 2, the memory the screen took), its assets
    /// decoded and the mouse's point hovered; told when the engine gives no book; nothing while
    /// the answer has not come (asked again at the host's next pass, [`HeroScreen::tick`]).
    fn ask_book(&mut self, s: &mut dyn Session) -> Result<(), String> {
        let Some(spells) = s.book(self.hero, &[])? else {
            return Ok(());
        };
        self.book_asked = false;
        let Some(spells) = spells else {
            self.lines
                .push(format!("the engine gives no book of hero {}", self.hero));
            return Ok(());
        };
        let view = view(s, self.ally.as_ref())?;
        let seen = (&view, s.rules());
        let facts = crate::book_play::facts(&self.fixed, seen, self.hero, &spells)?;
        let texts = self.fixed.catalogue;
        let layout = &self.fixed.layout.book;
        self.open
            .open_book(Some(facts), (layout, texts), self.fixed.player);
        if let Some(book) = self.open.book_mut() {
            self.turns = Turns::of(&*s, book, self.fixed.bugs);
        }
        self.open.moved(self.hands.mouse, texts);
        if let Some(book) = self.open.book() {
            let shown = crate::book::shown(book);
            self.lines
                .push(format!("the hero screen's spell book opened: {shown}"));
        }
        self.decode_shown()?;
        self.changed = true;
        Ok(())
    }

    /// The host's pass at its `now` through the session `s`: the creature dialog's creature stepped
    /// (E24 M6 T8, [`Clock`]); the map's biography of the hero shown (E24 L5) and the spell book's
    /// facts asked again while they have not come (a server's); the session's error closes the screen (told).
    pub(crate) fn tick(&mut self, s: &mut dyn Session, now: u64) {
        if self.closed {
            return;
        }
        let dialog = match self.open.child_mut() {
            Some(Child::Creature(open)) => Some(open.as_mut()),
            _ => None,
        };
        self.changed |= self.creature.tick(dialog, &self.batch, now);
        self.turn_on(now);
        let mut asked = self.ask_biography(s);
        if asked.is_ok() && self.book_asked {
            asked = self.ask_book(s);
        }
        if let Err(why) = asked {
            self.shut(s, &why);
        }
    }

    /// A turn's clip over its spell book on to the host's `now` (E24 M6 T9).
    fn turn_on(&mut self, now: u64) {
        if let Some(book) = self.open.book_mut() {
            let into = (&mut self.batch, &mut self.lines);
            self.changed |= self.turns.pass(book, into, now);
        }
    }

    /// The host's millisecond its creature dialog's creature steps next or its spell book's
    /// turn's clip is looked at (`Dialog::due`), none.
    pub(crate) fn due(&self) -> Option<u64> {
        let turn = self.turns.due(self.open.book());
        (self.creature.due(self.viewed()).or(turn)).filter(|_| !self.closed)
    }

    /// The creature dialog run modally over the screen, if it shows.
    fn viewed(&self) -> Option<&creature::Open> {
        match self.open.child() {
            Some(Child::Creature(open)) => Some(open),
            _ => None,
        }
    }

    /// Whether the spell book's facts or the hero's biography are asked and have not come.
    pub(crate) const fn waits(&self) -> bool {
        self.book_asked || self.biography_asked
    }

    /// Closed by the session's error or what it told ([`Attended::shut`]: a message kept on
    /// another player's turn, E24 M8 T5b2c3c, design-m8 §8.28, MCL-Q104 (b); since E24 M6 T8 the
    /// end of the viewer's own turn), `why` (a line), whatever is over it with it: the memories
    /// kept by the session. An artifact held on the cursor is where it was picked up, as at every
    /// close ([`HeroScreen::give_back`]): the engine was never told of the pick-up.
    pub(crate) fn shut(&mut self, s: &mut dyn Session, why: &str) {
        s.remember(self.open.combinations().clone());
        s.keep_book(self.open.book_memory());
        self.lines.push(format!("the hero screen closed: {why}"));
        self.closed = true;
        self.changed = true;
    }

    /// The close (Exit's, before Dismiss's dismissal; T3c2b2, design §6.14): an artifact held on
    /// the cursor stays where it was picked up, nothing sent, since no pick-up is told before its
    /// drop (the user, 2026-12-22: MCL-Q211's principle, design §6.57); in the original's profile
    /// given back (`hero_screen_destroy` 0x4E1550: `hero_give_artifact` 0x4E3070, no question, no
    /// build) by the engine's move to the place the session reads, the combination it completes or
    /// is remembered (`hero::given_back`). The screen's combinations kept by the session for the
    /// player's next screen, its spell book's memory for the next book on the map (E24 M6 T5c2).
    fn give_back(&mut self, s: &mut dyn Session, now: u64) -> Result<(), String> {
        s.keep_book(self.open.book_memory());
        let mut combinations = self.open.combinations().clone();
        let original = self.fixed.bugs == Bugs::Original;
        if let Some(held) = self.open.held().copied().filter(|_| original) {
            let read = without(&*s, self.hero, &held)?;
            combinations.extend(hero::given_back(&self.open.screen, read.back));
            if let Some(command) = crate::held::give_back(self.hero, &held, read.back) {
                self.moved = true;
                let refused = s.manage(now, command.clone())?;
                self.lines.push(match refused {
                    None => format!("the hero screen gave back {command:?}"),
                    Some(why) => format!("the hero screen's give-back {command:?} refused: {why}"),
                });
            }
        }
        s.remember(combinations);
        Ok(())
    }

    /// `commands` played by the session in order at the host's `now`, then the screen given the
    /// engine's view again.
    fn managed(
        &mut self,
        s: &mut dyn Session,
        commands: Vec<GameCommand>,
        now: u64,
    ) -> Result<(), String> {
        let texts = self.fixed.catalogue;
        for command in commands {
            self.moved = true;
            let price = price_of(&*s, &command, self.fixed.bugs);
            let refused = s.manage(now, command.clone())?;
            if refused.is_some() && crate::held::moves(&command) {
                self.open.move_refused();
            }
            if refused.is_none() {
                self.paid = price.or(self.paid);
            }
            self.lines.push(match refused {
                None => format!("the hero screen's {command:?} taken"),
                Some(why) => format!("the hero screen's {command:?} refused: {why}"),
            });
        }
        let shows = (self.hero, self.ally.as_ref());
        let (screen, window) = shown(&self.fixed, &*s, shows, self.open.held())?;
        self.open.refresh(window, screen, texts);
        self.decode_shown()?;
        self.changed = true;
        Ok(())
    }

    /// `input` given to the screen at the host's `now` (the module's documentation).
    fn take(&mut self, s: &mut dyn Session, input: &Input, now: u64) -> Result<(), String> {
        let texts = self.fixed.catalogue;
        // The spell book's facts asked (E24 M6 T5c2, a server's): a press or a key before they
        // came drops them (the screen went on without the book), as the hall's offer.
        if self.book_asked
            && matches!(
                input,
                Input::Event(Event::Click { down: true, .. } | Event::Key(_), _)
            )
        {
            self.book_asked = false;
            self.lines
                .push("the hero screen's spell book dropped before its facts came".into());
        }
        let book = self
            .open
            .book()
            .map(|b| matches!(b.over(), Some(Over::Told(_))));
        let turning = self.open.book().and_then(Book::turning).is_some();
        // Shift and Ctrl as the keys leave them: a press and the book's keys see them.
        self.hands.follow(input);
        let (mouse, shift) = (self.hands.mouse, self.hands.shift());
        let answer = match *input {
            Input::Event(Event::Pointer(Some(_)), _) => {
                self.changed |= self.open.moved(mouse, texts);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, .. }, _) => {
                self.changed |= self.open.moved(mouse, texts);
                if down {
                    self.open.press(mouse, (false, shift), texts)
                } else {
                    self.open.release(texts)
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => {
                self.open.press(mouse, (true, shift), texts)
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(texts),
            // A turn's clip over the book takes every key down but F4 (E24 M6 T9, 0x59742E).
            Input::Event(Event::Key(k), _) if turning && k != Key::F4 => {
                self.changed |= self.open.stop_turn();
                Answer::Nothing
            }
            // The spell book over the screen (E24 M6 T5c2): its keys by the window's table, an
            // OK box's over it.
            Input::Event(Event::Key(k), _) if book.is_some() => {
                let boxed = book == Some(true);
                match crate::book_play::scan(self.fixed.keys, (k, self.hands.ctrl()), boxed) {
                    Some(code) => self.open.key(Scan::plain(code), k.name(), texts),
                    None => Answer::Nothing,
                }
            }
            Input::Event(Event::KeyUp(k), _) if book.is_some() => self.open.key_up(k.name(), texts),
            Input::Event(Event::Key(k), _) => match scan_of(k) {
                Some(code) => self.open.key(Scan::plain(code), k.name(), texts),
                None => Answer::Nothing,
            },
            Input::Event(Event::KeyUp(k), _) if scan_of(k).is_some() => {
                self.open.key_up(k.name(), texts)
            }
            Input::Typed(c) => self.open.typed(c, texts),
            Input::Event(..) => Answer::Nothing,
        };
        self.play(s, answer, now)
    }

    /// `input` at the host's `now` through the session `s`; the session's error closes the screen
    /// (told).
    pub(crate) fn input(&mut self, s: &mut dyn Session, input: &Input, now: u64) {
        if self.closed {
            return;
        }
        if let Err(why) = self.take(s, input, now) {
            self.shut(s, &why);
        }
        self.heard.extend(self.open.sounds());
        self.turn_on(now);
    }

    /// The press samples its inputs started since they were last asked (E24 M7 T8b, the model's:
    /// `h3_map_view::hero::Open::sounds`), taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.heard);
        sounds.extend(self.open.sounds());
        sounds
    }

    /// Whether its drawing changed since it was last drawn.
    pub(crate) const fn changed(&self) -> bool {
        self.changed
    }

    /// The lines for play's report since it was last asked, taken.
    pub(crate) fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    /// Drawn over `screen`.
    ///
    /// # Errors
    /// An asset it shows is not decoded.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)?;
        self.changed = false;
        Ok(())
    }

    /// Whether the split dialog's edit takes typed text.
    pub(crate) fn types(&self) -> bool {
        matches!(self.open.child(), Some(Child::Split(_)))
    }

    /// Whether a message box shows over it: a box, the creature dialog's question; the spell
    /// book's OK box over the book.
    pub(crate) fn boxed(&self) -> bool {
        if let Some(book) = self.open.book() {
            return matches!(book.over(), Some(Over::Told(_)));
        }
        match self.open.child() {
            Some(Child::Told(_)) => true,
            Some(Child::Creature(c)) => c.asked.is_some(),
            _ => false,
        }
    }

    /// The artifact held on the cursor while nothing shows over the screen (T3c2b2: the
    /// cursor's `artifact.def` frame, `hero::Open::cursor`), none.
    pub(crate) fn artifact(&self) -> Option<u32> {
        self.open.cursor()
    }

    /// Whether a held popup hides the cursor (the spell book's held box too).
    pub(crate) fn hides_cursor(&self) -> bool {
        if let Some(book) = self.open.book() {
            return book.turning().is_some() || book.over().is_some_and(Over::holds);
        }
        self.open.child().is_some_and(Child::holds)
    }

    /// The default cursor's frame the creature dialog over the screen set (E24 M6 T8:
    /// `creature_dialog_proc`'s hover, 1 over an item and 0 off it; none before it set one), or the
    /// spell book (E24 M6 T5c2), while no box shows over it.
    pub(crate) fn cursor_frame(&self) -> Option<u32> {
        if let Some(open) = self.viewed() {
            return open.modal.cursor;
        }
        let book = self.open.book().filter(|b| b.over().is_none())?;
        book.open.cursor
    }

    /// What shows over the screen, if anything.
    #[cfg(test)]
    pub(crate) const fn child(&self) -> Option<&Child> {
        self.open.child()
    }

    /// The spell book over the screen, if it shows.
    #[cfg(test)]
    pub(crate) fn book(&self) -> Option<&Book> {
        self.open.book()
    }

    /// What an Upgrade just made cost ([`price_of`]), taken.
    pub(crate) const fn enlisted(&mut self) -> Option<Gain> {
        self.paid.take()
    }

    /// Whether it closed.
    pub(crate) const fn closed(&self) -> bool {
        self.closed
    }

    /// The hero the engine dismissed at its close, none.
    pub(crate) const fn dismissed(&self) -> Option<u16> {
        self.dismissed
    }

    /// Whether a command was played in it (E24 M7 T6d4: a move, the artifact held given back at
    /// the close; the town screen's facts after it at its close, design-m7 §7.54).
    pub(crate) const fn moved(&self) -> bool {
        self.moved
    }
}

/// The hero screen hosted over play's map: the session its moves go through and the screen.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    screen: HeroScreen<'a>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The screen of the viewer's hero `hero` in the session's view `s`, laid out with `fixed`
    /// ([`HeroScreen::open`]).
    ///
    /// # Errors
    /// [`HeroScreen::open`]'s.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        hero: u16,
    ) -> Result<Self, String> {
        let screen = HeroScreen::open(&*s, fixed, hero)?;
        Ok(Self { s, screen })
    }

    /// The hero the engine dismissed at the screen's close, none.
    pub(crate) const fn dismissed(&self) -> Option<u16> {
        self.screen.dismissed()
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.screen.shut(&mut *self.s, why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.screen.input(&mut *self.s, input, now);
    }

    fn tick(&mut self, now: u64) {
        self.screen.tick(&mut *self.s, now);
    }

    fn due(&self) -> Option<u64> {
        self.screen.due()
    }

    fn waits(&self) -> bool {
        self.screen.waits()
    }

    fn cursor_frame(&self) -> Option<u32> {
        self.screen.cursor_frame()
    }

    fn changed(&self) -> bool {
        self.screen.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.screen.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.screen.draw(screen)
    }

    fn types(&self) -> bool {
        self.screen.types()
    }

    fn boxed(&self) -> bool {
        self.screen.boxed()
    }

    fn hides_cursor(&self) -> bool {
        self.screen.hides_cursor()
    }

    fn artifact(&self) -> Option<u32> {
        self.screen.artifact()
    }

    fn enlisted(&mut self) -> Option<Gain> {
        self.screen.enlisted()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.screen.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.screen.closed().then_some(Closed::Return)
    }
}
