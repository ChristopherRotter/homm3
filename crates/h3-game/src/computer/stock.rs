//! A stock the state does not hold (E31 T7d; ADR-0030 point 14, survey
//! `docs/rules/surveys/E31-computer-player.md` §5.2 rows 22 and 35): the original's computer reads
//! the Artifact Merchants' and a Black Market's stock at any time, its player sees either only in
//! the open window (`docs/06-security.md`), so its world holds a closed one *empty* (no entry at
//! all, where a game's has one per class of its rules, sold or not). What the port does there is
//! the fair variant's alone; the faithful one's state holds every stock, its choices never come
//! here:
//!
//! - the merchants standing at the visited town: the window opened first and the purchases chosen
//!   from what it shows (`super::visit`, CPU-TWN-029);
//! - the merchants' building and a Black Market never looked into: the stock's mean worth over the
//!   artifacts it may be drawn from ([`guess`], a public fact: the rules' classes and the
//!   scenario's bans);
//! - a Black Market looked into: what was left in its window then ([`Seen`]), as a human remembers
//!   it (no market's stock is ever drawn anew); others may have bought from it since, which its
//!   next window shows.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::{MarketPlace, Pos};
use h3_content::{ArtifactClass, ArtifactTypeId};
use h3_contracts::PlayerId;

use super::memory::{Memory, Reader, write_count, write_pos};
use super::shop;
use crate::{GameRuleset, GameState};

/// The artifacts an entry of `class` may be drawn from as far as a player knows (ADV-OBJ-006): the
/// class's, without the scenario's bans; which of them the map has placed or a draw has given is
/// hidden. In id order.
pub(super) fn pool<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    class: ArtifactClass,
) -> impl Iterator<Item = ArtifactTypeId> + 'a {
    let artifacts = rules.core().artifacts();
    (0..artifacts.len())
        .filter(move |&index| artifacts[index].class == class)
        .filter_map(ArtifactTypeId::from_index)
        .filter(|&artifact| !state.adventure().artifact_banned(artifact))
}

/// The worth of a stock of `classes` nobody has shown the player (CPU-OBJ-017): each entry's mean
/// `worth` over the artifacts it may be ([`pool`]), truncated, 0 for a class with none; summed.
// rule: CPU-OBJ-017
pub(super) fn guess(
    state: &GameState,
    rules: &GameRuleset,
    classes: &[ArtifactClass],
    worth: impl Fn(ArtifactTypeId) -> i32,
) -> i32 {
    let mean = |class| {
        let (sum, count) = pool(state, rules, class)
            .fold((0_i64, 0_i64), |(sum, count), artifact| {
                (sum + i64::from(worth(artifact)), count + 1)
            });
        sum / count.max(1)
    };
    // Each class weighed once: the entries of one class are alike.
    let sum = ArtifactClass::ALL.into_iter().fold(0_i64, |sum, class| {
        let entries = classes.iter().filter(|&&c| c == class);
        let mut each = None;
        entries.fold(sum, |sum, _| {
            sum + *each.get_or_insert_with(|| mean(class))
        })
    });
    i32::try_from(sum).unwrap_or(i32::MAX)
}

/// What the player last saw in each Black Market's window (CPU-OBJ-017), by the market's anchor in
/// ascending order: the artifacts left unsold. Only the fair variant looks ([`look`]); the
/// faithful one's is always empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Seen(Vec<(Pos, Vec<ArtifactTypeId>)>);

impl Seen {
    /// What was left in the market at `market` when the player last looked; none for one it never
    /// looked into.
    pub(super) fn at(&self, market: Pos) -> Option<&[ArtifactTypeId]> {
        let at = self.0.binary_search_by_key(&market, |&(at, _)| at).ok()?;
        self.0.get(at).map(|(_, left)| &left[..])
    }

    /// The player sees `left` in the window of the market at `market`.
    pub(super) fn see(&mut self, market: Pos, left: Vec<ArtifactTypeId>) {
        match self.0.binary_search_by_key(&market, |&(at, _)| at) {
            Ok(at) => self.0[at].1 = left,
            Err(at) => self.0.insert(at, (market, left)),
        }
    }

    /// The markets seen as `Memory::encode` writes them: their number (u32), then each its tile
    /// (as a plan's) and what was left (its length u32, each artifact's id u16).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.0.len());
        for (market, left) in &self.0 {
            write_pos(out, *market);
            write_count(out, left.len());
            left.iter()
                .for_each(|artifact| out.extend_from_slice(&artifact.raw().to_le_bytes()));
        }
    }

    /// The markets [`Self::encode`] wrote.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let seen = reader.ascending(|reader| {
            let market = reader.pos()?;
            let mut left = Vec::new();
            for _ in 0..reader.word()? {
                left.push(ArtifactTypeId::from_raw(u16::from_le_bytes(reader.take()?)));
            }
            Some((market, left))
        })?;
        Some(Self(seen))
    }
}

/// What the player's open Black Market's window shows it, kept in its memory's turn of the day
/// ([`Seen`]; CPU-OBJ-017): at every call of the fair variant while the window is open, so what
/// is kept in the end is what its last purchase left.
// rule: CPU-OBJ-017
pub(super) fn look(state: &GameState, rules: &GameRuleset, player: PlayerId, memory: &mut Memory) {
    let seen = state.market(player).and_then(|visit| {
        let MarketPlace::Object { anchor, .. } = visit.place else {
            return None;
        };
        let entries = shop::black_market_entries(state, rules, visit)?;
        let left = entries.into_iter().filter_map(|(_, artifact)| artifact);
        Some((anchor, left.collect()))
    });
    let turn = memory.today(state.day());
    turn.zip(seen).into_iter().for_each(|(turn, (at, left))| {
        turn.record.seen.see(at, left);
    });
}
