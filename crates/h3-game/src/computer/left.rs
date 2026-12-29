//! What the fair player's own visits left on the map this week (E31 T7c; CPU-TRN-007). Its world
//! shows every weekly object, dwelling and Magic Spring as its week begins, whoever emptied it
//! (`GameState::world`: the game shows a player no such thing, survey §5.2 rows 16, 42, 44); a human
//! who has been there remembers. (A Seer's Hut it visited stays visited in its world, its quest gone
//! or not, since E24 L9b: the view keeps the seer's name, ADV-VIS-006, row 15. Before, one whose
//! quest its log no longer held was one it never saw again once the week turned.)
//! Without it the player's heroes came back to what they had emptied, one
//! step off and on again, until their points were spent. Kept in the turn's record
//! ([`super::start::Record::left`]) from the walk's visits ([`Left::visited`]) and the hire
//! dialog's end ([`Left::keep`]) until the week turns; the object values read it ([`Left::at`]).
//! Beside them the tiles the game refused its heroes a dig on ([`Left::refuse`]; E31 T7f3, AI-Q98):
//! its world shows no event (ADV-FOG-007), so it takes such a tile for one that can be dug until a
//! hero of its stands there and its listing gives no dig (TWN-DIG-001); its Grail target passes
//! them ([`super::grail`]).
//! The faithful variant, whose state holds the objects and the events as they stand, keeps none.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::Pos;

use super::memory::{Reader, write_count, write_pos};
use super::objects::Class;

/// What the player's heroes were shown this week that its world does not hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Left {
    /// The objects they visited, by entrance in ascending order, each with the creatures left in it
    /// by the dwelling's order (none for every other object and for a dwelling whose dialog never
    /// opened).
    visits: Vec<(Pos, Vec<u32>)>,
    /// The tiles they were refused a dig on, in ascending order.
    refused: Vec<Pos>,
}

impl Left {
    /// The creatures the player's last visit this week left at `pos`, none when it was not there.
    pub(super) fn at(&self, pos: Pos) -> Option<&[u32]> {
        let at = self.visits.binary_search_by_key(&pos, |&(at, _)| at).ok()?;
        self.visits.get(at).map(|(_, counts)| &counts[..])
    }

    /// A visit left `counts` at `pos`.
    pub(super) fn keep(&mut self, pos: Pos, counts: Vec<u32>) {
        match self.visits.binary_search_by_key(&pos, |&(at, _)| at) {
            Ok(at) => self.visits[at].1 = counts,
            Err(at) => self.visits.insert(at, (pos, counts)),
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

    /// The game refused a hero of the player's a dig where it stands, at `pos`.
    pub(super) fn refuse(&mut self, pos: Pos) {
        if let Err(at) = self.refused.binary_search(&pos) {
            self.refused.insert(at, pos);
        }
    }

    /// Whether the game refused a hero of the player's a dig at `pos` this week.
    pub(super) fn refuses(&self, pos: Pos) -> bool {
        self.refused.binary_search(&pos).is_ok()
    }

    /// The lists as `super::memory::Memory::encode` writes them.
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.visits.len());
        for (pos, counts) in &self.visits {
            write_pos(out, *pos);
            write_count(out, counts.len());
            for count in counts {
                out.extend_from_slice(&count.to_le_bytes());
            }
        }
        write_count(out, self.refused.len());
        for &pos in &self.refused {
            write_pos(out, pos);
        }
    }

    /// [`Self::encode`]'s lists. No room reserved by a length: a forged one ends at the first
    /// missing entry.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let visits = reader.ascending(|reader| {
            let pos = reader.pos()?;
            let count = reader.word()?;
            let mut counts = Vec::new();
            for _ in 0..count {
                counts.push(reader.word()?);
            }
            Some((pos, counts))
        })?;
        let refused = reader.ascending(|reader| reader.pos().map(|pos| (pos, ())))?;
        let refused = refused.into_iter().map(|(pos, ())| pos).collect();
        Some(Self { visits, refused })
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
