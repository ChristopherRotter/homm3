//! The army dialog hosted in play (E24 M6 T1c2, `docs/epics/E24-design-m6.md` §6.3;
//! `MCL-STUB-7` narrowed): the viewer's `Decision::ArmyDialog` (a join's group or a reward's
//! creatures with no room, an own mine's Leave Guards), since E24 M6 T4a its `Decision::Exchange`
//! (a map garrison's exchange, design-m6 §6.15) drawn from the engine's view over the map
//! as a hosted dialog (`crate::dialogs::host`, the map still under it) in place of its notice:
//! asked of the host at its opening (`h3_map_view::timeline::Question::window`), each of its moves
//! the session's management command (`Session::manage`) with the dialog drawn again from the
//! engine's view after it (`h3_map_view::army::again`), the windows it opens laid out over it
//! (`h3_map_view::army::child`: the creature dialog with its Dismiss and question, held by the
//! right button, the split dialog; the portrait's hero screen since E24 M6 T3c1b,
//! `crate::hero_play`, its notice where the host gives no screen); its OK closes it, the window
//! then answering the decision's `Close` as the notice's OK did.
//! - **The portrait's hero screen** (E24 M6 T3c1b, design-m6 §6.11; the click's mode 4,
//!   `town_garrison_click` 0x5D4EB7 to 0x5D4F06): the lower bar's hero's screen without Dismiss
//!   (`hero_screen_show` with `hero_screen_no_dismiss` 1) over the dialog, the inputs its own
//!   until it closes; then the click's end and the dialog drawn again whole from the engine's
//!   view (`adventure_full_update`, the dialog's redraw and the screen shown).
//!
//! - **No freeze for loading content** (the epic's decision): the dialog's own assets and the
//!   message box's fonts are decoded as it opens, before its first frame; a window over it decodes
//!   its own (a creature's DEF) as it opens, before it is drawn.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves (Shift as the
//!   keys left it), the left button's press and release, the right button's (`Key::RightButton`),
//!   Enter, Escape, Backspace and Split's D as the original's scan codes, typed characters into
//!   the split dialog's edit (the window's text input on while it shows).
//! - **The cursor** (`dialogs::host`'s arrow, the army dialog's `mouse_set_cursor(0, 1)`): the
//!   default cursor's under the Dismiss's question (a message box), none under the held creature
//!   dialog (*provisional*: as a held popup's), nor under a description held over the one that
//!   runs (E24 M6 T6h, design-m6 §6.49; `MCL-STUB-101` lifted).
//!
//! *Provisional* (the agent's): an engine's refusal of a move is told in play's report and the
//! dialog drawn again from the view as it is; the session's error closes the dialog (told).

use h3_formats::lod::LodArchive;
use h3_map_view::army::{self, Answer, Child, Kit, Open};
use h3_map_view::batch::Batch;
use h3_map_view::creature::{self, Sources};
use h3_map_view::finds::Gain;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::tables::ViewArt;
use h3_protocol::wire::game::{GameManifest, GameObservation};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::message::MessageBox;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::creature::popup;
use crate::creature_steps::Clock;
use crate::decoded;
pub(crate) use crate::decoded::decode;
use crate::dialogs::{Attended, Closed, Dialog, Hands, Input, Telling};
use crate::hero_play::{self, HeroScreen};
use crate::paint::Painter;
use crate::window::Session;

/// What the hosted dialog is laid out and drawn with: the map client's layout and archives, the
/// battle's asset tables, the catalogue, the heroes' large portraits, the game's manifest, the
/// hero screen's notice (laid out by the painter: `Notice::Hero`), the viewer's colour and the
/// profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    /// The map's art (the pictures of an Upgrade's price: E24 M6, design-m6 §6.71).
    pub art: &'a ViewArt,
    pub catalogue: &'a Catalogue,
    pub portraits: &'a [String],
    pub manifest: &'a GameManifest,
    pub hero: Option<&'a MessageBox>,
    pub player: u8,
    pub bugs: Bugs,
    /// What the portrait's hero screen is laid out with (E24 M6 T3c1b; its `no_dismiss` set);
    /// none: the notice.
    pub screen: Option<hero_play::Fixed<'a>>,
}

/// The army dialog hosted over play's map: the session its moves go through, the dialog, the
/// assets it decoded, the Dismiss's question and the descriptions' pictures' sizes, Shift and the
/// mouse as the inputs left them, whether its drawing changed, how it closed, the lines it tells
/// play's report and the press samples its inputs started not taken yet (E24 M7 T8b: taken from
/// the models after each input, so a window closed by a later one keeps its press's).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    question: MessageBox,
    sizes: [[i32; 2]; 2],
    hands: Hands,
    changed: bool,
    /// What the last Upgrade made cost, not told yet (E24 M6, `price_of`).
    paid: Option<Gain>,
    closed: Option<Closed>,
    /// The portrait's hero screen over the dialog (E24 M6 T3c1b), while it shows.
    hero: Option<HeroScreen<'a>>,
    /// Its creature dialog's creature's clock (E24 M6 T8).
    creature: Clock,
    /// The lines for play's report.
    pub lines: Vec<String>,
    heard: Vec<String>,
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
    /// The viewer's army dialog in the session's view `s`, laid out with `fixed` and its assets
    /// decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no army dialog in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
        let view = s.view().ok_or("the session gives no view")?;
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
        let open = army::open(
            &sources(&fixed, s),
            &view,
            (&layout.army, fixed.portraits, fixed.player),
            Memory::new(fixed.bugs),
        )
        .ok_or_else(|| format!("no army dialog in the view: {:?}", view.decision))?;
        let mut hosted = Self {
            s,
            fixed,
            open,
            batch,
            question,
            sizes,
            hands: Hands::default(),
            changed: true,
            paid: None,
            closed: None,
            hero: None,
            creature: Clock::default(),
            lines: Vec::new(),
            heard: Vec::new(),
        };
        hosted.decode_shown()?;
        Ok(hosted)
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

    /// The engine's view now.
    fn view(&self) -> Result<GameObservation, String> {
        self.s
            .view()
            .ok_or_else(|| "the session gives no view".into())
    }

    /// `answer` played through at the host's `now`: a window laid out over the dialog and its
    /// assets decoded, a command played by the session and the dialog given the engine's view
    /// again, the OK's close.
    fn play(&mut self, mut answer: Answer, now: u64) -> Result<(), String> {
        loop {
            // The portrait's hero screen (E24 M6 T3c1b) where the host lays it out.
            if let (Answer::Open(army::Opening::Hero), Some(fixed)) = (&answer, self.fixed.screen) {
                let mut screen =
                    HeroScreen::open(&*self.s, fixed, self.open.hero())?.handed(self.hands);
                self.lines.extend(screen.report());
                self.hero = Some(screen);
                self.changed = true;
                return Ok(());
            }
            answer = match answer {
                Answer::Nothing => return Ok(()),
                Answer::Changed => {
                    self.changed = true;
                    return Ok(());
                }
                Answer::Open(opening) => {
                    let view = self.view()?;
                    let sources = sources(&self.fixed, &*self.s);
                    let Fixed {
                        archives,
                        layout,
                        art,
                        catalogue,
                        player,
                        bugs,
                        ..
                    } = self.fixed;
                    let parts = (archives, &layout.message, art, catalogue);
                    let asks = |upgrade: &creature::Upgrade| {
                        crate::hero::upgrade_box(parts, upgrade, (player, bugs)).ok()
                    };
                    let kit = Kit {
                        sources: &sources,
                        stats: &self.fixed.layout.stats,
                        sizes: self.sizes,
                        question: &self.question,
                        upgrade: &asks,
                        split: &self.fixed.layout.split,
                        hero: self.fixed.hero,
                        player: self.fixed.player,
                    };
                    let child = army::child(&mut self.open, &kit, &view, opening);
                    self.lines.push(format!(
                        "the army dialog opened {opening:?}{}",
                        if child.is_some() {
                            ""
                        } else {
                            ": not laid out"
                        }
                    ));
                    let answer = self.open.give(child);
                    self.decode_shown()?;
                    answer
                }
                Answer::Described(text, picture) => {
                    let popup = popup(
                        &self.batch,
                        &self.fixed.layout.message,
                        (text, picture),
                        (self.fixed.player, self.fixed.bugs),
                    )?;
                    self.lines
                        .push("the creature dialog's description held".into());
                    let answer = self.open.describe(popup);
                    self.decode_shown()?;
                    answer
                }
                Answer::Command(command) => {
                    let price = hero_play::price_of(&*self.s, &command, self.fixed.bugs);
                    let refused = self.s.manage(now, command.clone())?;
                    if refused.is_none() {
                        self.paid = price.or(self.paid);
                    }
                    self.lines.push(match refused {
                        None => format!("the army dialog's {command:?} taken"),
                        Some(why) => format!("the army dialog's {command:?} refused: {why}"),
                    });
                    let view = self.view()?;
                    let layout = self.fixed.layout;
                    let sources = sources(&self.fixed, &*self.s);
                    army::again(
                        &mut self.open,
                        &sources,
                        &view,
                        (&layout.army, self.fixed.portraits),
                    );
                    self.decode_shown()?;
                    self.changed = true;
                    return Ok(());
                }
                Answer::Ok => {
                    self.closed = Some(Closed::Return);
                    self.changed = true;
                    return Ok(());
                }
            };
        }
    }

    /// The creature dialog run modally over the dialog, if it shows.
    fn viewed(&self) -> Option<&creature::Open> {
        match self.open.child() {
            Some(Child::Creature(open)) => Some(open),
            _ => None,
        }
    }

    /// `input` given to the portrait's hero screen at the host's `now`; at its close the click's
    /// end and the dialog drawn again from the engine's view (the module's documentation).
    fn take_hero(&mut self, input: &Input, now: u64) -> Result<(), String> {
        let Some(screen) = &mut self.hero else {
            return Ok(());
        };
        screen.input(&mut *self.s, input, now);
        self.lines.extend(screen.report());
        self.heard.extend(screen.sounds());
        if screen.closed() {
            self.hero = None;
            self.open.give(None);
            let view = self.view()?;
            let layout = self.fixed.layout;
            let sources = sources(&self.fixed, &*self.s);
            army::again(
                &mut self.open,
                &sources,
                &view,
                (&layout.army, self.fixed.portraits),
            );
            self.decode_shown()?;
            self.changed = true;
        }
        Ok(())
    }

    /// `input` given to the dialog at the host's `now` (the module's documentation).
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        // The mouse and the modifiers followed under the hero screen too.
        self.hands.follow(input);
        if self.hero.is_some() {
            return self.take_hero(input, now);
        }
        let key = |code: u8, by: &str| (Scan::plain(code), by.to_owned());
        // Shift or Ctrl is the split argument (`garrison_dialog_hover` 0x5D05F0, design §6.3), the
        // hover's at the next move.
        let (mouse, split) = (self.hands.mouse, self.hands.shift() || self.hands.ctrl());
        let answer = match *input {
            Input::Event(Event::Pointer(Some(_)), _) => {
                self.changed |= self.open.moved(mouse, split);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, .. }, _) => {
                self.changed |= self.open.moved(mouse, split);
                if down {
                    self.open.press(mouse, split)
                } else {
                    self.open.release()
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => self.open.right_press(mouse, split),
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(
                Event::Key(k @ (Key::Return | Key::Escape | Key::BackSpace | Key::D)),
                _,
            ) => {
                let (scan, by) = match k {
                    Key::Return => key(RETURN, "Return"),
                    Key::Escape => key(ESCAPE, "Escape"),
                    Key::D => key(army::SPLIT_KEY, "D"),
                    _ => key(BACKSPACE, "BackSpace"),
                };
                self.open.key(scan, &by)
            }
            Input::Event(
                Event::KeyUp(k @ (Key::Return | Key::Escape | Key::BackSpace | Key::D)),
                _,
            ) => self.open.key_up(k.name()),
            Input::Typed(c) => self.open.typed(c),
            Input::Event(..) => Answer::Nothing,
        };
        self.play(answer, now)
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    /// The portrait's hero screen with it (its memories kept).
    fn shut(&mut self, why: &str, _now: u64) {
        if let Some(mut screen) = self.hero.take() {
            screen.shut(&mut *self.s, why);
            self.lines.extend(screen.report());
            self.heard.extend(screen.sounds());
        }
        self.lines.push(format!("the army dialog closed: {why}"));
        self.closed = Some(Closed::Return);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(input, now) {
            self.shut(&why, now);
        }
        self.heard.extend(self.open.sounds());
    }

    /// A portrait's hero screen's pass (E24 M6 T5c2: its spell book's facts asked again); the
    /// creature dialog's creature stepped (E24 M6 T8, [`Clock`]).
    fn tick(&mut self, now: u64) {
        if let Some(screen) = &mut self.hero {
            screen.tick(&mut *self.s, now);
            self.lines.extend(screen.report());
        }
        let dialog = match self.open.child_mut() {
            Some(Child::Creature(open)) => Some(open),
            _ => None,
        };
        self.changed |= self.creature.tick(dialog, &self.batch, now);
    }

    fn due(&self) -> Option<u64> {
        let hero = self.hero.as_ref().and_then(HeroScreen::due);
        hero.or_else(|| self.creature.due(self.viewed()))
    }

    fn waits(&self) -> bool {
        self.hero.as_ref().is_some_and(HeroScreen::waits)
    }

    fn cursor_frame(&self) -> Option<u32> {
        match &self.hero {
            Some(hero) => hero.cursor_frame(),
            None => self.viewed().and_then(|open| open.modal.cursor),
        }
    }

    fn changed(&self) -> bool {
        self.changed || self.hero.as_ref().is_some_and(HeroScreen::changed)
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)?;
        if let Some(hero) = &mut self.hero {
            hero.draw(screen)?;
        }
        self.changed = false;
        Ok(())
    }

    fn types(&self) -> bool {
        match &self.hero {
            Some(hero) => hero.types(),
            None => matches!(self.open.child(), Some(Child::Split(_))),
        }
    }

    fn boxed(&self) -> bool {
        match &self.hero {
            Some(hero) => hero.boxed(),
            None => matches!(self.open.child(), Some(Child::Creature(c)) if c.asked.is_some()),
        }
    }

    fn hides_cursor(&self) -> bool {
        match &self.hero {
            Some(hero) => hero.hides_cursor(),
            None => match self.open.child() {
                Some(Child::Creature(open)) => open.describes(),
                child => matches!(child, Some(Child::Held(_))),
            },
        }
    }

    fn enlisted(&mut self) -> Option<Gain> {
        (self.paid.take()).or_else(|| self.hero.as_mut().and_then(HeroScreen::enlisted))
    }

    fn artifact(&self) -> Option<u32> {
        self.hero.as_ref().and_then(HeroScreen::artifact)
    }

    fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.heard);
        sounds.extend(self.open.sounds());
        if let Some(hero) = &mut self.hero {
            sounds.extend(hero.sounds());
        }
        sounds
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}
