//! A view told of the eliminations, and its end (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50
//! steps b2 to b5, *provisional*): what the viewer's seat was told since its last look, each
//! player's defeat once on the machine (a hot seat's humans share [`Kept::standing`]); the other
//! players who left (their colours the computer's), their seats away and back, the host's role come
//! to the viewer, a line of the chat each; why the view ends; the game left by the host's dialogs
//! over a server.

use h3_contracts::PlayerId;
use h3_map_view::clock::Linked;
use h3_map_view::ending::Fact;
use h3_protocol::wire::Refusal;
use h3_protocol::wire::game::GameReject;

use super::{Hosting, Kept, Viewed, humans_of};
use crate::host::Host as GameHost;
use crate::hot_seat::Seats;
use crate::leaving::Leaving;
use crate::remote::Presence;
use crate::saved::{NotSaved, SaveTold};

/// What another player's machine tells the viewer of `player` over the window or the town screen
/// open, at once (E24 M6 T9; design-m8 §8.25: a running dialog reads the network and answers the
/// messages it does not keep): the next gift (1074) or other player's end (1018) of a server's
/// game, whether or not the walks before it were given; one at a time, the rest left to the next
/// call or to the map ([`Viewed::told_facts`]). None in a game on one machine.
pub(super) fn told_over<H: GameHost>(
    hot: &Seats<H>,
    kept: &mut Kept,
    player: PlayerId,
) -> Option<Fact>
where
    Seats<H>: Hosting,
{
    if !hot.online() {
        return None;
    }
    let seat = hot.seat(player)?;
    let (now, after) = (seat.told(), kept.standing.looked(player.raw()));
    // (Told afresh, from number 1: the map's pass takes it up.)
    if now > after {
        let events = hot.events_since(player, after, now);
        let facts = (kept.standing).tell(player.raw(), now, &events, seat.view.as_ref());
        kept.facts.extend(facts);
    }
    let over = |fact: &Fact| match fact {
        Fact::Sent { .. } | Fact::Asked { .. } => true,
        Fact::Defeated { player: out, .. } => *out != player.raw(),
        Fact::TownLost { .. } => false,
    };
    let next = kept.facts.iter().position(over)?;
    Some(kept.facts.remove(next))
}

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
        self.out()
            .then(|| "the player is out of the game".to_owned())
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
        // Looked at ahead of the walks for a window that was open ([`told_over`]): what it left
        // waits for them.
        let ahead = self.kept.standing.looked(self.player.raw());
        if (upto + 1..=now).contains(&ahead) {
            return Vec::new();
        }
        let passed = ended && !self.waits && !self.shows() && !self.ends();
        let mut facts = if passed {
            Vec::new()
        } else {
            std::mem::take(&mut self.kept.facts)
        };
        let after = self.kept.standing.looked(self.player.raw());
        if upto == after {
            return facts;
        }
        let seat = self.hot.seat(self.player);
        let view = seat.and_then(|s| s.view.as_ref()).filter(|_| upto == now);
        let standing = &mut self.kept.standing;
        // Told afresh, from number 1 (a restarted server's): the past told again, its defeats known
        // to the machine already; what the view alone tells, below.
        let events = if upto < after {
            standing.turned(self.player.raw(), view);
            Vec::new()
        } else {
            self.hot.events_since(self.player, after, upto)
        };
        for fact in standing.tell(self.player.raw(), upto, &events, view) {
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

    /// The seat given up as Main Menu's or Quit's question was answered (MCL-Q149 (a), the
    /// original's: the player gone for good, its colour the computer's at once): whether play
    /// ends. Not while another player's level-up holds the game: a line of the chat, play goes on.
    /// A seat out of the game, one whose game is over or whose connection is lost only leaves.
    ///
    /// # Errors
    /// The session's, the connection not merely lost.
    pub(super) fn gives_up(&mut self) -> Result<bool, String> {
        if self.ends() || self.hot.down() || self.hot.gone() {
            return Ok(true);
        }
        match self.hot.resign() {
            Ok(Some(GameReject::WaitingForLevelUp {})) => {
                self.kept.link.push(Linked::Held);
                Ok(false)
            }
            Ok(_) => Ok(true),
            Err(_) if self.hot.down() => Ok(true),
            Err(why) => Err(why),
        }
    }

    /// What the server told of the viewer's saves since the last look (E24 M8, design-m8 §8.63): each
    /// kept in its player's file, a file's former save dropped on the server; the automatic ones of a
    /// player who set Autosave off kept no file (`next_player_turn` 0x4C70B1's test). For the one
    /// asked its box's text, or the key of the words for why there is none.
    pub(super) fn saves_told(&mut self) -> Option<Result<String, &'static str>> {
        let mut said = None;
        for told in self.hot.saves() {
            let (seq, kept) = match told {
                SaveTold::Made(seq, kept) => (seq, kept),
                SaveTold::Refused(why) => {
                    self.kept.notes.push(format!("not saved: {why:?}"));
                    said = Some(Err(why.key()));
                    continue;
                }
            };
            let Some(dialogs) = self.dialogs.as_deref_mut() else {
                continue;
            };
            match dialogs.keep(&kept, seq.is_some()) {
                Ok(written) => {
                    if let Some((save, key)) = &written.dropped {
                        self.hot.drop_save((save, key));
                    }
                    if seq.is_some() {
                        said = written.text.map(Ok);
                    }
                }
                Err(why) => {
                    self.kept.notes.push(format!("the save's file: {why}"));
                    if seq.is_some() {
                        // (Nobody would have its key.)
                        self.hot.drop_save((&kept.save, &kept.key));
                        said = Some(Err(NotSaved::Refused(Refusal::SaveFailed).key()));
                    }
                }
            }
        }
        said
    }

    /// The other players' seats away and held again since the last look, over a server, those handed
    /// over (resigned, or away beyond their grace), and the
    /// host's role come to the viewer (`network_message`'s 1015: the new host's machine alone tells
    /// it): a line each for the chat, in a battle for its log, in this order; the report's too.
    pub(super) fn leavings(&mut self) {
        if !self.hot.online() {
            return;
        }
        let presence = self.hot.presence();
        self.kept.notes.extend(presence.iter().map(|p| p.line()));
        let mut hosts = false;
        for told in presence {
            let line = match told {
                Presence::Away { player, grace_ms } => {
                    (self.colour_of(player)).map(|colour| Linked::Away { colour, grace_ms })
                }
                Presence::Back(player) => self.colour_of(player).map(Linked::Returned),
                Presence::Host(player) => {
                    hosts = player == self.player;
                    None
                }
            };
            self.kept.link.extend(line);
        }
        self.left();
        if hosts {
            self.kept.link.push(Linked::Hosts);
        }
    }

    /// Those handed over ([`Self::leavings`]).
    fn left(&mut self) {
        let mut now = humans_of(self.hot, self.player);
        if now.is_empty() {
            return;
        }
        let players = self.hot.seat(self.player).and_then(|s| s.view.as_ref());
        let players = players.map_or(&[][..], |v| v.players.as_slice());
        // The other side of the viewer's battle, gone in it, is told by the battle (E24 M8 T10: its
        // box, GENRLTXT 417), in the chat once it returned (the original keeps the leaving's 1014
        // for the map).
        let leaver = self.hot.leaver(self.player);
        if let (Some(leaver), Some(before)) = (leaver, &self.kept.human) {
            for ((is, was), p) in now.iter_mut().zip(before).zip(players) {
                *is |= *was && p.colour == leaver;
            }
        }
        let Some(before) = self.kept.human.replace(now.clone()) else {
            return;
        };
        let left = before.iter().zip(&now).zip(players).enumerate();
        let left = left.filter(|&(k, ((was, is), _))| *was && !is && k != self.player.index());
        self.kept
            .link
            .extend(left.map(|(_, (_, p))| Linked::Left(p.colour)));
    }
}
