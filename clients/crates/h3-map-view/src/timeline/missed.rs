//! The others' turns a viewer waited through, shown at the start of its own (E24 M8 T11,
//! MCL-Q336, the user's design of 2026-12-23, and its third look of 2026-12-29;
//! `docs/epics/E24-design-m8.md` §8.64, §8.69):
//!
//! - **While they play** nothing moves the viewer's view: a walk it sees there shows aside as it
//!   happens (`super::aside`), all else is laid on the map at once at its place in the order.
//! - **When the viewer's own turn comes** the map is put back as its own last turn left it and every
//!   walk of theirs the viewer saw is played, one after another, at the enemies' hero speed, a battle
//!   against it by what it changed at its place ([`Loop::fought_again`]), then the turn begins. The
//!   original's Replay Opponent Turn (`turn_records_replay` 0x49D7A0) begun by itself: every change of
//!   the map undone and done again in its order (an object taken, a flag, a boat, the fog), a walk's
//!   steps alone drawn as steps; no step's or pickup's sound, the mouse shown, the music and the
//!   surroundings of where each walking hero is chosen; Computer Walk Speed above 4 as 4. Not the
//!   original's: a beaten hero's dissolve. A key or a button down ends it at the map as it stands.
//!   Under Blackout Computer ("don't show") there is none.
//!
//! So in a server's view (each other player's turn) and in play's hot seat (the turns its view
//! missed, [`super::Cover::replay`]: from its box's OK on, while the cover's sound plays; what is
//! left of the sound's wait holds the turn's start after it). A single game's computers and every
//! recording play as before.

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::hover::Hover;
use crate::live::{Drawn, LiveHero, Status};

use super::{
    Action, AiTurn, Boats, CURSOR_TYPE, Defend, Ended, Hero, Loop, NextTurn, Owners, Steps,
    TurnStatus, Unplayable, VecDeque, Walked,
};

/// How long the one draw of a step shown again or aside shows at Computer Walk Speed 4, ms (*provisional*: the
/// original draws it with no wait; the window's hold of a single draw).
pub(super) const SHOWN_MS: u32 = 20;

/// The map as the others change it: what the original's turn records undo and do again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Ground {
    heroes: Vec<Hero>,
    left: Vec<usize>,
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

/// The others' turns since the viewer's own last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Missed {
    /// The first of them.
    from: usize,
    /// The map as it stood there.
    before: Arc<Ground>,
    /// A hot seat's cover's sound's wait: its beginning and its end at most.
    wait: Option<(u32, u32)>,
    stage: Stage,
}

/// How far they came.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Taken as they are told.
    Told(Told),
    /// Shown again.
    Again(Again),
    /// Shown, or none to show: what is left of the cover's sound's wait.
    Rest(Ended),
}

/// The turns as they are told (`super::aside`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Told {
    /// Whether something is not drawn yet.
    undrawn: bool,
    /// The millisecond what is under way was told at.
    pub(super) at: u32,
    /// Whether its next step begins a move.
    pub(super) begins: bool,
    /// What was told up to this millisecond is laid at once, if anything is.
    pub(super) laid: Option<u32>,
}

impl Told {
    /// Whether what is under way is laid at once.
    pub(super) fn passes(&self) -> bool {
        self.laid.is_some_and(|until| self.at <= until)
    }
}

/// The walks being shown again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Again {
    /// The next turn to show.
    next: usize,
    /// The map as it stands now.
    after: Arc<Ground>,
    /// What the viewer's own last turn's end left for its next day.
    ended: Ended,
}

/// How many steps of a hero's `walk` show to a viewer that sees the tiles `sees` tells.
fn seen(walk: &Steps, sees: &dyn Fn(&Hero) -> bool) -> usize {
    let steps = walk.steps.iter().enumerate();
    steps
        .filter(|(i, step)| !walk.unseen.contains(i) && (walk.seen.is_some() || sees(step)))
        .count()
}

impl Missed {
    /// The turns as they are told, to change.
    pub(super) fn told_mut(&mut self) -> Option<&mut Told> {
        match &mut self.stage {
            Stage::Told(told) => Some(told),
            _ => None,
        }
    }

    /// What `grown` tells grafted on the maps kept.
    pub(super) fn graft(&mut self, grown: &Hover) {
        Arc::make_mut(&mut self.before).graft(grown);
        if let Stage::Again(again) = &mut self.stage {
            Arc::make_mut(&mut again.after).graft(grown);
        }
    }
}

impl Loop {
    /// The map now.
    fn ground(&self) -> Ground {
        Ground {
            heroes: self.heroes.clone(),
            left: self.left.clone(),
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
        self.owners = ground.owners;
        (self.walked_tiles, self.fogged) = (ground.walked, ground.fogged);
        self.hover = ground.hover;
        self.drawn.seen = ground.seen;
        self.drawn.gone = ground.gone;
        self.drawn.added = ground.added;
        self.drawn.pictures = ground.pictures;
        (self.hero, self.index, self.selected_id) = (None, None, None);
        (self.lifted, self.hidden) = (false, false);
        self.fading = None;
        self.walk.offset = [0, 0];
    }

    /// Another's turn about to begin at `t` that the viewer waits through: the first since its own
    /// keeps the map as it stands; `wait` a hot seat's cover's.
    pub(super) fn misses(&mut self, t: u32, wait: Option<(u32, u32)>) {
        if self.missed.is_none() {
            // The viewer's own hero where its turn left it, not where it was chosen.
            self.keep_hero();
            self.missed = Some(Box::new(Missed {
                from: self.next_turn,
                before: Arc::new(self.ground()),
                wait,
                stage: Stage::Told(Told {
                    undrawn: false,
                    at: t,
                    begins: true,
                    laid: None,
                }),
            }));
        }
    }

    /// The others' turns as they are told, while the viewer waits through them.
    pub(super) fn told(&self) -> Option<&Told> {
        match self.missed.as_deref().map(|m| &m.stage) {
            Some(Stage::Told(told)) => Some(told),
            _ => None,
        }
    }

    /// [`Loop::told`], to change.
    pub(super) fn told_mut(&mut self) -> Option<&mut Told> {
        self.missed.as_deref_mut().and_then(Missed::told_mut)
    }

    /// Whether the viewer waits through another's turn under way; what it changes is drawn as it
    /// rests, or with its next step aside ([`Loop::draw_told`]).
    pub(super) fn at_once(&mut self) -> bool {
        self.told_mut().is_some_and(|told| {
            told.undrawn = true;
            true
        })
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
        let undrawn = |told: &mut Told| core::mem::take(&mut told.undrawn);
        if self.told_mut().is_some_and(undrawn) {
            self.keep_hero();
            self.draw_minimap();
            self.draw(t);
        }
    }

    /// Whether the viewer sees something of the others' turns from the `from`th on, up to its next own
    /// one, that shows again: a step, or what a battle against it changed; nothing under Blackout
    /// Computer.
    pub(super) fn seen_from(&self, from: usize) -> bool {
        let sees = |step: &Hero| self.sees(step.at);
        let others = self.turns.iter().skip(from);
        !self.blackout
            && others
                .take_while(|n| matches!(n.turn.status, Status::Turn(_)))
                .flat_map(|n| &n.walks)
                .any(|walk| {
                    seen(walk, &sees) > 0 || walk.defends.iter().any(|d| self.changed_by(d))
                })
    }

    /// Whether the battle `defend` against the viewer changed what the map shows.
    fn changed_by(&self, defend: &Defend) -> bool {
        let end = self.end_of(defend);
        !(end.lost.is_empty() && end.flags.is_empty())
    }

    /// The end of the battle `defend` against the viewer: the host's where it gave one.
    fn end_of<'d>(&'d self, defend: &'d Defend) -> &'d Defend {
        let told = (self.host.as_ref()).and_then(|h| h.defended(defend.battle));
        told.unwrap_or(defend)
    }

    /// The viewer's own turn comes at `t` after the others', what its own last turn's end left
    /// being `ended`: the map put back for their walks shown again first where it saw any
    /// ([`Loop::again_on`] begins them; in a server's view the turn's tone before them, so that a
    /// player who is away hears it), else what is left of a hot seat's cover's sound's wait. `ended`
    /// given back where neither holds the turn's start.
    pub(super) fn others_over(&mut self, t: u32, ended: Ended) -> Option<Ended> {
        if !(self.missed.as_ref()).is_some_and(|m| self.seen_from(m.from)) {
            return self.others_shown(t, ended);
        }
        self.show_again(ended);
        self.own_begins(t);
        self.own_sound(t);
        None
    }

    /// The map put back for the others' walks to show again ([`Loop::again_on`]), then the viewer's own
    /// turn, `ended` what its last one's end left.
    fn show_again(&mut self, ended: Ended) {
        let after = self.ground();
        let now = after.clone();
        let before = self.missed.as_deref_mut().map_or(now, |missed| {
            missed.stage = Stage::Again(Again {
                next: missed.from,
                after: Arc::new(after),
                ended,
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
    /// left of a hot seat's cover's sound's wait). Whether they were being shown.
    pub(super) fn again_on(&mut self, t: u32, over: bool) -> Result<bool, Unplayable> {
        let Some(Stage::Again(again)) = self.missed.as_deref_mut().map(|m| &mut m.stage) else {
            return Ok(false);
        };
        let i = again.next;
        again.next = i.saturating_add(1);
        let turn = self.turns.get(i).filter(|_| !over).cloned();
        if let Some(turn) = turn
            && let Status::Turn(status) = turn.turn.status
        {
            return self.again_turn(t, turn, status).map(|()| true);
        }
        let (after, ended) = ((*again.after).clone(), again.ended.clone());
        (self.ai, self.ai_step, self.aboard) = (None, None, None);
        self.drawn.replaying = false;
        self.lay(after);
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        match self.others_shown(t, ended) {
            Some(ended) => self.own_next(t, ended).map(|()| true),
            None => Ok(true),
        }
    }

    /// The other's turn `next` shown again at `t`: what it told as it began, its player's crest in the
    /// status window (`status` its facts) where something of it shows, then its walks
    /// ([`Loop::ai_on`]).
    fn again_turn(
        &mut self,
        t: u32,
        next: NextTurn,
        status: TurnStatus,
    ) -> Result<(), Unplayable> {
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
        self.place(&heroes);
        self.changed(&taken, &flags, (&lost, &gone), &boats);
        self.sight(&told);
        self.player = turn.player;
        let status = TurnStatus {
            crest: u32::from(turn.player),
            sand: 0,
            glass: 0,
            ..status
        };
        let sees = |step: &Hero| self.sees(step.at);
        if (walks.iter())
            .any(|w| seen(w, &sees) > 0 || w.defends.iter().any(|d| self.changed_by(d)))
        {
            self.show_status(Status::Turn(status));
        }
        self.ai = Some(AiTurn {
            kingdom: turn.kingdom,
            status,
            stepped: t,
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
            begun: 0,
            taken: 0,
            defended: 0,
            grafts: VecDeque::new(),
        });
        self.ai_on(t).map(|_| ())
    }

    /// The battle `defend` against the viewer at its place in the walks shown again at `t`: no screen,
    /// what it changed of the map alone (as [`Loop::defended_end`] did), the view on what was attacked:
    /// its flags raised, the beaten heroes off the map, the first of them fading out
    /// ([`Loop::beaten`]).
    pub(super) fn fought_again(&mut self, t: u32, defend: &Defend) {
        if !self.changed_by(defend) {
            return;
        }
        let end = self.end_of(defend).clone();
        self.lifted = false;
        self.stand();
        self.keep_hero();
        if let Some(on) = defend.at.filter(|on| !self.in_view(on.at)) {
            self.view = self.centred(on.at);
        }
        for flag in end.flags {
            self.raise(Some(flag));
        }
        self.draw_minimap();
        self.draw(t);
        let standing = |at: &_| {
            (0..self.heroes.len()).find(|&i| self.heroes[i].at == *at && !self.left.contains(&i))
        };
        let lost: Vec<usize> = end.lost.iter().filter_map(standing).collect();
        for &hero in &lost {
            self.gone_hero(hero);
        }
        self.beaten(t, &lost);
        self.draw(t);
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
    /// nothing. So a key's or a button's down while a walk aside leads to what opens on the waiting
    /// viewer's screen ([`Loop::opens_next`]); anything else is the viewer's own then. Whether it was.
    pub(super) fn again_input(&mut self, t: u32, action: Action) -> Result<bool, Unplayable> {
        let again = self.shows_again() && self.boxed.is_none();
        let rests = matches!(
            self.missed.as_deref(),
            Some(Missed {
                stage: Stage::Rest(_),
                ..
            })
        );
        let down = action.ends_walk() || matches!(action, Action::Down | Action::Tab);
        let opens = down && self.boxed.is_none() && self.opens_next(t);
        if !again && !rests && !opens {
            return Ok(false);
        }
        self.pointer = action.point().unwrap_or(self.pointer);
        let typed = !rests && self.edit.is_some() && self.chat_act(t, action);
        if again && !typed && down {
            return self.again_on(t, true);
        }
        if opens && !typed {
            self.laid_until(t);
        }
        Ok(true)
    }

    /// How long the one draw at Computer Walk Speed 4 of a step shown again or aside stands from `t`:
    /// as a step's last frame; none of a single game's (the window holds it on its own clock).
    pub(super) fn single_until(&self, t: u32) -> Option<u32> {
        (self.shows_again() || self.told().is_some()).then(|| t.saturating_add(SHOWN_MS))
    }
}
