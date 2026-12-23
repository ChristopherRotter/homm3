//! The Altar of Sacrifice's window hosted in play (E24 M6 T6f, `docs/epics/E24-design-m6.md`
//! §6.45; `MCL-STUB-7` narrowed): the viewer's `Decision::Altar` drawn from the engine's view over
//! the map as a hosted dialog (`crate::dialogs::host`, the map still under it) in place of its
//! notice: asked of the host at its opening (`h3_map_view::timeline::Question::window`). The
//! window (`h3_map_view::altar::Open`) holds the artifacts and amounts itself; the session's answers
//! are:
//!
//! - **Sacrifice** (`AltarAnswer::Artifacts`, `Creatures`): taken, the window without them, then
//!   the level-ups its events tell over it (`GameEvent::LevelUpOpened`, two offers, answered at its
//!   OK with the offer taken; `LevelGained`, a level the engine gave at once, told), each with its
//!   sample; the last closed, the engine's Altar again (`AltarOpened` after the level-ups): its
//!   texts. A refusal is told in play's report and changes nothing.
//! - **Done** (`AltarAnswer::Leave`), then the hero's artifacts moved as the window left them
//!   (`Manage::Artifact`, `h3_map_view::altar::stage::Stage::moves`): the engine's Altar takes
//!   nothing before a sacrifice, so what the window put elsewhere on the hero is made so after the
//!   leave.
//!
//! - **No freeze for loading content** (the epic's decision): both screens' assets are decoded as
//!   it opens, before its first frame.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, both buttons,
//!   Enter and Escape, a level-up's 1 and 2, as the original's scan codes.
//! - **The cursor:** the artifact held (`mouse_set_cursor` with 4) while nothing shows over the
//!   window, none under a held popup, the default one under a box, with the creature type's
//!   dialog's own frame over it.
//! - **A creature type's dialog's creature** steps as its loop's idle ticks step it
//!   (`crate::creature_steps`) every 100 ms while it runs modally; a held one stands. A right press
//!   over it holds the description of the item there, laid out here (`crate::creature::popup`; E24
//!   M6 T9, design §6.49), its creature standing meanwhile.
//! - **The press sample**: the model's, and a level-up's `nwherolv` as its dialog shows.
//!
//! - **The Spell Book's press** (`altar_worn_click` 0x5632A0: `spell_book_dialog` 0x59BDF0 with the
//!   kind 2, the hero's ground; E24 M6 T9, design §6.64) opens the hero's book over the window as
//!   the hero screen's does (`crate::book_play::Shown`): nothing is cast from it; its inputs, its
//!   cursor, its clips and its memory its own; closed, the window goes on.
//!
//! *Provisional* (the agent's): the session's error closes the window (told).

use std::collections::VecDeque;

use h3_map_view::altar::{Answer, Child, Open, Opening};
use h3_map_view::batch::Batch;
use h3_map_view::keys::Keys;
use h3_protocol::wire::game::{Answer as WireAnswer, GameCommand, GameEvent, GameObservation};
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::book::Opener;
use h3_ui::edit::{ESCAPE, RETURN, Scan};

use crate::altar::Laying;
use crate::book_play;
use crate::creature_steps::Clock;
use crate::decoded;
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::hero::load;
use crate::hero_play::Fixed;
use crate::paint::Painter;
use crate::town_play::levels::{Level, levels_of};
use crate::window::Session;

/// The keys the window takes by the original's scan codes: Enter (Done's, a box's OK), Escape (a
/// box's), 1 and 2 (a level-up's offers).
fn scan_of(key: Key) -> Option<u8> {
    Some(match key {
        Key::Return => RETURN,
        Key::Escape => ESCAPE,
        Key::Digit1 => 2,
        Key::Digit2 => 3,
        _ => return None,
    })
}

/// The Altar's window hosted over the map: the window, what it is laid out with, the window's keys
/// (the spell book's), its decoded assets, the hero's spell book while it shows over the window,
/// the level-ups told and not shown yet, the mouse and Ctrl, whether its drawing changed, how it
/// closed, the lines it tells play's report, the samples its inputs started not taken yet.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    laying: Laying<'a>,
    keys: &'a Keys,
    open: Open,
    book: Option<Box<book_play::Shown<'a>>>,
    batch: Batch,
    levels: VecDeque<Level>,
    /// The modal creature type's dialog's creature's.
    steps: Clock,
    mouse: [i32; 2],
    ctrl: bool,
    changed: bool,
    closed: Option<Closed>,
    lines: Vec<String>,
    heard: Vec<String>,
}

/// The session's view.
fn view(s: &dyn Session) -> Result<GameObservation, String> {
    s.view().ok_or_else(|| "the session gives no view".into())
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's Altar in the session's view `s` opened over the map, both screens' assets
    /// decoded (before its first frame), of a map of SoD or before (`sod`), with the window's
    /// `keys`.
    ///
    /// # Errors
    /// No view, no open Altar in it, or an asset that does not decode.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        laying: Laying<'a>,
        (sod, keys): (bool, &'a Keys),
    ) -> Result<Self, String> {
        let view = view(&*s)?;
        let open = (laying.open(&view, (s.rules(), sod)))
            .ok_or_else(|| format!("no Altar in the view: {:?}", view.decision))?;
        let mut batch = Batch::default();
        let a = &laying.layout.altar;
        // The creatures' screen's as it opens too (its button draws it at once).
        for name in [
            &a.creatures_background,
            &a.portraits,
            &a.max,
            &a.all_creatures,
            &a.to_artifacts,
            &a.label_font,
            &a.bar.def,
            &a.bar.track,
        ] {
            load(&mut batch, laying.archives, name)?;
        }
        laying.decode(&open, &mut batch)?;
        Ok(Self {
            s,
            laying,
            keys,
            open,
            book: None,
            batch,
            levels: VecDeque::new(),
            steps: Clock::default(),
            mouse: [0, 0],
            ctrl: false,
            changed: true,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
        })
    }

    /// The level-ups `events` tell of the window's hero (`answered`: those after an answer's own),
    /// then the first that waits.
    fn told(&mut self, events: &[GameEvent], answered: bool) -> Result<(), String> {
        let view = view(&*self.s)?;
        let told = levels_of(events, self.open.id, (&view, self.s.rules()), answered);
        self.levels.extend(told);
        self.next(&view)
    }

    /// The next level-up over the window with its sample (`nwherolv.82m`, `hero_level_up`
    /// 0x4DAA2B), or without one the engine's Altar again.
    fn next(&mut self, view: &GameObservation) -> Result<(), String> {
        if let Some(level) = self.levels.pop_front() {
            let laid = (self.laying.level(view, &level)).ok_or("a level-up does not lay out")?;
            self.lines.push(format!(
                "the level-up to level {} over the Altar's window",
                level.leveled.up.level
            ));
            self.open.level_up(laid);
            let sound = &self.laying.art.level_up.sound;
            if !sound.is_empty() {
                self.heard.push(sound.clone());
            }
            return Ok(());
        }
        let laying = self.laying;
        let numbers = |handle: u16| laying.number(handle);
        let kit = (laying.catalogue, &numbers as &dyn Fn(u16) -> Option<u16>);
        if self.open.again(kit, self.s.rules().core(), view) {
            Ok(())
        } else {
            Err(format!("no Altar again: {:?}", view.decision))
        }
    }

    /// `answer` sent through the session: whether it was taken (told).
    fn send(&mut self, answer: WireAnswer, now: u64) -> Result<bool, String> {
        let refused = self.s.answer(now, answer)?;
        self.lines.push(match &refused {
            None => format!("the Altar's {answer:?} taken"),
            Some(why) => format!("the Altar's {answer:?} refused: {why}"),
        });
        Ok(refused.is_none())
    }

    /// The window's `answer` played through at the host's `now`.
    fn play(&mut self, answer: Answer, now: u64) -> Result<(), String> {
        match answer {
            Answer::Nothing => return Ok(()),
            Answer::Changed => {}
            Answer::Open(Opening::Book) => return self.open_book(),
            Answer::Open(opening) => {
                let child = (self.laying).child(&opening, self.s.rules(), &mut self.batch);
                self.lines.push(format!(
                    "the Altar's window opened {opening:?}{}",
                    if child.is_some() { "" } else { ": nothing" }
                ));
                self.open.give(child);
            }
            Answer::Described(text, picture) => {
                let popup = self.laying.popup(&mut self.batch, (text, picture))?;
                self.open.describe(popup);
            }
            Answer::Sacrifice(command) => {
                if self.send(answer_of(command)?, now)? {
                    let view = view(&*self.s)?;
                    let laying = self.laying;
                    let numbers = |handle: u16| laying.number(handle);
                    let kit = (laying.catalogue, &numbers as &dyn Fn(u16) -> Option<u16>);
                    self.open.sacrificed(kit, self.s.rules().core(), &view);
                    let events = self.s.last_events();
                    self.told(&events, false)?;
                }
            }
            Answer::Level(offer) => {
                let mut events = Vec::new();
                if let Some(offer) = offer
                    && self.send(WireAnswer::LevelUp { offer }, now)?
                {
                    events = self.s.last_events();
                }
                self.told(&events, true)?;
            }
            Answer::Leave(command, moves) => {
                if self.send(answer_of(command)?, now)? {
                    for command in moves {
                        let refused = self.s.manage(now, command.clone())?;
                        self.lines.push(match refused {
                            None => format!("the Altar's {command:?} taken"),
                            Some(why) => format!("the Altar's {command:?} refused: {why}"),
                        });
                    }
                }
                self.lines.push("the Altar's window closed".into());
                self.closed = Some(Closed::Return);
            }
        }
        self.changed = true;
        self.laying.decode(&self.open, &mut self.batch).map(|_| ())
    }

    /// The hero's spell book over the window, its facts asked of the session with the hero's
    /// artifacts as the window has them: those on the altar and what it took off or put on
    /// (`Stage::moved`; the original's hero is changed as each is picked up and dropped).
    fn open_book(&mut self) -> Result<(), String> {
        let l = self.laying;
        let fixed = Fixed {
            layout: l.layout,
            archives: l.archives,
            tables: l.tables,
            art: l.art,
            catalogue: l.catalogue,
            manifest: l.manifest,
            visitors: &[],
            sod: true,
            no_dismiss: true,
            player: l.player,
            bugs: l.bugs,
            waiting: false,
            keys: self.keys,
        };
        let by = (
            self.open.id,
            self.open.moved_artifacts(),
            Opener::HeroScreen,
        );
        let hands = (Some(self.mouse), self.ctrl);
        let book = book_play::Shown::open(&mut *self.s, fixed, by, hands)?;
        self.book = Some(Box::new(book));
        self.changed = true;
        self.booked(false);
        Ok(())
    }

    /// What the spell book did with an input or a pass taken: its lines and its samples; closed,
    /// the window takes the inputs again, by a key (`keyed`) or the mouse.
    fn booked(&mut self, keyed: bool) {
        let Some(book) = &mut self.book else {
            return;
        };
        self.lines.extend(book.report());
        self.heard.extend(book.sounds());
        if book.closed() {
            self.book = None;
            self.open.back(self.mouse, keyed);
            self.changed = true;
        }
    }

    /// `input` given to the window at the host's `now` (the module's documentation).
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        let answer = {
            let rules = self.s.rules().core();
            match *input {
                Input::Event(Event::Pointer(Some((x, y))), _) => {
                    self.mouse = [x, y];
                    self.changed |= self.open.moved(rules, self.mouse);
                    Answer::Nothing
                }
                Input::Event(Event::Click { down, at: (x, y) }, _) => {
                    self.mouse = [x, y];
                    self.changed |= self.open.moved(rules, self.mouse);
                    if down {
                        self.open.press(rules, self.mouse)
                    } else {
                        self.open.release(rules)
                    }
                }
                Input::Event(Event::Key(Key::RightButton), _) => self.open.right_press(self.mouse),
                Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(rules),
                Input::Event(Event::Key(k), _) => match scan_of(k) {
                    Some(code) => self.open.key(Scan::plain(code), k.name()),
                    None => Answer::Nothing,
                },
                Input::Event(Event::KeyUp(k), _) => self.open.key_up(rules, k.name()),
                Input::Typed(_) | Input::Event(..) => Answer::Nothing,
            }
        };
        self.play(answer, now)
    }
}

/// The session's answer of the window's `command`.
fn answer_of(command: GameCommand) -> Result<WireAnswer, String> {
    match command {
        GameCommand::Answer { answer } => Ok(answer),
        other => Err(format!("not an answer: {other:?}")),
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    /// The window's own moves go with it (`Manage` after the Altar's leave: the turn is over).
    fn shut(&mut self, why: &str, _now: u64) {
        if let Some(book) = &mut self.book {
            book.shut(&mut *self.s, why);
            self.booked(true);
        }
        self.lines.push(format!("the Altar's window closed: {why}"));
        self.closed = Some(Closed::Return);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        match *input {
            Input::Event(Event::Key(Key::LeftCtrl | Key::RightCtrl), _) => self.ctrl = true,
            Input::Event(Event::KeyUp(Key::LeftCtrl | Key::RightCtrl), _) => self.ctrl = false,
            _ => {}
        }
        if let Some(book) = &mut self.book {
            if let Input::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) =
                *input
            {
                self.mouse = [x, y];
            }
            book.input(&mut *self.s, input, now);
            self.booked(matches!(
                input,
                Input::Event(Event::Key(_) | Event::KeyUp(_), _)
            ));
            return;
        }
        if let Err(why) = self.take(input, now) {
            self.shut(&why, now);
        }
        // Taken after each input: what shows over the window goes at its button's release.
        let sounds = self.open.sounds();
        self.heard.splice(0..0, sounds);
    }

    fn tick(&mut self, now: u64) {
        if let Some(book) = &mut self.book {
            book.tick(&mut *self.s, now);
            self.booked(true);
            return;
        }
        let modal = self.open.modal_mut();
        self.changed |= self.steps.tick_type(modal, &self.batch, now);
    }

    fn waits(&self) -> bool {
        self.book.as_ref().is_some_and(|book| book.waits())
    }

    fn due(&self) -> Option<u64> {
        if let Some(book) = &self.book {
            return book.due();
        }
        self.steps.due_type(match self.open.child() {
            Some(Child::Creature(modal)) => Some(modal),
            _ => None,
        })
    }

    fn changed(&self) -> bool {
        self.changed || self.book.as_ref().is_some_and(|book| book.changed())
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        let layout = self.laying.layout;
        let draws = (self.open).draws(&layout.player_palette, &layout.message.font_palette);
        let from = (&mut self.batch, self.laying.archives);
        decoded::paint(screen, &draws, from, self.laying.bugs)?;
        match &mut self.book {
            Some(book) => book.draw(screen),
            None => Ok(()),
        }
    }

    fn boxed(&self) -> bool {
        match &self.book {
            Some(book) => book.boxed(),
            None => matches!(self.open.child(), Some(Child::Box(_))),
        }
    }

    fn hides_cursor(&self) -> bool {
        if let Some(book) = &self.book {
            return book.hides_cursor();
        }
        match self.open.child() {
            Some(Child::Creature(modal)) => modal.describes(),
            child => matches!(child, Some(Child::Held(_))),
        }
    }

    fn cursor_frame(&self) -> Option<u32> {
        if let Some(book) = &self.book {
            return book.cursor_frame();
        }
        match self.open.child() {
            Some(Child::Creature(modal)) => modal.cursor,
            _ => None,
        }
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.heard)
    }

    fn artifact(&self) -> Option<u32> {
        self.open.cursor()
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}
