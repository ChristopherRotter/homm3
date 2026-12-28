//! The Inferno's Castle Gate in play (E24 M7 T6e4, `docs/epics/E24-design-m7.md` §7.80, §7.81):
//! the town list (M6's `h3_ui::town_gate`, its towns `h3_map_view::town::gate`'s) as a window over
//! the town screen ([`Over::Gate`], shared with the replay, `crate::town_frames`), and its OK's
//! jump through the session ([`Hosted::jump`]).

use h3_map_view::town::gate;
use h3_map_view::town::sequence::{Input, Key};
use h3_map_view::town::visit::VisitedTown;
use h3_protocol::wire::game::{GameCommand, GameObservation, TownCommand};
use h3_render::Bugs;
use h3_ui::message;
use h3_ui::text::Catalogue;
use h3_ui::town_gate::{self, Answer, GateLayout, Open};
use h3_ui::ui::Draw;

use super::{Done, Facts, Hosted, Over, levels};

/// The town list open over the screen: the town it leaves, the towns it lists by their places in
/// the screen player's list and their ids.
pub(crate) struct Gate {
    open: Open,
    town: u16,
    targets: Vec<(usize, u16)>,
}

impl Gate {
    /// The list of the town at `place` of `facts` laid out by `layout` with `texts` from the view
    /// `view` under `rules`, in the colours of `player`; on another player's turn (`waiting`) its
    /// OK never enabled; in the profile `bugs`. None when the engine would refuse the visitor (another player's hero:
    /// [`gate::sends`]).
    pub fn lay(
        (view, rules): (&GameObservation, &h3_game::GameRuleset),
        (facts, place): (&Facts, usize),
        (layout, texts): (&GateLayout, &Catalogue),
        (player, waiting, bugs): (u8, bool, Bugs),
    ) -> Option<Self> {
        let listed = facts.list.get(place)?;
        if !gate::sends(view, listed, rules) {
            return None;
        }
        let own = facts.list.get(..facts.listed)?;
        let places = gate::targets(view, (own, listed.town), rules);
        let targets: Vec<(usize, u16)> = places.iter().map(|&p| (p, own[p].town)).collect();
        let list = gate::list(texts, places.iter().map(|&p| own[p].name.clone()));
        let window = town_gate::layout(layout, &list, (town_gate::PLACE, player));
        let mut open = Open::new(window, &list, (layout.bar.clone(), bugs));
        if waiting {
            open.wait();
        }
        Some(Self {
            open,
            town: listed.town,
            targets,
        })
    }

    /// The place in the screen player's list of the town `id` it lists.
    pub fn place_of(&self, id: u16) -> Option<usize> {
        (self.targets.iter())
            .find(|&&(_, town)| town == id)
            .map(|&(place, _)| place)
    }

    /// `input` given to it: the left button its rows, its bar and its buttons, Enter the OK and
    /// Escape the Cancel; the OK the engine's jump to the town chosen.
    pub fn step(&mut self, input: Input) -> Done {
        let open = &mut self.open;
        let answer = match input {
            Input::Pointer(point) => open.moved(point),
            Input::Click(point) => match (open.press(point), open.release()) {
                (Answer::Changed, Answer::Nothing) => Answer::Changed,
                (_, released) => released,
            },
            Input::Press(point) => open.press(point),
            Input::Release(_) => open.release(),
            Input::RightRelease(_) if open.window.holds_mouse() => open.release(),
            Input::KeyDown(Key::Return) => open.key(message::Key::Ok, "Return"),
            Input::KeyDown(Key::Escape) => open.key(message::Key::Cancel, "Escape"),
            Input::KeyUp(Key::Return) => open.key_up("Return"),
            Input::KeyUp(Key::Escape) => open.key_up("Escape"),
            _ => Answer::Nothing,
        };
        match answer {
            Answer::Nothing => Done::Nothing,
            Answer::Changed => Done::Changed,
            Answer::Cancel => Done::Closed,
            Answer::Ok(chosen) => match self.targets.get(chosen) {
                Some(&(_, target)) => Done::Command(GameCommand::Town {
                    command: TownCommand::CastleGate {
                        town: self.town,
                        target,
                    },
                }),
                None => Done::Closed,
            },
        }
    }

    /// Its press samples since they were last taken (its OK's and Cancel's), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.open.window.sounds()
    }

    /// What it leaves on the screen at its OK, in the colours of `players` (`Open::left`).
    pub fn left(&self, players: &str) -> Vec<Draw> {
        self.open.left(players)
    }

    /// Its draws in the colours of `players`.
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        self.open.draws(players)
    }
}

/// What a Castle Gate's jump leaves the host until its close (E24 M7 T6e4).
#[derive(Default)]
pub(super) struct Jumped<'f> {
    /// The facts of the town jumped to and the model's count of facts taken at which the panel
    /// shows them (its load: the old town's screen, faded out before it, keeps the old facts).
    after: Option<(&'f Facts, usize)>,
    /// What the list left on the screen, until that load ([`Gate::left`]).
    left: Vec<Draw>,
    /// The viewer's hero that jumped last, by its id: the map's selection (`hero_relocate`'s
    /// `hero_select`) when the town shown last has no visitor.
    hero: Option<u16>,
}

impl<'f> Jumped<'f> {
    /// The facts the screen shows from its load on, once it took `taken` of them.
    pub fn loaded(&mut self, taken: usize) -> Option<&'f Facts> {
        self.after
            .take_if(|(_, at)| taken >= *at)
            .map(|(facts, _)| facts)
    }

    /// Whether the jump waits for its load.
    pub const fn waits(&self) -> bool {
        self.after.is_some()
    }

    /// Nothing of it left to show (the screen's cancel).
    pub fn drop_facts(&mut self) {
        self.after = None;
    }

    /// What the list left on the screen while the jump waits for its load, nothing after it.
    pub fn left(&self) -> Vec<Draw> {
        if self.waits() {
            self.left.clone()
        } else {
            Vec::new()
        }
    }

    /// The hero that jumped last.
    pub const fn hero(&self) -> Option<u16> {
        self.hero
    }
}

impl<'f> Hosted<'f, '_> {
    /// The Castle Gate's town list of the town shown laid out at the model's `at`
    /// ([`Gate::lay`]). A visitor the engine would refuse (another player's hero) shows the box of
    /// a town without one instead (told; E09 decision 279). Whether the click is played: not then.
    pub(super) fn gate_open(&mut self, at: u32) -> bool {
        let place = self.shown();
        let Some(view) = self.s.view() else {
            self.lines
                .push(format!("at {at} ms: the Castle Gate: no view"));
            self.pending = Some(None);
            return true;
        };
        let fixed = &self.fixed;
        let laid = Gate::lay(
            (&view, self.s.rules()),
            (self.facts, place),
            (&fixed.layout.town_gate, fixed.texts),
            (fixed.colour, fixed.waiting, fixed.bugs),
        );
        match laid {
            Some(gate) => {
                self.lines.push(format!(
                    "at {at} ms: the Castle Gate's list opened: towns {:?}",
                    gate.targets.iter().map(|&(_, t)| t).collect::<Vec<_>>()
                ));
                self.pending = Some(Some(Over::Gate(Box::new(gate))));
                true
            }
            None => {
                self.lines.push(format!(
                    "at {at} ms: the Castle Gate: a visitor the engine does not send"
                ));
                let text = (fixed.texts).text(gate::KEYS[0], &h3_ui::text::Args::new());
                self.screen.tell(text);
                false
            }
        }
    }

    /// The list's OK at the model's `at` and the host's `now`: `command` (the engine's
    /// `CastleGate` to `target`) through the session (a refusal or an error told, the list then
    /// closed as by Cancel), the facts of the town the visitor went to from the view with its
    /// screen's facts asked, given to the screen and kept for the panel's from its load, the
    /// arriving visitor's boxes and level-ups from the command's events
    /// ([`levels::visiting`]). Whether it was taken.
    pub(super) fn jump(&mut self, at: u32, command: GameCommand, target: u16, now: u64) -> bool {
        let players = &self.kit.layout.player_palette;
        let listed = match &self.over {
            Some(Over::Gate(gate)) => gate.place_of(target).map(|p| (p, gate.left(players))),
            _ => None,
        };
        let Some((place, left)) = listed else {
            return false;
        };
        // The visited town before the visit (its Vortex's flag, E24 M7's leftovers, design-m7
        // §7.84): the visitor the viewer's own, or its ally's (E24 M7 T9: its human's boxes lent).
        let visited = (self.s.view()).map_or_else(VisitedTown::default, |view| {
            VisitedTown::of(&view, target, &levels::here(self.s))
        });
        match self.s.manage(now, command.clone()) {
            Ok(None) => self.lines.push(format!("at {at} ms: {command:?} taken")),
            Ok(Some(why)) => {
                self.lines
                    .push(format!("at {at} ms: {command:?} refused: {why}"));
                return false;
            }
            Err(why) => {
                self.lines.push(format!(
                    "at {at} ms: {command:?}: the session's error: {why}"
                ));
                return false;
            }
        }
        let events = self.s.last_events();
        let facts = match self.facts_now(at, place) {
            Ok(facts) => &self.chain.push(facts).item,
            Err(why) => {
                self.lines
                    .push(format!("at {at} ms: the facts after it: {why}"));
                return false;
            }
        };
        let view = self.s.view();
        // The visitor alone: the garrison hero is not visited for (0x5D8678 on).
        let heroes = [None, facts.heroes[1]];
        let lent = levels::lent(&*self.s, heroes);
        let visiting = levels::visiting(
            &events,
            (heroes, visited, &lent),
            (view.as_ref(), self.s.rules()),
            self.kit.texts,
        );
        if !visiting.boxes.is_empty() {
            self.lines.push(format!(
                "at {at} ms: the arrival's boxes: {:?}",
                visiting.boxes
            ));
        }
        match facts.town(&mut self.kit, place) {
            Ok(shown) => self.screen.give(shown),
            Err(why) => {
                self.lines.push(format!("at {at} ms: {why}"));
                return false;
            }
        }
        self.kits_of(facts.towns[place].faction);
        self.jumped = Jumped {
            after: Some((facts, self.screen.taken() + 1)),
            left,
            hero: facts.heroes[1],
        };
        self.levels.extend(visiting.levels);
        self.screen.visit(visiting.steps);
        true
    }

    /// Whether a jump waits for its load or a box or level-up (its visit's) shows: a server's
    /// late answer then waits too ([`Self::poll_screen`]).
    pub(super) fn jump_pending(&self) -> bool {
        self.jumped.waits() || self.screen.popup.is_some() || self.level_up.is_some()
    }

    /// The tile of the hero that jumped last, on the map still, none else: the map's selection at
    /// the close with no visitor in the town shown last.
    pub(super) fn jumped_at(&self) -> Option<[i32; 3]> {
        let hero = self.jumped.hero()?;
        let view = self.s.view()?;
        let viewer = view.adventure.viewer;
        (view.adventure.heroes.iter())
            .find(|h| h.id == hero && h.owner == viewer)
            .map(|h| [h.pos.x.into(), h.pos.y.into(), h.pos.level.into()])
    }
}
