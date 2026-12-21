//! The view of a server's seat whose connection is lost and dialed again (E24 M8 T8a,
//! `docs/epics/E24-design-m8.md` §8.50 step 2, *provisional*, MCL-Q146): the view lives on (its
//! scrolls, its screens, Quit), each command of its refused meanwhile where it is given, the player
//! told in the chat (in a battle: its log) that the connection is lost and that it is back, the
//! report what happened ([`crate::remote::News`]).

use h3_map_view::clock::Linked;
use h3_protocol::wire::game::{GameCommand, GameReject};

use super::{Hosting, Viewed};
use crate::host::Host as GameHost;
use crate::hot_seat::Seats;
use crate::remote::News;

/// Why the view's command is refused while its connection is lost.
pub(super) const AWAY: &str = "the connection is lost";

/// Why a command of the view's was not played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refused {
    /// The game refused it.
    Game(GameReject),
    /// The connection was lost under it ([`AWAY`]): what became of it is known at the re-join.
    Away,
}

impl Refused {
    /// The reason in the report's words.
    pub(super) fn text(self) -> String {
        match self {
            Self::Game(why) => format!("{why:?}"),
            Self::Away => AWAY.to_owned(),
        }
    }
}

impl<H: GameHost> Viewed<'_, H>
where
    Seats<H>: Hosting,
{
    /// What happened to the connection since the last look, kept for the report and the player.
    /// Whether the seat re-joined.
    pub(super) fn linked(&mut self) -> bool {
        let mut back = false;
        for news in self.hot.news() {
            back |= matches!(news, News::Back(_));
            self.kept.link.push(match news {
                News::Lost(_) => Linked::Lost,
                News::Back(_) => Linked::Back,
            });
            self.kept.notes.extend(news.lines());
        }
        back
    }

    /// The viewer's `command` played ([`Seats::play`]): none when the game took it.
    ///
    /// # Errors
    /// The session's, the connection not merely lost.
    pub(super) fn given(&mut self, command: GameCommand) -> Result<Option<Refused>, String> {
        match self.hot.play(self.player, command) {
            Ok(refused) => Ok(refused.map(Refused::Game)),
            Err(_) if self.hot.down() => Ok(Some(Refused::Away)),
            Err(why) => Err(why),
        }
    }

    /// The machine's Quick Combat setting `on` sent where the seat's view holds the other
    /// ([`Seats::quick_combat`]): one the game does not take, or that does not go now, is noted
    /// in the report and sent again at the next call (the review's R6-7: it harms nothing).
    ///
    /// # Errors
    /// The session's, the connection not merely lost.
    pub(super) fn quick_combat(&mut self, on: bool) -> Result<(), String> {
        let why = if self.hot.down() {
            AWAY.to_owned()
        } else {
            match self.hot.quick_combat(on) {
                Ok((_, None)) => return Ok(()),
                Ok((_, Some(code))) => format!("{code:?}"),
                Err(_) if self.hot.down() => AWAY.to_owned(),
                Err(why) => return Err(why),
            }
        };
        self.kept
            .notes
            .push(format!("Quick Combat not changed: {why}"));
        Ok(())
    }

    /// The view still follows the seat's record: a re-join may begin it anew (the server cut it
    /// while the seat was away) or tell the end of a command the view gave up.
    ///
    /// # Errors
    /// It does not (`MCL-STUB-38`).
    pub(super) fn follows(&mut self) -> Result<(), String> {
        let first = self.hot.first(self.player);
        let before = self.kept.begun.replace(first);
        // stub: MCL-STUB-38 (a re-join whose record the server cut while away: a view rebased)
        let why = if before.is_some_and(|before| before != first) {
            "the seat's record begun anew at the re-join (the server cut it while it was away)"
        } else if self.hot.anew() {
            "the server took a command the view had given up at the connection's loss"
        } else {
            return Ok(());
        };
        Err(format!(
            "{}: {why}: the window's view does not follow it yet (MCL-STUB-38)",
            self.kept.notes.join("; ")
        ))
    }
}
