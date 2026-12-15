//! The spell book hosted in play (E24 M6 T5c2, `docs/epics/E24-design-m6.md` §6.22): the cast
//! button's book (`adventure_cast_open` 0x41C2F0, kind 1: `h3_map_view::book::Book` with
//! `Opener::Cast`) of the selected hero drawn over the map as a hosted dialog
//! (`crate::dialogs::host`, the map still under it) in place of its notice, asked of the host by
//! the cast button or its hotkey C (`h3_map_view::timeline::Loop::book_asked`); its facts the
//! engine's (`Session::book`, the `Host` seam's `GameQuery::Book`). The hero screen's Spell Book
//! opens the same book's kind 2 over its screen (`crate::hero_play`), with the same memory.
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
//!   spell's whole text with its picture (design-m6 §6.21).
//! - **The memory** (`h3_ui::book::Memory`, the original's 0x684B40): the session's
//!   (`Session::book_memory`, one per play session), given back at the close (`keep_book`) for
//!   the next book on the map, the cast button's or a hero screen's; the battles' book keeps its
//!   own (`MCL-STUB-108`).
//! - **The cursor** the book's (`crdeflt.def` frame 1 over an item, 0 elsewhere,
//!   [`Dialog::cursor_frame`]), the default arrow under an OK box, none under a held box.
//!
//! *Provisional* (the agent's): the book opens and closes without a fade; the session's error
//! closes it (told); a close is the map's whole redraw as the other hosted windows' (the
//! original's dialog manager restores what lay under it, the same pixels).

use h3_map_view::batch::{self, Batch};
use h3_map_view::book::{self, Answer, Book, Facts, Over};
use h3_map_view::creature::Sources;
use h3_map_view::keys::{Command, Context, Keys};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::wire::game::BookSpell;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::book::{Memory, Opener};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::Key as BoxKey;

use crate::army_play::decode;
use crate::dialogs::{Closed, Dialog, Input};
use crate::hero_play::Fixed;
use crate::window::Session;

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

/// The book's facts of the viewer's hero `hero` from the engine's `spells` (the session's
/// answer), as `fixed`'s layout shows them (`h3_map_view::book::facts`).
///
/// # Errors
/// No view, or no details of the hero in it.
pub(crate) fn facts(
    fixed: &Fixed<'_>,
    s: &dyn Session,
    hero: u16,
    spells: &[BookSpell],
) -> Result<Facts, String> {
    let view = s.view().ok_or("the session gives no view")?;
    let sources = Sources {
        manifest: fixed.manifest,
        rules: s.rules(),
        tables: fixed.tables,
        catalogue: fixed.catalogue,
    };
    book::facts(&sources, &view, hero, spells, &fixed.layout.book)
        .ok_or_else(|| format!("no book of hero {hero} in the view"))
}

/// The assets of `book`'s draws (its box over it too) decoded into `batch`.
///
/// # Errors
/// One is in no archive or does not decode.
pub(crate) fn decode_book(batch: &mut Batch, fixed: &Fixed<'_>, book: &Book) -> Result<(), String> {
    let scene = Scene {
        draws: (book.draws(&fixed.layout.player_palette).into_iter())
            .map(Draw::Dialog)
            .collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs: fixed.bugs,
    };
    for name in batch::names(&scene) {
        decode(batch, fixed.archives, &name)?;
    }
    Ok(())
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

/// The cast button's book hosted over play's map: the session it asks and keeps the memory
/// through, what it is drawn with, its hero, the memory, the book (none while its facts are
/// asked), the assets it decoded, the mouse's last point and Ctrl as the inputs left them,
/// whether its drawing changed, whether it closed, the lines it tells play's report.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    hero: u16,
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
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The cast button's book of the viewer's hero `hero`, its facts asked of the session `s` (the
    /// book opened when they came at once), laid out with `fixed`, the session's memory taken.
    ///
    /// # Errors
    /// The session's; no view; an asset that does not decode.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        hero: u16,
    ) -> Result<Self, String> {
        let memory = s.book_memory().unwrap_or_else(|| Memory::new(fixed.bugs));
        let mut hosted = Self {
            s,
            fixed,
            hero,
            memory,
            book: None,
            batch: Batch::default(),
            mouse: None,
            ctrl: false,
            changed: true,
            closed: false,
            lines: vec![format!("the spell book of hero {hero} asked")],
            spells: Vec::new(),
            chosen: None,
        };
        hosted.ask()?;
        Ok(hosted)
    }

    /// The book's facts asked of the session: the book opened with them (the kind 1: the
    /// adventure bookmark, its tab and page remembered when it was the last), its assets decoded,
    /// the mouse's point hovered; closed (told) for a hero the engine gives no book of; nothing
    /// while the answer has not come.
    fn ask(&mut self) -> Result<(), String> {
        let Some(spells) = self.s.book(self.hero)? else {
            return Ok(());
        };
        let Some(spells) = spells else {
            self.lines
                .push(format!("the engine gives no book of hero {}", self.hero));
            self.close();
            return Ok(());
        };
        let facts = facts(&self.fixed, &*self.s, self.hero, &spells)?;
        self.spells = spells;
        let texts = self.fixed.catalogue;
        let mut book = Book::open(
            &mut self.memory,
            facts,
            (&self.fixed.layout.book, texts),
            (Opener::Cast, self.fixed.player),
        );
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
    fn close(&mut self) {
        self.closed = true;
        self.changed = true;
        self.s.keep_book(self.memory);
    }

    /// `input` given to the book (the module's documentation); the mouse's point and Ctrl kept
    /// while its facts are asked.
    fn take(&mut self, input: &Input) -> Result<(), String> {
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
        self.play(answer)
    }

    /// `answer` played through: a box laid out over the book and its assets decoded, a turn's
    /// assets decoded, the close; a spell chosen closes it too, told, kept for the host
    /// ([`Hosted::chosen`]).
    fn play(&mut self, answer: Answer) -> Result<(), String> {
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
                self.close();
                return Ok(());
            }
            Answer::Cast(spell) => {
                self.lines
                    .push(format!("the spell book closed on spell {spell}"));
                self.chosen = Some(spell);
                self.close();
                return Ok(());
            }
        }
        self.changed = true;
        decode_book(&mut self.batch, &self.fixed, book)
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

    /// What shows over the book.
    fn over(&self) -> Option<&Over> {
        self.book.as_ref().and_then(Book::over)
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed {
            return;
        }
        if let Err(why) = self.take(input) {
            self.lines.push(format!("the spell book closed: {why}"));
            self.close();
        }
    }

    /// The facts asked again while they have not come (a server's).
    fn tick(&mut self, _now: u64) {
        if self.closed || self.book.is_some() {
            return;
        }
        if let Err(why) = self.ask() {
            self.lines.push(format!("the spell book closed: {why}"));
            self.close();
        }
    }

    fn waits(&self) -> bool {
        !self.closed && self.book.is_none()
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        if let Some(book) = self.book.as_ref().filter(|_| !self.closed) {
            for draw in book.draws(&self.fixed.layout.player_palette) {
                h3_ui::paint::draw(screen, &draw, &self.batch, self.fixed.bugs)?;
            }
        }
        self.changed = false;
        Ok(())
    }

    fn boxed(&self) -> bool {
        matches!(self.over(), Some(Over::Told(_)))
    }

    fn hides_cursor(&self) -> bool {
        matches!(self.over(), Some(Over::Held(_)))
    }

    fn cursor_frame(&self) -> Option<u32> {
        let book = self.book.as_ref().filter(|b| b.over().is_none())?;
        book.open.cursor
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.then_some(Closed::Return)
    }
}
