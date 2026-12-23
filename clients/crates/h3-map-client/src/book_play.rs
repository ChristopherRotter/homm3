//! The spell book hosted in play (E24 M6 T5c2, `docs/epics/E24-design-m6.md` §6.22): the cast
//! button's book (`adventure_cast_open` 0x41C2F0, kind 1: `h3_map_view::book::Book` with
//! `Opener::Cast`) of the selected hero drawn over the map as a hosted dialog
//! (`crate::dialogs::host`, the map still under it) in place of its notice, asked of the host by
//! the cast button or its hotkey C (`h3_map_view::timeline::Loop::book_asked`); its facts the
//! engine's (`Session::book`, the `Host` seam's `GameQuery::Book`). The hero screen's Spell Book
//! opens the same book's kind 2 over its screen (`crate::hero_play`), with the same memory; since
//! E24 M6 T9 the Altar of Sacrifice's over its window (`crate::altar_play`), by [`Shown`].
//!
//! - **The facts** asked as it opens, without waiting (a server's: the map runs on under nothing
//!   drawn until the answer came, the host polling, [`Dialog::waits`]); the engine's "no book"
//!   closes it, told. Its pictures and fonts decoded as it opens and after each answer that can
//!   draw a new one (a turn, a box), before they are drawn.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves (the book's hover:
//!   its status line and its cursor), the left button's press and release, the right button's
//!   (`Key::RightButton`: a place's text or an item's help held until its release), the keys by
//!   the window's table: the book's own (`Context::Book`: close, the bookmarks, the pages, the
//!   tabs) and, while an OK box shows over it, the box's (`Context::Message`), each as the
//!   original's scan code ([`scan`]).
//! - **A place's press on the adventure bookmark** that costs at most the hero's spell points
//!   closes the book as the original's does, the report naming the spell; since E24 M6 T5f1
//!   (design-m6 §6.29) its host casts it through the session ([`Hosted::chosen`],
//!   `crate::cast_play`). One over the limit GENRLTXT 207's OK box; on the combat bookmark the
//!   spell's whole text with its picture (design-m6 §6.21). Since E24 M6 T5f2 (design-m6 §6.30,
//!   *provisional*) a spell with a target (Dimension Door, Scuttle Boat, Town Portal from
//!   Advanced) closes it once its targets came (`Session::cast_targets`, [`Hosted::targets`]): at
//!   once in-process; a server's answer later, the book shown meanwhile and its inputs dropped.
//! - **The memory** (`h3_ui::book::Memory`, the original's 0x684B40): the session's
//!   (`Session::book_memory`, one per play session), given back at the close (`keep_book`) for
//!   the next book on the map, the cast button's or a hero screen's; the battles' book keeps its
//!   own (`MCL-STUB-108`).
//! - **The cursor** the book's (`crdeflt.def` frame 1 over an item, 0 elsewhere,
//!   [`Dialog::cursor_frame`]), the default arrow under an OK box, none under a held box.
//!
//! - **The page turns** (E24 M6 T9, design-m6 §6.58): with Animate SpellBook on (the host's
//!   setting) a turn plays its clip (`crate::page_turn`), the mouse hidden, until its end or a key
//!   down or a press, which it takes.
//!
//! *Provisional* (the agent's): the book opens and closes without a fade; the session's error
//! closes it (told); a close is the map's whole redraw as the other hosted windows' (the
//! original's dialog manager restores what lay under it, the same pixels).

use h3_game::GameRuleset;
use h3_map_view::batch::Batch;
use h3_map_view::book::{self, Answer, Book, Facts, Over};
use h3_map_view::creature::Sources;
use h3_map_view::keys::{Command, Context, Keys};
use h3_protocol::wire::game::{BookSpell, GameObservation, MovedArtifact};
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::book::{Memory, Opener};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::Key as BoxKey;

use crate::decoded;
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::hero_play::Fixed;
use crate::page_turn::Turns;
use crate::paint::Painter;
use crate::window::{Session, Targets};

/// The original's scan code of the window's `key` (`ctrl` held) for a spell book by the table
/// `keys`: while an OK box shows over it (`boxed`) the box's OK (Enter's) or Cancel (Escape's) in
/// the box's context, else the book's own key in its context; none for any other key.
pub(crate) fn scan(keys: &Keys, (key, ctrl): (Key, bool), boxed: bool) -> Option<u8> {
    let name = key.name();
    if boxed {
        return match keys.command(Context::Message, ctrl, name)? {
            Command::Message(BoxKey::Ok) => Some(RETURN),
            Command::Message(BoxKey::Cancel) => Some(ESCAPE),
            _ => None,
        };
    }
    match keys.command(Context::Book, ctrl, name)? {
        Command::Book(k) => Some(book::scan_of(k)),
        _ => None,
    }
}

/// The book's facts of the hero `hero` of `view` (the viewer's, or since E24 M7 T9 an ally's laid in
/// it) from the engine's `spells` (the session's answer) by its `rules`, as `fixed`'s layout shows
/// them (`h3_map_view::book::facts`).
///
/// # Errors
/// No details of the hero in the view.
pub(crate) fn facts(
    fixed: &Fixed<'_>,
    (view, rules): (&GameObservation, &GameRuleset),
    hero: u16,
    spells: &[BookSpell],
) -> Result<Facts, String> {
    let sources = Sources {
        manifest: fixed.manifest,
        rules,
        tables: fixed.tables,
        catalogue: fixed.catalogue,
    };
    book::facts(&sources, view, hero, spells, &fixed.layout.book)
        .ok_or_else(|| format!("no book of hero {hero} in the view"))
}

/// The assets of `book`'s draws (its box over it too) decoded into `batch`.
///
/// # Errors
/// One is in no archive or does not decode.
pub(crate) fn decode_book(batch: &mut Batch, fixed: &Fixed<'_>, book: &Book) -> Result<(), String> {
    let draws = book.draws(&fixed.layout.player_palette);
    decoded::draws(batch, fixed.archives, &draws, fixed.bugs)
}

/// The box an [`Answer::Open`] asks laid out with `fixed` (the hero screen's boxes:
/// `crate::hero::told_box`) and given to `book`.
pub(crate) fn give_box(
    book: &mut Book,
    fixed: &Fixed<'_>,
    (told, style): (&h3_map_view::hero::Told, h3_ui::message::Style),
) -> Answer {
    let laid = crate::hero::told_box(
        (
            fixed.archives,
            &fixed.layout.message,
            fixed.art,
            fixed.catalogue,
        ),
        (told, style),
        (fixed.player, fixed.bugs),
    );
    book.give(laid, style)
}

/// A book in play, the session given with each call (E24 M6 T9: the cast button's over the map,
/// [`Hosted`], and the worn Spell Book's over the Altar's window, `crate::altar_play`): what it is
/// drawn with, its hero, who opened it, the memory, the book (none while its facts are asked), the
/// assets it decoded, the mouse's last point and Ctrl as the inputs left them, whether its drawing
/// changed, whether it closed, the lines it tells play's report, the press samples its inputs
/// started not taken yet (E24 M7 T8b: its box's OK; the book's own items are no DEF buttons).
pub(crate) struct Shown<'a> {
    fixed: Fixed<'a>,
    hero: u16,
    /// The hero's artifacts as the window under the book holds them (the Altar's; none others').
    moved: Vec<MovedArtifact>,
    opener: Opener,
    memory: Memory,
    book: Option<Book>,
    batch: Batch,
    mouse: Option<[i32; 2]>,
    ctrl: bool,
    changed: bool,
    closed: bool,
    lines: Vec<String>,
    spells: Vec<BookSpell>,
    chosen: Option<u16>,
    /// The engine's targets of the spell chosen with a target (E24 M6 T5f2, design-m6 §6.30:
    /// `Session::cast_targets`), asked as the book closes on it; the close waits for them.
    targets: Option<Targets>,
    awaiting: bool,
    heard: Vec<String>,
    /// The turns' clips (E24 M6 T9, `crate::page_turn`).
    turns: Turns,
}

impl<'a> Shown<'a> {
    /// The book of the viewer's hero `hero` opened by `opener`, its facts asked of the session `s`
    /// (the book opened when they came at once), laid out with `fixed`, the session's memory taken,
    /// the mouse's point and Ctrl as `hands` have them.
    ///
    /// # Errors
    /// The session's; no view; an asset that does not decode.
    pub(crate) fn open(
        s: &mut dyn Session,
        fixed: Fixed<'a>,
        (hero, moved, opener): (u16, Vec<MovedArtifact>, Opener),
        (mouse, ctrl): (Option<[i32; 2]>, bool),
    ) -> Result<Self, String> {
        let memory = s.book_memory().unwrap_or_else(|| Memory::new(fixed.bugs));
        let mut shown = Self {
            fixed,
            hero,
            moved,
            opener,
            memory,
            book: None,
            batch: Batch::default(),
            mouse,
            ctrl,
            changed: true,
            closed: false,
            lines: vec![format!("the spell book of hero {hero} asked")],
            heard: Vec::new(),
            spells: Vec::new(),
            chosen: None,
            targets: None,
            awaiting: false,
            turns: Turns::default(),
        };
        shown.ask(s)?;
        Ok(shown)
    }

    /// The book's facts asked of the session: the book opened with them (the cast button's on the
    /// adventure bookmark, its tab and page remembered when it was the last), its assets decoded,
    /// the mouse's point hovered; closed (told) for a hero the engine gives no book of; nothing
    /// while the answer has not come.
    fn ask(&mut self, s: &mut dyn Session) -> Result<(), String> {
        let Some(spells) = s.book(self.hero, &self.moved)? else {
            return Ok(());
        };
        let Some(spells) = spells else {
            self.lines
                .push(format!("the engine gives no book of hero {}", self.hero));
            self.close(s);
            return Ok(());
        };
        let view = s.view().ok_or("the session gives no view")?;
        let facts = facts(&self.fixed, (&view, s.rules()), self.hero, &spells)?;
        self.spells = spells;
        let texts = self.fixed.catalogue;
        let mut book = Book::open(
            &mut self.memory,
            facts,
            (&self.fixed.layout.book, texts),
            (self.opener, self.fixed.player),
        );
        self.turns = Turns::of(&*s, &mut book, self.fixed.bugs);
        if let Some(at) = self.mouse {
            book.moved(&mut self.memory, texts, at);
        }
        decode_book(&mut self.batch, &self.fixed, &book)?;
        self.lines.push(format!(
            "the spell book opened: {}",
            crate::book::shown(&book)
        ));
        self.book = Some(book);
        self.changed = true;
        Ok(())
    }

    /// Closed: the memory given back to the session.
    fn close(&mut self, s: &mut dyn Session) {
        self.closed = true;
        self.changed = true;
        s.keep_book(self.memory);
    }

    /// `input` given to the book (the module's documentation); the mouse's point and Ctrl kept
    /// while its facts are asked.
    fn take(&mut self, s: &mut dyn Session, input: &Input) -> Result<(), String> {
        let texts = self.fixed.catalogue;
        match *input {
            Input::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) => {
                self.mouse = Some([x, y]);
            }
            Input::Event(Event::Key(Key::LeftCtrl | Key::RightCtrl), _) => self.ctrl = true,
            Input::Event(Event::KeyUp(Key::LeftCtrl | Key::RightCtrl), _) => self.ctrl = false,
            _ => {}
        }
        let Some(book) = &mut self.book else {
            return Ok(());
        };
        let memory = &mut self.memory;
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                self.changed |= book.moved(memory, texts, [x, y]);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                self.changed |= book.moved(memory, texts, [x, y]);
                if down {
                    book.press(memory, texts, ([x, y], false))
                } else {
                    book.release()
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => {
                let at = self.mouse.unwrap_or_default();
                book.press(memory, texts, (at, true))
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => book.right_release(),
            // A turn's clip takes every key down but F4 (0x59742E).
            Input::Event(Event::Key(k), _) if book.turning().is_some() && k != Key::F4 => {
                book.stop()
            }
            Input::Event(Event::Key(k), _) => {
                let boxed = matches!(book.over(), Some(Over::Told(_)));
                match scan(self.fixed.keys, (k, self.ctrl), boxed) {
                    Some(code) => book.key(memory, texts, (code, k.name())),
                    None => Answer::Nothing,
                }
            }
            Input::Event(Event::KeyUp(k), _) => book.key_up(k.name()),
            Input::Event(..) | Input::Typed(_) => Answer::Nothing,
        };
        self.play(s, answer)
    }

    /// `answer` played through: a box laid out over the book and its assets decoded, a turn's
    /// assets decoded, the close; a spell chosen closes it too, told, kept for the host
    /// ([`Shown::chosen`]).
    fn play(&mut self, s: &mut dyn Session, answer: Answer) -> Result<(), String> {
        let Some(book) = &mut self.book else {
            return Ok(());
        };
        match answer {
            Answer::Nothing => return Ok(()),
            Answer::Changed => {}
            Answer::Open(told, style) => {
                self.lines
                    .push(format!("the spell book opened a box {style:?}"));
                give_box(book, &self.fixed, (&told, style));
            }
            Answer::Closed => {
                self.lines.push("the spell book closed".into());
                self.close(s);
                return Ok(());
            }
            Answer::Cast(spell) => {
                self.chosen = Some(spell);
                // E24 M6 T5f2: a spell with a target closes the book once its targets came.
                if let Some((spell, mastery)) = self.chosen()
                    && crate::cast_play::targeted(s.rules(), spell, mastery)
                {
                    self.lines.push(format!(
                        "the spell book chose spell {spell}, its targets asked"
                    ));
                    self.awaiting = true;
                    return self.ask_targets(s);
                }
                self.lines
                    .push(format!("the spell book closed on spell {spell}"));
                self.close(s);
                return Ok(());
            }
        }
        self.changed = true;
        decode_book(&mut self.batch, &self.fixed, book)
    }

    /// The targets of the spell chosen asked of the session (E24 M6 T5f2): the book closed on it
    /// when they came (at once in-process; a server's later, the book shown meanwhile, its inputs
    /// dropped: *provisional*).
    fn ask_targets(&mut self, s: &mut dyn Session) -> Result<(), String> {
        let Some(spell) = self.chosen else {
            return Ok(());
        };
        let Some(targets) = s.cast_targets(self.hero, spell)? else {
            return Ok(());
        };
        self.lines.push(match &targets {
            Ok(tiles) => format!(
                "the spell book closed on spell {spell}, {} targets",
                tiles.len()
            ),
            Err(why) => format!("the spell book closed on spell {spell}, refused: {why:?}"),
        });
        self.targets = Some(targets);
        self.awaiting = false;
        self.close(s);
        Ok(())
    }

    /// The engine's targets of the spell the book closed on, a spell with a target (E24 M6 T5f2);
    /// none for another.
    pub(crate) fn targets(&mut self) -> Option<Targets> {
        self.targets.take()
    }

    /// The spell the book closed on and the hero's mastery of it there as the engine's book gave
    /// it (E24 M6 T5f1); none: closed with none (its close, Escape, Enter, an error).
    pub(crate) fn chosen(&self) -> Option<(u16, u8)> {
        let spell = self.chosen?;
        let mastery = (self.spells.iter())
            .find(|s| s.spell == spell)
            .map_or(0, |s| s.mastery);
        Some((spell, mastery))
    }

    /// The book shown, none while its facts are asked or after its close.
    #[cfg(test)]
    pub(crate) fn book(&self) -> Option<&Book> {
        self.book.as_ref().filter(|_| !self.closed)
    }

    /// A turn's clip over the book on to the host's `now` (E24 M6 T9).
    fn turn_on(&mut self, now: u64) {
        if let Some(book) = self.book.as_mut().filter(|_| !self.closed) {
            let into = (&mut self.batch, &mut self.lines);
            self.changed |= self.turns.pass(book, into, now);
        }
    }

    /// What shows over the book.
    fn over(&self) -> Option<&Over> {
        self.book.as_ref().and_then(Book::over)
    }

    /// Closed on no spell, one whose targets were asked too (`why`, a line): nothing is cast.
    pub(crate) fn shut(&mut self, s: &mut dyn Session, why: &str) {
        self.chosen = None;
        self.lines.push(format!("the spell book closed: {why}"));
        self.close(s);
    }

    /// `input` given to the book at the host's `now` through the session `s`; the session's error
    /// closes it (told).
    pub(crate) fn input(&mut self, s: &mut dyn Session, input: &Input, now: u64) {
        if self.closed || self.awaiting {
            return;
        }
        if let Err(why) = self.take(s, input) {
            self.shut(s, &why);
        }
        if let Some(book) = &mut self.book {
            self.heard.extend(book.sounds());
        }
        self.turn_on(now);
    }

    /// The host's pass at its `now`: the facts asked again while they have not come (a server's);
    /// since E24 M6 T5f2 the chosen spell's targets alike; else a turn's clip on.
    pub(crate) fn tick(&mut self, s: &mut dyn Session, now: u64) {
        let asked = if self.closed {
            return;
        } else if self.awaiting {
            self.ask_targets(s)
        } else if self.book.is_none() {
            self.ask(s)
        } else {
            self.turn_on(now);
            return;
        };
        if let Err(why) = asked {
            self.shut(s, &why);
        }
    }

    /// Whether what it asked has not come.
    pub(crate) const fn waits(&self) -> bool {
        !self.closed && (self.book.is_none() || self.awaiting)
    }

    /// A turn's clip's next look.
    pub(crate) fn due(&self) -> Option<u64> {
        self.turns.due(self.book.as_ref().filter(|_| !self.closed))
    }

    /// Whether its drawing changed since it was last drawn.
    pub(crate) const fn changed(&self) -> bool {
        self.changed
    }

    /// The lines it tells play's report, taken.
    pub(crate) fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    /// The book drawn over `screen` (nothing while its facts are asked).
    ///
    /// # Errors
    /// An asset that does not decode.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        if let Some(book) = self.book.as_ref().filter(|_| !self.closed) {
            let draws = book.draws(&self.fixed.layout.player_palette);
            let from = (&mut self.batch, self.fixed.archives);
            decoded::paint(screen, &draws, from, self.fixed.bugs)?;
        }
        self.changed = false;
        Ok(())
    }

    /// Whether an OK box shows over the book.
    pub(crate) fn boxed(&self) -> bool {
        matches!(self.over(), Some(Over::Told(_)))
    }

    /// Whether the cursor is hidden: a turn's clip or a held box.
    pub(crate) fn hides_cursor(&self) -> bool {
        let turning = self.book.as_ref().and_then(Book::turning).is_some();
        turning || matches!(self.over(), Some(Over::Held(_)))
    }

    /// The cursor's frame the book set, while no box shows over it.
    pub(crate) fn cursor_frame(&self) -> Option<u32> {
        let book = self.book.as_ref().filter(|b| b.over().is_none())?;
        book.open.cursor
    }

    /// The press samples it started since they were last taken, taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.heard);
        if let Some(book) = &mut self.book {
            sounds.extend(book.sounds());
        }
        sounds
    }

    /// Whether it closed.
    pub(crate) const fn closed(&self) -> bool {
        self.closed
    }
}

/// The cast button's book hosted over play's map: the session it asks and keeps the memory
/// through, and the book.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    shown: Shown<'a>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The cast button's book of the viewer's hero `hero` ([`Shown::open`]).
    ///
    /// # Errors
    /// [`Shown::open`]'s.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        hero: u16,
    ) -> Result<Self, String> {
        let by = (hero, Vec::new(), Opener::Cast);
        let shown = Shown::open(&mut *s, fixed, by, (None, false))?;
        Ok(Self { s, shown })
    }

    /// [`Shown::targets`].
    pub(crate) fn targets(&mut self) -> Option<Targets> {
        self.shown.targets()
    }

    /// [`Shown::chosen`].
    pub(crate) fn chosen(&self) -> Option<(u16, u8)> {
        self.shown.chosen()
    }

    /// [`Shown::book`].
    #[cfg(test)]
    pub(crate) fn book(&self) -> Option<&Book> {
        self.shown.book()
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
        self.shown.shut(&mut *self.s, why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.shown.input(&mut *self.s, input, now);
    }

    fn tick(&mut self, now: u64) {
        self.shown.tick(&mut *self.s, now);
    }

    fn waits(&self) -> bool {
        self.shown.waits()
    }

    fn due(&self) -> Option<u64> {
        self.shown.due()
    }

    fn changed(&self) -> bool {
        self.shown.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.shown.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.shown.draw(screen)
    }

    fn boxed(&self) -> bool {
        self.shown.boxed()
    }

    fn hides_cursor(&self) -> bool {
        self.shown.hides_cursor()
    }

    fn cursor_frame(&self) -> Option<u32> {
        self.shown.cursor_frame()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.shown.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.shown.closed().then_some(Closed::Return)
    }
}
