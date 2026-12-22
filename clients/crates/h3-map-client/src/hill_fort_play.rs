//! A Hill Fort's window hosted in play (E24 M6 T6e, `docs/epics/E24-design-m6.md` §6.41;
//! `MCL-STUB-7` narrowed): the viewer's `Decision::HillFort` drawn from the engine's view over the
//! map as a hosted dialog (`crate::dialogs::host`, the map still under it) in place of its notice:
//! asked of the host at its opening (`h3_map_view::timeline::Question::window`), a row's upgrade,
//! All's and OK's leave the session's answers (`Session::answer`: `HillFortAnswer::Upgrade`,
//! `All`, `Leave`), the window given the engine's view after each
//! (`h3_map_view::hill_fort::Open::after`: the rows and the sum again, or closed with the engine's
//! decision); a refusal's text, the hero's box and a creature's dialog laid out over it
//! (`h3_map_view::hill_fort::child`).
//!
//! - **No freeze for loading content** (the epic's decision): the window's own assets (every
//!   state's buttons) and the message box's fonts are decoded as it opens, before its first frame;
//!   a window over it decodes its own as it opens, before it is drawn.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, the left button's
//!   press and release, the right button's (`Key::RightButton`), Enter, Escape, 1 to 7 and A as
//!   the original's scan codes.
//! - **The cursor** (`dialogs::host`'s arrow until the mouse enters an item, then the default
//!   cursor's frame the procedure sets: 1 over an item with a text, 0 elsewhere,
//!   [`Dialog::cursor_frame`]): the default cursor's under a box, none under a held window.
//! - **The press sample**: the model's (`h3_map_view::hill_fort::Open::sounds`), taken after each
//!   input and played by play as its own buttons' (`Dialog::sounds`).
//! - **The original's two oddities** are kept until the user answers: an upgraded stack's second
//!   price left without its picture (MCL-Q229), the item the last window left entered told nothing
//!   as the next one's first (MCL-Q230: `Fixed::hovered`, the window's own over play's run).
//!
//! *Provisional* (the agent's): a refused answer is told in play's report and the window drawn
//! again from the view as it is; the session's error closes the window (told); the creature
//! dialog's own creature stands (as the recruit dialog's).

use std::cell::Cell;

use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::creature::Sources;
use h3_map_view::hill_fort::{self, After, Answer, Child, Kit, Open, Opening};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::wire::game::{GameCommand, GameManifest, GameObservation};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::hill_fort::{ALL_KEY, FIRST_KEY};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::dialogs::{Closed, Dialog, Input};
use crate::files;
use crate::window::Session;

/// The profile of the original's two oddities the window keeps until they are answered
/// (MCL-Q229, MCL-Q230).
const ODDITIES: Bugs = Bugs::Original;

/// What the hosted window is laid out and drawn with: the map client's layout and archives, the
/// battle's asset tables, the heroes' large portraits, the catalogue, the game's manifest, the
/// viewer's colour, the profile and the item the last window left entered.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub portraits: &'a [String],
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub player: u8,
    pub bugs: Bugs,
    pub hovered: &'a Cell<Option<u16>>,
}

/// The Hill Fort's window hosted over play's map: the session its answers go through, the window,
/// the assets it decoded, the creature dialog's descriptions' pictures' sizes, the mouse as the
/// inputs left it, whether its drawing changed, how it closed, the lines it tells play's report
/// and the press samples its inputs started not taken yet.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    sizes: [[i32; 2]; 2],
    mouse: [i32; 2],
    changed: bool,
    closed: Option<Closed>,
    lines: Vec<String>,
    heard: Vec<String>,
}

/// `name` decoded into `batch` from `archives` unless it is already.
fn decode(batch: &mut Batch, archives: &[LodArchive<'_>], name: &str) -> Result<(), String> {
    let name = name.to_ascii_uppercase();
    if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
        return Ok(());
    }
    let (_, data) = files::find(archives, &name)?.ok_or(format!("{name}: in no archive"))?;
    batch.add(&name, &data).map_err(|e| e.to_string())
}

/// The session's view.
fn view(s: &dyn Session) -> Result<GameObservation, String> {
    s.view().ok_or_else(|| "the session gives no view".into())
}

/// The sources of `fixed` and the session's rules.
fn sources<'a>(fixed: Fixed<'a>, s: &'a dyn Session) -> Sources<'a> {
    Sources {
        manifest: fixed.manifest,
        rules: s.rules(),
        tables: fixed.tables,
        catalogue: fixed.catalogue,
    }
}

/// The scan code of a key the window takes: Enter, Escape, 1 to 7, A.
const fn code(key: Key) -> Option<u8> {
    Some(match key {
        Key::Return => RETURN,
        Key::Escape => ESCAPE,
        Key::A => ALL_KEY,
        Key::Digit1 => FIRST_KEY,
        Key::Digit2 => FIRST_KEY + 1,
        Key::Digit3 => FIRST_KEY + 2,
        Key::Digit4 => FIRST_KEY + 3,
        Key::Digit5 => FIRST_KEY + 4,
        Key::Digit6 => FIRST_KEY + 5,
        Key::Digit7 => FIRST_KEY + 6,
        _ => return None,
    })
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's Hill Fort in the session's view `s` opened over the map, laid out with
    /// `fixed` and its assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no Hill Fort in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
        let view = view(&*s)?;
        let open = hill_fort::open(
            (&sources(fixed, &*s), fixed.portraits),
            &view,
            (&fixed.layout.hill_fort, fixed.player),
            (fixed.hovered.get(), ODDITIES),
            Memory::new(fixed.bugs),
        )
        .ok_or_else(|| format!("no Hill Fort in the view: {:?}", view.decision))?;
        let mut batch = Batch::default();
        let layout = fixed.layout;
        let described = [&layout.stats.morale_described, &layout.stats.luck_described];
        let buttons = layout.hill_fort.rows.iter().chain(&layout.hill_fort.all);
        for name in [&layout.message.font, &layout.message.caption_font]
            .into_iter()
            .chain(described)
            .chain(buttons)
        {
            decode(&mut batch, fixed.archives, name)?;
        }
        let sizes = described.map(|d| {
            batch.sprite(&d.to_ascii_uppercase()).map_or([0, 0], |s| {
                [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
            })
        });
        let mut hosted = Self {
            s,
            fixed,
            open,
            batch,
            sizes,
            mouse: [0, 0],
            changed: true,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
        };
        hosted.decode_shown()?;
        Ok(hosted)
    }

    /// The assets of what the window shows decoded.
    fn decode_shown(&mut self) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        let scene = Scene {
            draws: draws.into_iter().map(Draw::Dialog).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs: self.fixed.bugs,
        };
        for name in batch::names(&scene) {
            decode(&mut self.batch, self.fixed.archives, &name)?;
        }
        Ok(())
    }

    /// `opening` laid out over the window and given, its assets decoded.
    fn give(&mut self, opening: &Opening) -> Result<(), String> {
        let message = &self.fixed.layout.message;
        let font = |name: &str| {
            self.batch
                .font(&name.to_ascii_uppercase())
                .cloned()
                .ok_or_else(|| format!("{name}: not decoded"))
        };
        let fonts = (font(&message.font)?, font(&message.caption_font)?);
        let kit = Kit {
            sources: &sources(self.fixed, &*self.s),
            stats: &self.fixed.layout.stats,
            sizes: self.sizes,
            message,
            fonts: (&fonts.0, &fonts.1),
            player: self.fixed.player,
        };
        let child = hill_fort::child(&mut self.open, &kit, opening);
        let laid = if child.is_some() {
            ""
        } else {
            ": not laid out"
        };
        self.lines
            .push(format!("the Hill Fort's window opened {opening:?}{laid}"));
        self.open.give(child);
        self.changed = true;
        self.decode_shown()
    }

    /// `answer` played through at the host's `now`: a window laid out over it, an answer played
    /// by the session and the window given the engine's view after it.
    fn play(&mut self, answer: Answer, now: u64) -> Result<(), String> {
        match answer {
            Answer::Nothing => Ok(()),
            Answer::Changed => {
                self.changed = true;
                Ok(())
            }
            Answer::Open(opening) => self.give(&opening),
            Answer::Command(command) => {
                let GameCommand::Answer { answer: wire } = command else {
                    return Err(format!("not an answer: {command:?}"));
                };
                let refused = self.s.answer(now, wire)?;
                self.lines.push(match &refused {
                    None => format!("the Hill Fort's {wire:?} taken"),
                    Some(why) => format!("the Hill Fort's {wire:?} refused: {why}"),
                });
                let view = view(&*self.s)?;
                let facts = (&sources(self.fixed, &*self.s), self.fixed.portraits);
                let after = self.open.after(facts, &view);
                self.changed = true;
                if after == After::Closed {
                    self.closed = Some(Closed::Return);
                }
                self.decode_shown()
            }
        }
    }

    /// `input` given to the window at the host's `now` (the module's documentation).
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                self.mouse = [x, y];
                self.changed |= self.open.moved(self.mouse);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                self.mouse = [x, y];
                self.changed |= self.open.moved(self.mouse);
                if down {
                    self.open.press(self.mouse)
                } else {
                    self.open.release()
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => self.open.right_press(self.mouse),
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(Event::Key(k), _) => code(k).map_or(Answer::Nothing, |code| {
                self.open.key(Scan::plain(code), k.name())
            }),
            Input::Event(Event::KeyUp(k), _) => self.open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        self.play(answer, now)
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(input, now) {
            self.lines
                .push(format!("the Hill Fort's window closed: {why}"));
            self.closed = Some(Closed::Return);
        }
        self.fixed.hovered.set(self.open.dialog.hovered());
        self.heard.extend(self.open.sounds());
    }

    fn tick(&mut self, _now: u64) {}

    fn changed(&self) -> bool {
        self.changed
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        for draw in self.open.draws(&self.fixed.layout.player_palette) {
            h3_ui::paint::draw(screen, &draw, &self.batch, self.fixed.bugs)?;
        }
        Ok(())
    }

    fn types(&self) -> bool {
        false
    }

    fn boxed(&self) -> bool {
        matches!(self.open.child(), Some(Child::Box(_)))
    }

    fn hides_cursor(&self) -> bool {
        self.open.child().is_some_and(Child::held)
    }

    fn cursor_frame(&self) -> Option<u32> {
        self.open.dialog.cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.heard)
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}
