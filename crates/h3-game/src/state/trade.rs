//! A network game's meeting of two humans' heroes, the trade (GAM-TEM-005; E24 M6 T9, design note
//! `docs/epics/E24-design-m6.md` §6.61): the original opens its exchange screen on both players'
//! machines (`meeting_exchange_screen` 0x4AADF0, message 1064) and one of the two acts at a time,
//! the visitor's owner first; its button passes the action to the other (`swap_button_click`
//! 0x5B1245, message 1070). The meeting stays the visitor's owner's decision (GAM-DEC-003), which
//! alone closes it. Each acts on its own hero and gives onto the other's (GAM-TEM-003): the visitor's
//! owner as in every meeting with an ally's hero, the visited hero's owner, whose turn it is not, the met
//! hero's stacks and artifacts by the same rule (the original takes its artifacts alone, a slip of
//! 0x5AF46C, which asks for the player in turn: MCL-Q256 (b)). What either
//! changes of its own hero is told to the other too, whose screen shows it (`swap_network_sync`
//! 0x5AFBF0). The game knows a network game by the host's word ([`GameState::networked`]).

use h3_contracts::{HeroId, PlayerId};
use h3_heroes::HeldStep;

use super::{Decision, GameState, NETWORKED, Together};
use crate::command::{Actor, GameCommandError, GameEvent, Sink};
use crate::manage::{Manage, ManageError};
use crate::{ArmyRef, ArmySlot, GameRuleset};

/// A trade as both its players see it (GAM-TEM-005): the meeting's two heroes and their owners, the
/// visitor's first, and which of the two acts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade {
    /// The visitor, then the visited hero.
    pub heroes: [HeroId; 2],
    /// Their owners.
    pub players: [PlayerId; 2],
    /// Whether the visited hero's owner acts, else the visitor's.
    pub visited: bool,
}

impl Trade {
    /// The place of `player`'s hero among the two, 0 the visitor's: `player` is one of the owners.
    fn side(&self, player: PlayerId) -> usize {
        usize::from(self.players[1] == player)
    }

    /// `player`'s hero, one of the owners.
    pub fn own(&self, player: PlayerId) -> HeroId {
        self.heroes[self.side(player)]
    }

    /// The hero that is not `player`'s, one of the owners.
    pub fn other(&self, player: PlayerId) -> HeroId {
        self.heroes[1 - self.side(player)]
    }

    /// The player that acts.
    pub fn acts(&self) -> PlayerId {
        self.players[usize::from(self.visited)]
    }

    /// Whether the trade takes `command` of `player`, one of the owners, when it acts: the
    /// visitor's owner's all that its meeting takes (its other heroes' own too); the visited hero's
    /// owner's its met hero's stacks and artifacts alone, moved (or split) between the two heroes'
    /// places, its combinations assembled and disassembled (MCL-Q256 (b)); no stack dismissed or
    /// upgraded, whose dialog's buttons the original disables outside the own turn.
    pub(crate) fn takes(&self, player: PlayerId, command: &Manage) -> bool {
        let [_, visited] = self.heroes;
        self.side(player) == 0
            || match *command {
                Manage::Army(army) => {
                    let (from, to) = army.slots();
                    let held = |at: ArmySlot| {
                        self.heroes
                            .iter()
                            .any(|&hero| at.army == ArmyRef::Hero(hero))
                    };
                    held(from) && to.is_some_and(held)
                }
                Manage::Artifact { from, to } => {
                    [from.0, to.0].iter().all(|hero| self.heroes.contains(hero))
                }
                // (The visitor's named: refused as an ally's, `check_gift`.)
                Manage::Held { from, ref steps } => {
                    let mut named = steps.iter().map(HeldStep::hero).chain([from.0]);
                    named.all(|hero| self.heroes.contains(&hero))
                }
                Manage::Assemble { hero, .. } | Manage::Disassemble { hero, .. } => hero == visited,
                Manage::Pass => true,
                _ => false,
            }
    }
}

impl GameState {
    /// The game played over a network, each human on a machine of its own (GAM-TEM-005; E24 M6
    /// T9): a meeting of two humans' heroes is a trade then. The host's word, given to a game just
    /// built, before its first command (a server's game of connections); no other host's. Kept, and
    /// hashed, only where it can matter, in a game with allies.
    #[must_use]
    pub fn networked(mut self) -> Self {
        self.switches |= NETWORKED * u8::from(self.adventure.has_allies());
        self
    }

    /// Whether the game was made [`Self::networked`] and has allies.
    pub const fn is_networked(&self) -> bool {
        self.switches & NETWORKED != 0
    }

    /// Whether a meeting of `player`'s hero with an ally's, `owner`'s, opens as a trade: both human
    /// in a network game (GAM-TEM-005; 0x4AAE53 to 0x4AAE93).
    // rule: GAM-TEM-005
    pub(super) fn opens_trade(&self, player: PlayerId, owner: PlayerId) -> bool {
        self.is_networked() && [player, owner].iter().all(|&p| self.human(p) == Some(true))
    }

    /// The trade `player` takes part in, if one is open: its own open meeting's or its hero's as
    /// the visited (GAM-TEM-005).
    pub fn trade(&self, player: PlayerId) -> Option<Trade> {
        self.trade_at(player).map(|(_, trade)| trade)
    }

    /// [`Self::trade`] with its decision's place among the open ones.
    pub(super) fn trade_at(&self, player: PlayerId) -> Option<(usize, Trade)> {
        let open = self.decisions.as_deref().unwrap_or_default();
        open.iter().enumerate().find_map(|(at, decision)| {
            let &Decision::Meeting {
                owner,
                heroes,
                trade: Some(visited),
            } = decision
            else {
                return None;
            };
            let met = self.adventure.hero(heroes[1]);
            met.map(|on| [owner, on.owner])
                .filter(|players| players.contains(&player))
                .map(|players| {
                    let trade = Trade {
                        heroes,
                        players,
                        visited,
                    };
                    (at, trade)
                })
        })
    }

    /// [`Self::managed`] of `player`, one of `trade`'s two (GAM-TEM-005): the visitor's owner in
    /// its turn as ever, the visited hero's owner by the meeting, while the game waits for no other
    /// player's level-up.
    #[cold]
    #[inline(never)]
    pub(super) fn trading(
        &self,
        player: PlayerId,
        trade: Trade,
    ) -> Result<(Together, Option<Trade>), GameCommandError> {
        let ready = if trade.side(player) == 0 {
            self.check_managing(player)
        } else {
            let held = self.check_held(Actor::Player(player));
            held.map(|()| Together::Meeting(trade.heroes))
        };
        ready.and_then(|together| {
            if trade.acts() == player {
                Ok((together, Some(trade)))
            } else {
                Err(ManageError::NotActing.into())
            }
        })
    }

    /// `Manage` by `player`, which acts in `trade` (GAM-TEM-005): `Pass` gives the other the action;
    /// else what it may do ([`Trade::takes`], anything else [`GameCommandError::NotYourTurn`]) as in
    /// any meeting with an ally's hero (GAM-TEM-003). What changed of `player`'s own hero is told to
    /// the other as well.
    // rule: GAM-TEM-005
    #[cold]
    #[inline(never)]
    pub(super) fn manage_in_trade<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, together, trade): (PlayerId, Together, Trade),
        command: Manage,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        if !trade.takes(player, &command) {
            return Err(GameCommandError::NotYourTurn(player));
        }
        if command == Manage::Pass {
            let open = self.trade_at(player);
            open.into_iter()
                .for_each(|open| self.pass_trade(open, sink));
            return Ok(());
        }
        let side = trade.side(player);
        let mut shared = Shared {
            sink,
            hero: trade.heroes[side],
            from: player,
            to: trade.players[1 - side],
        };
        self.manage_together(rules, (player, together), command, &mut shared)
    }

    /// The action of `trade`, its decision's place `at`, passed to the other player (GAM-TEM-005),
    /// told to both (`TradePassed`).
    fn pass_trade<S: Sink>(&mut self, (at, trade): (usize, Trade), sink: &mut S) {
        let visited = !trade.visited;
        self.replace(
            at,
            Decision::Meeting {
                owner: trade.players[0],
                heroes: trade.heroes,
                trade: Some(visited),
            },
        );
        for player in trade.players {
            sink.emit(GameEvent::TradePassed { player, visited });
        }
    }

    /// The trade of `player`, whose seat is no human's any more, ended (GAM-TEM-005: the original's
    /// exchange screen closes on the machine that is left, message 1014): the meeting closes when
    /// the visited hero's owner left, as by its owner's `Close`; when the visitor's did it stays a
    /// decision for whoever plays the seat, a meeting with an ally's hero as any.
    // rule: GAM-TEM-005
    pub(super) fn end_trade<S: Sink>(&mut self, player: PlayerId, sink: &mut S) {
        let Some((at, trade)) = self.trade_at(player) else {
            return;
        };
        let owner = trade.players[0];
        if owner == player {
            let heroes = trade.heroes;
            let trade = None;
            self.replace(
                at,
                Decision::Meeting {
                    owner,
                    heroes,
                    trade,
                },
            );
        } else {
            self.close(at);
            sink.emit(GameEvent::DecisionClosed { player: owner });
        }
        tell_closed(trade, sink);
    }
}

/// Both players of `trade` told it closed (`TradeClosed`).
pub(super) fn tell_closed<S: Sink>(trade: Trade, sink: &mut S) {
    for player in trade.players {
        sink.emit(GameEvent::TradeClosed { player });
    }
}

/// A command's sink in a trade: the changes of the acting player's own met hero told to the other
/// player too, each right after its own (its stacks' slots, its details), every other event as it
/// is (what changes of the other's hero is told to both already, GAM-TEM-003).
struct Shared<'a, S> {
    sink: &'a mut S,
    /// The acting player's hero of the two.
    hero: HeroId,
    /// The acting player.
    from: PlayerId,
    /// The other.
    to: PlayerId,
}

impl<S: Sink> Sink for Shared<'_, S> {
    const RECORDS: bool = S::RECORDS;

    fn emit(&mut self, event: GameEvent) {
        self.sink.emit(event);
        let player = self.to;
        match event {
            GameEvent::StackChanged {
                player: own,
                at,
                stack,
            } if own == self.from && at.army == ArmyRef::Hero(self.hero) => {
                self.sink
                    .emit(GameEvent::StackChanged { player, at, stack });
            }
            GameEvent::HeroChanged {
                player: own,
                hero,
                change,
            } if own == self.from && hero == self.hero => {
                self.sink.emit(GameEvent::HeroChanged {
                    player,
                    hero,
                    change,
                });
            }
            _ => {}
        }
    }
}
