//! The viewer's walk streamed step by step (E24's last task, L7; `docs/epics/E24-design-last.md`
//! §9.72; MCL-Q87 (b), MCL-Q39 (a)), as a record tells it: the `Walk` accepted with its first step,
//! each host's step in a `GameEvents` of its own with its reveal, then its end or its owner's stop.
//! [`super::played`] makes it one [`Move`](crate::timeline::Move) with what was told of it so far
//! ([`Streamed`]), a record's whole or, live, one still open.
//!
//! **Live** a step comes every 100 to 200 ms, and the seat's record grows with the game: so between
//! the walk's first step and its end the steps are read on from where the record was read last
//! ([`Walker`]), the art told and the view kept there, and the record is read whole again only at
//! the end, whose visit is told by it.

use alloc::vec::Vec;

use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{AdventureEvent, GameEvent, GameObservation, GameReveal, Object};

use super::changes::Grown;
use super::played::{explored_since, hidden_since, live_boat, looks_of};
use super::{Creatures, MapFile, Refused, changes};
use crate::art::MapArt;
use crate::art::told::ToldArt;
use crate::tables::TownArt;
use crate::timeline::{Later, SeenHero, Sighted, Streamed};

/// The looks of the heroes come into sight since a start, by their record ids.
pub(super) type Looks = Vec<(u16, SeenHero)>;

/// A record's map file with its art and its import's objects' places in the map's order.
pub(super) type OfFile<'a> = (&'a MapFile, &'a MapArt, &'a [usize]);

/// What `reveal` shows of the map's objects and heroes, folded into `observation` (E24 M5 T8, R2-10;
/// E24 M8 T2b3b2, T9): play's (`told`) the objects it tells first, a file's (`file`) by the map's,
/// with those added in play grown on it (E24 L12).
/// `known` the heroes the view's start shows, `looks` those come since, which the reveal's join.
///
/// # Errors
/// Play's pictures do not read; neither art is given.
pub(super) fn revealed(
    reveal: &GameReveal,
    observation: &mut GameObservation,
    (told, file): (Option<&mut ToldArt>, Option<(OfFile<'_>, &mut Vec<Grown>)>),
    (known, looks): (&[u16], &mut Looks),
    by: changes::Drawing<'_>,
) -> Result<Sighted, Refused> {
    let before = observation.adventure.explored.clone();
    let types: Vec<(u16, u8)> = (observation.heroes.iter())
        .filter_map(|h| u8::try_from(h.hero_type).ok().map(|t| (h.id, t)))
        .collect();
    observation.reveal(reveal);
    // Play's what it told first (E24 M8 T2b3b2).
    let numbers = (by.rules, by.creatures, by.templates);
    let seen = (&*observation, &reveal.adventure.objects[..]);
    let of_file = file.as_ref().map(|((_, art, _), _)| *art);
    let (mut sighted, told) = match (told, file) {
        (Some(t), _) => {
            let held = (t.reveal(&reveal.adventure.pictures, &observation.adventure))
                .map_err(Refused::Told)?
                .start;
            changes::resolve_dwellings(t, held, by);
            // One added in play that the view shows only now (E24 M8 T9, R3-7).
            let added = changes::add_missing(t, &reveal.adventure.objects, by);
            let mut sighted = super::sighted_told((t, held), by, seen, &before);
            sighted.added = added;
            (sighted, Some(&*t))
        }
        (None, Some(((file, art, kept), grown))) => {
            let entries = &file.setup.map.objects[..];
            let held = |o: &Object| super::in_file(entries, by.rules, o);
            // One added in play that the view shows only now, on the file's.
            let new = changes::grow_missing((art, grown), &reveal.adventure.objects, &held, by);
            let mut sighted =
                super::sighted((&file.raw, entries, kept), art, numbers, seen, &before);
            sighted.add(new);
            (sighted, None)
        }
        (None, None) => return Err(Refused::Setup),
    };
    let art = told.map_or_else(|| of_file, |t| Some(&t.art));
    // The heroes it brings into sight (E24 M5 T12a, MCL-Q94 (a)); since E24 M8 T9 one seen before
    // too, where it stands now.
    let came = looks_of(&reveal.adventure.heroes, observation, by.rules);
    changes::look(looks, known, &came);
    sighted.heroes.extend(came.iter().map(|&(_, seen)| seen));
    // What it hides again (E24 M8 T9, R3-1).
    sighted.hidden = art.map_or_else(Vec::new, |art| hidden_since(observation, art, &before));
    if let Some(told) = told {
        let find = |t: u16, at| told.find_at((t, at), &[]);
        changes::towns_shown(&reveal.towns, observation, &find, by, &mut sighted);
    }
    let type_of = |id: u16| types.iter().find(|(h, _)| *h == id).map(|&(_, t)| t);
    changes::lost(&reveal.lost, &type_of, &mut sighted);
    Ok(sighted)
}

/// The points a step of the hero `hero` leaves, as its owner is told them, if `event` is one.
fn stepped(event: &GameEvent, hero: u16) -> Option<Option<u32>> {
    match event {
        GameEvent::Adventure {
            event: AdventureEvent::HeroStepped {
                hero: h, points, ..
            },
        } if *h == hero => Some(*points),
        _ => None,
    }
}

/// Whether `event` tells the hero `hero`'s points left, which a command's end does.
fn left(event: &GameEvent, hero: u16) -> Option<u32> {
    match event {
        GameEvent::Adventure {
            event:
                AdventureEvent::MovementChanged {
                    hero: h, movement, ..
                },
        } if *h == hero => Some(*movement),
        _ => None,
    }
}

/// A `Walk` being read (its record's `super::played::Open`).
#[derive(Debug, Default)]
pub(super) struct Stream {
    /// The engine held it (`WalkOpened`); not, its first step was the whole move.
    held: bool,
    /// It is in progress.
    open: bool,
    /// Its owner's stop was accepted.
    stopping: bool,
    /// Its owner's stop ended it.
    halted: bool,
    /// The steps told before the last command's.
    from: usize,
    later: Vec<(usize, Later)>,
}

impl Stream {
    /// Its owner's stop accepted; whether it is in progress (else the answer is another's).
    pub(super) fn stop(&mut self) -> bool {
        self.stopping |= self.open;
        self.open
    }

    /// Whether it is in progress.
    pub(super) const fn open(&self) -> bool {
        self.open
    }

    /// Whether its owner's stop ended it.
    pub(super) const fn halted(&self) -> bool {
        self.halted
    }

    /// A command's `events` begin, `taken` of the `path` steps of `hero`'s walk told before them,
    /// the last leaving `points`: the place of the event that closes it, if one does. A walk that
    /// ends short of its path with nothing told after its close and no more paid was stopped by its
    /// owner; else its end told why it stopped there, or its points went with a last step not paid
    /// (MCL-Q189 (a); told of points left, so where none were nothing is).
    pub(super) fn command(
        &mut self,
        events: &[GameEvent],
        (hero, path): (u16, usize),
        (taken, points): (usize, Option<u32>),
    ) -> Option<usize> {
        self.from = taken;
        let opens =
            |e: &GameEvent| matches!(e, GameEvent::WalkOpened { hero: h, .. } if *h == hero);
        if events.iter().any(opens) {
            (self.held, self.open) = (true, true);
        }
        let closes = |e: &GameEvent| matches!(e, GameEvent::DecisionClosed { .. });
        let at = events.iter().position(closes).filter(|_| self.open)?;
        self.open = false;
        let (walked, end) = events.split_at(at);
        let steps: Vec<Option<u32>> = walked.iter().filter_map(|e| stepped(e, hero)).collect();
        let short = taken + steps.len() < path;
        let told = end[1..].iter().any(|e| left(e, hero).is_none());
        let leaves = steps.last().copied().unwrap_or(points);
        let paid = (events.iter().rev().find_map(|e| left(e, hero)))
            .is_some_and(|now| leaves.is_some_and(|before| before != now));
        let nothing_left = leaves == Some(0);
        self.halted = short && !told && (self.stopping || !paid && !nothing_left);
        Some(at)
    }

    /// What a reveal after the last command's steps shows, where that is a later step's than the
    /// walk's first; else it is given back, the walk's own.
    pub(super) fn reveal(&mut self, later: Later) -> Option<Later> {
        if self.from == 0 {
            return Some(later);
        }
        if !later.is_empty() {
            self.later.push((self.from, later));
        }
        None
    }

    /// The walk as the timeline takes it, `told` steps told; none where nothing was held.
    pub(super) fn told(self, told: usize) -> Option<Streamed> {
        self.held.then_some(Streamed {
            told,
            open: self.open,
            halted: self.halted,
            later: self.later,
            came: Vec::new(),
        })
    }
}

/// One more step of a walk in progress, as its messages tell it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepTold {
    /// The hero's points after it.
    pub points: Option<i32>,
    /// The tiles it shows.
    pub revealed: Vec<Pos>,
    /// What else it shows.
    pub later: Later,
}

/// The viewer's walk in progress read on, step by step, from where its record was read last (the
/// module's documentation).
#[derive(Debug, Clone, PartialEq)]
pub struct Walker {
    /// The walking hero's record id.
    hero: u16,
    told: ToldArt,
    observation: GameObservation,
    known: Vec<u16>,
    looks: Looks,
}

impl Walker {
    /// From the record's end: the walk's hero `hero`, the art told, the view and the heroes shown.
    pub(super) fn new(
        hero: u16,
        told: ToldArt,
        observation: GameObservation,
        (known, looks): (Vec<u16>, Looks),
    ) -> Self {
        Self {
            hero,
            told,
            observation,
            known,
            looks,
        }
    }

    /// The art as told so far.
    #[must_use]
    pub const fn told(&self) -> &ToldArt {
        &self.told
    }

    /// The steps `messages` tell, the record's since the last; none where they tell anything else,
    /// the walk's end or its stop too: the record is then read whole.
    ///
    /// # Errors
    /// A reveal's pictures do not read.
    pub fn read(
        &mut self,
        messages: &[ServerMessage],
        (rules, creatures): (&GameRuleset, &Creatures),
        (templates, towns): (&[ObjectTemplate], Option<&TownArt>),
    ) -> Result<Option<Vec<StepTold>>, Refused> {
        let by = changes::Drawing {
            rules,
            creatures,
            templates,
            towns,
        };
        let mut told: Vec<StepTold> = Vec::new();
        for message in messages {
            match message {
                ServerMessage::GameEvents { events, .. } => {
                    for event in events {
                        if let Some(points) = stepped(event, self.hero) {
                            told.push(StepTold {
                                points: points.map(|p| i32::try_from(p).unwrap_or(i32::MAX)),
                                ..StepTold::default()
                            });
                        } else if left(event, self.hero).is_none() {
                            return Ok(None);
                        }
                        self.observation.fold(event);
                    }
                }
                ServerMessage::GameReveal { reveal, .. } => {
                    let Some(step) = told.last_mut() else {
                        return Ok(None);
                    };
                    let before = self.observation.adventure.explored.clone();
                    let sighted = revealed(
                        reveal,
                        &mut self.observation,
                        (Some(&mut self.told), None),
                        (&self.known, &mut self.looks),
                        by,
                    )?;
                    step.revealed = explored_since(&self.observation, &self.told.art, &before);
                    step.later = Later {
                        boats: (reveal.adventure.boats.iter())
                            .filter_map(live_boat)
                            .collect(),
                        sighted,
                    };
                }
                ServerMessage::GameDecision { decision, .. } => {
                    self.observation.decision_told(decision.as_ref());
                }
                ServerMessage::GameFacts { facts, .. } => self.observation.facts_told(facts),
                ServerMessage::GameArmies { armies, .. } => self.observation.armies_told(armies),
                ServerMessage::GameDetails { details, .. } => {
                    self.observation.details_told(details);
                }
                ServerMessage::GameQuests { quests, .. } => self.observation.quests_told(quests),
                ServerMessage::GameAccepted { .. } | ServerMessage::GameSnapshot { .. } => {
                    return Ok(None);
                }
                _ => {}
            }
        }
        Ok(Some(told))
    }
}
