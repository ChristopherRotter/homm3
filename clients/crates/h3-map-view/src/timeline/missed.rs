//! The others' turns a viewer waited through, shown at the start of its own (E24 M8 T11,
//! MCL-Q336, the user's design of 2026-12-23; `docs/epics/E24-design-m8.md` §8.64):
//!
//! - **While they play** nothing moves the viewer's view: what each command told is laid on the map
//!   at once, a hero on its new tile, no walk drawn (the original's remote step: `hero_select`
//!   0x417D06 to 0x417D43, `hero_move_step` 0x4810F5 to 0x481142).
//! - **When the viewer's own turn comes** the map is put back as the first of them found it and
//!   their walks the viewer saw are played one after another at the enemies' hero speed, then the
//!   turn begins. The original's Replay Opponent Turn (`turn_records_replay` 0x49D7A0) begun by
//!   itself: every change of the map undone and done again in its order (an object taken, a flag, a
//!   boat, the fog), a walk's steps alone drawn as steps; no dissolve, no step's or pickup's sound,
//!   the mouse shown, the music and the surroundings of where each walking hero is chosen; Computer
//!   Walk Speed above 4 as 4. A key or a button down ends it at the map as it stands. Under
//!   Blackout Computer ("don't show") there is none.
//!
//! - **When another's move opens something on the viewer's screen** meanwhile (a battle against it,
//!   an ally's exchange with its hero, its own end), the walks so far are shown before it and the
//!   turns missed begin anew after it (`super::before`, MCL-Q193).
//!
//! So in a server's view (each other player's turn) and in play's hot seat (the turns its view
//! missed, [`super::Cover::replay`]: from its box's OK on, while the cover's sound plays; what is
//! left of the sound's wait holds the turn's start after it). A single game's computers and every
//! recording play as before.

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::hover::Hover;
use crate::live::{Drawn, Kingdom, LiveHero, Selected, Status};

use super::before::Delayed;
use super::parts::{self, Place};
use super::{
    Action, AiTurn, Boats, CURSOR_TYPE, Ended, Hero, Loop, NextTurn, Owners, Steps, TurnStatus,
    Unplayable, VecDeque, Walked,
};

/// How long the one draw of a replayed step shows at Computer Walk Speed 4, ms (*provisional*: the
/// original draws it with no wait; the window's hold of a single draw).
pub(super) const SHOWN_MS: u32 = 20;

/// The map as the others change it: what the original's turn records undo and do again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Ground {
    heroes: Vec<Hero>,
    left: Vec<usize>,
    strayed: Vec<usize>,
    boats: Boats,
    owners: Owners,
    walked: Walked,
    fogged: Walked,
    hover: Option<Arc<Hover>>,
    seen: Arc<Vec<LiveHero>>,
    gone: Arc<Vec<usize>>,
    added: Arc<Vec<usize>>,
    pictures: Arc<Vec<(usize, Drawn)>>,
}

impl Ground {
    /// What `grown` tells grafted on ([`Loop::tell`]).
    fn graft(&mut self, grown: &Hover) {
        self.hover = self.hover.take().map(|mut hover| {
            Arc::make_mut(&mut hover).graft(grown);
            hover
        });
    }
}

/// The others' last turns kept for the adventure options' Replay Opponent Turn (E24 L8, design-last
/// §9.84): the turn records the original keeps from a player's turn to its next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Kept {
    /// The first of them, by its place among the view's turns.
    from: usize,
    /// The map as it found it.
    before: Arc<Ground>,
}

/// What Replay Opponent Turn puts back at its end beside the map: the viewer's own turn as it stood.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Back {
    kingdom: Kingdom,
    hero: Option<Hero>,
    index: Option<usize>,
    id: Option<u8>,
    player: u8,
    blackout: bool,
}

/// The others' turns since the viewer's own last one, or since the last battle against it or what
/// else opened so on its screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Missed {
    /// Where they begin: the first of them, or the place in it of that battle.
    from: Place,
    /// The map as it stood there.
    before: Arc<Ground>,
    /// A hot seat's cover's sound's wait: its beginning and its end at most.
    wait: Option<(u32, u32)>,
    stage: Stage,
    /// Shown again in the viewer's own turn (Replay Opponent Turn): what its end puts back; none at
    /// the turn's start.
    back: Option<Box<Back>>,
}

/// How far they came.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Taken at once as they are told; whether something is not drawn yet.
    Told { undrawn: bool },
    /// Shown again.
    Again(Again),
    /// Shown, or none to show: what is left of the cover's sound's wait.
    Rest(Ended),
}

/// The walks being shown again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Again {
    /// The next turn to show, from where.
    next: Place,
    /// The map as it stands now.
    after: Arc<Ground>,
    then: Next,
}

/// What comes after the walks shown again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Next {
    /// The viewer's own turn: what its last one's end left for its next day.
    Own(Ended),
    /// What the turn under way came to that opens on the viewer's screen: a battle against it, an
    /// ally's exchange with its hero, its end.
    Opens(Box<Delayed>),
}

impl Missed {
    /// What `grown` tells grafted on the maps kept.
    pub(super) fn graft(&mut self, grown: &Hover) {
        Arc::make_mut(&mut self.before).graft(grown);
        if let Stage::Again(again) = &mut self.stage {
            Arc::make_mut(&mut again.after).graft(grown);
        }
    }
}

impl Kept {
    /// What `grown` tells grafted on the map kept.
    pub(super) fn graft(&mut self, grown: &Hover) {
        Arc::make_mut(&mut self.before).graft(grown);
    }
}

impl Loop {
    /// The map now.
    fn ground(&self) -> Ground {
        Ground {
            heroes: self.heroes.clone(),
            left: self.left.clone(),
            strayed: self.strayed.clone(),
            boats: self.boats.clone(),
            owners: Arc::clone(&self.owners),
            walked: Arc::clone(&self.walked_tiles),
            fogged: Arc::clone(&self.fogged),
            hover: self.hover.clone(),
            seen: Arc::clone(&self.drawn.seen),
            gone: Arc::clone(&self.drawn.gone),
            added: Arc::clone(&self.drawn.added),
            pictures: Arc::clone(&self.drawn.pictures),
        }
    }

    /// The map `ground` laid in place of the one now, no hero of it walking.
    fn lay(&mut self, ground: Ground) {
        (self.heroes, self.left, self.boats) = (ground.heroes, ground.left, ground.boats);
        self.strayed = ground.strayed;
        self.owners = ground.owners;
        (self.walked_tiles, self.fogged) = (ground.walked, ground.fogged);
        self.hover = ground.hover;
        self.drawn.seen = ground.seen;
        self.drawn.gone = ground.gone;
        self.drawn.added = ground.added;
        self.drawn.pictures = ground.pictures;
        (self.hero, self.index, self.selected_id) = (None, None, None);
        (self.lifted, self.hidden) = (false, false);
        self.walk.offset = [0, 0];
    }

    /// Another's turn about to begin that the viewer waits through: the first since its own keeps
    /// the map as it stands; `wait` a hot seat's cover's.
    pub(super) fn misses(&mut self, wait: Option<(u32, u32)>) {
        if self.missed.is_none() {
            // The viewer's own hero where its turn left it, not where it was chosen.
            self.keep_hero();
            self.missed = Some(Box::new(Missed {
                from: Place::turn(self.next_turn),
                before: Arc::new(self.ground()),
                wait,
                stage: Stage::Told { undrawn: false },
                back: None,
            }));
        }
    }

    /// The view's next turn another's: the first since the viewer's own keeps the map as it stands
    /// for Replay Opponent Turn, the ones kept before gone.
    pub(super) fn others_begin(&mut self) {
        let before = self.next_turn.checked_sub(1);
        let another = |n: &NextTurn| matches!(n.turn.status, Status::Turn(_));
        if before.and_then(|n| self.turns.get(n)).is_some_and(another) {
            return;
        }
        self.keep_hero();
        self.screens.others = Some(Box::new(Kept {
            from: self.next_turn,
            before: Arc::new(self.ground()),
        }));
    }

    /// A battle against the viewer over, or the map standing for what the host opens on its screen,
    /// the turn it came in going on: what the viewer misses begins anew there, on the map as it
    /// stands (MCL-Q193: nothing before a battle is shown after it).
    pub(super) fn misses_anew(&mut self) {
        let Some(from) = self.under_way().filter(|_| self.missed.is_some()) else {
            return;
        };
        self.keep_hero();
        self.missed = Some(Box::new(Missed {
            from,
            before: Arc::new(self.ground()),
            wait: None,
            stage: Stage::Told { undrawn: true },
            back: None,
        }));
    }

    /// How far the other's turn under way went.
    pub(super) fn under_way(&self) -> Option<Place> {
        let turn = self.next_turn.saturating_sub(1);
        (self.ai.as_ref()).map(|ai| Place {
            turn,
            mark: ai.at(),
        })
    }

    /// Whether another's turn under way is taken at once, nothing of it shown as it goes; what it
    /// changes is drawn as it rests ([`Loop::draw_told`]).
    pub(super) fn at_once(&mut self) -> bool {
        match self.missed.as_deref_mut().map(|m| &mut m.stage) {
            Some(Stage::Told { undrawn }) => {
                *undrawn = true;
                true
            }
            _ => false,
        }
    }

    /// Whether the others' turns since the viewer's own last one can be shown again
    /// (`turn_records_of_another` 0x49DA70): one of them told the viewer something of the map, its
    /// fog among it (`reveal_disk` 0x49D39C and `hide_disk` 0x49D615 keep a record each), not what a
    /// week's start brought (MCL-Q556: the original counts what the viewer never saw too), nor the
    /// hourglass's level or a hero whose turn came and who stood still (R-l6-5: facts of this machine's
    /// host, shown again by none).
    pub(super) fn replayable(&self) -> bool {
        let kept = self.screens.others.as_ref();
        kept.is_some_and(|kept| Self::told_of_the_map(self.others_from(kept.from)))
    }

    /// Whether the others' turns `turns` begins with told the viewer something of the map: what
    /// Replay Opponent Turn can show of them.
    #[must_use]
    pub fn told_of_the_map(turns: &[NextTurn]) -> bool {
        let others = |n: &&NextTurn| matches!(n.turn.status, Status::Turn(_));
        turns.iter().take_while(others).any(|n| {
            let still = |w: &Steps| w.steps.is_empty() && w.ends.is_empty();
            !(n.walks.iter().all(still)
                && n.heroes.is_empty()
                && n.taken.is_empty()
                && n.flags.is_empty()
                && n.lost.is_empty()
                && n.gone.is_empty()
                && n.boats.is_empty()
                && n.told.explored.is_empty()
                && n.told.hidden.is_empty())
        })
    }

    /// A loop of the others' last turns alone ([`crate::reach::Hosted::again`]: the turns a view
    /// that begins inside its own turn never had, a loaded game's): they are shown again from its
    /// start on, as Replay Opponent Turn shows a view's own; over once nothing is
    /// [`Drawn::replaying`](super::Drawn).
    pub(super) fn again_alone(&mut self) -> Result<(), Unplayable> {
        self.screens.others = Some(Box::new(Kept {
            from: self.next_turn,
            before: Arc::new(self.ground()),
        }));
        self.replay_open(0)
    }

    /// Replay Opponent Turn (`turn_records_replay` 0x49D7A0; E24 L8, design-last §9.84): the map put
    /// back as the others' last turns found it, drawn and shown, then their walks one after another
    /// as at the turn's start ([`Loop::again_on`]), Blackout Computer or not; at the end, or at a key
    /// or a button, the map as it stood.
    pub(super) fn replay_open(&mut self, t: u32) -> Result<(), Unplayable> {
        let kept = self.screens.others.clone().filter(|_| self.replayable());
        let Some(kept) = kept else {
            self.options_over(t);
            return Ok(());
        };
        self.keep_hero();
        let back = Back {
            kingdom: self.kingdom.clone(),
            hero: self.hero,
            index: self.index,
            id: self.selected_id,
            player: self.player,
            blackout: core::mem::take(&mut self.blackout),
        };
        self.missed = Some(Box::new(Missed {
            from: Place::turn(kept.from),
            before: kept.before,
            wait: None,
            stage: Stage::Told { undrawn: false },
            back: Some(Box::new(back)),
        }));
        self.show_again(Next::Own(Ended::default()));
        self.path.clear();
        self.draw_minimap();
        self.draw(t);
        self.again_on(t, false).map(|_| ())
    }

    /// Replay Opponent Turn over at `t` (0x49D9A1 to 0x49DA5A): the viewer's turn as it stood, its
    /// hero or town selected again with the view on it (`hero_select` 0x417B20 or `town_select`
    /// 0x417830 with c), the view drawn and shown.
    fn replayed(&mut self, t: u32, back: Back) {
        // The last walk hid the mouse.
        self.cursor.shown = true;
        self.kingdom = back.kingdom;
        (self.hero, self.index, self.selected_id) = (back.hero, back.index, back.id);
        self.player = back.player;
        self.blackout = back.blackout;
        // A loop of them alone is over with it (E24 L8b): the view under it shows the turn as it
        // stood ([`super::screens::Shut::Replay`]).
        if self.host.as_ref().is_none_or(|h| !h.again) {
            self.turn_again(t);
        }
    }

    /// The viewer's turn shown as it stood after the others' turns shown again, what the adventure
    /// options opened over ended.
    pub(super) fn turn_again(&mut self, t: u32) {
        match self.kingdom.selected {
            Selected::Hero(_) => self.reselect(t),
            Selected::Town(i) if let Some(Some(chosen)) = self.chosen.towns.get(i).cloned() => {
                self.choose_town(t, i, chosen);
            }
            _ => {
                self.draw_lists();
                self.choose(t, true);
                self.draw_minimap();
                self.draw(t);
            }
        }
        self.options_over(t);
        self.idle_message(t);
    }

    /// The other's turn under way as the record tells it, where the walks before what it opens show
    /// again the one it goes on with after them.
    pub(super) fn turn_told(&mut self) -> Option<&mut AiTurn> {
        match self.missed.as_deref_mut().map(|m| &mut m.stage) {
            Some(Stage::Again(Again {
                then: Next::Opens(delayed),
                ..
            })) => Some(&mut delayed.turn),
            _ => self.ai.as_mut(),
        }
    }

    /// Whether the others' walks are being shown again.
    pub(super) fn shows_again(&self) -> bool {
        matches!(
            self.missed.as_deref(),
            Some(Missed {
                stage: Stage::Again(_),
                ..
            })
        )
    }

    /// What was taken at once since the last draw drawn, the view where it stands.
    pub(super) fn draw_told(&mut self, t: u32) {
        if let Some(Stage::Told { undrawn }) = self.missed.as_deref_mut().map(|m| &mut m.stage)
            && core::mem::take(undrawn)
        {
            self.keep_hero();
            self.draw_minimap();
            self.draw(t);
        }
    }

    /// The others' turns from the view's turn `from` on that come before the viewer's next own.
    fn others_from(&self, from: usize) -> &[NextTurn] {
        let rest = self.turns.get(from..).unwrap_or_default();
        let others = |n: &&NextTurn| matches!(n.turn.status, Status::Turn(_));
        &rest[..rest.iter().take_while(others).count()]
    }

    /// The steps the viewer saw of the others' walks from `from` on as far as `to`, else up to its
    /// next own turn: what there is to show again; none under Blackout Computer.
    pub(super) fn seen_from(&self, from: Place, to: Option<Place>) -> usize {
        if self.blackout {
            return 0;
        }
        let last = to.map_or(self.turns.len(), |to| to.turn.saturating_add(1));
        let sees = |step: &Hero| self.sees(step.at);
        (from.turn..last)
            .map_while(|i| self.turns.get(i).map(|n| (i, n)))
            .take_while(|(_, n)| matches!(n.turn.status, Status::Turn(_)))
            .flat_map(|(i, n)| {
                parts::between(&n.walks, from.at(i), to.and_then(|to| to.at(i)), &sees)
            })
            .map(|walk| parts::seen(&walk, &sees))
            .sum()
    }

    /// The steps the viewer saw since it misses turns.
    pub(super) fn seen_since(&self, to: Option<Place>) -> usize {
        (self.missed.as_ref()).map_or(0, |m| self.seen_from(m.from, to))
    }

    /// The viewer's own turn comes at `t` after the others', what its own last turn's end left
    /// being `ended`: the map put back for their walks shown again first where it saw any
    /// ([`Loop::again_on`] begins them; in a server's view the turn's tone before them, so that a
    /// player who is away hears it), else what is left of a hot seat's cover's sound's wait. `ended`
    /// given back where neither holds the turn's start.
    pub(super) fn others_over(&mut self, t: u32, ended: Ended) -> Option<Ended> {
        if self.seen_since(None) == 0 {
            return self.others_shown(t, ended);
        }
        self.show_again(Next::Own(ended));
        self.own_begins(t);
        self.own_sound(t);
        None
    }

    /// The map put back for the others' walks to show again ([`Loop::again_on`]), `then` after them.
    pub(super) fn show_again(&mut self, then: Next) {
        let after = self.ground();
        let now = after.clone();
        let before = self.missed.as_deref_mut().map_or(now, |missed| {
            missed.stage = Stage::Again(Again {
                next: missed.from,
                after: Arc::new(after),
                then,
            });
            (*missed.before).clone()
        });
        self.lay(before);
        // What the mouse or a hotkey held down when they begin is let go.
        let held = self.held.take().map(|(id, _)| id);
        let keyed = core::mem::take(&mut self.keyed);
        for id in held.into_iter().chain(keyed.into_iter().map(|(_, id)| id)) {
            self.show_pressed(id, false);
        }
        self.dragging = None;
        self.drawn.replaying = true;
    }

    /// The others' walks being shown again on from `t`: the next turn's, or after the last, or
    /// `over` at the player's word, the map as it stands and the viewer's own turn (after what is
    /// left of a hot seat's cover's sound's wait) or what waited for them. Whether they were being
    /// shown.
    pub(super) fn again_on(&mut self, t: u32, over: bool) -> Result<bool, Unplayable> {
        let Some(Stage::Again(again)) = self.missed.as_deref_mut().map(|m| &mut m.stage) else {
            return Ok(false);
        };
        let from = again.next;
        let to = match &again.then {
            Next::Own(_) => None,
            Next::Opens(delayed) => Some(delayed.at),
        };
        again.next = Place::turn(from.turn.saturating_add(1));
        let left = !over && to.is_none_or(|to| from.turn <= to.turn);
        let turn = self.turns.get(from.turn).filter(|_| left).cloned();
        if let Some(turn) = turn
            && let Status::Turn(status) = turn.turn.status
        {
            return self.again_turn(t, (turn, status), from, to).map(|()| true);
        }
        let (after, then) = ((*again.after).clone(), again.then.clone());
        // Shown by itself, the turns leave the map as they went.
        let after = if self.host.as_ref().is_some_and(|h| h.again) {
            self.keep_hero();
            self.ground()
        } else {
            after
        };
        (self.ai, self.ai_step, self.aboard) = (None, None, None);
        self.drawn.replaying = false;
        self.lay(after);
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        if let Some(back) = self.missed.as_mut().and_then(|m| m.back.take()) {
            self.missed = None;
            self.replayed(t, *back);
            return Ok(true);
        }
        match then {
            Next::Own(ended) => match self.others_shown(t, ended) {
                Some(ended) => self.own_next(t, ended).map(|()| true),
                None => Ok(true),
            },
            Next::Opens(delayed) => {
                self.missed = self.missed.take().map(|missed| {
                    Box::new(Missed {
                        stage: Stage::Told { undrawn: true },
                        ..*missed
                    })
                });
                self.opens_now(t, *delayed);
                Ok(true)
            }
        }
    }

    /// The other's turn `next` shown again at `t` from its place `from` (its start: what it told
    /// as it began too) as far as `to`, else whole: its player's crest in the status window
    /// (`status` its facts) where a walk of it shows, then its walks ([`Loop::ai_on`]).
    fn again_turn(
        &mut self,
        t: u32,
        (next, status): (NextTurn, TurnStatus),
        from: Place,
        to: Option<Place>,
    ) -> Result<(), Unplayable> {
        let i = from.turn;
        let NextTurn {
            turn,
            heroes,
            walks,
            taken,
            flags,
            lost,
            gone,
            boats,
            told,
            ..
        } = next;
        if from == Place::turn(i) {
            self.place(&heroes);
            self.changed(&taken, &flags, (&lost, &gone), &boats);
            self.sight(&told);
        }
        self.player = turn.player;
        let status = TurnStatus {
            crest: u32::from(turn.player),
            sand: 0,
            glass: 0,
            ..status
        };
        let sees = |step: &Hero| self.sees(step.at);
        let walks = parts::between(&walks, from.at(i), to.and_then(|to| to.at(i)), &sees);
        if walks.iter().any(|w| parts::seen(w, &sees) > 0) {
            self.show_status(Status::Turn(status));
        }
        self.other_stepped = t;
        self.ai = Some(AiTurn {
            kingdom: turn.kingdom,
            status,
            slot: 0,
            walks: walks.into(),
            steps: VecDeque::new(),
            done: 0,
            ends: VecDeque::new(),
            judged: None,
            chosen: false,
            open: false,
            ended: Ended::default(),
            defends: VecDeque::new(),
            leaving: VecDeque::new(),
            glass: VecDeque::new(),
            level: None,
            begun: 0,
            taken: 0,
            defended: 0,
            grafts: VecDeque::new(),
        });
        self.ai_on(t).map(|_| ())
    }

    /// Nothing of the others' turns left to show at `t`: a hot seat's cover's sound still waited for
    /// holds the turn's start, the map drawn as it stands; else `ended` given back, the sound's rest
    /// ended.
    fn others_shown(&mut self, t: u32, ended: Ended) -> Option<Ended> {
        let wait = self.missed.as_ref().and_then(|m| m.wait);
        if wait.is_some_and(|wait| !self.wait_over(t, wait)) {
            self.draw_minimap();
            self.draw(t);
            self.missed = self.missed.take().map(|missed| {
                Box::new(Missed {
                    stage: Stage::Rest(ended),
                    ..*missed
                })
            });
            return None;
        }
        self.missed = None;
        if wait.is_some() {
            self.cover_over(t);
        }
        Some(ended)
    }

    /// What is left of a hot seat's cover's sound's wait at `t`: whether it holds the loop's turn;
    /// at its end the viewer's own turn.
    pub(super) fn resting(&mut self, t: u32) -> Result<bool, Unplayable> {
        let Some(Missed {
            wait: Some(wait),
            stage: Stage::Rest(ended),
            ..
        }) = self.missed.as_deref()
        else {
            return Ok(false);
        };
        if !self.wait_over(t, *wait) {
            return Ok(true);
        }
        let ended = ended.clone();
        self.missed = None;
        self.cover_over(t);
        self.own_next(t, ended).map(|()| false)
    }

    /// An action given at `t` while the others' walks show again (`turn_records_replay` reads one
    /// message after each record: a key's or a button's down ends it) or while the rest of a hot
    /// seat's cover's sound is waited for: the mouse's point read at once; a line being typed
    /// takes its keys; a key or a button down ends the walks and does nothing more; anything else
    /// nothing. Whether it was.
    pub(super) fn again_input(&mut self, t: u32, action: Action) -> Result<bool, Unplayable> {
        let again = self.shows_again() && self.boxed.is_none();
        let rests = matches!(
            self.missed.as_deref(),
            Some(Missed {
                stage: Stage::Rest(_),
                ..
            })
        );
        if !again && !rests {
            return Ok(false);
        }
        self.pointer = action.point().unwrap_or(self.pointer);
        let typed = again && self.edit.is_some() && self.chat_act(t, action);
        if again && !typed && action.ends_walk() {
            return self.again_on(t, true);
        }
        Ok(true)
    }

    /// How long a replayed step's one draw at Computer Walk Speed 4 stands from `t`: as a step's
    /// last frame; none while no walk is shown again (the window holds it on its own clock).
    pub(super) fn single_until(&self, t: u32) -> Option<u32> {
        self.shows_again().then(|| t.saturating_add(SHOWN_MS))
    }
}
