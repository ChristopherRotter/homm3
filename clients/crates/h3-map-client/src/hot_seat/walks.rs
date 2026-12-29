//! The seats' side of a walk streamed step by step (E24's last task, L7;
//! `docs/epics/E24-design-last.md` §9.73): whether a seat's hero walks, its next step or its stop
//! asked of the host, and what the seat was told of it since. Nothing here waits: a server's step is
//! looked for at each of the window's passes.

use h3_contracts::PlayerId;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::Decision;

use super::{Seats, number};
use crate::host::Host;

impl<H: Host> Seats<H> {
    /// Whether `player`'s walk is in progress, as its seat was told.
    #[must_use]
    pub fn walking(&self, player: PlayerId) -> bool {
        let view = self.seat(player).and_then(|s| s.view.as_ref());
        view.is_some_and(|v| matches!(v.decision, Some(Decision::Walk { .. })))
    }

    /// The next step of `player`'s walk asked of the host ([`Host::step`]), or with `stop` its end
    /// ([`Host::stop_walk`]); the frames folded.
    ///
    /// # Errors
    /// The host's; a frame does not fold.
    pub fn stride(&mut self, player: PlayerId, stop: bool) -> Result<(), String> {
        let mut told = Vec::new();
        let asked = if stop {
            self.host.stop_walk(player, &mut told)
        } else {
            self.host.step(player, &mut told)
        };
        self.deliver(told)?;
        asked?;
        if self.host.whole() {
            self.settle()?;
        }
        Ok(())
    }

    /// What `player`'s seat was told past its message `after`, where every command of it is told
    /// whole (over the wire a step's reveal and turn come behind its events, a frame each).
    #[must_use]
    pub fn told_past(&self, player: PlayerId, after: u32) -> Option<Vec<ServerMessage>> {
        if self.owes_turn(player) || self.opening[player.index()].is_some() {
            return None;
        }
        let told = self.told.get(player.index())?;
        let later = |m: &&ServerMessage| number(m).is_some_and(|n| n > after);
        let from = told.iter().rev().take_while(later).count();
        (from > 0).then(|| told[told.len() - from..].to_vec())
    }
}
