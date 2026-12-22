//! The University's dialog hosted in play (E24 M6 T6b, `docs/epics/E24-design-m6.md` §6.32;
//! `MCL-STUB-7` narrowed): the viewer's `Decision::University` (a University's visit on the map)
//! drawn from the engine's view over the map as a hosted dialog (`crate::dialogs::host`, the map
//! still under it) in place of its notice: asked of the host at its opening
//! (`h3_map_view::timeline::Question::window`), Buy's purchase and OK's leave the session's
//! answers (`Session::answer`: `UniversityAnswer::Buy`, `Leave`), the dialog given the engine's
//! view after each (`h3_map_view::university::Open::after`: the skills' page again with the
//! slots and the treasury, or closed with the engine's decision); a refused slot's box over it
//! (its OK), a right press's popup held while the right button is.
//!
//! - **No freeze for loading content** (the epic's decision): the dialog's own assets (both
//!   pages': the purchase's hidden as it opens), the message box's fonts and the skills' pictures
//!   are decoded as it opens, before its first frame.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, the left button's
//!   press and release, the right button's (`Key::RightButton`), Enter and Escape as the
//!   original's scan codes.
//! - **The cursor** (`dialogs::host`'s arrow): the default cursor's under the refused slot's box,
//!   none under a held popup.
//! - **The press sample** (E24 M7 T8b): the model's (`h3_map_view::university::Open::sounds`: OK's,
//!   Buy's, Cancel's and the refused slot's box's OK; none for a disabled Buy), taken after each
//!   input and played by play as its own buttons' (`Dialog::sounds`).
//! - **Over the town screen** (M7's T6e, a Conflux's Magic University): [`University`] holds no
//!   session (each call lends it), so the town screen hosts it as the map hosts [`Hosted`]; the
//!   engine names its place (`UniversitySeen::Town`), so it lays out at the town's place with the
//!   Conflux's building (`h3_map_view::university::open`).
//! - **On another player's turn** (E24 M7 T6e2, `MCL-STUB-208` lifted; design-m7 §7.72): the
//!   town's dialog laid out read-only from the view ([`University::open_waiting`]:
//!   `h3_map_view::university::waiting`, no engine's decision and no command sent), Buy disabled
//!   on every purchase's page (no gold given), OK and Cancel closing it with nothing sent
//!   (MCL-Q103 (a)).
//!
//! *Provisional* (the agent's): a refusal of a purchase is told in play's report and the dialog
//! drawn again from the view as it is; the session's error closes the dialog (told).

use h3_formats::lod::LodArchive;
use h3_map_view::batch::{self, Batch};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::university::{self, After, Answer, Child, Kit, Open};
use h3_protocol::wire::game::{Answer as WireAnswer, GameCommand, GameObservation};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::text::Catalogue;

use crate::dialogs::{Attended, Closed, Dialog, Input};
use crate::files;
use crate::window::Session;

/// What the hosted dialog is laid out and drawn with: the map client's layout and archives, the
/// catalogue, the viewer's colour and the profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub catalogue: &'a Catalogue,
    pub player: u8,
    pub bugs: Bugs,
}

/// The University's dialog without the session its answers go through (each call lends it, so
/// the town screen hosts it too): the dialog, the assets it decoded, the skills' pictures' size,
/// the mouse as the inputs left it, whether its drawing changed, how it closed, the lines it
/// tells play's report and the press samples its inputs started not taken yet (E24 M7 T8b: taken
/// from the model after each input, so a box closed by a later one keeps its press's).
pub(crate) struct University<'a> {
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    size: [i32; 2],
    mouse: [i32; 2],
    changed: bool,
    closed: Option<Closed>,
    /// The lines for play's report.
    pub lines: Vec<String>,
    heard: Vec<String>,
    /// Whether a purchase was taken (E24 M7 T6e1: the town screen's resource bar drawn again
    /// from the view's at its close, 0x5D3B00).
    bought: bool,
    /// Laid out read-only on another player's turn (E24 M7 T6e2): its answers send nothing.
    waiting: bool,
}

/// The University's dialog hosted over play's map: the session its answers go through and the
/// dialog ([`University`]).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    university: University<'a>,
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

/// What the dialog's answers go through (E24 M7 T6e1): play's session, the town screen's replay's
/// engine game (`crate::town_frames`).
pub(crate) trait Answers {
    /// The view now.
    ///
    /// # Errors
    /// None to give.
    fn view_now(&self) -> Result<GameObservation, String>;

    /// `answer` played at the host's `now`: its refusal, none when taken.
    ///
    /// # Errors
    /// The session's own.
    fn answer_now(&mut self, now: u64, answer: WireAnswer) -> Result<Option<String>, String>;
}

impl<S: Session + ?Sized> Answers for S {
    fn view_now(&self) -> Result<GameObservation, String> {
        self.view()
            .ok_or_else(|| "the session gives no view".into())
    }

    fn answer_now(&mut self, now: u64, answer: WireAnswer) -> Result<Option<String>, String> {
        self.answer(now, answer)
    }
}

impl<'a> University<'a> {
    /// The viewer's University in the session's view `s`, laid out with `fixed` and its assets
    /// decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no University in it, or an asset that does not decode.
    pub(crate) fn open<A: Answers + ?Sized>(s: &A, fixed: Fixed<'a>) -> Result<Self, String> {
        let view = s.view_now()?;
        let open = university::open(
            fixed.catalogue,
            &view,
            (&fixed.layout.university, fixed.player),
        )
        .ok_or_else(|| format!("no University in the view: {:?}", view.decision))?;
        Self::laid(fixed, open, false)
    }

    /// The Magic University of `town` for its hero `student` laid out read-only from the view
    /// `view` under `rules` on another player's turn (E24 M7 T6e2, `MCL-STUB-208` lifted:
    /// `h3_map_view::university::waiting`, no gold so that Buy stays disabled), its assets
    /// decoded; its answers send nothing.
    ///
    /// # Errors
    /// The town part's University or the student's facts not in the view, or an asset that does
    /// not decode.
    pub(crate) fn open_waiting(
        view: &GameObservation,
        rules: &h3_game::GameRuleset,
        (town, student): (u16, u16),
        fixed: Fixed<'a>,
    ) -> Result<Self, String> {
        let (visit, slots) = university::waiting(view, rules, (town, student))
            .ok_or("no University's facts in the view")?;
        let open = university::open_visit(
            fixed.catalogue,
            (&visit, &slots),
            0,
            (&fixed.layout.university, fixed.player),
        );
        Self::laid(fixed, open, true)
    }

    /// The dialog `open` with `fixed`'s assets decoded, `waiting` read-only.
    fn laid(fixed: Fixed<'a>, open: Open, waiting: bool) -> Result<Self, String> {
        let mut batch = Batch::default();
        let layout = fixed.layout;
        // Both pages' assets as it opens (the purchase's page hidden then: its presses draw it).
        let u = &layout.university;
        for name in [
            &layout.message.font,
            &layout.message.caption_font,
            &u.background,
            &u.purchase,
            &u.skills,
            &u.bars,
            &u.resources,
            &u.ok_box,
            &u.buy_box,
            &u.ok,
            &u.buy,
            &u.cancel,
            &u.pictures,
        ] {
            decode(&mut batch, fixed.archives, name)?;
        }
        let size = batch
            .sprite(&layout.university.pictures.to_ascii_uppercase())
            .map_or([0, 0], |s| {
                [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
            });
        let mut opened = Self {
            fixed,
            open,
            batch,
            size,
            mouse: [0, 0],
            changed: true,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
            bought: false,
            waiting,
        };
        opened.decode_shown()?;
        Ok(opened)
    }

    /// The assets of what the dialog shows decoded.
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

    /// `answer` played through: a box laid out over the dialog and its assets decoded, an answer
    /// played by the session `s` at the host's `now` and the dialog given the engine's view after
    /// it.
    fn play<A: Answers + ?Sized>(
        &mut self,
        s: &mut A,
        answer: Answer,
        now: u64,
    ) -> Result<(), String> {
        match answer {
            Answer::Nothing => Ok(()),
            Answer::Changed => {
                self.changed = true;
                Ok(())
            }
            Answer::Open(opening) => {
                let fonts = |name: &str| {
                    self.batch
                        .font(&name.to_ascii_uppercase())
                        .cloned()
                        .ok_or_else(|| format!("{name}: not decoded"))
                };
                let message = &self.fixed.layout.message;
                let fonts = (fonts(&message.font)?, fonts(&message.caption_font)?);
                let kit = Kit {
                    message,
                    fonts: (&fonts.0, &fonts.1),
                    picture: (&self.fixed.layout.university.pictures, self.size),
                    player: self.fixed.player,
                    bugs: self.fixed.bugs,
                };
                let child = university::child(&self.open, &kit, &opening);
                self.lines
                    .push(format!("the University dialog opened {opening:?}"));
                self.open.give(child);
                self.changed = true;
                self.decode_shown()
            }
            Answer::Command(command) => {
                let GameCommand::Answer { answer: wire } = command else {
                    return Err(format!("not an answer: {command:?}"));
                };
                // Read-only on another player's turn (E24 M7 T6e2): OK and Cancel close it, no
                // command sent (Buy is disabled).
                if self.waiting {
                    self.lines.push(format!(
                        "the University dialog's {wire:?} on another's turn: closed"
                    ));
                    self.changed = true;
                    self.closed = Some(Closed::Return);
                    return Ok(());
                }
                let refused = s.answer_now(now, wire)?;
                self.lines.push(match &refused {
                    None => format!("the University dialog's {wire:?} taken"),
                    Some(why) => format!("the University dialog's {wire:?} refused: {why}"),
                });
                let view = s.view_now()?;
                let after = self.open.after(&view);
                self.bought |= refused.is_none() && after == After::Shown;
                self.changed = true;
                if after == After::Closed {
                    self.closed = Some(Closed::Return);
                }
                Ok(())
            }
        }
    }

    /// `input` given to the dialog at the host's `now` (the module's documentation), its answers
    /// through the session `s`.
    fn take<A: Answers + ?Sized>(
        &mut self,
        s: &mut A,
        input: &Input,
        now: u64,
    ) -> Result<(), String> {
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
            Input::Event(Event::Key(k @ (Key::Return | Key::Escape)), _) => {
                let code = if k == Key::Return { RETURN } else { ESCAPE };
                self.open.key(Scan::plain(code), k.name())
            }
            Input::Event(Event::KeyUp(k @ (Key::Return | Key::Escape)), _) => {
                self.open.key_up(k.name())
            }
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        self.play(s, answer, now)
    }

    /// Closed by the session's error or what it told (E24 M6 T8, [`Attended::shut`]), `why` (a
    /// line), whatever is over it with it, nothing answered.
    pub(crate) fn shut(&mut self, why: &str) {
        self.lines
            .push(format!("the University dialog closed: {why}"));
        self.closed = Some(Closed::Return);
    }

    /// `input` at the host's `now`, its answers through the session `s` (an error told, the dialog
    /// closed); nothing once closed.
    pub(crate) fn input<A: Answers + ?Sized>(&mut self, s: &mut A, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(s, input, now) {
            self.shut(&why);
        }
        self.heard.extend(self.open.sounds());
    }

    /// The press samples its inputs started since they were last asked (E24 M7 T8b, the model's:
    /// `h3_map_view::university::Open::sounds`), taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.heard);
        sounds.extend(self.open.sounds());
        sounds
    }

    /// Whether its drawing changed since it was last drawn or its draws taken.
    pub(crate) const fn changed(&self) -> bool {
        self.changed
    }

    /// The lines for play's report since they were last taken.
    pub(crate) fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    /// Its draws (a host's kit draws them over its screen), its change taken.
    pub(crate) fn draws(&mut self) -> Vec<h3_ui::ui::Draw> {
        self.changed = false;
        self.open.draws(&self.fixed.layout.player_palette)
    }

    /// Drawn over `screen` with its own decoded assets.
    ///
    /// # Errors
    /// A draw's asset is not decoded.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        for draw in self.draws() {
            h3_ui::paint::draw(screen, &draw, &self.batch, self.fixed.bugs)?;
        }
        Ok(())
    }

    /// Whether a message box shows over it (a refused slot's).
    pub(crate) fn boxed(&self) -> bool {
        matches!(self.open.child(), Some(Child::Box(_)))
    }

    /// Whether the cursor hides (a popup held over it).
    pub(crate) fn hides_cursor(&self) -> bool {
        matches!(self.open.child(), Some(Child::Held(_)))
    }

    /// How it closed; none while it shows.
    pub(crate) fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }

    /// Whether a purchase was taken (E24 M7 T6e1).
    pub(crate) const fn bought(&self) -> bool {
        self.bought
    }

    /// What shows topmost as the original's timeline names it (E24 M7 T6e1, the town screen's
    /// `top`): [`h3_map_view::university::Open::top`].
    pub(crate) fn top(&self) -> &'static str {
        self.open.top()
    }
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's University in the session's view `s` opened over the map
    /// ([`University::open`]).
    ///
    /// # Errors
    /// No view, no University in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
        let university = University::open(&*s, fixed)?;
        Ok(Self { s, university })
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.university.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.university.input(&mut *self.s, input, now);
    }

    fn changed(&self) -> bool {
        self.university.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.university.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.university.draw(screen)
    }

    fn types(&self) -> bool {
        false
    }

    fn boxed(&self) -> bool {
        self.university.boxed()
    }

    fn hides_cursor(&self) -> bool {
        self.university.hides_cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.university.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.university.closed()
    }
}
