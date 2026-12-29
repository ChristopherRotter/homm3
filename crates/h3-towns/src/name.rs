//! The town's name (E09 increment 9, design note §162; survey `E09-last-rules.md` §1; ADR-0028
//! point 2 as amended by E09 T87, decision 321): a town the map names keeps the map's text; an
//! unnamed one draws its place in its faction's record's list at the game's build, the setup
//! stream's draws after the Grail's (ADR-0017 point 4; only the quests' words after them,
//! ADV-QST-014), and keeps it for the game (TWN-NAM-001). The state holds
//! the place, the part the text ([`crate::TownRecord::names`]), so that a client may name a listed
//! town from its own catalogue. A pure function over the draws given; [`crate::Towns::draw_names`]
//! applies it to the store.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::FactionId;
use h3_kernel::Rng;

use crate::ruleset::TownRuleset;

/// A town's name (TWN-NAM-001): the map's text, its place in a record's list, or none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TownName {
    /// The map's own text, kept as the map gives it (an empty one too), never drawn over.
    Map(String),
    /// The `index`-th name of the list of `record`'s town record ([`crate::TownRecord::names`]):
    /// its own faction's, or another's once its own list is used up.
    Listed {
        /// The faction of the record whose list holds it.
        record: FactionId,
        /// Its index in that list.
        index: u8,
    },
    /// No name: an unnamed town before the build's draw, or after it with a part that has no
    /// list at all (the synthetic packs).
    #[default]
    None,
}

impl TownName {
    /// Its text by `part`: the map's, the listed one, or empty (none, or a place the part's
    /// lists do not hold, never after the build).
    pub fn text<'a>(&'a self, part: &'a TownRuleset) -> &'a str {
        match self {
            Self::Map(text) => text,
            Self::Listed { record, index } => part
                .town(*record)
                .and_then(|r| r.names.get(usize::from(*index)))
                .map_or("", String::as_str),
            Self::None => "",
        }
    }

    /// Its place in a list, for a listed name.
    pub const fn listed(&self) -> Option<(FactionId, u8)> {
        match self {
            Self::Listed { record, index } => Some((*record, *index)),
            _ => None,
        }
    }
}

/// The index among `n` items (`n` at least 1): drawn below `n`, and **no draw for one**, as the
/// original's sampler (`sampler_draw` 0x50C740).
fn pick(n: usize, draws: &mut Rng) -> usize {
    if n <= 1 {
        return 0;
    }
    let n = u32::try_from(n).unwrap_or(u32::MAX);
    usize::try_from(draws.below(n)).unwrap_or(0)
}

/// The lists' names given so far at one game's build (the original's nine samplers, refilled at
/// each new game's `setup_towns` 0x4CAA70): by record in the part's order, each name's flag.
#[derive(Debug)]
pub(crate) struct NameDraw<'a> {
    part: &'a TownRuleset,
    given: Vec<Vec<bool>>,
}

impl<'a> NameDraw<'a> {
    /// No name given yet.
    pub(crate) fn new(part: &'a TownRuleset) -> Self {
        let given = part
            .towns()
            .iter()
            .map(|r| vec![false; r.names.len()])
            .collect();
        Self { part, given }
    }

    /// The names of record `r`'s list not given yet.
    fn left(&self, r: usize) -> usize {
        self.given[r].iter().filter(|&&g| !g).count()
    }

    /// The name of an unnamed town of `faction` (TWN-NAM-001; E09 design §162): k uniform below
    /// the count of its record's names not given yet, the k-th of them in the list's order; once
    /// its record's list is used up (or it has none), a record drawn uniform among those with
    /// names left, then its name the same way; no draw where one is left. Once every list is used
    /// up, every list starts again (`TWN-QUIRK-37`: the original loops for ever). [`TownName::None`]
    /// with a part that has no list at all, drawing nothing.
    // rule: TWN-NAM-001
    pub(crate) fn draw(&mut self, faction: FactionId, draws: &mut Rng) -> TownName {
        let records = self.part.towns();
        if records.iter().all(|r| r.names.is_empty()) {
            return TownName::None;
        }
        // TWN-QUIRK-37 (fix, no flag): every list used up, every list starts again.
        if (0..records.len()).all(|r| self.left(r) == 0) {
            self.given.iter_mut().for_each(|g| g.fill(false));
        }
        let own = records.iter().position(|r| r.faction == faction);
        let r = match own.filter(|&r| self.left(r) > 0) {
            Some(r) => r,
            None => {
                let with: Vec<usize> = (0..records.len()).filter(|&r| self.left(r) > 0).collect();
                with[pick(with.len(), draws)]
            }
        };
        let unused: Vec<usize> = (0..self.given[r].len())
            .filter(|&i| !self.given[r][i])
            .collect();
        let i = unused[pick(unused.len(), draws)];
        self.given[r][i] = true;
        TownName::Listed {
            record: records[r].faction,
            index: u8::try_from(i).unwrap_or(u8::MAX),
        }
    }
}

#[cfg(test)]
mod tests;
