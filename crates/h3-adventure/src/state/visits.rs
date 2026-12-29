//! The visits' block (ADR-0016 point 1, E08 decision 133; increment 7's design note §10 in
//! `E08-log.md`): what visits leave on the map's objects beyond their removal
//! (`Occupancy`'s), with no bound of the original's on how many objects carry it (A-17's 32 marks
//! per class not reproduced): each hero's once-per-hero marks, each player's knowledge of what a
//! visit left (ADV-VIS-006, §13) and the objects emptied (a find searched, a Pyramid looted); since
//! E08 T133a1 the Black Markets' sold entries (increment 14's design note §8). The state holds one
//! only once a visit writes it, then one block the forks share (a write copies it, its bit grids
//! sharing their leaves). E08 T61b; the visits that write it come with T62.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId};
use h3_kernel::{CanonicalHash, StateHasher};

use crate::persistent::BitGrid;
use crate::setup::Pos;

/// Objects per row of an [`ObjectBits`]: a leaf's side, so a row of objects is one word, as
/// `Occupancy`'s removed objects.
const ROW: usize = BitGrid::<16>::SIDE as usize;

/// A bit per object of the static map, by index: object `i` is column `i % 32` of row `i / 32`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ObjectBits(BitGrid);

impl ObjectBits {
    /// No bit set, for `objects` objects (at most `32 × u16::MAX`, as the static map holds).
    fn new(objects: usize) -> Self {
        let rows = u16::try_from(objects.div_ceil(ROW)).unwrap_or(u16::MAX);
        Self(BitGrid::new(BitGrid::<16>::SIDE, rows, 1))
    }

    /// The grid tile standing for object `index`.
    fn slot(index: usize) -> Pos {
        let column = u16::try_from(index % ROW).unwrap_or(u16::MAX);
        Pos::new(column, u16::try_from(index / ROW).unwrap_or(u16::MAX), 0)
    }

    /// Whether object `index`'s bit is set (an index past the objects: no).
    fn get(&self, index: usize) -> bool {
        self.0.get(Self::slot(index))
    }

    /// Sets object `index`'s bit (an index past the objects: nothing).
    fn set(&mut self, index: usize) {
        self.0.set(Self::slot(index), true);
    }

    /// The objects whose bit is set here and not in `before` (all set without one), in index
    /// order.
    fn added_since(&self, before: Option<&Self>) -> impl Iterator<Item = usize> + use<> {
        let added = self.0.added_since(before.map(|before| &before.0));
        (added.into_iter()).map(|at| usize::from(at.y) * ROW + usize::from(at.x))
    }
}

/// What visits left on the map's objects (increment 7's design note §10): a hero's marks, a
/// player's knowledge and the objects emptied, each a bit per object index. A value only the state
/// stores: building or changing one changes no game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visits {
    /// How many objects the static map holds.
    objects: usize,
    /// Each hero's once-per-hero marks (the once-per-hero objects' visited flags), by hero id;
    /// none for a hero that marked nothing.
    marks: BTreeMap<HeroId, ObjectBits>,
    /// Each player's knowledge of what a visit left on an object, by player id (ADV-VIS-006: the
    /// visitor's owner's, the team's marks as its own until E10).
    known: Vec<ObjectBits>,
    /// The objects a visit emptied: a find searched, a Pyramid looted.
    emptied: ObjectBits,
    /// The emptied objects each player saw so, by player id: a find or a Pyramid as its team's own
    /// last visit left it (ADV-VIS-006; R-l5-3), so one that another team emptied since is none of
    /// them; a looted bank as soon as it is known (its hint reads it as it stands).
    seen_emptied: Vec<ObjectBits>,
    /// The Black Markets' sold entries (E08 T133a1; increment 14's design note §8): by object
    /// index a bit per entry of its stock ([`crate::MAX_STOCK`] at most); none for a market
    /// nothing was bought at. *Agent's call:* here, not a block of its own (a few markets per
    /// map, written rarely).
    sold: BTreeMap<u32, u8>,
}

impl Visits {
    /// Nothing marked, known or emptied, for a static map of `objects` objects and a game of
    /// `players` players.
    pub fn new(objects: usize, players: u8) -> Self {
        Self {
            objects,
            marks: BTreeMap::new(),
            known: (0..players).map(|_| ObjectBits::new(objects)).collect(),
            emptied: ObjectBits::new(objects),
            seen_emptied: (0..players).map(|_| ObjectBits::new(objects)).collect(),
            sold: BTreeMap::new(),
        }
    }

    /// Whether `hero` has marked the object at `index` (a once-per-hero object it visited).
    pub fn is_marked(&self, hero: HeroId, index: usize) -> bool {
        self.marks.get(&hero).is_some_and(|marks| marks.get(index))
    }

    /// `hero` marks the object at `index` (an index past the objects: nothing).
    pub fn mark(&mut self, hero: HeroId, index: usize) {
        if index < self.objects {
            self.marks
                .entry(hero)
                .or_insert_with(|| ObjectBits::new(self.objects))
                .set(index);
        }
    }

    /// Whether `player` knows what a visit left on the object at an index or one of `heroes` has
    /// marked it ([`Self::knows`], [`Self::is_marked`]), the player's and the heroes' bits looked
    /// up once (E31 T6g: a player's world asks it of every object it does not see).
    pub(crate) fn remembered<'a>(
        &'a self,
        player: PlayerId,
        heroes: &[HeroId],
    ) -> impl Fn(usize) -> bool + 'a {
        let known = self.known.get(usize::from(player.raw()));
        let marks: Vec<&ObjectBits> = (heroes.iter())
            .filter_map(|hero| self.marks.get(hero))
            .collect();
        move |index| {
            known.is_some_and(|known| known.get(index))
                || marks.iter().any(|marks| marks.get(index))
        }
    }

    /// Whether `player` knows what a visit left on the object at `index` (a player not in the
    /// game knows nothing).
    pub fn knows(&self, player: PlayerId, index: usize) -> bool {
        self.known
            .get(usize::from(player.raw()))
            .is_some_and(|known| known.get(index))
    }

    /// `player` learns what a visit left on the object at `index` (a player not in the game:
    /// nothing).
    pub fn learn(&mut self, player: PlayerId, index: usize) {
        if let Some(known) = self.known.get_mut(usize::from(player.raw())) {
            known.set(index);
        }
    }

    /// Whether a visit emptied the object at `index`.
    pub fn is_emptied(&self, index: usize) -> bool {
        self.emptied.get(index)
    }

    /// A visit empties the object at `index`.
    pub fn empty(&mut self, index: usize) {
        self.emptied.set(index);
    }

    /// Whether `player` knows the object at `index` emptied, as its team's own last visit left it
    /// (a player not in the game: no).
    pub fn saw_emptied(&self, player: PlayerId, index: usize) -> bool {
        (self.seen_emptied.get(usize::from(player.raw()))).is_some_and(|seen| seen.get(index))
    }

    /// `player` sees the object at `index` emptied (a player not in the game: nothing).
    pub fn see_emptied(&mut self, player: PlayerId, index: usize) {
        if let Some(seen) = self.seen_emptied.get_mut(usize::from(player.raw())) {
            seen.set(index);
        }
    }

    /// The objects `player` knows now and did not in `was`, the block as it was before (none: no
    /// visit had written one), in index order (E24 L5, `taught.rs`).
    pub(super) fn learned_since(&self, was: Option<&Self>, player: PlayerId) -> Vec<usize> {
        let player = usize::from(player.raw());
        let before = was.and_then(|was| was.known.get(player));
        let now = self.known.get(player).into_iter();
        now.flat_map(|now| now.added_since(before)).collect()
    }

    /// The emptied objects a player knows and did not see emptied, another team having done so
    /// since its team's last visit, in index order, then the players': where what each player saw
    /// emptied is not what it knows of the emptied ones.
    fn unseen(&self) -> Vec<(usize, usize)> {
        let players = || self.known.iter().zip(&self.seen_emptied).enumerate();
        (self.emptied.added_since(None))
            .flat_map(|index| {
                players()
                    .filter(move |(_, (known, seen))| known.get(index) && !seen.get(index))
                    .map(move |(player, _)| (index, player))
            })
            .collect()
    }

    /// The objects `player` saw emptied since `was` ([`Self::learned_since`]).
    pub(super) fn emptied_since(&self, was: Option<&Self>, player: PlayerId) -> Vec<usize> {
        let player = usize::from(player.raw());
        let before = was.and_then(|was| was.seen_emptied.get(player));
        let now = self.seen_emptied.get(player).into_iter();
        now.flat_map(|now| now.added_since(before)).collect()
    }

    /// The objects `hero` marked since `was` ([`Self::learned_since`]).
    pub(super) fn marked_since(&self, was: Option<&Self>, hero: HeroId) -> Vec<usize> {
        let before = was.and_then(|was| was.marks.get(&hero));
        let now = self.marks.get(&hero).into_iter();
        now.flat_map(|now| now.added_since(before)).collect()
    }

    /// Whether the entry `entry` of the Black Market at `index` was bought (an entry past
    /// [`crate::MAX_STOCK`]: no).
    pub fn is_sold(&self, index: usize, entry: u8) -> bool {
        u32::try_from(index)
            .ok()
            .and_then(|index| self.sold.get(&index))
            .and_then(|bits| bits.checked_shr(u32::from(entry)))
            .is_some_and(|bits| bits & 1 == 1)
    }

    /// The entry `entry` of the Black Market at `index` is bought (an index past the objects or an
    /// entry past [`crate::MAX_STOCK`]: nothing).
    pub fn sell(&mut self, index: usize, entry: u8) {
        let bit = 1u8.checked_shl(u32::from(entry));
        if let (true, Ok(index), Some(bit)) = (index < self.objects, u32::try_from(index), bit) {
            *self.sold.entry(index).or_default() |= bit;
        }
    }
}

impl Visits {
    /// The block in a player's world (E31 T6e1, `world.rs`): for a world of `objects` objects,
    /// each of which `old_of` gives the old index of (none for a town's placeholder), the marks of
    /// the heroes `kept` holds, `viewer`'s knowledge alone, moved with their objects; since E31
    /// T6e2 (rows 35, 36) the emptied objects `viewer` saw emptied (`ADV-VIS-006`: what its
    /// team's visits showed) and the sold entries of the Black Market whose window is open to it
    /// (`window`, by old index) alone; none when nothing is left.
    pub(super) fn world(
        &self,
        (objects, old_of): (usize, &[Option<usize>]),
        (viewer, window): (PlayerId, Option<usize>),
        kept: impl Fn(HeroId) -> bool,
    ) -> Option<Self> {
        let moved_by = |set: &dyn Fn(usize) -> bool| {
            let mut moved = ObjectBits::new(objects);
            for (new, old) in old_of.iter().enumerate() {
                if old.is_some_and(set) {
                    moved.set(new);
                }
            }
            moved
        };
        let moved = |bits: &ObjectBits| moved_by(&|old| bits.get(old));
        let none = ObjectBits::new(objects);
        // The viewer's own bits of each player's, no other's.
        let own = |bits: &[ObjectBits]| -> Vec<ObjectBits> {
            (bits.iter().enumerate())
                .map(|(player, bits)| {
                    if player == viewer.index() {
                        moved(bits)
                    } else {
                        none.clone()
                    }
                })
                .collect()
        };
        let world = Self {
            objects,
            marks: (self.marks.iter())
                .filter(|&(&hero, _)| kept(hero))
                .map(|(&hero, marks)| (hero, moved(marks)))
                .filter(|(_, marks)| *marks != none)
                .collect(),
            known: own(&self.known),
            emptied: moved_by(&|old| self.saw_emptied(viewer, old)),
            seen_emptied: own(&self.seen_emptied),
            sold: (self.sold.iter())
                .filter(|&(&old, _)| window.is_some_and(|open| open == old as usize))
                .filter_map(|(&old, &bits)| {
                    let new = old_of.iter().position(|&index| index == Some(old as usize));
                    new.map(|new| (u32::try_from(new).unwrap_or(u32::MAX), bits))
                })
                .collect(),
        };
        let empty = Self::new(objects, u8::try_from(self.known.len()).unwrap_or(u8::MAX));
        (world != empty).then_some(world)
    }
}

impl CanonicalHash for Visits {
    /// The marks as their number and, in hero id order, the hero's id and its grid; each player's
    /// knowledge as their number and grids in player order; the emptied objects' grid
    /// ([`BitGrid`]'s encoding); since adventure state hash v27 (E08 T133a1) the sold entries as
    /// their number and, in object order, the index and its bits; since R-l5-3, last and only when
    /// there are any ([`Self::unseen`]), the emptied objects a player knows not emptied, as their
    /// number and each one's index and player: every other game's encoding is v36's, so no
    /// version. The number of objects follows
    /// from the static map.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_len(self.marks.len());
        for (hero, marks) in &self.marks {
            h.write_u16(hero.raw());
            marks.0.hash_into(h);
        }
        h.write_len(self.known.len());
        for known in &self.known {
            known.0.hash_into(h);
        }
        self.emptied.0.hash_into(h);
        h.write_len(self.sold.len());
        for (&index, &bits) in &self.sold {
            h.write_u32(index);
            h.write_u8(bits);
        }
        let unseen = self.unseen();
        if !unseen.is_empty() {
            h.write_len(unseen.len());
            for (index, player) in unseen {
                h.write_len(index);
                h.write_len(player);
            }
        }
    }
}
