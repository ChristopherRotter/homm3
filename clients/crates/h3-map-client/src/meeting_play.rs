//! The meeting hosted in play (E24 M6 T4b4, `docs/epics/E24-design-m6.md` §6.20; `MCL-STUB-7`
//! narrowed): the viewer's `Decision::Meeting` (its hero stepped onto another of its heroes, or
//! onto an ally's: GAM-DEC-003, GAM-TEM-003) drawn from the engine's view over the map as a hosted
//! dialog (`crate::dialogs::host`) in place of its notice: asked of the host at its opening
//! (`h3_map_view::timeline::Question::window`), on T4b1 to T4b3b's model
//! (`h3_map_view::meeting::Open`, design §6.16 to §6.19) as the recording tool's host plays it
//! (`crate::meeting`), but through the session: each of its commands (a stack's move, split or
//! dismissal; an artifact's move; a combination's assembly or disassembly) the session's
//! management command (`Session::manage`) with the screen laid out again from the engine's view
//! after it (`meeting::Open::update`; TRAPS, "A hosted window reads the engine's projection"),
//! the windows it opens laid out over it (`h3_map_view::meeting::child`: a box, the creature
//! dialog held or modal, the split dialog), a portrait's hero screen over it without Dismiss
//! (`crate::hero_play::HeroScreen`, `hero_screen_show` with edx 1 from 0x5B00D6), at whose close
//! the meeting is laid out again (`meeting::Open::refresh`) and the mouse moved at the pointer
//! (observed, `portrait-exit`); OK (Enter) closes it, a held artifact kept where it was picked up
//! (MCL-Q211 (b), design §6.57), the window then answering the decision's `Close` as the notice's
//! OK did.
//!
//! - **The artifacts' moves** (design §6.18): with a session that reads them
//!   (`Session::artifact_moves`) the screen takes them (`meeting::Open::with_artifact_moves`),
//!   both heroes laid out from the session's reads while one is held
//!   (`Session::artifact_held` with the hero dropped on: the host's answer to `GameQuery::Held`): the
//!   hero without it, the positions lit on either hero, each backpack's refusal and, in SoD, what
//!   a drop does there. The drop's question asked once per player and combination (the session's
//!   memory, `Session::combinations`, `remember`; shared with the portraits' hero screens). In the
//!   original's profile the close gives a held artifact to the visitor (`swap_manager_close`
//!   0x5AED20) by the engine's move to the place the session reads, the combination it completes
//!   there remembered (`hero::given_back`: the hero screen's give-back, the same
//!   `hero_give_artifact`). The cursor is the held artifact's
//!   ([`Hosted`]'s `Dialog::artifact`) while nothing shows over the screen.
//! - **A network game's trade** (E24 M6 T9, design §6.61; GAM-TEM-005): an ally's human's hero met
//!   over a server, hosted on both machines: the visitor's as its decision's window, the visited
//!   hero's player's as the trade comes on the other's turn (`Session::trade_due`), its portrait's
//!   hero screen as on another player's turn (`Fixed::waiting`). The session's trade is read again
//!   at each pass ([`Hosted::follow`]): what the other player changed laid out at once
//!   (`meeting::Open::synced`), the screen closed with the trade (the visitor's OK, its turn's end,
//!   a seat handed over). OK by the visited hero's player closes its own screen alone, the action
//!   given back first if it has it (MCL-Q257 (b)). An artifact held at any close, or as the action is
//!   passed, stays where it was: nothing is sent (the user, 2026-12-22).
//! - **No freeze for loading content** (the epic's decision): the screen's fonts and pictures are
//!   decoded as it opens, before its first frame; a window over it decodes its own as it opens.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, the left button's
//!   press and release (Shift as the keys left it), the right button's (`Key::RightButton`),
//!   Enter, Escape and Backspace as the original's scan codes, typed characters into the split
//!   dialog's edit (the window's text input on while it shows).
//! - **The cursor** (`dialogs::host`'s arrow): the default cursor's under a box or the creature
//!   dialog's question, none under a held popup.
//!
//! *Provisional* (the agent's): an engine's refusal of a move is told in play's report and the
//! screen laid out again from the view as it is; the session's error closes the screen (told).
//! The screen opens and closes without a fade, as the army dialog (not recorded in play). The
//! session's memory of the combinations goes to a portrait's hero screen and comes back at its
//! close (one player's, design §6.13).

use h3_map_view::batch::Batch;
use h3_map_view::creature::{self, Sources};
use h3_map_view::hero::{self, Child, Held, Kit, Portraits};
use h3_map_view::meeting::{self, Answer, Meeting, Open};
use h3_protocol::wire::game::{GameCommand, GameObservation, Manage};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{BACKSPACE, ESCAPE, RETURN, Scan};
use h3_ui::message::{MessageBox, Style};
use h3_ui::stats::Memory;

use crate::creature::popup;
use crate::creature_steps::Clock;
use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Hands, Input};
use crate::hero_play::{Fixed, HeroScreen};
use crate::window::{Session, Traded};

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

/// An artifact held on the meeting's cursor: both heroes (the visitor first), the hero it is off
/// and the artifact.
type Holding = ([u16; 2], u16, Held);

/// The meeting in the session's view and its window laid out (in the viewer's colours, the map's
/// kind); with an artifact `held` on the cursor both heroes from the session's reads
/// (`Session::artifact_held` of the hero it is off, dropped on each: design §6.20): the view as if
/// it were off its hero, the positions lit on each (its own position on the hero it is off), each
/// backpack's refusal and, in SoD, what a drop does on each position.
fn laid(
    fixed: &Fixed<'_>,
    s: &dyn Session,
    held: Option<&Holding>,
) -> Result<(Meeting, MessageBox), String> {
    let sources = sources(fixed, s);
    let portraits = Portraits {
        large: &fixed.art.status.portraits,
        small: &fixed.art.lists.portraits,
    };
    let of = |view: &GameObservation| {
        meeting::of(&sources, view, (&fixed.layout.hero, portraits))
            .ok_or_else(|| format!("no meeting in the view: {:?}", view.decision))
    };
    let mut shown = match held {
        None => of(&view(s)?)?,
        Some((heroes, off, h)) => {
            let read = |onto: u16| {
                s.artifact_held((*off, onto), h).ok_or_else(|| {
                    format!(
                        "the session reads no hero {off} without its artifact at {:?} dropped on \
                         hero {onto}",
                        h.place
                    )
                })
            };
            let reads = [read(heroes[0])?, read(heroes[1])?];
            let mut shown = of(&reads[0].view)?;
            for (screen, read) in shown.heroes.iter_mut().zip(&reads) {
                // Its own position lit on the hero it is off (a drop there puts it back).
                // stub: MCL-STUB-149 (the other player of a trade sees it at its place still)
                let own = Held {
                    at: h.at.filter(|_| screen.hero == *off),
                    ..*h
                };
                screen.lit = crate::held::lit(&read.takes, &own, &screen.positions);
                crate::held::lift(screen, &read.lifts);
                screen.refusal = read.refusal;
                if fixed.sod {
                    screen.dropped = hero::dropped(&sources, &screen.artifacts, h.artifact);
                }
            }
            shown
        }
    };
    if !fixed.sod {
        // Before SoD a worn combination or part asks nothing (E24 M6 T8, R2-4, as the hero
        // screen's: `crate::hero_play`).
        for screen in &mut shown.heroes {
            screen.asks = [None; hero::POSITIONS];
        }
    }
    let window = meeting::layout(
        &fixed.layout.meeting,
        &shown,
        (fixed.player, fixed.sod, fixed.bugs),
        fixed.catalogue,
    );
    Ok((shown, window))
}

/// The meeting hosted over play's map: the session its moves go through, what it is drawn with
/// (the hero screen's: a portrait's screen opens with them, its `no_dismiss` set), the screen, the
/// assets it decoded, the creature dialog's question and the descriptions' pictures' sizes, Shift
/// and the mouse as the inputs left them, whether a portrait's hero screen was opened by the right
/// button, whether its drawing changed, how it closed, the portrait's hero screen while it shows,
/// its creature dialog's creature's clock and the lines it tells play's report, the press samples
/// its inputs started not taken yet (E24 M7 T8b: taken from the models after each input, so a
/// window closed by a later one keeps its press's), the trade as the screen shows it (E24 M6 T9;
/// none in any other meeting).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    question: MessageBox,
    sizes: [[i32; 2]; 2],
    hands: Hands,
    right: bool,
    changed: bool,
    closed: Option<Closed>,
    hero: Option<HeroScreen<'a>>,
    creature: Clock,
    lines: Vec<String>,
    heard: Vec<String>,
    traded: Option<Traded>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's meeting in the session's view `s`, laid out with `fixed` and its assets decoded
    /// (before its first frame).
    ///
    /// # Errors
    /// No view, no meeting in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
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
        let (shown, window) = laid(&fixed, &*s, None)?;
        let line = format!(
            "the meeting of hero {} with hero {} opened",
            shown.heroes[0].hero, shown.heroes[1].hero
        );
        let mut open =
            Open::new(window, shown, Memory::new(fixed.bugs)).with_combinations(s.combinations());
        if s.artifact_moves() {
            open = open.with_artifact_moves();
        }
        let traded = s.trade();
        let mut hosted = Self {
            traded,
            s,
            fixed,
            open,
            batch,
            question,
            sizes,
            hands: Hands::default(),
            right: false,
            changed: true,
            closed: None,
            hero: None,
            creature: Clock::default(),
            lines: vec![line],
            heard: Vec::new(),
        };
        hosted.decode_shown()?;
        Ok(hosted)
    }

    /// The assets of what the screen shows decoded (a window over it as it opens).
    fn decode_shown(&mut self) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        decoded::draws(
            &mut self.batch,
            self.fixed.archives,
            &draws,
            self.fixed.bugs,
        )
    }

    /// The artifact held on the cursor now, with both heroes and the hero it is off.
    fn holding(&self) -> Option<Holding> {
        let heroes = self
            .open
            .meeting
            .heroes
            .each_ref()
            .map(|screen| screen.hero);
        self.open
            .held()
            .map(|(side, held)| (heroes, heroes[side], *held))
    }

    /// The screen laid out again from the session's view, with the artifact held now.
    fn update(&mut self) -> Result<(), String> {
        let held = self.holding();
        let (shown, window) = laid(&self.fixed, &*self.s, held.as_ref())?;
        self.traded = self.s.trade();
        self.open.update(window, shown);
        self.decode_shown()?;
        self.changed = true;
        Ok(())
    }

    /// What the screen shows.
    #[cfg(test)]
    pub(crate) const fn shown(&self) -> &Meeting {
        &self.open.meeting
    }

    /// Whether the viewer is the visited hero's player of a trade.
    fn visited(&self) -> bool {
        self.traded.is_some() && self.open.meeting.ally == Some(0)
    }

    /// The session's trade read again at the host's `now` (GAM-TEM-005): over, the screen closes
    /// (`swap_network_message` 0x5AEB00's 1065 and 1014); changed by the other player, or the
    /// action passed (1066, 1070), the screen laid out again, under a portrait's hero screen at its
    /// close. Nothing in any other meeting.
    fn follow(&mut self, now: u64) -> Result<(), String> {
        let Some(before) = self.traded.as_ref().filter(|_| self.closed.is_none()) else {
            return Ok(());
        };
        let after = self.s.trade();
        if after.as_ref() == Some(before) {
            return Ok(());
        }
        if after.is_none() {
            self.shut("the trade is over", now);
            return Ok(());
        }
        self.traded = after;
        if self.hero.is_none() {
            let held = self.holding();
            let (shown, window) = laid(&self.fixed, &*self.s, held.as_ref())?;
            self.open.synced(window, shown);
            self.decode_shown()?;
            self.changed = true;
            self.lines.push("the meeting laid out again".into());
        }
        Ok(())
    }

    /// OK in a trade: the action given back first by the visited hero's player who has it
    /// (MCL-Q257 (b)), the artifact held left where it was, the combinations kept.
    fn leave(&mut self, now: u64) -> Result<(), String> {
        let acts = self.open.meeting.trade.is_some_and(|trade| trade.acts);
        if self.visited() && acts {
            let manage = Manage::Pass {};
            let refused = self.s.manage(now, GameCommand::Manage { manage })?;
            self.lines.push(match refused {
                None => "the meeting's action given back".into(),
                Some(why) => format!("the meeting's action not given back: {why}"),
            });
        }
        self.s.remember(self.open.combinations().clone());
        Ok(())
    }

    /// `answer` played through at the host's `now`: a window laid out over the screen and its
    /// assets decoded, a portrait's hero screen opened, commands played by the session and the
    /// screen laid out again, the held artifact's change laid out, OK's close.
    fn play(&mut self, mut answer: Answer, now: u64) -> Result<(), String> {
        loop {
            answer = match answer {
                Answer::Nothing => return Ok(()),
                // A press's end may draw the selection's frames (`TradeSel.pcx`) for the first
                // time.
                Answer::Changed => {
                    self.changed = true;
                    return self.decode_shown();
                }
                Answer::Open(opening) => {
                    let view = view(&*self.s)?;
                    let fixed = self.fixed;
                    let sources = sources(&fixed, &*self.s);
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
                    let child = meeting::child(&mut self.open, &kit, &view, opening);
                    self.lines.push(format!(
                        "the meeting opened {named}{}",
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
                Answer::Hero(side) => {
                    let hero = self.open.meeting.heroes[side].hero;
                    // The player's memory for the screen's questions: the meeting's so far.
                    self.s.remember(self.open.combinations().clone());
                    let mut screen =
                        HeroScreen::open(&*self.s, self.fixed, hero)?.handed(self.hands);
                    self.lines.extend(screen.report());
                    self.hero = Some(screen);
                    self.changed = true;
                    return Ok(());
                }
                Answer::Command(command) => return self.managed(vec![command], now),
                Answer::Commands(commands) => return self.managed(commands, now),
                // An artifact picked up or put back: both heroes without the one held now.
                Answer::Refresh => {
                    self.lines
                        .push(format!("the meeting holds {:?}", self.open.held()));
                    return self.update();
                }
                Answer::Close => {
                    self.closed = Some(Closed::Return);
                    self.changed = true;
                    if self.traded.is_some() {
                        self.leave(now)?;
                    } else {
                        self.give_back(now)?;
                    }
                    self.lines.push("the meeting closed".into());
                    return Ok(());
                }
            };
        }
    }

    /// `commands` played by the session in order at the host's `now`, then the screen laid out
    /// again from the engine's view (whether the engine took them or not). A move of an artifact
    /// refused sends none after it (a swap's second, [`crate::held::lifts_onto`]; an assembly).
    fn managed(&mut self, commands: Vec<GameCommand>, now: u64) -> Result<(), String> {
        let mut refused_move = false;
        for command in commands {
            if refused_move {
                self.lines
                    .push(format!("the meeting's {command:?} not sent"));
                continue;
            }
            let refused = self.s.manage(now, command.clone())?;
            if refused.is_some() && crate::held::moves(&command) {
                self.open.move_refused();
                refused_move = true;
            }
            self.lines.push(match refused {
                None => format!("the meeting's {command:?} taken"),
                Some(why) => format!("the meeting's {command:?} refused: {why}"),
            });
        }
        self.update()
    }

    /// OK's close: an artifact held on the cursor stays with the hero and at the place it was
    /// picked up from, nothing sent (MCL-Q211 (b), the user, 2026-12-22, design §6.57: no pick-up is
    /// told before its drop); in the original's profile given to the visitor whoever it was off
    /// (`swap_manager_close` 0x5AED20, `hero_give_artifact` 0x4E3070, no question, no build) by the
    /// engine's move to the place the session reads, the combination it completes there remembered
    /// (`hero::given_back`). The screen's combinations kept by the session for the player's next
    /// screen.
    fn give_back(&mut self, now: u64) -> Result<(), String> {
        let mut combinations = self.open.combinations().clone();
        let original = self.fixed.bugs == Bugs::Original;
        if let Some(([visitor, _], off, held)) = self.holding().filter(|_| original) {
            let read = self.s.artifact_held((off, visitor), &held).ok_or_else(|| {
                format!(
                    "the session reads no hero {off} without its artifact at {:?} given to hero \
                     {visitor}",
                    held.place
                )
            })?;
            combinations.extend(hero::given_back(&self.open.meeting.heroes[0], read.back));
            if let Some(command) = crate::held::give_back_to((off, visitor), &held, read.back) {
                let refused = self.s.manage(now, command.clone())?;
                self.lines.push(match refused {
                    None => format!("the meeting gave {command:?}"),
                    Some(why) => format!("the meeting's gift {command:?} refused: {why}"),
                });
            }
        }
        self.s.remember(combinations);
        Ok(())
    }

    /// The creature dialog run modally over the screen, if it shows.
    fn viewed(&self) -> Option<&creature::Open> {
        match self.open.child() {
            Some(Child::Creature(open)) => Some(open),
            _ => None,
        }
    }

    /// `input` given to a portrait's hero screen at the host's `now`; at its close the meeting
    /// laid out again from the engine's view (`meeting::Open::refresh`: what the original keeps
    /// kept, by the button that opened it), the player's memory the screen's, then the mouse's
    /// move at the pointer's place (observed: `portrait-exit`).
    fn take_hero(&mut self, input: &Input, now: u64) -> Result<(), String> {
        let Some(screen) = &mut self.hero else {
            return Ok(());
        };
        screen.input(&mut *self.s, input, now);
        self.lines.extend(screen.report());
        self.heard.extend(screen.sounds());
        if screen.closed() {
            self.hero = None;
            self.open = self.open.clone().with_combinations(self.s.combinations());
            let (shown, window) = laid(&self.fixed, &*self.s, None)?;
            self.traded = self.s.trade();
            self.open.refresh(window, shown, self.right);
            self.open.moved(self.hands.mouse, self.fixed.catalogue);
            self.decode_shown()?;
            self.changed = true;
        }
        Ok(())
    }

    /// `input` given to the screen at the host's `now` (the module's documentation).
    fn take(&mut self, input: &Input, now: u64) -> Result<(), String> {
        // The mouse and Shift followed under the hero screen too: the meeting's move at its close is
        // there, its next press with Shift as it is then.
        self.hands.follow(input);
        if self.hero.is_some() {
            return self.take_hero(input, now);
        }
        let texts = self.fixed.catalogue;
        let key = |code: u8, by: &str| (Scan::plain(code), by.to_owned());
        let (mouse, shift) = (self.hands.mouse, self.hands.shift());
        let answer = match *input {
            Input::Event(Event::Pointer(Some(_)), _) => {
                self.changed |= self.open.moved(mouse, texts);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, .. }, _) => {
                self.changed |= self.open.moved(mouse, texts);
                if down {
                    self.right = false;
                    self.open.press(mouse, (false, shift), texts)
                } else {
                    self.open.release()
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => {
                self.right = true;
                self.open.press(mouse, (true, shift), texts)
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(Event::Key(k @ (Key::Return | Key::Escape | Key::BackSpace)), _) => {
                let (scan, by) = match k {
                    Key::Return => key(RETURN, "Return"),
                    Key::Escape => key(ESCAPE, "Escape"),
                    _ => key(BACKSPACE, "BackSpace"),
                };
                self.open.key(scan, &by)
            }
            Input::Event(Event::KeyUp(k @ (Key::Return | Key::Escape | Key::BackSpace)), _) => {
                self.open.key_up(k.name())
            }
            Input::Typed(c) => self.open.typed(c),
            Input::Event(..) => Answer::Nothing,
        };
        self.play(answer, now)
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        let why = self.s.passed(now)?;
        // Closed by a message while the trade goes on (the view opening again): shown again then.
        if why.is_some() && self.visited() {
            self.s.trade_shown(false);
        }
        Ok(why)
    }

    /// A portrait's hero screen with it (its memories kept). An artifact held on the cursor stays
    /// where it was picked up, as at OK's close ([`Hosted::give_back`]).
    fn shut(&mut self, why: &str, _now: u64) {
        match self.hero.take() {
            Some(mut screen) => {
                screen.shut(&mut *self.s, why);
                self.lines.extend(screen.report());
                self.heard.extend(screen.sounds());
            }
            None => self.s.remember(self.open.combinations().clone()),
        }
        self.lines.push(format!("the meeting closed: {why}"));
        self.closed = Some(Closed::Return);
        self.changed = true;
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
    /// creature dialog's creature stepped (E24 M6 T8, [`Clock`]); a trade read again first (E24 M6
    /// T9).
    fn tick(&mut self, now: u64) {
        if let Err(why) = self.follow(now) {
            self.shut(&why, now);
        }
        if let Some(screen) = &mut self.hero {
            screen.tick(&mut *self.s, now);
            self.lines.extend(screen.report());
        }
        let dialog = match self.open.child_mut() {
            Some(Child::Creature(open)) => Some(open.as_mut()),
            _ => None,
        };
        self.changed |= self.creature.tick(dialog, &self.batch, now);
    }

    fn due(&self) -> Option<u64> {
        let hero = self.hero.as_ref().and_then(HeroScreen::due);
        hero.or_else(|| self.creature.due(self.viewed()))
    }

    fn waits(&self) -> bool {
        self.traded.is_some() || self.hero.as_ref().is_some_and(HeroScreen::waits)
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
            None => match self.open.child() {
                Some(Child::Told(_)) => true,
                Some(Child::Creature(c)) => c.asked.is_some(),
                _ => false,
            },
        }
    }

    fn hides_cursor(&self) -> bool {
        match &self.hero {
            Some(hero) => hero.hides_cursor(),
            None => self.open.child().is_some_and(Child::holds),
        }
    }

    fn artifact(&self) -> Option<u32> {
        match &self.hero {
            Some(hero) => hero.artifact(),
            None => self.open.cursor(),
        }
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
