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
//! - a stock never looked into (for the merchants' building, a Black Market's visit): its mean
//!   worth over the artifacts it may be drawn from ([`guess`], a public fact: the rules' classes
//!   and the scenario's bans);
//! - a stock looked into: what was left in its window then ([`Seen`]), as a human remembers it (no
//!   stock is ever drawn anew); others may have bought from it since, which its next window shows.
//!   So a window opened buys something or teaches the player that an artifact is gone: none is
//!   opened over and over for what it is known not to hold.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::{MarketPlace, Pos};
use h3_content::{ArtifactClass, ArtifactTypeId};
use h3_contracts::PlayerId;

use super::memory::{Reader, write_count, write_pos};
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
        entries.fold(sum, |sum, _| sum + *each.get_or_insert_with(|| mean(class)))
    });
    i32::try_from(sum).unwrap_or(i32::MAX)
}

/// What the player last saw in the windows of the stocks (CPU-OBJ-017, CPU-TWN-029): the artifacts
/// left unsold. Only the fair variant looks ([`look`]); the faithful one's is always empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Seen {
    /// Each Black Market's by its anchor, in ascending order.
    markets: Vec<(Pos, Vec<ArtifactTypeId>)>,
    /// The Artifact Merchants' (one stock for the whole game); none before the first look.
    merchants: Option<Vec<ArtifactTypeId>>,
}

impl Seen {
    /// What was left in the market at `market` when the player last looked; none for one it never
    /// looked into.
    pub(super) fn at(&self, market: Pos) -> Option<&[ArtifactTypeId]> {
        let at = (self.markets)
            .binary_search_by_key(&market, |&(at, _)| at)
            .ok()?;
        self.markets.get(at).map(|(_, left)| &left[..])
    }

    /// What was left at the Artifact Merchants when the player last looked, at any town; none
    /// before.
    pub(super) fn merchants(&self) -> Option<&[ArtifactTypeId]> {
        self.merchants.as_deref()
    }

    /// The player sees `left` in the window of the market at `market`.
    pub(super) fn see(&mut self, market: Pos, left: Vec<ArtifactTypeId>) {
        match (self.markets).binary_search_by_key(&market, |&(at, _)| at) {
            Ok(at) => self.markets[at].1 = left,
            Err(at) => self.markets.insert(at, (market, left)),
        }
    }

    /// The player sees `left` in the Artifact Merchants' window.
    pub(super) fn see_merchants(&mut self, left: Vec<ArtifactTypeId>) {
        self.merchants = Some(left);
    }

    /// What was seen as `Memory::encode` writes it: the markets' number (u32), then each its tile
    /// (as a plan's) and what was left (its length u32, each artifact's id u16); then the
    /// merchants (u8 0 never seen, else 1 and what was left).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.markets.len());
        for (market, left) in &self.markets {
            write_pos(out, *market);
            write_left(out, left);
        }
        out.push(u8::from(self.merchants.is_some()));
        self.merchants.iter().for_each(|left| write_left(out, left));
    }

    /// What [`Self::encode`] wrote.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let markets = reader.ascending(|reader| Some((reader.pos()?, read_left(reader)?)))?;
        let merchants = match reader.flag()? {
            true => Some(read_left(reader)?),
            false => None,
        };
        Some(Self { markets, merchants })
    }
}

/// Artifacts left, their number (u32) and each one's id (u16).
fn write_left(out: &mut Vec<u8>, left: &[ArtifactTypeId]) {
    write_count(out, left.len());
    left.iter()
        .for_each(|artifact| out.extend_from_slice(&artifact.raw().to_le_bytes()));
}

/// What [`write_left`] wrote.
fn read_left(reader: &mut Reader<'_>) -> Option<Vec<ArtifactTypeId>> {
    let mut left = Vec::new();
    for _ in 0..reader.word()? {
        left.push(ArtifactTypeId::from_raw(u16::from_le_bytes(reader.take()?)));
    }
    Some(left)
}

/// What the player's open window shows it of a stock, a Black Market's or the Artifact Merchants',
/// kept in `seen`, its memory's ([`Seen`]; CPU-OBJ-017, CPU-TWN-029): at every call of the fair
/// variant while the window is open, so what is kept in the end is what its last purchase left.
/// `state` is the player's world: its merchants' stock has entries only in their open window.
// rule: CPU-OBJ-017, CPU-TWN-029
pub(super) fn look(state: &GameState, rules: &GameRuleset, player: PlayerId, seen: &mut Seen) {
    let merchants = state.adventure().merchants_stock();
    if !merchants.is_empty() {
        seen.see_merchants(merchants.iter().flatten().copied().collect());
    }
    let market = state.market(player).and_then(|visit| {
        let MarketPlace::Object { anchor, .. } = visit.place else {
            return None;
        };
        Some((anchor, shop::black_market_entries(state, rules, visit)?))
    });
    if let Some((anchor, entries)) = market {
        let left = entries.into_iter().filter_map(|(_, artifact)| artifact);
        seen.see(anchor, left.collect());
    }
}
