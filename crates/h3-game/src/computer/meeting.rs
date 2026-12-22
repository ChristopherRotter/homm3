//! The computer's exchanges at a meeting and at a map garrison (E31 T4b; survey
//! `docs/rules/surveys/E31-computer-player.md` §3.4; CPU-ANS-010): where a human gets the exchange
//! screen (`meeting_exchange_screen` 0x4AADF0, `garrison_exchange_dialog` 0x5D1130), the original
//! calls `ai_meeting` 0x525DC0 or `ai_garrison_visit` 0x524370 ([`Meeting`]), an errand of the
//! frame (`super::errand`) that answers the engine's open meeting or exchange with the human's
//! management commands, then closes it:
//!
//! - a meeting of the player's hero with another of its own or an ally's (after the Scholar's
//!   spells, the game's): the hero
//!   of the larger primary sum takes the other's army (`ai_army_exchange_apply` 0x42C3B0,
//!   `super::armies::exchange` with the other hero's army as the other army and the difference of
//!   the sums as the advantage; equal sums: no army exchange) and its formation follows
//!   (`ai_army_arrange` 0x42D8E0); then the artifacts offered from the visitor to the other and
//!   back (`ai_heroes_artifact_exchange` 0x433FE0 at 0x525E5C and 0x525E65,
//!   `super::equip::exchanged`, CPU-ART-014);
//! - a map garrison of the player's whose troops may be taken out (+0x3C): the hero takes its
//!   army (the advantage its whole sum), then its formation; a team-mate's or a fixed one gets
//!   nothing (where a human gets the dialog).
//!
//! An ally's hero, a human's too, is met as an own one (E12 T41, `AI-STUB-39` lifted: the
//! original's visitor decides for both, `ADV-QUIRK-90`) where the engine lets a computer's meeting
//! take from it (GAM-TEM-003, `GameState::takes_from_allies`: `faithful`, a seat that is no
//! human's); else, and in the fair variant, it is left at once ([`Meeting::left`]: gifts alone
//! pass, which the original's exchange is not). The garrison's
//! test of RoE's campaigns (none below index 7) has no counterpart: the engine plays no campaign.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_contracts::HeroId;

use super::armies::arrange::Formation;
use super::armies::exchange::{Exchange, Side};
use super::equip;
use super::errand::{Ctx, Step};
use super::fight::Fighter;
use super::memory::Reader;
use super::towns::{self, wears_alliance};
use super::turn::{meeting_sum_of, primary_sum_of};

/// What the visitor met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Met {
    /// Another hero (the engine's meeting).
    Hero(HeroId),
    /// A map garrison (the engine's exchange, which names it while it is open).
    Garrison,
}

/// A meeting's or a map garrison's exchange in progress (`ai_meeting` 0x525DC0,
/// `ai_garrison_visit` 0x524370; CPU-ANS-010): the visitor, what it met and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Meeting {
    visitor: HeroId,
    met: Met,
    stage: Stage,
}

/// Where a [`Meeting`] stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Its start: who takes.
    Start,
    /// The army exchange of the taker (CPU-ARM-009).
    Exchange(HeroId, Exchange),
    /// The taker's formation after it (CPU-ARM-007).
    Formation(Formation),
    /// The visitor's artifacts offered to the other hero (CPU-ART-014).
    Given(HeroId),
    /// The other hero's offered back.
    Returned(HeroId),
    /// The close of the meeting or the exchange.
    Close,
    /// Its end.
    Over,
}

impl Meeting {
    /// The exchange of `visitor` with what it `met`.
    pub(super) const fn new(visitor: HeroId, met: Met) -> Self {
        Self {
            visitor,
            met,
            stage: Stage::Start,
        }
    }

    /// The meeting of `visitor` with what it `met` closed with nothing exchanged (E12 T41): an
    /// ally's hero the player may give gifts alone (GAM-TEM-003).
    pub(super) const fn left(visitor: HeroId, met: Met) -> Self {
        Self {
            visitor,
            met,
            stage: Stage::Close,
        }
    }

    /// The next batch (CPU-ANS-010; `Errand::resume` gives it), false at its end: the module's
    /// steps, each a stage that ends in the next one, then the close (`Answer::Close`).
    // rule: CPU-ANS-010
    pub(super) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        self.stage = match core::mem::replace(&mut self.stage, Stage::Over) {
            Stage::Start => self.start(ctx),
            Stage::Exchange(taker, mut exchange) => {
                if exchange.next(ctx, queue) {
                    Stage::Exchange(taker, exchange)
                } else {
                    Stage::Formation(Formation::new(ctx.state, ctx.rules, taker))
                }
            }
            Stage::Formation(mut formation) => {
                if formation.next(ctx, queue) {
                    Stage::Formation(formation)
                } else {
                    match self.met {
                        Met::Hero(other) => Stage::Given(other),
                        Met::Garrison => Stage::Close,
                    }
                }
            }
            Stage::Given(other) => {
                queue.extend(equip::exchanged(ctx, (self.visitor, other)));
                Stage::Returned(other)
            }
            Stage::Returned(other) => {
                queue.extend(equip::exchanged(ctx, (other, self.visitor)));
                Stage::Close
            }
            Stage::Close => {
                queue.push(Step::CloseDialog);
                Stage::Over
            }
            Stage::Over => return false,
        };
        true
    }

    /// Who takes (`ai_meeting` 0x525DC0, `ai_garrison_visit` 0x524370): at an own garrison whose
    /// troops may be taken out the visitor (its primary sum the advantage); at another hero, an
    /// own or an ally's, the one of the larger primary sum (the original compares the other's with the visitor's, 0x525DE5;
    /// without AI-QUIRK-1 the heroes' own skills', survey §5.5 #86, `meeting_sum_of`), equal sums
    /// none (the artifacts next); else nothing (the close).
    fn start(&self, ctx: &Ctx<'_>) -> Stage {
        let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
        let sum = |hero| {
            state
                .hero(hero)
                .map_or(0, |d| primary_sum_of(d, rules.core()))
        };
        let slips = super::slips(rules);
        let met_sum = |hero| {
            state
                .hero(hero)
                .map_or(0, |d| meeting_sum_of(d, rules.core(), slips))
        };
        match self.met {
            Met::Garrison => {
                let at = state
                    .exchange(player)
                    .and_then(|open| usize::try_from(open.garrison).ok());
                let adventure = state.adventure();
                let own = |&at: &usize| {
                    adventure.owner(at) == Some(player)
                        && adventure.garrison_removable(at) == Some(true)
                };
                if at.filter(own).is_some() {
                    let taker = (self.visitor, sum(self.visitor));
                    exchange(ctx, taker, Side::Garrison)
                } else {
                    Stage::Close
                }
            }
            Met::Hero(other) => {
                let (mine, theirs) = (met_sum(self.visitor), met_sum(other));
                match theirs.cmp(&mine) {
                    core::cmp::Ordering::Less => {
                        let advantage = mine.wrapping_sub(theirs);
                        exchange(ctx, (self.visitor, advantage), Side::Hero(other))
                    }
                    core::cmp::Ordering::Greater => {
                        let advantage = theirs.wrapping_sub(mine);
                        exchange(ctx, (other, advantage), Side::Hero(self.visitor))
                    }
                    core::cmp::Ordering::Equal => Stage::Given(other),
                }
            }
        }
    }

    /// The meeting as the encoding writes it: the visitor (u16), what it met (u8: 0 a hero and
    /// its id u16, 1 a garrison), then the stage (u8, the variants' order from
    /// 0) and its fields: an exchange's taker (u16) and `Exchange::encode`, a formation
    /// (`Formation::encode`), the other hero (u16).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.visitor.raw().to_le_bytes());
        match self.met {
            Met::Hero(hero) => {
                out.push(0);
                out.extend_from_slice(&hero.raw().to_le_bytes());
            }
            Met::Garrison => out.push(1),
        }
        match &self.stage {
            Stage::Start => out.push(0),
            Stage::Exchange(taker, exchange) => {
                out.push(1);
                out.extend_from_slice(&taker.raw().to_le_bytes());
                exchange.encode(out);
            }
            Stage::Formation(formation) => {
                out.push(2);
                formation.encode(out);
            }
            Stage::Given(other) => {
                out.push(3);
                out.extend_from_slice(&other.raw().to_le_bytes());
            }
            Stage::Returned(other) => {
                out.push(4);
                out.extend_from_slice(&other.raw().to_le_bytes());
            }
            Stage::Close => out.push(5),
            Stage::Over => out.push(6),
        }
    }

    /// The meeting [`Self::encode`] wrote, if the bytes are one's.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let visitor = reader.hero()?;
        let met = match reader.take()? {
            [0] => Met::Hero(reader.hero()?),
            [1] => Met::Garrison,
            _ => return None,
        };
        let stage = match reader.take()? {
            [0] => Stage::Start,
            [1] => Stage::Exchange(reader.hero()?, Exchange::decode(reader)?),
            [2] => Stage::Formation(Formation::decode(reader)?),
            [3] => Stage::Given(reader.hero()?),
            [4] => Stage::Returned(reader.hero()?),
            [5] => Stage::Close,
            [6] => Stage::Over,
            _ => return None,
        };
        Some(Self {
            visitor,
            met,
            stage,
        })
    }
}

/// The exchange of the taker (its id and its primary advantage) with the army of `side`: the
/// plan's flags as `ai_army_exchange_apply` 0x42C3B0 reads them (the Alliance's flag of the
/// taker's owner, `player_hero_wears_artifact` 129 of its +0x22 at 0x525DEA and 0x525E1F: an
/// ally's when the ally's hero takes; the taker's own morale; the advantage as a word).
fn exchange(ctx: &Ctx<'_>, (taker, advantage): (HeroId, u16), side: Side) -> Stage {
    let state = ctx.state;
    let found = state.adventure().hero(taker).zip(state.hero(taker));
    let (alliance, morale) = found.map_or((false, 0), |(on_map, details)| {
        let morale = towns::morale(state, ctx.rules, Fighter { on_map, details });
        (wears_alliance(state, on_map.owner), morale)
    });
    let flags = (
        alliance,
        morale,
        i16::from_ne_bytes(advantage.to_ne_bytes()),
    );
    Stage::Exchange(taker, Exchange::with((taker, side), flags))
}
