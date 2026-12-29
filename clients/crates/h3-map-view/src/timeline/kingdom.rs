//! The Kingdom Overview asked of play's host (E24 L10, `docs/epics/E24-design-last.md` §9.105): the
//! panel's button 3 and its key K (`adventure_command` 0x409E51) ask it with a host that takes it
//! ([`crate::reach::Hosted::kingdoms`]), else its notice; the map under it runs the tick alone until
//! its close, the map's whole update as after the town screen's. Closed by a town's picture
//! (0x409E63: the overview's answer 2) that town's screen is asked at the close
//! ([`crate::reach::Hosted::kingdom_opens`]), over a screen left black: the town itself, by its
//! entrance (the original keeps its number, 0x51F508), whatever the map's list, which a town lost on
//! another player's turn leaves behind the host's view, has at its row's place.

use alloc::sync::Arc;

use super::{Loop, TownOpened, Unplayable};
use crate::notice::Notice;
use crate::panels;
use crate::reach::{Closing, OverviewTown};

/// The Kingdom Overview asked of the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KingdomAsked {
    /// The millisecond it was asked at.
    pub at: u32,
    /// Asked on another player's turn in a server's view.
    pub waiting: bool,
}

impl Loop {
    /// The Kingdom Overview asked of the host, none since [`Loop::close_kingdom`].
    #[must_use]
    pub const fn kingdom_asked(&self) -> Option<KingdomAsked> {
        self.kingdom_asked
    }

    /// The Kingdom Overview asked at `t` closed by the host, `town` the town whose screen it closed
    /// for.
    pub fn close_kingdom(&mut self, t: u32, closing: Option<Closing>, town: Option<OverviewTown>) {
        if let (Some(host), Some(closing), Some(town)) = (&mut self.host, &closing, town) {
            Arc::make_mut(host).kingdom_opens.push((closing.at, town));
        }
        self.hosted_closed(t, closing);
        if self.kingdom_asked.is_some_and(|a| a.at == t) {
            self.kingdom_asked = None;
        }
    }

    /// The Kingdom Overview opened at `t`: with a host that takes it asked of it unless the host
    /// closed the one asked at `t` already; else its notice (refused in a recording).
    pub(super) fn kingdom_screen(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(host) = self.host.as_ref().filter(|h| h.kingdoms) else {
            let why = Unplayable::Command(panels::id::KINGDOM);
            return self.screen(why, Notice::Kingdom);
        };
        if !host.closed.contains(&t) {
            self.kingdom_asked.get_or_insert(KingdomAsked {
                at: t,
                waiting: self.drawn.waiting,
            });
        }
        Ok(())
    }

    /// The town's screen the overview closed at `t` for, asked of the host at the close.
    pub(super) fn opened_from_kingdom(&mut self, t: u32) -> Result<(), Unplayable> {
        let opens = self
            .host
            .as_ref()
            .map_or(&[][..], |h| h.kingdom_opens.as_slice());
        let Some(&(_, town)) = opens.iter().find(|(at, _)| *at == t) else {
            return Ok(());
        };
        let why = Unplayable::Command(panels::id::KINGDOM);
        self.town_by(t, (TownOpened::Listed(town.place), town.door), why)
    }
}
