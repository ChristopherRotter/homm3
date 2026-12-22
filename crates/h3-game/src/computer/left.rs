//! What the fair player's own visits left on the map this week (E31 T7c; CPU-TRN-007). Its world
//! shows every weekly object, dwelling and Magic Spring as its week begins, whoever emptied it
//! (`GameState::world`: the game shows a player no such thing, survey §5.2 rows 16, 42, 44), and a
//! Seer's Hut whose quest its log no longer holds as one it never saw (row 15); a human who has
//! been there remembers. Without it the player's heroes came back to what they had emptied, one
//! step off and on again, until their points were spent. Kept in the turn's record
//! ([`super::start::Record::left`]) from the walk's visits ([`Left::visited`]) and the hire
//! dialog's end ([`Left::keep`]) until the week turns; the object values read it ([`Left::at`]).
//! The faithful variant, whose state holds the objects as they stand, keeps none.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::Pos;

use super::memory::{Reader, write_count, write_pos};
use super::objects::Class;

/// The objects the player's heroes visited this week, by entrance in ascending order, each with
/// the creatures left in it by the dwelling's order (none for every other object and for a dwelling
/// whose dialog never opened).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Left(Vec<(Pos, Vec<u32>)>);

impl Left {
    /// The creatures the player's last visit this week left at `pos`, none when it was not there.
    pub(super) fn at(&self, pos: Pos) -> Option<&[u32]> {
        let at = self.0.binary_search_by_key(&pos, |&(at, _)| at).ok()?;
        self.0.get(at).map(|(_, counts)| &counts[..])
    }

    /// A visit left `counts` at `pos`.
    pub(super) fn keep(&mut self, pos: Pos, counts: Vec<u32>) {
        match self.0.binary_search_by_key(&pos, |&(at, _)| at) {
            Ok(at) => self.0[at].1 = counts,
            Err(at) => self.0.insert(at, (pos, counts)),
        }
    }

    /// A visit of an object of `class` at `pos` begins: one its world shows full again
    /// ([`forgotten`]) is taken as emptied, until a dwelling's dialog says what is left
    /// ([`Self::keep`]).
    pub(super) fn visited(&mut self, pos: Pos, class: Class) {
        if forgotten(class) {
            self.keep(pos, Vec::new());
        }
    }

    /// The list as `super::memory::Memory::encode` writes it.
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.0.len());
        for (pos, counts) in &self.0 {
            write_pos(out, *pos);
            write_count(out, counts.len());
            for count in counts {
                out.extend_from_slice(&count.to_le_bytes());
            }
        }
    }

    /// [`Self::encode`]'s list. No room reserved by a length: a forged one ends at the first
    /// missing entry.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let list = reader.ascending(|reader| {
            let pos = reader.pos()?;
            let count = reader.word()?;
            let mut counts = Vec::new();
            for _ in 0..count {
                counts.push(reader.word()?);
            }
            Some((pos, counts))
        })?;
        Some(Self(list))
    }
}

/// Whether a player's world shows an object of `class` as if nobody had visited it, though a visit
/// empties it: the weekly objects, the dwellings, the Magic Springs and a Seer's Hut; or finds that
/// it leads nowhere: the monoliths and the Subterranean Gates (103, of [`Class::Other`];
/// `super::plan::frontier`).
const fn forgotten(class: Class) -> bool {
    matches!(
        class,
        Class::Dwelling
            | Class::MagicSpring
            | Class::MonolithEntrance
            | Class::MonolithTwoWay
            | Class::MysticalGarden
            | Class::Other
            | Class::SeerHut
            | Class::WaterWheel
            | Class::Windmill
    )
}
