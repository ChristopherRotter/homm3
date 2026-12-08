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
//!
//! *Provisional* (the agent's): an engine's refusal of a move is told in play's report and the
//! screen drawn again from the view as it is; the session's error closes the screen (told). The
//! screen opens and closes without a fade, as the army dialog (not recorded in play).

use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::creature::{self, Sources};
use h3_map_view::hero::{self, Answer, Child, Kit, Open, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::tables::ViewArt;
use h3_protocol::wire::game::{GameCommand, GameManifest, GameObservation, Manage};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::army_play::decode;
use crate::dialogs::{Closed, Dialog, Input};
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
/// portrait), the viewer's colour and the profile.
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

/// The session's view now.
fn view(s: &dyn Session) -> Result<GameObservation, String> {
    s.view().ok_or_else(|| "the session gives no view".into())
}

/// The screen of hero `hero` in `view` and its window laid out (the module's documentation).
fn shown(
    fixed: &Fixed<'_>,
    s: &dyn Session,
    view: &GameObservation,
    hero: u16,
) -> Result<(hero::Screen, MessageBox), String> {
    let sources = sources(fixed, s);
    let portraits = Portraits {
        large: &fixed.art.status.portraits,
        small: &fixed.art.lists.portraits,
    };
    let visiting = fixed.no_dismiss || fixed.visitors.contains(&hero);
    let screen = hero::of(
        &sources,
        view,
        hero,
        (&fixed.layout.hero, portraits, visiting),
    )
    .ok_or_else(|| format!("no hero screen of hero {hero} in the view"))?;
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
/// and the mouse as the inputs left them, the hero shown, whether its drawing changed, whether it
/// closed and the hero the engine dismissed at its close, the lines it tells play's report.
pub(crate) struct HeroScreen<'a> {
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    question: MessageBox,
    sizes: [[i32; 2]; 2],
    shift: bool,
    mouse: [i32; 2],
    hero: u16,
    changed: bool,
    closed: bool,
    dismissed: Option<u16>,
    lines: Vec<String>,
}

impl<'a> HeroScreen<'a> {
    /// The screen of the viewer's hero `hero` in the session's view, laid out with `fixed` and its
    /// assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no screen of the hero in it, or an asset that does not decode.
    pub(crate) fn open(s: &dyn Session, fixed: Fixed<'a>, hero: u16) -> Result<Self, String> {
        let view = view(s)?;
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
        let (screen, window) = shown(&fixed, s, &view, hero)?;
        let mut opened = Self {
            fixed,
            open: Open::new(window, screen, Memory::new(fixed.bugs)),
            batch,
            question,
            sizes,
            shift: false,
            mouse: [0, 0],
            hero,
            changed: true,
            closed: false,
            dismissed: None,
            lines: vec![format!("the hero screen of hero {hero} opened")],
        };
        opened.decode_shown()?;
        Ok(opened)
    }

    /// The assets of what the screen shows decoded (a window over it as it opens).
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

    /// `answer` played through at the host's `now`: a window laid out over the screen and its
    /// assets decoded, a command played by the session and the screen given the engine's view
    /// again, another hero's screen shown, the close (Dismiss's with the engine's dismissal).
    fn play(&mut self, s: &mut dyn Session, mut answer: Answer, now: u64) -> Result<(), String> {
        let texts = self.fixed.catalogue;
        loop {
            answer = match answer {
                Answer::Nothing => return Ok(()),
                // stub: MCL-STUB-105 (the artifacts' moves in play: the screen is made without
                // them, so it never asks a refresh for a held artifact; T3c2b2)
                Answer::Changed | Answer::Refresh => {
                    self.changed = true;
                    return Ok(());
                }
                Answer::Open(opening) => {
                    let view = view(s)?;
                    let fixed = self.fixed;
                    let sources = sources(&fixed, &*s);
                    let told = |told: &hero::Told, style: Style| {
                        crate::hero::told_box(
                            (
                                fixed.archives,
                                &fixed.layout.message,
                                fixed.art,
                                fixed.catalogue,
                            ),
                            (told, style),
                            (fixed.player, fixed.bugs),
                        )
                    };
                    let kit = Kit {
                        sources: &sources,
                        stats: &fixed.layout.stats,
                        sizes: self.sizes,
                        question: &self.question,
                        split: &fixed.layout.split,
                        quick: (&fixed.layout.hero_quick_view, &fixed.art.status),
                        told: &told,
                        player: fixed.player,
                    };
                    let named = format!("{opening:?}");
                    let child = hero::child(&mut self.open, &kit, &view, opening);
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
                // A drop's move and its question's assembly (T3c2b1): unreached in play until
                // the artifacts' moves are (MCL-STUB-105), played as the other commands.
                Answer::Commands(commands) => {
                    self.managed(s, commands, now)?;
                    return Ok(());
                }
                Answer::Hero(k) => {
                    let hero = *self
                        .open
                        .screen
                        .heroes
                        .get(k)
                        .ok_or_else(|| format!("no hero listed at row {k}"))?;
                    let view = view(s)?;
                    let (screen, window) = shown(&self.fixed, &*s, &view, hero)?;
                    self.hero = hero;
                    self.open.show(window, screen);
                    self.lines
                        .push(format!("the hero screen shows hero {hero}"));
                    self.decode_shown()?;
                    self.changed = true;
                    return Ok(());
                }
                Answer::Exit => {
                    self.lines.push("the hero screen closed".into());
                    self.closed = true;
                    self.changed = true;
                    return Ok(());
                }
                Answer::Dismiss => {
                    self.closed = true;
                    self.changed = true;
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
            let refused = s.manage(now, command.clone())?;
            self.lines.push(match refused {
                None => format!("the hero screen's {command:?} taken"),
                Some(why) => format!("the hero screen's {command:?} refused: {why}"),
            });
        }
        let view = view(s)?;
        let (screen, window) = shown(&self.fixed, &*s, &view, self.hero)?;
        self.open.refresh(window, screen, texts);
        self.decode_shown()?;
        self.changed = true;
        Ok(())
    }

    /// `input` given to the screen at the host's `now` (the module's documentation).
    fn take(&mut self, s: &mut dyn Session, input: &Input, now: u64) -> Result<(), String> {
        let texts = self.fixed.catalogue;
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                self.mouse = [x, y];
                self.changed |= self.open.moved(self.mouse, texts);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                self.mouse = [x, y];
                self.changed |= self.open.moved(self.mouse, texts);
                if down {
                    self.open.press(self.mouse, (false, self.shift), texts)
                } else {
                    self.open.release(texts)
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => {
                self.open.press(self.mouse, (true, self.shift), texts)
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            // Shift as the keys leave it: a press sees it.
            Input::Event(Event::Key(Key::LeftShift | Key::RightShift), _) => {
                self.shift = true;
                Answer::Nothing
            }
            Input::Event(Event::KeyUp(Key::LeftShift | Key::RightShift), _) => {
                self.shift = false;
                Answer::Nothing
            }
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
            self.lines.push(format!("the hero screen closed: {why}"));
            self.closed = true;
            self.changed = true;
        }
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
        for draw in self.open.draws(&self.fixed.layout.player_palette) {
            h3_ui::paint::draw(screen, &draw, &self.batch, self.fixed.bugs)?;
        }
        self.changed = false;
        Ok(())
    }

    /// Whether the split dialog's edit takes typed text.
    pub(crate) fn types(&self) -> bool {
        matches!(self.open.child(), Some(Child::Split(_)))
    }

    /// Whether a message box shows over it: a box, the creature dialog's question.
    pub(crate) fn boxed(&self) -> bool {
        match self.open.child() {
            Some(Child::Told(_)) => true,
            Some(Child::Creature(c)) => c.asked.is_some(),
            _ => false,
        }
    }

    /// Whether a held popup hides the cursor.
    pub(crate) fn hides_cursor(&self) -> bool {
        matches!(self.open.child(), Some(Child::Held(_)))
    }

    /// Whether it closed.
    pub(crate) const fn closed(&self) -> bool {
        self.closed
    }

    /// The hero the engine dismissed at its close, none.
    pub(crate) const fn dismissed(&self) -> Option<u16> {
        self.dismissed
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

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.screen.input(&mut *self.s, input, now);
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

    fn closed(&self) -> Option<Closed> {
        self.screen.closed().then_some(Closed::Return)
    }
}
