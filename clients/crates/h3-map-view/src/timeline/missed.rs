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

/// How long the one draw of a replayed step shows at Computer Walk Speed 4, ms (*provisional*: the
/// original draws it with no wait; the window's hold of a single draw).
const SHOWN_MS: u32 = 20;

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
        if let Some(hover) = &mut self.hover {
            Arc::make_mut(hover).graft(grown);
        }
    }
}

/// The others' turns since the viewer's own last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Missed {
    /// The first of them, by its place among the view's turns.
    from: usize,
    /// The map as it found it.
    before: Arc<Ground>,
    /// A hot seat's cover's sound's wait: its beginning and its end at most.
    wait: Option<(u32, u32)>,
    stage: Stage,
}

/// How far they came.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Taken at once as they are told; whether something is not drawn yet.
    Told { undrawn: bool },
    /// Shown again: the next turn to show, the map as it stands now, what the viewer's own turn's
    /// end left for its next day.
    Again {
        next: usize,
        after: Arc<Ground>,
        ended: Ended,
    },
    /// Shown, or none to show: what is left of the cover's sound's wait.
    Rest(Ended),
}

impl Missed {
    /// What `grown` tells grafted on the maps kept.
    pub(super) fn graft(&mut self, grown: &Hover) {
        Arc::make_mut(&mut self.before).graft(grown);
        if let Stage::Again { after, .. } = &mut self.stage {
            Arc::make_mut(after).graft(grown);
        }
    }
}

/// Whether `walk` shows a step of a hero's to a viewer that sees the tiles `sees` tells.
fn seen(walk: &Steps, sees: impl Fn(&Hero) -> bool) -> bool {
    let mut steps = walk.steps.iter().enumerate();
    steps.any(|(i, step)| !walk.unseen.contains(&i) && (walk.seen.is_some() || sees(step)))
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
        self.walk.offset = [0, 0];
    }

    /// Another's turn about to begin that the viewer waits through: the first since its own keeps
    /// the map as it stands; `wait` a hot seat's cover's.
    pub(super) fn misses(&mut self, wait: Option<(u32, u32)>) {
        if self.missed.is_none() {
            self.missed = Some(Box::new(Missed {
                from: self.next_turn,
                before: Arc::new(self.ground()),
                wait,
                stage: Stage::Told { undrawn: false },
            }));
        }
    }

    /// Whether another's turn under way is taken at once, nothing of it shown as it goes; what it
    /// changes is drawn as it rests ([`Loop::rested`]).
    pub(super) fn at_once(&mut self) -> bool {
        match self.missed.as_deref_mut().map(|m| &mut m.stage) {
            Some(Stage::Told { undrawn }) => {
                *undrawn = true;
                true
            }
            _ => false,
        }
    }

    /// Whether the others' walks are being shown again.
    pub(super) fn shows_again(&self) -> bool {
        matches!(
            self.missed.as_deref(),
            Some(Missed {
                stage: Stage::Again { .. },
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

    /// Whether the others' turns from the view's turn `from` on have a walk to show again: one
    /// with a step the viewer saw, not under Blackout Computer.
    pub(super) fn walked_from(&self, from: usize) -> bool {
        let sees = |step: &Hero| self.sees(step.at);
        !self.blackout
            && (self.others_from(from).iter()).any(|n| n.walks.iter().any(|w| seen(w, sees)))
    }

    /// The viewer's own turn comes at `t` after the others', what its own last turn's end left
    /// being `ended`: their walks shown again first where it saw any (in a server's view the
    /// turn's tone before them, so that a player who is away hears it), then what is left of a hot
    /// seat's cover's sound's wait. Whether either holds the turn's start; else `ended` given back.
    pub(super) fn others_over(
        &mut self,
        t: u32,
        ended: Ended,
    ) -> Result<Option<Ended>, Unplayable> {
        let Some(mut missed) = self.missed.take() else {
            return Ok(Some(ended));
        };
        if !self.walked_from(missed.from) {
            return Ok(self.others_shown(t, *missed, ended));
        }
        let before = (*missed.before).clone();
        missed.stage = Stage::Again {
            next: missed.from,
            after: Arc::new(self.ground()),
            ended,
        };
        self.missed = Some(missed);
        self.lay(before);
        // What the mouse or a hotkey held down when the turn came is let go.
        let held = self.held.take().map(|(id, _)| id);
        let keyed = core::mem::take(&mut self.keyed);
        for id in held.into_iter().chain(keyed.into_iter().map(|(_, id)| id)) {
            self.show_pressed(id, false);
        }
        self.dragging = None;
        self.drawn.replaying = true;
        self.own_begins(t);
        self.own_sound(t);
        self.again_next(t)?;
        Ok(None)
    }

    /// The next of the others' turns shown again from `t`, after the last the viewer's own turn
    /// ([`Loop::again_over`]). Whether they are being shown.
    pub(super) fn again_next(&mut self, t: u32) -> Result<bool, Unplayable> {
        let until = self.next_turn;
        let Some(Stage::Again { next, .. }) = self.missed.as_deref_mut().map(|m| &mut m.stage)
        else {
            return Ok(false);
        };
        let place = *next;
        *next += 1;
        match self.turns.get(place).filter(|_| place < until).cloned() {
            Some(turn) => self.again_turn(t, turn)?,
            None => self.again_over(t)?,
        }
        Ok(true)
    }

    /// The other's turn `next` shown again from `t`: what it told as it began, its player's crest
    /// in the status window where a walk of it shows, then its walks ([`Loop::ai_on`]).
    fn again_turn(&mut self, t: u32, next: NextTurn) -> Result<(), Unplayable> {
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
        let value = match turn.status {
            Status::Turn(status) => status.value,
            _ => 0,
        };
        let status = TurnStatus {
            crest: u32::from(turn.player),
            sand: 0,
            glass: 0,
            value,
        };
        if walks.iter().any(|w| seen(w, |step| self.sees(step.at))) {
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

    /// The others' walks shown, or ended by the player, at `t`: the map as it stands, the viewer's
    /// own turn (after what is left of a hot seat's cover's sound's wait).
    fn again_over(&mut self, t: u32) -> Result<(), Unplayable> {
        (self.ai, self.ai_step, self.aboard) = (None, None, None);
        self.drawn.replaying = false;
        if let Some(missed) = self.missed.take()
            && let Stage::Again { after, ended, .. } = &missed.stage
        {
            self.lay((**after).clone());
            self.set_cursor(CURSOR_TYPE, self.rules.arrow);
            let ended = ended.clone();
            if let Some(ended) = self.others_shown(t, *missed, ended) {
                return self.own_next(t, ended);
            }
        }
        Ok(())
    }

    /// Nothing of `missed` left to show at `t`: a hot seat's cover's sound still waited for holds
    /// the turn's start, the map drawn as it stands; else `ended` given back, the sound's rest
    /// ended.
    fn others_shown(&mut self, t: u32, missed: Missed, ended: Ended) -> Option<Ended> {
        let Some(wait) = missed.wait else {
            return Some(ended);
        };
        if self.wait_over(t, wait) {
            self.cover_over(t);
            return Some(ended);
        }
        self.draw_minimap();
        self.draw(t);
        self.missed = Some(Box::new(Missed {
            stage: Stage::Rest(ended),
            ..missed
        }));
        None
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
        self.own_next(t, ended)?;
        Ok(false)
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
        let down = action.ends_walk() || matches!(action, Action::Down | Action::Tab);
        if again && !typed && down {
            self.again_over(t)?;
        }
        Ok(true)
    }

    /// What the battle `defend` against the viewer, fought as it came, changed on the map: at
    /// once as its walk shows again (no battle twice), its end the host's.
    pub(super) fn defended_again(&mut self, defend: &Defend) {
        let told = self.host.as_ref().and_then(|h| h.defended(defend.battle));
        let (flags, lost) = {
            let end = told.unwrap_or(defend);
            (end.flags.clone(), end.lost.clone())
        };
        self.changed(&[], &flags, (&[], &[]), &[]);
        self.keep_hero();
        for at in lost {
            let standing = |i: &usize| self.heroes[*i].at == at && !self.left.contains(i);
            if let Some(beaten) = (0..self.heroes.len()).find(standing) {
                self.gone_hero(beaten);
                if self.index == Some(beaten) {
                    (self.hero, self.index, self.lifted) = (None, None, false);
                }
            }
        }
    }

    /// How long a replayed step's one draw at Computer Walk Speed 4 stands from `t`: as a step's
    /// last frame; none while no walk is shown again (the window holds it on its own clock).
    pub(super) fn single_until(&self, t: u32) -> Option<u32> {
        self.shows_again().then(|| t.saturating_add(SHOWN_MS))
    }
}
