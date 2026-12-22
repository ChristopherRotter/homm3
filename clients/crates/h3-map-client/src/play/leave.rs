//! A view told of the eliminations, and its end (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50
//! steps b2 to b5, *provisional*): what the viewer's seat was told since its last look, each
//! player's defeat once on the machine (a hot seat's humans share [`Kept::standing`]); the other
//! players who left (their colours the computer's), a line of the chat; why the view ends; the
//! game left by the host's dialogs over a server.

use h3_map_view::clock::Linked;
use h3_map_view::ending::Fact;

use super::{Hosting, Viewed, humans};
use crate::host::Host as GameHost;
use crate::hot_seat::Seats;
use crate::leaving::Leaving;

impl<H: GameHost> Viewed<'_, H>
where
    Seats<H>: Hosting,
{
    /// Whether the viewer is out of the game.
    pub(super) fn out(&self) -> bool {
        self.players()
            .get(self.player.index())
            .is_some_and(|p| p.defeated.is_some())
    }

    /// Whether the view goes on only to its end, or to its End Turn: the game over, or the viewer
    /// out of it.
    pub(super) fn ends(&self) -> bool {
        self.hot.result().is_some() || self.out()
    }

    /// Why the viewer's commands are refused at the view's end.
    pub(super) fn ended_refusal(&self) -> Option<String> {
        if self.hot.result().is_some() {
            return Some("the game is over".to_owned());
        }
        self.out().then(|| "the player is out of the game".to_owned())
    }

    /// What the viewer is told since its last look, those an End Turn before left to it first;
    /// `ended` as its End Turn was just played: in a hot seat what came after the turn passed on
    /// is the next view's. Nothing while the view does not show what was told: over a server what
    /// its walks were not given yet, a turn passed on whose End Turn was not asked yet.
    pub(super) fn told_facts(&mut self, ended: bool) -> Vec<Fact> {
        let now = self.told_now();
        let upto = if self.waits {
            self.told
        } else if ended || self.shows() || self.ends() {
            now
        } else {
            return Vec::new();
        };
        let passed = ended && !self.waits && !self.shows() && !self.ends();
        let mut facts = if passed {
            Vec::new()
        } else {
            std::mem::take(&mut self.kept.facts)
        };
        let after = self.kept.standing.looked(self.player);
        if upto <= after {
            return facts;
        }
        let events = self.hot.events_since(self.player, after, upto);
        let seat = self.hot.seat(self.player);
        let view = seat.and_then(|s| s.view.as_ref()).filter(|_| upto == now);
        let standing = &mut self.kept.standing;
        for fact in standing.tell(self.player, upto, &events, view) {
            if passed && fact != (Fact::TownLost { ended: true }) {
                self.kept.facts.push(fact);
            } else {
                facts.push(fact);
            }
        }
        facts
    }

    /// Why the view ends ([`Session::leaving`](crate::window::Session::leaving)): the game over, or
    /// the viewer out of it, once what was told of the others' turns was given to the view.
    pub(super) fn leaves(&self) -> Option<Leaving> {
        if self.waits && self.told != self.told_now() {
            return None;
        }
        if let Some(result) = self.hot.result() {
            return Some(Leaving::Over(result));
        }
        self.out().then(|| {
            if self.hot.online() {
                Leaving::Eliminated
            } else {
                Leaving::Out
            }
        })
    }

    /// The other players handed over since the last look, over a server (resigned, or away beyond
    /// its grace): a line each for the chat, in a battle for its log.
    pub(super) fn leavings(&mut self) {
        if !self.hot.online() {
            return;
        }
        let now = humans(self.hot, self.player);
        if now.is_empty() {
            return;
        }
        let Some(before) = self.kept.human.replace(now.clone()) else {
            return;
        };
        let players = self.hot.seat(self.player).and_then(|s| s.view.as_ref());
        let players = players.map_or(&[][..], |v| v.players.as_slice());
        let left = before.iter().zip(&now).zip(players).enumerate();
        let left = left.filter(|&(k, ((was, is), _))| *was && !is && k != self.player.index());
        self.kept.link.extend(left.map(|(_, (_, p))| Linked::Left(p.colour)));
    }
}
