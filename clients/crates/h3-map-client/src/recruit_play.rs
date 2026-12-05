//! The recruit dialog hosted in play (E24 M6 T2b, `docs/epics/E24-design-m6.md` §6.4;
//! `MCL-STUB-7` narrowed): the viewer's `Decision::Hire` (a dwelling's, a Refugee Camp's or a War
//! Machine Factory's hire, its question accepted) drawn from the engine's view over the map as a
//! hosted dialog (`crate::dialogs::host`, the map still under it) in place of its notice: asked of
//! the host at its opening (`h3_map_view::timeline::Question::window`), Recruit's purchase and
//! Cancel's close the session's answers (`Session::answer`: `HireAnswer::Buy`, `Close`), the
//! dialog given the engine's view after each (`h3_map_view::recruit::Open::after`: the no-room
//! box over it, the counts and the treasury again, or closed with the engine's decision), a
//! card's creature dialog laid out over it (`h3_map_view::recruit::child`: modal with its OK, or
//! held by the right button).
//!
//! - **No freeze for loading content** (the epic's decision): the dialog's own assets and the
//!   message box's fonts are decoded as it opens, before its first frame; a window over it
//!   decodes its own (a creature's DEF) as it opens, before it is drawn.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, the left button's
//!   press and release, the right button's (`Key::RightButton`), Enter, Escape, Backspace and M
//!   as the original's scan codes, typed digits into the amount's edit (the window's text input
//!   on while no window shows over the dialog).
//! - **The cards' creatures** (the procedure's idle tick, `dialog_creature_step` 0x4EB060, a war
//!   machine's 0x4EB250): each stepped (`h3_ui::stats::Steps`, the viewer's own generator) once
//!   the host's clock reaches the frame deadline, which then moves to the later of now and itself
//!   plus 100 ms; none while a window shows over the dialog (its loop runs no procedure of the
//!   dialog's). The creature dialog's own creature stands (*provisional*, as the army dialog's).
//! - **The cursor** (`dialogs::host`'s arrow): the default cursor's under the no-room box (a
//!   message box), none under the held creature dialog (*provisional*: as a held popup's).
//!
//! *Provisional* (the agent's): a refusal other than the no-room one is told in play's report and
//! the dialog drawn again from the view as it is; the session's error closes the dialog (told).

use std::collections::BTreeMap;

use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::creature::Sources;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::recruit::{self, After, Answer, Child, Kit, Open, Opening};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::wire::game::{GameCommand, GameManifest, GameObservation};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::recruit::MAX_KEY;
use h3_ui::stats::{Memory, STEP_MS, Steps};
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::dialogs::{Closed, Dialog, Input};
use crate::files;
use crate::window::Session;

/// The original numbers of the war machines (their own steps' weights).
const WAR_MACHINES: core::ops::RangeInclusive<u16> = 145..=148;

/// What the hosted dialog is laid out and drawn with: the map client's layout and archives, the
/// battle's asset tables, the catalogue, the game's manifest, the viewer's colour and the
/// profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub player: u8,
    pub bugs: Bugs,
}

/// The recruit dialog hosted over play's map: the session its answers go through, the dialog,
/// the assets it decoded, the descriptions' pictures' sizes, the cards' steps and their deadline,
/// the mouse as the inputs left it, whether its drawing changed, how it closed and the lines it
/// tells play's report.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    sizes: [[i32; 2]; 2],
    steps: Vec<Steps>,
    deadline: Option<u64>,
    mouse: [i32; 2],
    changed: bool,
    closed: Option<Closed>,
    /// The lines for play's report.
    pub lines: Vec<String>,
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

/// The session's view with its decision the engine's projection (`Session::decision`): the
/// fold of the seat's frames carries no hire dialog's creatures and costs (SRV-STUB-5), so the
/// in-process host reads them as it reads every decision (`HotSeat::decision`).
fn hire_view(s: &dyn Session) -> Result<GameObservation, String> {
    let mut view = s.view().ok_or("the session gives no view")?;
    view.decision = s.decision();
    Ok(view)
}

/// The sources of `fixed` and the session's rules.
fn sources<'a>(fixed: &'a Fixed<'a>, s: &'a dyn Session) -> Sources<'a> {
    Sources {
        manifest: fixed.manifest,
        rules: s.rules(),
        tables: fixed.tables,
        catalogue: fixed.catalogue,
    }
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's hire in the session's view `s` opened at the host's `now`, laid out with
    /// `fixed` and its assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no hire in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>, now: u64) -> Result<Self, String> {
        let view = hire_view(&*s)?;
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
        let open = recruit::open(
            &sources(&fixed, s),
            &view,
            (&layout.recruit, fixed.player),
            Memory::new(fixed.bugs),
        )
        .ok_or_else(|| format!("no hire in the view: {:?}", view.decision))?;
        let mut hosted = Self {
            s,
            fixed,
            open,
            batch,
            sizes,
            steps: Vec::new(),
            deadline: None,
            mouse: [0, 0],
            changed: true,
            closed: None,
            lines: Vec::new(),
        };
        hosted.decode_shown()?;
        hosted.steps = hosted.card_steps(now);
        hosted.deadline = Some(now.saturating_add(u64::from(STEP_MS)));
        Ok(hosted)
    }

    /// Each card's creature's steps from its DEF's groups (decoded), the viewer's own generator
    /// seeded by `now` and the card.
    fn card_steps(&self, now: u64) -> Vec<Steps> {
        let tables = self.fixed.tables;
        let manifest = self.fixed.manifest;
        self.open
            .hire
            .creatures
            .iter()
            .zip(0_u32..)
            .map(|(sold, k)| {
                let entry = manifest
                    .keys
                    .creatures
                    .get(usize::from(sold.creature))
                    .and_then(|key| tables.creatures.get(key));
                let frames: BTreeMap<u32, u32> = entry
                    .and_then(|e| self.batch.sprite(&e.def.to_ascii_uppercase()))
                    .map(|s| {
                        s.def
                            .groups
                            .iter()
                            .map(|g| (g.id, u32::try_from(g.frames.len()).unwrap_or(0)))
                            .collect()
                    })
                    .unwrap_or_default();
                let war_machine = entry.is_some_and(|e| WAR_MACHINES.contains(&e.original));
                // The viewer's own generator (the battle's dialog's, §7.2), seeded by the time.
                let seed = u32::try_from(now & u64::from(u32::MAX))
                    .unwrap_or(0)
                    .wrapping_add(k)
                    .wrapping_mul(2_654_435_761)
                    | 1;
                Steps::new(frames, war_machine, seed)
            })
            .collect()
    }

    /// The assets of what the dialog shows decoded (a window over it as it opens).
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

    /// The engine's view now, its hire the engine's projection ([`hire_view`]).
    fn view(&self) -> Result<GameObservation, String> {
        hire_view(&*self.s)
    }

    /// `opening` laid out over the dialog and given, its assets decoded.
    fn give(&mut self, opening: Opening) -> Result<Answer, String> {
        let fonts = |name: &str| {
            self.batch
                .font(&name.to_ascii_uppercase())
                .cloned()
                .ok_or_else(|| format!("{name}: not decoded"))
        };
        let message = &self.fixed.layout.message;
        let fonts = (fonts(&message.font)?, fonts(&message.caption_font)?);
        let sources = sources(&self.fixed, &*self.s);
        let kit = Kit {
            sources: &sources,
            stats: &self.fixed.layout.stats,
            sizes: self.sizes,
            message,
            fonts: (&fonts.0, &fonts.1),
            player: self.fixed.player,
        };
        let child = recruit::child(&mut self.open, &kit, opening);
        self.lines.push(format!(
            "the recruit dialog opened {opening:?}{}",
            if child.is_some() {
                ""
            } else {
                ": not laid out"
            }
        ));
        let answer = self.open.give(child);
        self.decode_shown()?;
        Ok(answer)
    }

    /// `answer` played through at the host's `now`: a window laid out over the dialog and its
    /// assets decoded, an answer played by the session and the dialog given the engine's view
    /// after it.
    fn play(&mut self, mut answer: Answer, now: u64) -> Result<(), String> {
        loop {
            answer = match answer {
                Answer::Nothing => return Ok(()),
                Answer::Changed => {
                    self.changed = true;
                    return Ok(());
                }
                Answer::Open(opening) => self.give(opening)?,
                Answer::Command(command) => {
                    let GameCommand::Answer { answer: wire } = command else {
                        return Err(format!("not an answer: {command:?}"));
                    };
                    let refused = self.s.answer(now, wire)?;
                    self.lines.push(match &refused {
                        None => format!("the recruit dialog's {wire:?} taken"),
                        Some(why) => format!("the recruit dialog's {wire:?} refused: {why}"),
                    });
                    let view = self.view()?;
                    let sources = sources(&self.fixed, &*self.s);
                    let after = self.open.after(&sources, &view, refused.as_deref());
                    self.changed = true;
                    match after {
                        After::Shown => return Ok(()),
                        After::Closed => {
                            self.closed = Some(Closed::Return);
                            return Ok(());
                        }
                        After::NoRoom => Answer::Open(Opening::NoRoom),
                    }
                }
            };
        }
    }

    /// `input` given to the dialog at the host's `now` (the module's documentation).
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        let scan = |code: u8, by: &str| (Scan::plain(code), by.to_owned());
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
            Input::Event(
                Event::Key(k @ (Key::Return | Key::Escape | Key::BackSpace | Key::M)),
                _,
            ) => {
                let (code, by) = match k {
                    Key::Return => scan(RETURN, "Return"),
                    Key::Escape => scan(ESCAPE, "Escape"),
                    Key::M => scan(MAX_KEY, "M"),
                    _ => scan(BACKSPACE, "BackSpace"),
                };
                self.open.key(code, &by)
            }
            Input::Event(
                Event::KeyUp(k @ (Key::Return | Key::Escape | Key::BackSpace | Key::M)),
                _,
            ) => self.open.key_up(k.name()),
            Input::Typed(c) => self.open.typed(c),
            Input::Event(..) => Answer::Nothing,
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
            self.lines.push(format!("the recruit dialog closed: {why}"));
            self.closed = Some(Closed::Return);
        }
    }

    fn tick(&mut self, now: u64) {
        let Some(deadline) = self.deadline else {
            return;
        };
        if self.open.child().is_some() || now < deadline {
            return;
        }
        for (card, steps) in self.steps.iter_mut().enumerate() {
            steps.step();
            self.open.dialog.show(card, [steps.group, steps.frame]);
        }
        self.deadline = Some(now.max(deadline.saturating_add(u64::from(STEP_MS))));
        self.changed = true;
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        for draw in self.open.draws(&self.fixed.layout.player_palette) {
            h3_ui::paint::draw(screen, &draw, &self.batch, self.fixed.bugs)?;
        }
        self.changed = false;
        Ok(())
    }

    fn types(&self) -> bool {
        self.open.child().is_none()
    }

    fn boxed(&self) -> bool {
        matches!(self.open.child(), Some(Child::Box(_)))
    }

    fn hides_cursor(&self) -> bool {
        matches!(self.open.child(), Some(Child::Held(_)))
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}
