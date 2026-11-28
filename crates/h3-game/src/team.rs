//! The team's views kept current (GAM-TEM-004; E10 T3b2, increment 1's design note §6): a viewer
//! sees the army of each hero of its allies exact ([`crate::HeroInfo::army`]), so each slot a
//! command changes is told to the allies of the hero's owner that see it
//! ([`GameEvent::HeroStackSeen`]), the owner having its own events.

use alloc::vec::Vec;

use h3_adventure::Viewers;
use h3_contracts::{ArmyStack, HeroId, PlayerId};

use crate::command::{GameEvent, Sink};
use crate::{GameRuleset, GameState};

/// The armies of the heroes on the map before a command, by id, in a game where some player has
/// an ally: taken with [`Self::of`] before the command, told with [`Self::tell`] after it, for a
/// sink that keeps events (as `h3_adventure::OwnHeroes`).
#[derive(Default)]
pub(crate) struct TeamArmies(Vec<(HeroId, Vec<ArmyStack>)>);

impl TeamArmies {
    /// The heroes' armies on the map now, by id; none in a game where no player has an ally
    /// (nothing to tell, no work).
    pub(crate) fn of(state: &GameState) -> Option<Self> {
        let adventure = state.adventure();
        adventure.has_allies().then(|| {
            Self(
                adventure
                    .heroes()
                    .iter()
                    .map(|hero| (hero.id, hero.army.clone()))
                    .collect(),
            )
        })
    }

    /// Tells each ally of a hero's owner that sees the hero on the map in `state`, in hero, slot
    /// and player order, each slot of its army that differs from these, with what it holds now
    /// (a hero not on the map then: each of its stacks). A hero that left the map is told nothing:
    /// its removal was.
    // rule: GAM-TEM-004
    pub(crate) fn tell<S: Sink>(&self, state: &GameState, rules: &GameRuleset, sink: &mut S) {
        let adventure = state.adventure();
        let seen = adventure
            .heroes()
            .iter()
            .map(|hero| (hero, adventure.allies_seeing(rules.core(), hero)))
            .filter(|&(_, seen_by)| seen_by != Viewers::NONE);
        for (hero, seen_by) in seen {
            let was = self
                .0
                .binary_search_by_key(&hero.id, |(id, _)| *id)
                .map_or(&[][..], |at| &self.0[at].1[..]);
            for (slot, stack) in changed(was, &hero.army) {
                for player in (0..adventure.players()).map(PlayerId::new) {
                    if seen_by.contains(player) {
                        sink.emit(GameEvent::HeroStackSeen {
                            player,
                            hero: hero.id,
                            slot,
                            stack,
                        });
                    }
                }
            }
        }
    }
}

/// The slots whose stacks differ between the armies `was` and `is`, in slot order, each with
/// what `is` holds there.
fn changed<'a>(
    was: &'a [ArmyStack],
    is: &'a [ArmyStack],
) -> impl Iterator<Item = (u8, Option<ArmyStack>)> + 'a {
    let at = |army: &[ArmyStack], slot| army.iter().find(|stack| stack.slot == slot).copied();
    let last = was.iter().chain(is).map(|stack| stack.slot).max();
    last.into_iter()
        .flat_map(|last| 0..=last)
        .filter_map(move |slot| {
            let now = at(is, slot);
            (at(was, slot) != now).then_some((slot, now))
        })
}
