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
//!   plus 100 ms (since E24 M7 T8b the host wakes for it, [`Dialog::due`]); none while a window
//!   shows over the dialog (its loop runs no procedure of the dialog's).
//! - **A card's creature dialog run modally** steps its own creature (E24 M6 T9, design-m6 §6.57):
//!   `creature_dialog_run` 0x5F47F0 sets the one frame deadline 100 ms on and its procedure steps
//!   the creature as the cards' (a war machine's 0x4EB250), so the cards go on from that deadline
//!   once it closed; held by the right button it stands (`popup_run_held` runs no procedure).
//! - **The cursor** (the default cursor's frame 0 from the opening, 0x550145, then the one a
//!   creature dialog's hover sets, which stays after it: the procedure 0x550940 sets none,
//!   [`Recruit::cursor`]): the default cursor's under the no-room box (a message box), none under
//!   the held creature dialog (*provisional*: as a held popup's).
//!
//! - **Over the town screen** (E24 M7 T5d2, `docs/epics/E24-design-m7.md` §7.36): the dialog
//!   itself is [`Recruit`], which holds no session (each call lends it), so the town screen
//!   (`crate::town_play`) hosts it over its screen or the fort's window as the map hosts
//!   [`Hosted`]: its cards stepped when the town's frames' deadline moves ([`Recruit::step_at`],
//!   the screen's shared deadline) in place of its own clock, drawn by the town screen's kit
//!   ([`Recruit::draws`]). A town's dialog closes after a purchase as the original's
//!   (`recruit_dialog_init_town`'s +0x48 98): since E09 T87 the engine closes a town's hire after
//!   any purchase (MCL-Q308 (b), GAM-DEC-008), so the dialog closes with the engine's decision
//!   (`After::Closed`); its own `Close` after the purchase dropped at E24 M7's T90 read-in
//!   (design-m7 §7.56).
//!
//! - **A purchase that leaves it open** (several creatures: a Golem Factory, a War Machine
//!   Factory; E24 M6 T9): the map's status window shows the hero's army after it at once
//!   ([`Dialog::enlisted`]), the resource bar at the close, as the original's.
//!
//! *Provisional* (the agent's): a refusal other than the no-room one is told in play's report and
//! the dialog drawn again from the view as it is; the session's error closes the dialog (told).

use std::collections::BTreeMap;

use h3_content::CreatureFlag;
use h3_formats::lod::LodArchive;
use h3_game::GameRuleset;
use h3_kernel::Handle;
use h3_map_view::batch::Batch;
use h3_map_view::creature::Sources;
use h3_map_view::engine::Creatures;
use h3_map_view::finds::Gain;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::recruit::{self, After, Answer, Child, Kit, Open, Opening};
use h3_protocol::wire::game::{
    Answer as WireAnswer, Decision, GameCommand, GameManifest, GameObservation, Hire, HireAnswer,
    HireTarget,
};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::recruit::MAX_KEY;
use h3_ui::stats::{Memory, STEP_MS, Steps};
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::creature_steps;
use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::paint::Painter;
use crate::window::{Session, by_slot, status_of};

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

/// The recruit dialog without the session its answers go through (E24 M7 T5d2: each call lends
/// it, so the town screen hosts it too): the dialog, the assets it decoded, the descriptions'
/// pictures' sizes, the cards' steps and their deadline (its own clock's, or the host's frames'
/// deadline last stepped at), the mouse as the inputs left it, whether its drawing changed,
/// whether its source is a town's (its dialog closes after a purchase) and a purchase was taken,
/// how it closed, the lines it tells play's report and the press samples its inputs started not
/// taken yet (E24 M7 T8b: taken from the model after each input, so a window closed by a later
/// one keeps its press's).
pub(crate) struct Recruit<'a> {
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    sizes: [[i32; 2]; 2],
    steps: Vec<Steps>,
    /// The steps of the creature dialog's creature over it (E24 M6 T9), and whether it opened
    /// since the town screen last asked ([`Recruit::ran_creature`]).
    creature: Option<Steps>,
    ran: bool,
    /// The default cursor's frame set last: 0 at its opening, then a creature dialog's hover's.
    cursor: u32,
    deadline: Option<u64>,
    stepped: Option<u32>,
    mouse: [i32; 2],
    changed: bool,
    bought: bool,
    /// A purchase was taken since the map last asked ([`Hosted::enlisted`]).
    paid: bool,
    /// Opened on another player's turn (E24 M8 T5b2c3b, [`Recruit::open_waiting`]): no decision
    /// of the engine's open, so its close sends nothing.
    waiting: bool,
    closed: Option<Closed>,
    /// The lines for play's report.
    pub lines: Vec<String>,
    heard: Vec<String>,
}

/// The recruit dialog hosted over play's map: the session its answers go through and the dialog
/// ([`Recruit`]).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    recruit: Recruit<'a>,
}

/// The session's view, its decision the hire as the session told it (E24 M8 T3a: its
/// `GameDecision`, the hire dialog's creatures and costs; SRV-STUB-5 lifted).
fn hire_view(s: &dyn Session) -> Result<GameObservation, String> {
    s.view().ok_or_else(|| "the session gives no view".into())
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

impl<'a> Recruit<'a> {
    /// The viewer's hire in the session's view `s` opened at the host's `now`, laid out with
    /// `fixed` and its assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no hire in it, or an asset that does not decode.
    pub(crate) fn open(s: &dyn Session, fixed: Fixed<'a>, now: u64) -> Result<Self, String> {
        let view = hire_view(s)?;
        let sources = sources(&fixed, s);
        let open = recruit::open(
            &sources,
            &view,
            (&fixed.layout.recruit, fixed.player),
            Memory::new(fixed.bugs),
        )
        .ok_or_else(|| format!("no hire in the view: {:?}", view.decision))?;
        Self::laid(fixed, open, (false, s.rules()), now)
    }

    /// The dialog of a town's `hire` on another player's turn (E24 M8 T5b2c3b, design-m8 §8.27:
    /// the host's, `h3_map_view::town::played::hire`; no decision of the engine's open), laid out
    /// read-only (`h3_map_view::recruit::open_waiting`) at the host's `now`; its close the
    /// dialog's own, nothing sent.
    ///
    /// # Errors
    /// The session gives no view, or the dialog does not lay out.
    pub(crate) fn open_waiting(
        s: &dyn Session,
        fixed: Fixed<'a>,
        hire: &Hire,
        now: u64,
    ) -> Result<Self, String> {
        let view = hire_view(s)?;
        let sources = sources(&fixed, s);
        let open = recruit::open_waiting(
            &sources,
            (&view, hire),
            (&fixed.layout.recruit, fixed.player),
            Memory::new(fixed.bugs),
        )
        .ok_or_else(|| format!("the hire does not lay out: {hire:?}"))?;
        Self::laid(fixed, open, (true, s.rules()), now)
    }

    /// The dialog `open` with its assets decoded and its cards' steps at the host's `now`
    /// (`waiting`: opened on another player's turn; the war machines the `rules`').
    fn laid(
        fixed: Fixed<'a>,
        open: Open,
        (waiting, rules): (bool, &GameRuleset),
        now: u64,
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
        let mut hosted = Self {
            fixed,
            open,
            batch,
            sizes,
            steps: Vec::new(),
            creature: None,
            ran: false,
            cursor: 0,
            deadline: None,
            stepped: None,
            mouse: [0, 0],
            changed: true,
            bought: false,
            paid: false,
            waiting,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
        };
        hosted.decode_shown()?;
        hosted.steps = hosted.card_steps(rules, now);
        Ok(hosted)
    }

    /// Its cards' creatures drawn at `shown`, each its group and frame (the original's as captured),
    /// the Kingdom Overview's recordings' viewer's (E24 L10).
    pub(crate) fn show(&mut self, shown: &[[u32; 2]]) {
        for (card, &shown) in shown.iter().enumerate() {
            self.open.dialog.show(card, shown);
        }
    }

    /// Each card's creature's steps from its DEF's groups (decoded), a war machine's by the
    /// `rules`' flag (their own weights; E24 M6 T8, R1-9), the viewer's own generator seeded by
    /// `now` and the card.
    fn card_steps(&self, rules: &GameRuleset, now: u64) -> Vec<Steps> {
        let creatures = &self.open.hire.creatures;
        (creatures.iter().zip(0_u32..))
            .map(|(sold, k)| self.steps_of(sold.creature, rules, (now, k)))
            .collect()
    }

    /// The steps of `creature` from its DEF's groups (decoded), a war machine's by the `rules`'
    /// flag, the viewer's own generator (the battle's dialog's, §7.2) seeded by `now` and `k`.
    fn steps_of(&self, creature: u16, rules: &GameRuleset, (now, k): (u64, u32)) -> Steps {
        let keys = &self.fixed.manifest.keys.creatures;
        let entry =
            (keys.get(usize::from(creature))).and_then(|key| self.fixed.tables.creatures.get(key));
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
        let war_machine = (rules.core().creature(Handle::from_raw(creature)))
            .is_some_and(|c| c.flags.contains(CreatureFlag::WarMachine));
        let seed = u32::try_from(now & u64::from(u32::MAX))
            .unwrap_or(0)
            .wrapping_add(k)
            .wrapping_mul(2_654_435_761)
            | 1;
        Steps::new(frames, war_machine, seed)
    }

    /// The assets of what the dialog shows decoded (a window over it as it opens).
    fn decode_shown(&mut self) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        decoded::draws(
            &mut self.batch,
            self.fixed.archives,
            &draws,
            self.fixed.bugs,
        )
    }

    /// `opening` laid out over the dialog at the host's `now` and given (the session `s`'s rules),
    /// its assets decoded; a creature dialog run modally starts its creature's steps, the frame
    /// deadline 100 ms on (`creature_dialog_run` 0x5F47F3).
    fn give(&mut self, s: &dyn Session, opening: Opening, now: u64) -> Result<Answer, String> {
        let fonts = |name: &str| {
            self.batch
                .font(&name.to_ascii_uppercase())
                .cloned()
                .ok_or_else(|| format!("{name}: not decoded"))
        };
        let message = &self.fixed.layout.message;
        let fonts = (fonts(&message.font)?, fonts(&message.caption_font)?);
        let sources = sources(&self.fixed, s);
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
        self.creature = None;
        if let (Some(Child::Creature(_)), Opening::Creature { card, .. }) =
            (self.open.child(), opening)
        {
            let sold = self.open.hire.creatures.get(card).map(|c| c.creature);
            self.creature = sold.map(|c| self.steps_of(c, s.rules(), (now, 0)));
            self.ran = true;
            if let Some(deadline) = &mut self.deadline {
                *deadline = now.saturating_add(u64::from(STEP_MS));
            }
        }
        Ok(answer)
    }

    /// `answer` played through at the host's `now`: a window laid out over the dialog and its
    /// assets decoded, an answer played by the session `s` and the dialog given the engine's view
    /// after it (a town's dialog closed after its purchase with the engine's decision: MCL-Q308,
    /// E09 T87).
    fn play(&mut self, s: &mut dyn Session, mut answer: Answer, now: u64) -> Result<(), String> {
        loop {
            answer = match answer {
                Answer::Nothing => return Ok(()),
                Answer::Changed => {
                    self.changed = true;
                    return Ok(());
                }
                Answer::Open(opening) => self.give(&*s, opening, now)?,
                Answer::Described(text, picture) => {
                    let message = &self.fixed.layout.message;
                    let profile = (self.fixed.player, self.fixed.bugs);
                    let popup =
                        crate::creature::popup(&self.batch, message, (text, picture), profile)?;
                    let answer = self.open.describe(popup);
                    self.decode_shown()?;
                    answer
                }
                Answer::Command(command) => {
                    let GameCommand::Answer { answer: wire } = command else {
                        return Err(format!("not an answer: {command:?}"));
                    };
                    // On another player's turn (E24 M8 T5b2c3b) no hire of the engine's is
                    // open: its close the dialog's own, nothing else answered (Recruit and Max
                    // disabled).
                    if self.waiting {
                        self.lines
                            .push(format!("the recruit dialog's {wire:?} kept: read alone"));
                        self.changed = true;
                        self.closed = Some(Closed::Return);
                        return Ok(());
                    }
                    let refused = s.answer(now, wire)?;
                    self.lines.push(match &refused {
                        None => format!("the recruit dialog's {wire:?} taken"),
                        Some(why) => format!("the recruit dialog's {wire:?} refused: {why}"),
                    });
                    let close = WireAnswer::Hire {
                        answer: HireAnswer::Close {},
                    };
                    if refused.is_none() && wire != close {
                        self.bought = true;
                        self.paid = true;
                    }
                    let view = hire_view(&*s)?;
                    let sources = sources(&self.fixed, &*s);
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

    /// `input` given to the dialog at the host's `now` (the module's documentation), its answers
    /// through the session `s`.
    fn take(&mut self, s: &mut dyn Session, input: &Input, now: u64) -> Result<(), String> {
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
        self.play(s, answer, now)
    }

    /// Closed by the session's error or what it told (E24 M6 T8, [`Attended::shut`]), `why` (a
    /// line), whatever is over it with it, nothing answered.
    pub(crate) fn shut(&mut self, why: &str) {
        self.lines.push(format!("the recruit dialog closed: {why}"));
        self.closed = Some(Closed::Return);
    }

    /// `input` at the host's `now`, its answers through the session `s` (an error told, the dialog
    /// closed); nothing once closed.
    pub(crate) fn input(&mut self, s: &mut dyn Session, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(s, input, now) {
            self.shut(&why);
        }
        if let Some(Child::Creature(modal)) = self.open.child() {
            self.cursor = modal.cursor.unwrap_or(self.cursor);
        }
        self.heard.extend(self.open.sounds());
    }

    /// The press samples its inputs started since they were last asked (E24 M7 T8b, the model's:
    /// `h3_map_view::recruit::Open::sounds`), taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.heard);
        sounds.extend(self.open.sounds());
        sounds
    }

    /// Each card's creature stepped, or the creature of the creature dialog run modally over it
    /// (none while another window shows over the dialog, or a description over that one: their
    /// loops run no procedure of the dialog's); whether it was.
    fn step(&mut self) -> bool {
        if let (Some(Child::Creature(modal)), Some(steps)) =
            (self.open.child_mut(), self.creature.as_mut())
        {
            if modal.describes() {
                return false;
            }
            steps.step();
            creature_steps::show(modal, steps);
            self.changed = true;
            return true;
        }
        if self.open.child().is_some() {
            return false;
        }
        for (card, steps) in self.steps.iter_mut().enumerate() {
            steps.step();
            self.open.dialog.show(card, [steps.group, steps.frame]);
        }
        self.changed = true;
        true
    }

    /// Its own clock at the host's `now` (over the map): the cards (the creature dialog's creature
    /// while one runs over it) stepped once the clock reaches the frame deadline, which then moves
    /// to the later of now and itself plus 100 ms.
    pub(crate) fn tick(&mut self, now: u64) {
        let Some(deadline) = self.deadline else {
            return;
        };
        if now < deadline || !self.step() {
            return;
        }
        self.deadline = Some(now.max(deadline.saturating_add(u64::from(STEP_MS))));
    }

    /// The host's millisecond its own clock steps the cards next (E24 M7 T8b, K2: the map's host
    /// wakes for it): its frame deadline, none over the town screen (the screen's deadline is),
    /// while a window but the modal creature dialog shows over it, or a description over that one
    /// (their loops run no procedure of the dialog's), or once closed.
    pub(crate) fn due(&self) -> Option<u64> {
        self.deadline
            .filter(|_| !self.covered() && self.closed.is_none())
    }

    /// Whether a window whose loop runs no procedure of the dialog's shows over it: any but the
    /// creature dialog run modally (the no-room box, one held), or a description over that one.
    /// Its host over the town screen holds the shared deadline then (`Screen::hire_covered`).
    pub(crate) fn covered(&self) -> bool {
        match self.open.child() {
            None => false,
            Some(Child::Creature(modal)) => modal.describes(),
            Some(_) => true,
        }
    }

    /// Whether a creature dialog ran modally over it since last asked (E24 M6 T9: the town
    /// screen's shared deadline is then 100 ms on, `Screen::creature_ran`, and the next telling
    /// of it only kept).
    pub(crate) const fn ran_creature(&mut self) -> bool {
        let ran = core::mem::replace(&mut self.ran, false);
        if ran {
            self.stepped = None;
        }
        ran
    }

    /// The default cursor's frame: 0 at its opening (`recruit_dialog_show`'s `mouse_set_cursor`
    /// 0x550145), then as a creature dialog over it set it last (its hover's: 1 over an item, 0
    /// elsewhere, at 0x5F4E75 and 0x5F4F81), kept after that one closed (the procedure 0x550940
    /// sets none).
    pub(crate) const fn cursor(&self) -> u32 {
        self.cursor
    }

    /// The host's frames' `deadline` now (E24 M7 T5d2: over the town screen, its shared deadline,
    /// which the dialog's tick moves on): the cards (or the creature dialog's creature) stepped
    /// when it moved since last told (the first telling only kept: the cards stand at the
    /// opening); whether they were.
    pub(crate) fn step_at(&mut self, deadline: u32) -> bool {
        self.deadline = None;
        match self.stepped.replace(deadline) {
            Some(last) if last != deadline => self.step(),
            _ => false,
        }
    }

    /// Whether its drawing changed since it was last drawn or its draws taken.
    pub(crate) const fn changed(&self) -> bool {
        self.changed
    }

    /// The lines for play's report since they were last taken.
    pub(crate) fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    /// Its draws (the town screen's kit draws them over its screen: E24 M7 T5d2), its change
    /// taken.
    pub(crate) fn draws(&mut self) -> Vec<h3_ui::ui::Draw> {
        self.changed = false;
        self.open.draws(&self.fixed.layout.player_palette)
    }

    /// Drawn over `screen` with its own decoded assets.
    ///
    /// # Errors
    /// A draw's asset is not decoded.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        let draws = self.draws();
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)
    }

    /// Whether its amount's edit takes typed digits (no window over it).
    pub(crate) fn types(&self) -> bool {
        self.open.child().is_none()
    }

    /// Whether a message box shows over it (the no-room box).
    pub(crate) fn boxed(&self) -> bool {
        matches!(self.open.child(), Some(Child::Box(_)))
    }

    /// Whether the cursor hides (a creature dialog held over it, or a description over the one
    /// that runs).
    pub(crate) fn hides_cursor(&self) -> bool {
        match self.open.child() {
            Some(Child::Creature(modal)) => modal.describes(),
            child => matches!(child, Some(Child::Held(_))),
        }
    }

    /// Whether a purchase was taken (E24 M7 T5d2: the town screen's facts after it).
    pub(crate) const fn bought(&self) -> bool {
        self.bought
    }

    /// How it closed; none while it shows.
    pub(crate) fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's hire in the session's view `s` opened at the host's `now` over the map
    /// ([`Recruit::open`]), its cards on its own clock (100 ms on).
    ///
    /// # Errors
    /// No view, no hire in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>, now: u64) -> Result<Self, String> {
        let mut recruit = Recruit::open(&*s, fixed, now)?;
        recruit.deadline = Some(now.saturating_add(u64::from(STEP_MS)));
        Ok(Self { s, recruit })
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
        self.recruit.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.recruit.input(&mut *self.s, input, now);
    }

    fn tick(&mut self, now: u64) {
        self.recruit.tick(now);
    }

    fn due(&self) -> Option<u64> {
        self.recruit.due()
    }

    fn changed(&self) -> bool {
        self.recruit.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.recruit.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.recruit.draw(screen)
    }

    fn types(&self) -> bool {
        self.recruit.types()
    }

    fn boxed(&self) -> bool {
        self.recruit.boxed()
    }

    fn hides_cursor(&self) -> bool {
        self.recruit.hides_cursor()
    }

    fn cursor_frame(&self) -> Option<u32> {
        Some(self.recruit.cursor())
    }

    /// After a purchase that leaves the dialog open: the visitor's army and status as the engine
    /// has them now.
    fn enlisted(&mut self) -> Option<Gain> {
        let paid = core::mem::replace(&mut self.recruit.paid, false);
        let Some(Decision::Hire { hire }) = self.s.decision().filter(|_| paid) else {
            return None;
        };
        let HireTarget::Hero { hero } = hire.target else {
            return None;
        };
        let army = self.s.army(hero)?;
        Some(Gain {
            army: by_slot(&army, &Creatures::new(self.s.rules())),
            slotted: true,
            shown: status_of(&*self.s, Some(hero)),
            ..Gain::default()
        })
    }

    fn sounds(&mut self) -> Vec<String> {
        self.recruit.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.recruit.closed()
    }
}
