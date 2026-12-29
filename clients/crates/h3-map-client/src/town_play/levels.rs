//! A visit's level-ups over the town screen (E24 M7 T6d3 the replay's, design-m7 §7.53; since E24
//! M7 T6d4 part b play's, §7.55): the level-up's dialog M5's (`h3_map_view::levels`,
//! `level_up_dialog` 0x4F8880 at (205, 65)) laid out between the visit's boxes, right after the
//! box that gave the experience (`town_visit_buildings` 0x5BDC63: the Academy of Battle Scholars',
//! `hero_gain_experience` with its levels at once), in its owner's colours, driven as M5's map
//! loop's box: a press on an offer's picture or frame chooses it, Enter or Escape its OK (once an
//! offer is chosen), the OK's release closes it.
//!
//! - **The engine's** ([`visiting`], [`levels_of`]): the visit's boxes and level-ups from the
//!   events of its command (an `Open`'s, a hero's entry's walk's), each hero's boxes (the garrison
//!   hero's, then the visitor's) then its level-ups, one step each: a `LevelUpOpened`'s the
//!   engine's open decision (two offers), answered at its OK with the offer chosen; a
//!   `LevelGained`'s a level the engine gave at once (one offer or none), shown, nothing answered.
//!   An answer's own events give the hero's next levels (the engine draws a level after the one
//!   before is answered), shown at once over the screen, the dialog's window kept.
//! - **An ally's hero's** (E24 M7 T9, MCL-Q325 (b), design-m7 §7.95): the original shows a box to its
//!   hero's owner when human here, so in a hot seat another human's hero's boxes and level-ups show
//!   in the viewer's turn, from that seat's own events and view lent by the host
//!   ([`Session::lent`]), its level-up in its colours, answered through its seat; a computer's and a
//!   server's other seat's none.
//! - **A right press on an offer** (E24 L3, `docs/epics/E24-design-last.md` §9.33) holds its skill's
//!   description over the dialog as over the map's, until the button's release or the left one's
//!   press or release ([`Shown::describe`]).

use std::collections::{BTreeMap, VecDeque};

use h3_game::GameRuleset;
use h3_map_view::engine::{self, Leveled};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::levels::{self, LevelUp, Offer};
use h3_map_view::status::hero_key;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::sequence::{Input, Key, Visit};
use h3_map_view::town::visit::{self, Visited, VisitedTown};
use h3_protocol::wire::game::{AdventureEvent, GameEvent, GameObservation, SkillOffer};
use h3_render::Bugs;
use h3_ui::message::{self, MessageBox, Outcome};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Draw, Item};

use crate::creature;
use crate::town_screen::Kit;
use crate::window::{Lent, Session};

/// A level-up of the visit (E24 M7 T6d4 part b): its hero (the engine's id), its dialog's facts
/// (the engine's, [`engine::told_level`]), and whether its OK answers the engine's open decision
/// (a level with two offers) or tells a level the engine gave at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Level {
    /// The hero.
    pub hero: u16,
    /// The dialog's facts.
    pub leveled: Leveled,
    /// Whether its OK answers the engine's decision.
    pub asks: bool,
    /// Its owner's colour where it is another human's hero of this machine (E24 M7 T9: lent by the
    /// host); none for the viewer's own.
    pub lent: Option<u8>,
}

/// The level-ups `events` tell of hero `hero` in order, laid out with `view` (the view after them)
/// and `rules` ([`engine::told_level`]); with `answered` the first `LevelGained` left out (an
/// answer's events: the level the answer gave, its dialog just closed).
pub(crate) fn levels_of(
    events: &[GameEvent],
    hero: u16,
    (view, rules): (&GameObservation, &GameRuleset),
    answered: bool,
) -> Vec<Level> {
    let mut skip = answered;
    let mut out = Vec::new();
    for event in events {
        let (of, asks) = match *event {
            GameEvent::LevelUpOpened { hero, .. } => (hero, true),
            GameEvent::LevelGained { hero, .. } => (hero, false),
            _ => continue,
        };
        if of != hero {
            continue;
        }
        if skip && !asks {
            skip = false;
            continue;
        }
        if let Some(leveled) = engine::told_level(view, rules, event) {
            out.push(Level {
                hero,
                leveled,
                asks,
                lent: None,
            });
        }
    }
    out
}

/// The level-ups `lent` tells of the ally's hero `hero` ([`levels_of`] by its own view).
pub(crate) fn lent_levels(
    lent: &Lent,
    hero: u16,
    rules: &GameRuleset,
    answered: bool,
) -> Vec<Level> {
    let mut levels = levels_of(&lent.events, hero, (&lent.view, rules), answered);
    for level in &mut levels {
        level.lent = Some(lent.colour);
    }
    levels
}

/// A visit's steps over the town screen (E24 M7 T6d4 part b): the boxes and level-ups `events`
/// tell of the heroes `heroes` (the garrison hero's id, then the visitor's), and the level-ups
/// in their order.
#[derive(Debug, Clone, Default)]
pub(crate) struct Visiting {
    /// The screen's steps: each hero's boxes, then a [`Visit::LevelUp`] for each of its levels.
    pub steps: Vec<Visit>,
    /// The level-ups, one for each [`Visit::LevelUp`] in order.
    pub levels: VecDeque<Level>,
    /// The boxes (the report's).
    pub boxes: Vec<Visited>,
}

/// The colours of the humans at this machine (the original's "human here", 0x4CE970): a hot
/// seat's, else the viewer alone (a server's other seats sit elsewhere).
pub(crate) fn here(s: &dyn Session) -> Vec<u8> {
    s.seated().map_or_else(
        || vec![s.colour()],
        |seated| seated.names.iter().map(|&(colour, _)| colour).collect(),
    )
}

/// What the host lends of the last command for each of `heroes` ([`Session::lent`]).
pub(crate) fn lent(s: &dyn Session, heroes: [Option<u16>; 2]) -> [Option<Lent>; 2] {
    heroes.map(|hero| s.lent(hero?))
}

/// Whether `event` tells a visit's gift to `hero` (its change or its timed mark: the boxes').
fn gives(event: &GameEvent, hero: u16) -> bool {
    match event {
        GameEvent::HeroChanged { hero: changed, .. } => *changed == hero,
        GameEvent::Adventure {
            event: AdventureEvent::TimedMarkChanged { hero: marked, .. },
        } => *marked == hero,
        _ => false,
    }
}

/// The visit `events` tell of `heroes` (the garrison hero's id, then the visitor's) in the town
/// `place`, its boxes' texts from `texts` (`town_visit_buildings`' order, [`visit::boxes`]: each
/// hero's Vortex, Stables and building visited once), each hero's level-ups after its boxes from
/// `view` (the view after them, none without one) and `rules`; an ally's hero's from what its
/// human's seat lends (`lent`, one for each hero: E24 M7 T9).
pub(crate) fn visiting(
    events: &[GameEvent],
    (heroes, place, lent): ([Option<u16>; 2], VisitedTown, &[Option<Lent>; 2]),
    (view, rules): (Option<&GameObservation>, &GameRuleset),
    texts: &Catalogue,
) -> Visiting {
    let stables = visit::stables(rules);
    let mut out = Visiting {
        steps: Vec::new(),
        levels: VecDeque::new(),
        boxes: Vec::new(),
    };
    let mut events = events.to_vec();
    for (hero, lent) in heroes.into_iter().zip(lent) {
        let Some((hero, lent)) = hero.zip(lent.as_ref()) else {
            continue;
        };
        events.extend(lent.events.iter().filter(|e| gives(e, hero)).cloned());
    }
    let shown = visit::boxes(&events, heroes, place, stables);
    for ((hero, boxes), lent) in heroes.into_iter().zip(shown).zip(lent) {
        let Some(hero) = hero else {
            continue;
        };
        out.steps.extend(super::boxes(&boxes, texts));
        out.boxes.extend(boxes);
        let levels = match lent {
            Some(lent) => lent_levels(lent, hero, rules, false),
            None => view.map_or_else(Vec::new, |view| {
                levels_of(&events, hero, (view, rules), false)
            }),
        };
        out.steps.extend(levels.iter().map(|_| Visit::LevelUp));
        out.levels.extend(levels);
    }
    out
}

/// A level-up's dialog over the screen: the box open, its offers, the samples it started not taken
/// yet (E24 M7 T8b: its build's `nwherolv`) and an offer's description held over it.
pub(crate) struct Shown {
    open: message::Open,
    offers: Vec<Offer>,
    started: Vec<String>,
    held: Option<MessageBox>,
}

/// What an input did to the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Done {
    /// Nothing shown changed.
    Nothing,
    /// It changed: draw it again.
    Changed,
    /// Its OK clicked: it closed.
    Closed,
    /// A right press on this offer: its description to be shown ([`Shown::describe`]).
    Described(Offer),
}

impl Shown {
    /// The dialog of `up` for the hero named `name` of the class `class` (the original's class
    /// number) with the large portrait `portrait`, in player `colour`'s colours (the hero's
    /// owner's), its parts decoded by `kit` with the adventure `layout` and the catalogue `texts`
    /// (play's map's, `paint`'s `lay_levels`).
    ///
    /// # Errors
    /// A part does not decode.
    pub(crate) fn open(
        kit: &mut Kit<'_>,
        (layout, texts): (&AdventureLayout, &Catalogue),
        up: &LevelUp,
        (name, class, portrait): (&str, u8, &str),
        colour: u8,
    ) -> Result<Self, String> {
        let dialog = &layout.level_up;
        let parts = dialog
            .dialog
            .items
            .iter()
            .chain(&dialog.two)
            .chain(&dialog.one)
            .filter_map(|item| match item {
                Item::Picture(p) => Some(p.picture.clone()),
                Item::Def(d) => d.def.clone(),
                Item::Button(b) => Some(b.def.clone()),
                Item::Label(l) => Some(l.font.clone()),
                _ => None,
            })
            .chain([portrait.to_owned()]);
        for part in parts {
            kit.load(&part)?;
        }
        let class = texts
            .known(&format!("hero-class.{class}"), &Args::new())
            .unwrap_or_default();
        let shown = up.texts(texts, name, &class);
        // Its sample before the dialog (E24 M7 T8b: `hero_level_up` 0x4DAA2B, `nwherolv.82m` by
        // `play_sound_async` in category 3 at 127, not waited for; for a human owner here), the
        // map's level-up's (the tables' `[map.level_up] sound`, `Loop::open_level`'s).
        let sound = &kit.tables.level_up.sound;
        Ok(Self {
            open: message::Open::new(levels::dialog(dialog, up, shown, portrait, colour)),
            offers: up.offers.clone(),
            held: None,
            started: (!sound.is_empty())
                .then(|| sound.clone())
                .into_iter()
                .collect(),
        })
    }

    /// `level`'s dialog over the town screen in play (E24 M7 T6d4 part b), its hero's owner
    /// `colour`: [`Self::open`] with the hero's name (play's own by its type in `view`, else the
    /// map's, else the type's), its class (the rules') and its large portrait (its own as the
    /// view's looks give it, else its type's) from the view's `tables`.
    ///
    /// # Errors
    /// Its portrait past the tables'; a part does not decode.
    pub(crate) fn lay(
        kit: &mut Kit<'_>,
        (view, names): (&GameObservation, &BTreeMap<u8, String>),
        level: &Level,
        colour: u8,
    ) -> Result<Self, String> {
        let (layout, tables, texts): (&AdventureLayout, &ViewArt, &Catalogue) =
            (kit.layout, kit.tables, kit.texts);
        let leveled = &level.leveled;
        let ty = leveled.up.hero;
        let name = engine::hero_names(view)
            .get(&ty)
            .or_else(|| names.get(&ty))
            .cloned()
            .unwrap_or_else(|| texts.text(&hero_key(ty), &Args::new()));
        let portrait = tables
            .status
            .portraits
            .get(usize::from(leveled.portrait.unwrap_or(ty)))
            .ok_or("a level-up's hero's portrait is past the tables'")?
            .clone();
        let laid = (name.as_str(), leveled.class, portrait.as_str());
        Self::open(kit, (layout, texts), &leveled.up, laid, colour)
    }

    /// `input` given to the dialog (`level_up_dialog`'s procedure 0x4F9780, M5's map loop's
    /// `box_input`): a press on an offer's picture or frame its choice, elsewhere the box's own;
    /// Enter and Escape its OK's keys.
    pub(crate) fn step(&mut self, input: Input) -> Done {
        let key = |k: Key| match k {
            Key::Return => Some("Return"),
            Key::Escape => Some("Escape"),
            _ => None,
        };
        if self.held.is_some() {
            // `popup_run_held` 0x602A40: every other message dropped; a key held as it opened lets
            // the OK go without its click (CLT-Q39).
            return match input {
                Input::RightRelease(_) | Input::Click(_) | Input::Press(_) | Input::Release(_) => {
                    self.held = None;
                    Done::Changed
                }
                Input::KeyUp(k) if self.open.let_go(key(k)) == Outcome::Changed => Done::Changed,
                _ => Done::Nothing,
            };
        }
        if let Input::RightPress(point) = input
            && !self.open.holds_mouse()
        {
            let offer = levels::offer_at(&self.open.message, point);
            return (offer.and_then(|n| self.offers.get(n)))
                .map_or(Done::Nothing, |&offer| Done::Described(offer));
        }
        let outcome = match input {
            Input::Pointer(point) => self.open.moved(point),
            // A click: its press, then its release (the OK's click; nothing after an offer's).
            Input::Click(point) => {
                let pressed = self.press(point);
                match self.open.release() {
                    Outcome::Nothing => pressed,
                    released => released,
                }
            }
            Input::Press(point) => self.press(point),
            Input::Release(_) => self.open.release(),
            // The button's own loop ends at either release (design-m6 §6.63).
            Input::RightRelease(_) if self.open.holds_mouse() => self.open.release(),
            Input::KeyDown(k) => {
                key(k).map_or(Outcome::Nothing, |by| self.open.key(message::Key::Ok, by))
            }
            Input::KeyUp(k) => key(k).map_or(Outcome::Nothing, |by| self.open.key_up(by)),
            Input::RightPress(_) | Input::RightRelease(_) => Outcome::Nothing,
        };
        match outcome {
            Outcome::Nothing => Done::Nothing,
            Outcome::Changed => Done::Changed,
            Outcome::Closed(_) => Done::Closed,
        }
    }

    /// The description of `offer` ([`Done::Described`]'s) laid out with the parts of `kit` in the
    /// colours of `player` and held over the dialog.
    ///
    /// # Errors
    /// Its font is not decoded.
    pub(crate) fn describe(
        &mut self,
        kit: &Kit<'_>,
        offer: Offer,
        (player, bugs): (u8, Bugs),
    ) -> Result<(), String> {
        let text = (offer.description(kit.texts), None);
        let layout = &kit.layout.message;
        self.held = Some(creature::popup(&kit.batch, layout, text, (player, bugs))?);
        Ok(())
    }

    /// Whether a description is held over it (`popup_run_held` hides the mouse).
    pub(crate) const fn describes(&self) -> bool {
        self.held.is_some()
    }

    /// The samples it started since they were last taken (E24 M7 T8b): its build's `nwherolv`,
    /// then its OK's press samples (`h3_ui::press`; none while it is disabled); taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.started);
        sounds.extend(self.open.sounds());
        sounds
    }

    /// A left press at `point`: an offer's choice, else the box's press.
    fn press(&mut self, point: [i32; 2]) -> Outcome {
        let message = &mut self.open.message;
        match levels::offer_at(message, point) {
            Some(n) => {
                if levels::choose(message, n, self.offers.len()) {
                    Outcome::Changed
                } else {
                    Outcome::Nothing
                }
            }
            None => self.open.press(point),
        }
    }

    /// The offer its OK answers the engine's decision with (the left's first, the right's
    /// second; the left where none is chosen: the OK is disabled until one is).
    pub(crate) fn offer(&self) -> SkillOffer {
        match levels::chosen(&self.open.message, self.offers.len()) {
            Some(1) => SkillOffer::Second,
            _ => SkillOffer::First,
        }
    }

    /// Its draws in the colours of `players` (`PLAYERS.PAL`), the chosen offer's frame in the
    /// game palette `palette`'s entry 45.
    pub(crate) fn draws(&self, players: &str, palette: &str) -> Vec<Draw> {
        let message = &self.open.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        draws.extend(levels::frame_draws(message, palette));
        if let Some(held) = &self.held {
            draws.extend(held.dialog.draws(&held.shown, players));
        }
        draws
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn a_key_let_go_under_a_description_lets_the_ok_go() {
        // R-l12-1 (CLT-Q39): Enter held as the description opens, let go under it: the OK up without
        // its click; the mouse clicks it then.
        let layout = files::load_layout(&files::default_map()).unwrap();
        let up = LevelUp {
            hero: 0,
            level: 2,
            primary: 0,
            offers: vec![Offer { skill: 1, level: 1 }],
        };
        let dialog = levels::dialog(&layout.level_up, &up, BTreeMap::new(), "x.pcx", 0);
        let ok = dialog.dialog.item(message::OK).unwrap().area().unwrap();
        let [x, y] = [0, 1].map(|i| dialog.dialog.place[i] + ok.0[i] + ok.1[i] / 2);
        let mut shown = Shown {
            open: message::Open::new(dialog.clone()),
            offers: up.offers,
            started: Vec::new(),
            held: None,
        };
        let down = |shown: &Shown| shown.open.message.shown.state(message::OK).pressed;
        assert_eq!(shown.step(Input::KeyDown(Key::Return)), Done::Changed);
        assert!(down(&shown));
        shown.held = Some(dialog);
        assert_eq!(shown.step(Input::KeyUp(Key::Escape)), Done::Nothing);
        assert!(down(&shown));
        assert_eq!(shown.step(Input::KeyUp(Key::Return)), Done::Changed);
        assert!(!down(&shown) && shown.describes());
        assert_eq!(shown.step(Input::RightRelease([x, y])), Done::Changed);
        assert!(!shown.describes());
        assert_eq!(shown.step(Input::Click([x, y])), Done::Closed);
    }
}
