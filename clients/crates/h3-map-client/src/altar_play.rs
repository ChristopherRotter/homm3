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
//!   window, none under a held popup, the default one under a box.
//! - **A creature type's dialog's creature** steps as its loop's idle ticks step it
//!   (`dialog_creature_step` 0x4EB060, `h3_ui::stats::Steps`) every 100 ms while it runs modally;
//!   a held one stands.
//! - **The press sample**: the model's, and a level-up's `nwherolv` as its dialog shows.
//!
//! *Provisional* (the agent's): the session's error closes the window (told). The Spell Book's
//! press opens nothing (`MCL-STUB-115`).

use std::collections::VecDeque;

use h3_map_view::altar::{Answer, Child, Open};
use h3_map_view::batch::Batch;
use h3_protocol::wire::game::{Answer as WireAnswer, GameCommand, GameEvent, GameObservation};
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::stats::{STEP_MS, Steps};

use crate::altar::Laying;
use crate::dialogs::{Closed, Dialog, Input};
use crate::hero::load;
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

/// The Altar's window hosted over the map: the window, what it is laid out with, its decoded
/// assets, the level-ups told and not shown yet, the mouse, whether its drawing changed, how it
/// closed, the lines it tells play's report, the samples its inputs started not taken yet.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    laying: Laying<'a>,
    open: Open,
    batch: Batch,
    levels: VecDeque<Level>,
    /// The modal creature type's dialog's creature and when it steps next.
    creature: Option<(Steps, u64)>,
    mouse: [i32; 2],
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
    /// decoded (before its first frame), of a map of SoD or before (`sod`).
    ///
    /// # Errors
    /// No view, no open Altar in it, or an asset that does not decode.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        laying: Laying<'a>,
        sod: bool,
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
            open,
            batch,
            levels: VecDeque::new(),
            creature: None,
            mouse: [0, 0],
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

    /// The creature of the creature type's dialog just opened, if it runs modally, stepping from
    /// the host's `now` on.
    fn steps(&mut self, now: u64) -> Option<(Steps, u64)> {
        let def = self.open.creature_mut()?.def.clone()?;
        load(&mut self.batch, self.laying.archives, &def).ok()?;
        let sprite = self.batch.sprite(&def.to_ascii_uppercase())?;
        let count = |n: usize| u32::try_from(n).unwrap_or(0);
        let frames = (sprite.def.groups.iter())
            .map(|g| (g.id, count(g.frames.len())))
            .collect();
        // The viewer's own generator, seeded by the time (as the recruit dialog's cards).
        let seed = u32::try_from(now & u64::from(u32::MAX)).unwrap_or(0) | 1;
        let first = now.saturating_add(u64::from(STEP_MS));
        Some((Steps::new(frames, false, seed), first))
    }

    /// `answer` sent through the session: whether it was taken (told).
    fn send(&mut self, answer: WireAnswer, now: u64) -> Result<bool, String> {
        let refused = self.s.answer(now, answer.clone())?;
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
            Answer::Open(opening) => {
                let child = (self.laying).child(&opening, self.s.rules(), &mut self.batch);
                self.lines.push(format!(
                    "the Altar's window opened {opening:?}{}",
                    if child.is_some() { "" } else { ": nothing" }
                ));
                self.open.give(child);
                self.creature = self.steps(now);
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
                if let Some(offer) = offer {
                    if self.send(WireAnswer::LevelUp { offer }, now)? {
                        events = self.s.last_events();
                    }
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

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(input, now) {
            self.lines.push(format!("the Altar's window closed: {why}"));
            self.closed = Some(Closed::Return);
        }
        // Taken after each input: what shows over the window goes at its button's release.
        let sounds = self.open.sounds();
        self.heard.splice(0..0, sounds);
    }

    fn tick(&mut self, now: u64) {
        let Some(def) = self.open.creature_mut() else {
            self.creature = None;
            return;
        };
        if let Some((steps, due)) = &mut self.creature
            && now >= *due
        {
            steps.step();
            (def.group, def.frame) = (steps.group, steps.frame);
            *due = now.max(due.saturating_add(u64::from(STEP_MS)));
            self.changed = true;
        }
    }

    fn due(&self) -> Option<u64> {
        self.creature.as_ref().map(|(_, due)| *due)
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        let layout = self.laying.layout;
        for draw in (self.open).draws(&layout.player_palette, &layout.message.font_palette) {
            h3_ui::paint::draw(screen, &draw, &self.batch, self.laying.bugs)?;
        }
        Ok(())
    }

    fn boxed(&self) -> bool {
        matches!(self.open.child(), Some(Child::Box(_)))
    }

    fn hides_cursor(&self) -> bool {
        matches!(self.open.child(), Some(Child::Held(_)))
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
