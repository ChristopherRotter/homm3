//! What a player sees of a whole game's clock (E16 M5 T16, v58; SRV-Q31, SRV-Q32): its own
//! turn's timer, the chess clocks of its battle against another player's side, its level-up's
//! time, and whether the game waits for another player's level-up (never whose, nor its offers).
//! Each time is what was left when the message was sent; a running one counts down from there on
//! the client's own clock.
//!
//! A map offer shows how its games are timed (E16 M5 T17, v60: [`OfferClock`]), before anyone
//! joins; since v160 (E24 M8) with no limit in a battle where none is set. Since v163 (E24 M8 T10) a
//! turn's timer starts at its player's word that its screen begins the turn (`TurnBegun`); since
//! v170 the others do too, at the word for what they time ([`BegunScreen`]).
//!
//! Provisional (the 2b review list): the shapes; a player told only its own timers (another
//! player's turn timer would show where it fights: its timer stops in a battle between players);
//! milliseconds as 32 bits (49 days).

use serde::{Deserialize, Serialize};

use super::Pos;

/// A player's view of the game's clock: sent as `GameClock` whenever it changes otherwise than by
/// counting down, and after a join's snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameClock {
    /// Its turn's timer, while its turn runs under a limited duration: stopped while a level-up
    /// holds the game, while it fights another player's side, until it begins
    /// ([`Self::begins`]) and, since v170, while an ally asked in its trade has no exchange screen
    /// yet (15 s at most in all of a turn's meetings together); at 0 the server ends its turn (its decisions answered by their
    /// defaults, its battle played by the computer).
    pub turn: Option<Timer>,
    /// Whether its turn's timer waits for its word that its screen begins the turn
    /// (`ClientMessage::TurnBegun`, v163; 15 s at most, then it runs): at the turn's start and,
    /// since v170, again after a battle against another player's side, until the map is back.
    pub begins: bool,
    /// The chess clocks of its battle against another player's side, where the game limits it
    /// ([`OfferClock::battle_ms`]): the side to act's runs; a side at 0 is the computer's for the
    /// rest of the battle.
    pub battle: Option<Duel>,
    /// Its own level-up's time while it holds the game, if the game limits it: at 0 the server
    /// answers it by its default. Stopped until its dialog opened (v170: its word
    /// [`BegunScreen::LevelUp`], 15 s at most).
    pub level_up: Option<Timer>,
    /// Whether the game waits for another player's level-up: no command of this player's is
    /// accepted meanwhile, and its timers are stopped.
    pub waits: bool,
}

/// A timer as it stood when told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timer {
    /// The milliseconds left.
    pub left_ms: u32,
    /// Whether it runs.
    pub running: bool,
}

/// A battle's chess clocks, by side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Duel {
    /// The attacker's.
    pub attacker: Timer,
    /// The defender's.
    pub defender: Timer,
    /// Whether the clock of the side to act waits for its player's word that its screen has begun
    /// the battle ([`BegunScreen::Battle`], v170; 15 s at most, then it runs): both are stopped.
    pub begins: bool,
}

/// What a seat says its screen has begun (`ClientMessage::ScreenBegun`, v170), named so that a late
/// word begins no other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BegunScreen {
    /// Its battle against another player's side takes its input, or asks its first question
    /// (a hidden one's), as `BattleStarted` named it.
    Battle {
        /// The attacking and the defending hero.
        heroes: [Option<u16>; 2],
        /// The battle's tile.
        tile: Pos,
    },
    /// The exchange screen of the trade another player's hero began with its own is open, as
    /// `TradeOpened` named it.
    Meeting {
        /// The visitor and the visited hero.
        heroes: [u16; 2],
    },
    /// The dialog of its level-up is open, as `Decision::LevelUp` told it.
    LevelUp {
        /// The hero.
        hero: u16,
        /// The level it reached.
        level: u8,
    },
}

/// How a map offer's games are timed (E16 M5 T17, v60), as the lobby shows it: the session's
/// clock (`session::game::Clock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfferClock {
    /// A turn's duration in milliseconds (an offer's is one of the original's eleven: 1, 2, 4, 6,
    /// 8, 10, 15, 20, 25 or 30 minutes); `None`: unlimited, no turn timer and no chess clock.
    pub turn_ms: Option<u32>,
    /// A level-up's time while it holds the game; `None`: the game waits for it.
    pub level_up_ms: Option<u32>,
    /// Each side's time at the start of a battle between two players' sides, under a limited
    /// turn duration; `None` (v160, E24 M8): such a battle has no limit.
    pub battle_ms: Option<u32>,
    /// The time a side gains after each of its battle commands there; 0 without a limit.
    pub increment_ms: u32,
}
