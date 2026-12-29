//! A walk of the viewer's hero streamed step by step (E24's last task, L7, `MCL-STUB-24` lifted;
//! `docs/epics/E24-design-last.md` §9.73): the window's walk is one command, `Walk`, its steps the
//! host's. On this machine each step is taken as the window asks it, when the one before has shown,
//! so nothing of the walk is ahead of the screen; a server takes them on its clock at the pace the
//! command names, and the window looks at each pass for what came.

use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{AdventureCommand, GameCommand, Pos as WirePos};

use super::{Hosting, Viewed};
use crate::host::Host as GameHost;
use crate::hot_seat::Seats;

/// What a walk's host told of it since the window looked last.
#[derive(Debug, Clone, PartialEq)]
pub enum Strode {
    /// Nothing yet, or no whole step.
    Waits,
    /// It goes on: what the viewer was told meanwhile.
    On(Vec<ServerMessage>),
    /// It is over: its last step, its owner's stop, or the turn's end.
    Over,
}

/// A path's walk whose steps take `step_ms` each, streamed; one step's whole at once, as nothing of
/// it could be stopped.
pub(super) fn command(hero: u16, path: Vec<WirePos>, step_ms: u32) -> GameCommand {
    let command = if path.len() > 1 {
        AdventureCommand::Walk {
            hero,
            path,
            step_ms: Some(u16::try_from(step_ms).unwrap_or(u16::MAX)),
        }
    } else {
        AdventureCommand::MoveHero { hero, path }
    };
    GameCommand::Adventure { command }
}

impl<H: GameHost> Viewed<'_, H>
where
    Seats<H>: Hosting,
{
    /// [`crate::window::Session::stride`].
    pub(super) fn strode(&mut self, after: u32, ask: Option<bool>) -> Result<Strode, String> {
        // A server's steps come by themselves: looked for at each pass.
        if self.hot.online() || ask.is_some() {
            self.hot.stride(self.player, ask == Some(true))?;
        }
        let Some(told) = self.hot.told_past(self.player, after) else {
            return Ok(Strode::Waits);
        };
        Ok(if self.hot.walking(self.player) {
            Strode::On(told)
        } else {
            Strode::Over
        })
    }
}
