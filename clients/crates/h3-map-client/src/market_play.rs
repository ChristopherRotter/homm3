//! The market window hosted in play (E24 M6 T6d1, `docs/epics/E24-design-m6.md` §6.37;
//! `MCL-STUB-7` narrowed): the viewer's `Decision::Market` of a market whose every screen the
//! client draws (a Trading Post's: screens 0 and 1; since E24 M6 T6d2 a Freelancer's Guild's:
//! screen 4, §6.38; since E24 M6 T6d3a a Black Market's: screen 2, §6.39; since E24 M6 T6d3b a
//! town's with its merchants, screen 3 too, §6.40, M7's to host over the town screen;
//! `h3_map_view::market::drawn`) drawn from the engine's view over the map as a hosted dialog
//! (`crate::dialogs::host`, the map still under it) in place of its notice: asked of the host at
//! its opening (`h3_map_view::timeline::Question::window`, `Notice::Trade`), Trade's trade,
//! transfer, sale and purchase and OK's leave the session's answers (`Session::answer`:
//! `MarketAnswer::Trade`, `Transfer`, `Sell`, `Buy`, `Leave`), the window given the engine's view
//! after each (`h3_map_view::market::Open::after`: the picks cleared, the treasury, the army and
//! the stock the view tells, or closed with the engine's decision; a refused answer
//! `Open::refused`: the view as it is, the picks kept, MCL-Q227). No map market keeps
//! `Notice::Market` since T6d3a.
//!
//! - **No freeze for loading content** (the epic's decision): both screens' assets are decoded as
//!   it opens, before its first frame (a screen's button draws the other at once).
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves, the left button's
//!   press and release, the right button's press (on screen 4's slot the map's creature dialog of
//!   the hero's stack held over the window, `h3_map_view::creature::open` unmodal at (119, 20)
//!   without Dismiss; on screen 2's entry its artifact's box held, `artifact_box` 0x4D9A00's
//!   popup at y 28, `h3_map_view::hero::artifact_box` laid out as the hero screen's
//!   `crate::hero::told_box`; since E24 M6 T6d3b on screen 3's place the artifact it names, with
//!   its scroll's spell; elsewhere nothing: no item has a right-click text) and release (the
//!   held dialog dropped), Enter and Escape as the original's scan codes, Left and Right (screen
//!   3's backpack's arrows). Screen 3's war machine or book pressed: GENRLTXT 22's OK box over
//!   the window, modal (`h3_map_view::market::Answer::Told`, laid out by `crate::hero::told_box`
//!   centred).
//! - **The press sample**: the model's (`h3_map_view::market::Open::sounds`: Trade's, Max's, the
//!   screens' buttons' and OK's; none for a disabled one), taken after each input and played by
//!   play as its own buttons' (`Dialog::sounds`).
//! - **Over the town screen** (E24 M7 T6e3, design-m7 §7.75): [`Market`] holds no session (each
//!   call lends it), so the town screen hosts it as the map hosts [`Hosted`] ([`Market::open_on`],
//!   [`Place::Town`]: the screen the clicked building opens, the original's buttons of the town's
//!   faction); the engine names its place (`MarketSeen::Town`: the Marketplace's title);
//!   [`Market::top`] what shows topmost for the town screen's timeline, [`Market::sent`] whether a
//!   trade was sent. On another player's turn ([`Place::Waiting`]) laid out from the view, its
//!   Trade disabled, its OK closing it with nothing sent.
//! - **The cursor** hides while a right press holds a box over the window (E24 M7 T6e3: recorded,
//!   `guild-sale` and `merchants`; `popup_run_held` hides the mouse).
//!
//! *Provisional* (the agent's): a refused answer is told in play's report and the window drawn
//! again from the view as it is, its picks kept (since E24 M6 T6d3a; MCL-Q227); the session's
//! error closes the window (told). A purchase that completes a combination in SoD asks its
//! assembly over the window before the window shows the purchase (E24 M6 T6h, design-m6 §6.48:
//! `hero_give_artifact`'s question before `market_buy_artifact_redraw`; `MCL-STUB-111` lifted);
//! the yes' assembly is the engine's once the window's close closed its decision
//! (`crate::gain_play::Assemblies`).

use h3_formats::lod::LodArchive;
use h3_map_view::batch::Batch;
use h3_map_view::creature::{self, At, HERO_SCREEN, Sources};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::market::{self, After, Answer, Held, Open, Sale};
use h3_map_view::tables::ViewArt;
use h3_protocol::wire::game::{
    Answer as WireAnswer, GameCommand, GameManifest, GameObservation, MarketAnswer, Merchants,
};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, LEFT, RETURN, RIGHT, Scan};
use h3_ui::market::Screen as Page;
use h3_ui::message::Style;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_view::tables::Tables;

use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::gain_play::{Assemblies, Before};
use crate::paint::Painter;
use crate::window::Session;

/// What the hosted window is laid out and drawn with: the map client's layout and archives, the
/// battle's asset tables and the game's manifest (the creatures' original numbers and the creature
/// dialog's sources: screen 4), the map's art (an artifact's box: screen 2), the catalogue, the
/// viewer's colour and the profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub art: &'a ViewArt,
    pub manifest: &'a GameManifest,
    pub catalogue: &'a Catalogue,
    pub player: u8,
    pub bugs: Bugs,
}

/// Where the window opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place<'m> {
    /// Over the map: the engine's market on its first screen.
    Map,
    /// Over the screen of a town of the faction (the original's code) in its player's turn (E24 M7
    /// T6e3): the engine's market on the screen the clicked building opens.
    Town {
        /// The screen.
        first: Page,
        /// The town's faction.
        faction: u8,
    },
    /// The same on another player's turn: no engine's market, laid out read-only from the view for
    /// the town and its visitor.
    Waiting {
        /// The screen.
        first: Page,
        /// The town's faction.
        faction: u8,
        /// The town.
        town: u16,
        /// Its visitor.
        hero: u16,
        /// Its Artifact Merchants as the engine told them (MCL-Q315 (a), design-m7 §7.88); none:
        /// the Freelancer's Guild's window.
        merchants: Option<&'m Merchants>,
    },
}

/// The original number of the creature of `handle` in the game of `fixed`'s manifest (the
/// battle's asset tables' `original`).
fn original(fixed: &Fixed<'_>, handle: u16) -> Option<u16> {
    let key = fixed.manifest.keys.creatures.get(usize::from(handle))?;
    fixed.tables.creatures.get(key).map(|e| e.original)
}

/// The market window without the session its answers go through (each call lends it, so the
/// town screen hosts it too): the window, the assets it decoded, the mouse as the inputs left it,
/// whether its drawing changed, how it closed, the lines it tells play's report and the press
/// samples its inputs started not taken yet.
pub(crate) struct Market<'a> {
    fixed: Fixed<'a>,
    /// Laid out on another player's turn ([`Place::Waiting`]): nothing is sent.
    waits: bool,
    /// An answer but the leave was sent (E24 M7 T6e3).
    sent: bool,
    /// What a right press's held box is on the timeline (its `top`).
    held: &'static str,
    open: Open,
    batch: Batch,
    mouse: [i32; 2],
    changed: bool,
    closed: Option<Closed>,
    /// The lines for play's report.
    pub lines: Vec<String>,
    heard: Vec<String>,
    /// The hero and the combination whose question is over the window (E24 M6 T6h), and the
    /// assemblies its yes asked for.
    asked: Option<(u16, u32)>,
    assemblies: Assemblies,
}

/// The market window hosted over play's map: the session its answers go through and the window
/// ([`Market`]).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    market: Market<'a>,
}

/// The session's view.
fn view(s: &dyn Session) -> Result<GameObservation, String> {
    s.view().ok_or_else(|| "the session gives no view".into())
}

impl<'a> Market<'a> {
    /// The viewer's market in the session's view `s`, laid out with `fixed` and both screens'
    /// assets decoded (before its first frame), over the map ([`Self::open_on`]).
    ///
    /// # Errors
    /// No view, no market the client draws in it, or an asset that does not decode.
    pub(crate) fn open(s: &dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
        Self::open_on(s, fixed, Place::Map)
    }

    /// The viewer's market in the session's view `s` opened at `place`, laid out with `fixed` and
    /// its screens' assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, no market the client draws in it (at a town none on the screen asked, or no hero's
    /// facts on another player's turn), or an asset that does not decode.
    pub(crate) fn open_on(
        s: &dyn Session,
        fixed: Fixed<'a>,
        place: Place<'_>,
    ) -> Result<Self, String> {
        let view = view(s)?;
        let numbers = |handle: u16| original(&fixed, handle);
        let sale = Sale {
            positions: h3_map_view::hero::engine_worn(s.rules(), &fixed.layout.hero.positions)
                .unwrap_or_default(),
            bugs: fixed.bugs,
        };
        let texts = (fixed.catalogue, &numbers as market::Numbers<'_>, &sale);
        let laid = (&fixed.layout.market, fixed.player);
        let open = match place {
            Place::Map => market::open(texts, &view, laid),
            Place::Town { first, faction } => market::open_at(texts, &view, laid, (first, faction)),
            Place::Waiting {
                first,
                faction,
                town,
                hero,
                merchants,
            } => market::waiting(&view, s.rules(), (town, hero), merchants)
                .map(|w| market::open_waiting(texts, (&view, &w), laid, (first, faction))),
        }
        .ok_or_else(|| format!("no market drawn in the view: {:?}", view.decision))?;
        let mut batch = Batch::default();
        let m = &fixed.layout.market;
        // Every screen's assets as it opens (a screen's button draws another at once).
        for name in [
            &m.resources_background,
            &m.transfer_background,
            &m.creatures_background,
            &m.flags,
            &m.recipient_frame,
            &m.portraits,
            &m.slot_frame,
            &m.artifacts_background,
            &m.artifacts,
            &m.to_resources,
            &m.to_transfer,
            &m.to_artifacts,
            &m.sale_background,
            &m.sale_frame,
            &m.backpack_left,
            &m.backpack_right,
        ] {
            decode(&mut batch, fixed.archives, name)?;
        }
        let mut opened = Self {
            fixed,
            waits: matches!(place, Place::Waiting { .. }),
            sent: false,
            held: "message",
            open,
            batch,
            mouse: [0, 0],
            changed: true,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
            asked: None,
            assemblies: Assemblies::default(),
        };
        opened.decode_shown()?;
        Ok(opened)
    }

    /// The assets of what the window shows decoded.
    fn decode_shown(&mut self) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        decoded::draws(
            &mut self.batch,
            self.fixed.archives,
            &draws,
            self.fixed.bugs,
        )
    }

    /// `answer` played through: a change drawn, an answer played by the session `s` at the host's
    /// `now` and the window given the engine's view after it.
    fn play(&mut self, s: &mut dyn Session, answer: Answer, now: u64) -> Result<(), String> {
        match answer {
            Answer::Nothing => Ok(()),
            Answer::Changed => {
                self.changed = true;
                self.decode_shown()
            }
            Answer::Command(command) => {
                // On another player's turn its OK alone answers (its Trade disabled): closed.
                if self.waits {
                    self.closed = Some(Closed::Return);
                    return Ok(());
                }
                let leave = WireAnswer::Market {
                    answer: MarketAnswer::Leave {},
                };
                self.sent |= command != GameCommand::Answer { answer: leave };
                let GameCommand::Answer { answer: wire } = command else {
                    return Err(format!("not an answer: {command:?}"));
                };
                let hero = market::market(&view(&*s)?).and_then(|w| w.hero);
                let mut before = Before::of(&*s, hero);
                let refused = s.answer(now, wire)?;
                self.lines.push(match &refused {
                    None => format!("the market window's {wire:?} taken"),
                    Some(why) => format!("the market window's {wire:?} refused: {why}"),
                });
                // What a purchase completes, asked before the window shows it.
                if let (Some(hero), Some(done)) = (hero, before.asked(s).pop()) {
                    self.asked = Some((hero, done.whole));
                    let told = h3_map_view::hero::assembly(self.fixed.catalogue, done.whole);
                    return self.tell(&told, Style::OkCancel);
                }
                self.assemblies.play(s, now, &mut self.lines)?;
                let view = view(&*s)?;
                let after = if refused.is_some() {
                    self.open.refused(self.fixed.catalogue, &view)
                } else {
                    self.open.after(self.fixed.catalogue, &view)
                };
                self.changed = true;
                if after == After::Closed {
                    self.closed = Some(Closed::Return);
                }
                Ok(())
            }
            Answer::Told(text) => self.tell(&h3_map_view::hero::Told::plain(text), Style::Ok),
            Answer::Asked(yes) => {
                if let Some((hero, whole)) = self.asked.take() {
                    self.lines.push(format!(
                        "the combination {whole}'s question answered {}",
                        if yes { "yes" } else { "no" }
                    ));
                    if yes {
                        self.assemblies.add(hero, whole);
                    }
                }
                self.open.after(self.fixed.catalogue, &view(&*s)?);
                self.changed = true;
                self.decode_shown()
            }
        }
    }

    /// The box `told` of `style` (screen 3's GENRLTXT 22, a purchase's combination question;
    /// `message_box` 0x4F6570: centred, modal) over the window, laid out as the hero screen's
    /// boxes (`crate::hero::told_box`), its assets decoded.
    fn tell(&mut self, told: &h3_map_view::hero::Told, style: Style) -> Result<(), String> {
        let fixed = &self.fixed;
        let laid = crate::hero::told_box(
            (
                fixed.archives,
                &fixed.layout.message,
                fixed.art,
                fixed.catalogue,
            ),
            (told, style),
            (fixed.player, fixed.bugs),
        )
        .ok_or("no box of the window's")?;
        self.open.tell(laid);
        self.lines
            .push(format!("the market window's box told: {style:?}"));
        self.changed = true;
        self.decode_shown()
    }

    /// The map's creature dialog of `at` (the hero's stack: `creature_dialog` 0x4C6C50 at (119,
    /// 20), held, without Dismiss) held over the window, from the session `s`'s view, its assets
    /// decoded.
    fn hold(&mut self, s: &dyn Session, at: At) -> Result<(), String> {
        let fixed = &self.fixed;
        let view = view(s)?;
        let sources = Sources {
            manifest: fixed.manifest,
            rules: s.rules(),
            tables: fixed.tables,
            catalogue: fixed.catalogue,
        };
        let (sizes, question) = crate::hero::parts(
            &mut self.batch,
            fixed.archives,
            fixed.layout,
            (fixed.catalogue, fixed.bugs),
        )?;
        let mut memory = Memory::new(fixed.bugs);
        let dialog = creature::open(
            &sources,
            &view,
            (at, false, (false, None)),
            (&fixed.layout.stats, HERO_SCREEN, fixed.player, sizes),
            question,
            &mut memory,
        )
        .ok_or_else(|| format!("no creature dialog of {at:?}"))?;
        self.open.hold(dialog.modal.open.message);
        self.held = "creature";
        self.lines
            .push(format!("the creature dialog of slot {} held", at.slot));
        self.changed = true;
        self.decode_shown()
    }

    /// The box of `artifact` (`artifact_box` 0x4D9A00: its description at y 28, centred across, a
    /// popup held while the right button is; a Spell Scroll's with its `spell`) held over the
    /// window, laid out as the hero screen's boxes (`crate::hero::told_box`), its assets decoded.
    fn hold_artifact(&mut self, artifact: u32, spell: Option<u16>) -> Result<(), String> {
        let fixed = &self.fixed;
        let told = h3_map_view::hero::artifact_box(fixed.catalogue, artifact, spell);
        let laid = crate::hero::told_box(
            (
                fixed.archives,
                &fixed.layout.message,
                fixed.art,
                fixed.catalogue,
            ),
            (&told, Style::Popup),
            (fixed.player, fixed.bugs),
        )
        .ok_or_else(|| format!("no box of the artifact {artifact}"))?;
        self.open.hold(laid);
        self.held = "message";
        self.lines
            .push(format!("the box of the artifact {artifact} held"));
        self.changed = true;
        self.decode_shown()
    }

    /// `input` given to the window at the host's `now` (the module's documentation), its answers
    /// through the session `s`.
    fn take(&mut self, s: &mut dyn Session, input: &Input, now: u64) -> Result<(), String> {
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
            Input::Event(Event::Key(Key::RightButton), _) => {
                match self.open.right_press(self.mouse) {
                    Some(Held::Creature(at)) => self.hold(&*s, at)?,
                    Some(Held::Artifact { artifact, spell }) => {
                        let core = s.rules().core();
                        let spell = spell.map(|n| h3_map_view::spells::number(core, n));
                        self.hold_artifact(artifact, spell)?;
                    }
                    None => {}
                }
                Answer::Nothing
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(
                Event::Key(k @ (Key::Return | Key::Escape | Key::Left | Key::Right)),
                _,
            ) => {
                let code = match k {
                    Key::Return => RETURN,
                    Key::Escape => ESCAPE,
                    Key::Left => LEFT,
                    _ => RIGHT,
                };
                self.open.key(Scan::plain(code), k.name())
            }
            Input::Event(
                Event::KeyUp(k @ (Key::Return | Key::Escape | Key::Left | Key::Right)),
                _,
            ) => self.open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        self.play(s, answer, now)
    }

    /// Closed by the session's error or what it told (E24 M6 T8, [`Attended::shut`]), `why` (a
    /// line), whatever is over it with it, nothing answered.
    pub(crate) fn shut(&mut self, why: &str) {
        self.lines.push(format!("the market window closed: {why}"));
        self.closed = Some(Closed::Return);
    }

    /// `input` at the host's `now`, its answers through the session `s` (an error told, the
    /// window closed); nothing once closed.
    pub(crate) fn input(&mut self, s: &mut dyn Session, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Err(why) = self.take(s, input, now) {
            self.shut(&why);
        }
        self.heard.extend(self.open.sounds());
    }

    /// The press samples its inputs started since they were last asked (the model's), taken.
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
        let draws = self.draws();
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)
    }

    /// Whether a message box shows over it (screen 3's refusal's OK box).
    pub(crate) const fn boxed(&self) -> bool {
        self.open.tells()
    }

    /// Whether the cursor hides (a creature dialog or an artifact's box held over it:
    /// `popup_run_held` 0x602A40).
    pub(crate) const fn hides_cursor(&self) -> bool {
        self.open.holds()
    }

    /// The mouse is at `point` as the window opens over the town screen: no move's hover, the next
    /// press's place ([`Open::pointed`]).
    pub(crate) const fn pointed(&mut self, point: [i32; 2]) {
        self.mouse = point;
        self.open.pointed(point);
    }

    /// What shows topmost, as a town sequence's timeline names it (E24 M7 T6e3): the window
    /// `market`, a right press's held creature dialog `creature`, an artifact's held box or
    /// GENRLTXT 22's OK box `message`.
    pub(crate) const fn top(&self) -> &'static str {
        if self.open.tells() {
            "message"
        } else if self.open.holds() {
            self.held
        } else {
            "market"
        }
    }

    /// Whether an answer but its leave was sent (a trade, a transfer, a sale or a purchase): the
    /// town screen takes the facts after it at the close.
    pub(crate) const fn sent(&self) -> bool {
        self.sent
    }

    /// How it closed; none while it shows.
    pub(crate) fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's market in the session's view `s` opened over the map ([`Market::open`]).
    ///
    /// # Errors
    /// No view, no market the client draws in it, or an asset that does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
        let market = Market::open(&*s, fixed)?;
        Ok(Self { s, market })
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
        self.market.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.market.input(&mut *self.s, input, now);
    }

    fn changed(&self) -> bool {
        self.market.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.market.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.market.draw(screen)
    }

    fn types(&self) -> bool {
        false
    }

    fn boxed(&self) -> bool {
        self.market.boxed()
    }

    fn hides_cursor(&self) -> bool {
        self.market.hides_cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.market.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.market.closed()
    }
}
