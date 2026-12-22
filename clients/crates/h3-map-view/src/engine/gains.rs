//! The combinations' questions of a record's gains (E24 M6 T6h, *provisional*;
//! `docs/epics/E24-design-m6.md` §6.48): where one of the viewer's visits in a record gives a
//! hero a part that completes a combination ([`crate::gained::completed`], the hero's details
//! before its command and as its `GameDetails` tell them after), with the record's answer: a yes
//! where the hero's next assembly before another walk is that combination's. The player's memory
//! is the record's own, from its start: a drop on a worn position that completes one (the hero
//! screen's question) sets it too. A record's alone (the record player's): play asks its host.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_protocol::wire::game::{GameCommand, GameObservation, HeroDetails, Manage};

use crate::gained::{Completed, combination_of, completed, details};

/// A visit's gain's question in a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gained {
    /// The visit's place among [`super::Played::visits`].
    pub visit: usize,
    /// The answer of the visit's whose events gave it (its place among the visit's answers); none:
    /// the visit's own.
    pub answer: Option<usize>,
    /// What it completes.
    pub completed: Completed,
    /// The record's answer: the assembly.
    pub yes: bool,
}

/// The gains read so far: the hero whose command is under way with its details before it, the
/// visit it belongs to, the player's memory and how many of the questions found are answered.
#[derive(Debug, Clone, Default)]
pub(super) struct Gains {
    before: Option<(u16, HeroDetails)>,
    visit: Option<(usize, Option<usize>)>,
    remembered: BTreeSet<u32>,
    answered: usize,
    pub(super) found: Vec<Gained>,
}

impl Gains {
    /// `command` accepted on the view `observation`, of the visit `visit` (its place, its hero and
    /// its answers so far; none: no visit's): an assembly answers yes the question of what it
    /// builds; any other command but an answer leaves the questions before it a no.
    pub(super) fn command(
        &mut self,
        command: &GameCommand,
        visit: Option<(usize, u16, usize)>,
        (observation, core): (&GameObservation, &Ruleset),
    ) {
        let hero = match command {
            GameCommand::Manage {
                manage: Manage::Assemble { hero, at },
            } => {
                let part = details(observation, *hero)
                    .and_then(|d| d.worn.get(usize::from(*at)).copied().flatten());
                let whole = part.and_then(|part| combination_of(core, part.artifact));
                for asked in self.found.iter_mut().skip(self.answered) {
                    asked.yes |= whole.as_ref().is_some_and(|w| w.0 == asked.completed.whole);
                }
                None
            }
            GameCommand::Answer { .. } => visit.map(|(_, hero, _)| hero),
            _ => {
                self.answered = self.found.len();
                match command {
                    GameCommand::Manage {
                        manage: Manage::Artifact { to, .. },
                    } => Some(to.hero),
                    _ => visit.map(|(_, hero, _)| hero),
                }
            }
        };
        self.visit = visit.map(|(k, _, answers)| (k, answers.checked_sub(1)));
        self.before = hero.and_then(|hero| details(observation, hero).map(|d| (hero, d.clone())));
    }

    /// The own heroes' details told after a command's events, `observation` holding them.
    pub(super) fn details(&mut self, observation: &GameObservation, core: &Ruleset) {
        let told = self.before.take().and_then(|(hero, before)| {
            details(observation, hero).map(|after| (hero, before, after))
        });
        let Some((hero, before, after)) = told else {
            return;
        };
        let done = completed(core, (&before, after), &mut self.remembered);
        if let Some((visit, answer)) = self.visit {
            self.found.extend(done.into_iter().map(|completed| Gained {
                visit,
                answer,
                completed,
                yes: false,
            }));
        }
        self.before = Some((hero, after.clone()));
    }
}
