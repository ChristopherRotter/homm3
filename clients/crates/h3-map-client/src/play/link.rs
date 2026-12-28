//! The view of a server's seat whose connection is lost and dialed again (E24 M8 T8a,
//! `docs/epics/E24-design-m8.md` §8.50 step 2, *provisional*, MCL-Q146): the view lives on (its
//! scrolls, its screens, Quit), each command of its refused meanwhile where it is given, the player
//! told in the chat (in a battle: its log) that the connection is lost and that it is back, the
//! report what happened ([`crate::remote::News`]).
//!
//! **Opened again** (step 4): where the seat's messages do not follow those the view laid out
//! ([`crate::remote::Anew`]), the window leaves the view as it stands
//! ([`crate::window::Session::anew`]) and play opens the next one from there
//! (`super::online_viewed`); until then its commands are refused and nothing more is laid out.

use h3_map_view::clock::Linked;
use h3_protocol::wire::game::{GameCommand, GameReject};

use super::{Hosting, Reader, Viewed};
use crate::host::Host as GameHost;
use crate::hot_seat::Seats;
use crate::remote::{Anew, News};

/// Why the view's command is refused while its connection is lost.
pub(super) const AWAY: &str = "the connection is lost";

/// Why it is refused once the view does not follow the seat's messages.
pub(super) const ANEW: &str = "the view opens again";

/// Why a command of the view's was not played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refused {
    /// The game refused it.
    Game(GameReject),
    /// The connection was lost under it ([`AWAY`]): what became of it is known at the re-join.
    Away,
    /// The view opens again ([`ANEW`]): what the game made of it shows there.
    Anew,
}

impl Refused {
    /// The reason in the report's words.
    pub(super) fn text(self) -> String {
        match self {
            Self::Game(why) => format!("{why:?}"),
            Self::Away => AWAY.to_owned(),
            Self::Anew => ANEW.to_owned(),
        }
    }
}

impl<H: GameHost> Reader<'_, H>
where
    Seats<H>: Hosting,
{
    /// What happened to the connection since the last look, kept for the report and the player.
    fn linked(&mut self) {
        for news in self.hot.news() {
            self.clock.back |= matches!(news, News::Back(_));
            self.clock.link.push(match news {
                News::Lost(_) => Linked::Lost,
                News::Back(_) => Linked::Back,
                News::Unsaid(_) => Linked::Unsaid,
            });
            self.clock.notes.extend(news.lines());
        }
    }

    /// Whether the view still follows the seat's messages ([`Hosting::anew`]); where it does not, why
    /// is kept until the view is left ([`crate::window::Session::anew`]).
    pub(super) fn follows(&mut self) -> bool {
        let anew = self.hot.anew();
        self.linked();
        if let Some(anew) = anew {
            self.clock.anew.get_or_insert(match anew {
                Anew::Cut => "the server cut the seat's record while it was away",
                Anew::Afresh => "the server restarted and told the game afresh",
                Anew::Taken => "the server took a command given up at the connection's loss",
            });
        }
        self.clock.anew.is_none()
    }
}

impl<H: GameHost> Viewed<'_, H>
where
    Seats<H>: Hosting,
{
    /// [`Reader::linked`]'s.
    pub(super) fn linked(&mut self) {
        self.split().1.linked();
    }

    /// [`Reader::follows`]'s.
    pub(super) fn follows(&mut self) -> bool {
        self.split().1.follows()
    }

    /// The viewer's `command` played ([`Seats::play`]): none when the game took it.
    ///
    /// # Errors
    /// The session's, the connection not merely lost.
    pub(super) fn given(&mut self, command: GameCommand) -> Result<Option<Refused>, String> {
        let refused = match self.hot.play(self.player, command) {
            Ok(refused) => refused.map(Refused::Game),
            Err(_) if self.hot.down() => Some(Refused::Away),
            Err(why) => return Err(why),
        };
        Ok(if self.follows() {
            refused
        } else {
            Some(Refused::Anew)
        })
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
}
