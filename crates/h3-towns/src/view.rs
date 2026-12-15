//! What a viewer's own towns tell it of another's (E09 increment 1's design note §12): so far the
//! Tavern its towns count for the garrison's level (the level and the views: E09 T8c). Since E09
//! T91e the counts a view lists by the part's length ([`Counts`], design §169).

use crate::derive::Roles;
use crate::record::Town;
use crate::ruleset::{MAX_CREATURE_INDEXES, TownRuleset};

/// Counts as a view lists them (E09 T91e, design §169; ADR-0031 point 7): the first
/// [`Self::len`] of the engine's capacity of [`MAX_CREATURE_INDEXES`], `Copy` as the views that
/// carry it. A town's counts by creature index have the part's [`TownRuleset::indexes`] (index
/// `line − 1 + lines × step`, [`TownRuleset::index_of`]; SoD's 14: the seven levels' dwellings,
/// then their upgrades), its counts by level the part's [`TownRuleset::levels`] (SoD's 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// The counts, every one from `len` 0.
    counts: [u16; MAX_CREATURE_INDEXES],
    /// How many are listed, at most [`MAX_CREATURE_INDEXES`].
    len: u8,
}

impl Counts {
    /// No counts.
    pub const EMPTY: Self = Self {
        counts: [0; MAX_CREATURE_INDEXES],
        len: 0,
    };

    /// The `len` counts `count(at)` for `at` from 0 (at most [`MAX_CREATURE_INDEXES`]).
    pub fn from_fn(len: usize, mut count: impl FnMut(usize) -> u16) -> Self {
        let len = len.min(MAX_CREATURE_INDEXES);
        Self {
            counts: core::array::from_fn(|at| if at < len { count(at) } else { 0 }),
            // At most `MAX_CREATURE_INDEXES`, 32.
            len: u8::try_from(len).unwrap_or(u8::MAX),
        }
    }

    /// The first `len` of `all` (at most [`MAX_CREATURE_INDEXES`]), each past `all`'s end 0.
    pub fn of(all: &[u16], len: usize) -> Self {
        Self::from_fn(len, |at| all.get(at).copied().unwrap_or(0))
    }

    /// The listed counts.
    pub fn as_slice(&self) -> &[u16] {
        self.counts.get(..usize::from(self.len)).unwrap_or(&[])
    }

    /// The count at `at`; 0 from [`Self::len`].
    pub fn get(&self, at: usize) -> u16 {
        self.as_slice().get(at).copied().unwrap_or(0)
    }

    /// How many are listed.
    pub const fn len(&self) -> usize {
        self.len as usize
    }

    /// Whether none is listed.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// Whether the town counts for its owner's Tavern level: a **standing** building of role
/// `tavern` (the Tavern, or Castle's Brotherhood of the Sword that supersedes it; E09 survey
/// §12.3: `player_tavern_count` 0x4CCE30). The viewer's level is E09 T8c's (design §12).
// rule: TWN-VEW-002
pub fn has_tavern(town: &Town, part: &TownRuleset) -> bool {
    Roles::of(town, part)
        .standing_roles()
        .any(|(_, r)| r.tavern)
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;
    use crate::fixture::*;

    #[test]
    fn a_standing_tavern_counts() {
        // covers: TWN-VEW-002
        let part = part();
        let tavern = |built: &[usize]| has_tavern(&town(built), &part);
        assert!(tavern(&[TAVERN]));
        // The Brotherhood supersedes the Tavern and counts in its place, alone too.
        assert!(tavern(&[TAVERN, BROTHERHOOD]));
        assert!(tavern(&[BROTHERHOOD]));
        assert!(!tavern(&[VILLAGE_HALL, FORT]));
        assert!(!has_tavern(&town_of(WILD, &[TAVERN]), &part));
        assert!(!has_tavern(&town(&[TAVERN]), &empty_part()));
    }

    #[test]
    fn counts_list_the_first_of_their_length() {
        let all: Vec<u16> = (1..=40).collect();
        let sod = Counts::of(&all, 14);
        assert_eq!(sod.as_slice(), &all[..14]);
        assert_eq!((sod.len(), sod.is_empty()), (14, false));
        assert_eq!((sod.get(13), sod.get(14), sod.get(99)), (14, 0, 0));
        // A shorter source: the rest 0; a longer length: the capacity's.
        let short = Counts::of(&[5, 6], 4);
        assert_eq!(short.as_slice(), [5, 6, 0, 0]);
        let full = Counts::of(&all, 99);
        assert_eq!(full.len(), MAX_CREATURE_INDEXES);
        assert_eq!(full.as_slice(), &all[..MAX_CREATURE_INDEXES]);
        assert_eq!(Counts::of(&all, 0), Counts::EMPTY);
        assert!(Counts::EMPTY.is_empty());
        assert_eq!(Counts::EMPTY.as_slice(), [0_u16; 0]);
        let mut asked = Vec::new();
        let squares = Counts::from_fn(3, |at| {
            asked.push(at);
            u16::try_from(at * at).unwrap()
        });
        assert_eq!((squares.as_slice(), asked), (&[0, 1, 4][..], vec![0, 1, 2]));
    }
}
