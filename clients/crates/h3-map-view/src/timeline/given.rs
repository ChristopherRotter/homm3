//! What the viewer's visits change of its own heroes and towns on the map past their finds, told
//! beside them ([`Took`], each by its find's walk): the towns taken (E24 M8 T10) and since E24 L1
//! (`docs/epics/E24-design-last.md` §9.16, §9.17) the hero freed from a Prison and the jumps
//! through a teleporter ([`super::leaps`]). Play's and a record's are the engine's
//! (`crate::engine::Played`); a recording's its live part's `[[freed]]` and `[[leap]]`
//! ([`Took::read`], *provisional*: a comparison's facts, one of each at most).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::{Found, Loop, SeenHero, Sighted, TownAfter, TownListed};
use crate::engine::{OPENED, REVISIT, rank};
use crate::finds::{Gain, Lists};
use crate::live::{HeroStatus, Kingdom, KingdomHero, Live, LiveHero, Selected, Stack, Status};

/// A recording's find has no walk ([`super::Found::walk`]): its table's one row is of any.
const RECORDED: usize = usize::MAX;

/// What the viewer's visits took, each by its find's walk ([`super::Found::walk`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Took {
    /// The towns.
    pub towns: Vec<(usize, TownListed)>,
    /// What each Prison's visit changed: the hero come and the kingdom's heroes after it.
    pub freed: Vec<(usize, Arc<TownAfter>)>,
    /// Where each teleporter's visit put its hero.
    pub leaps: Vec<(usize, Leap)>,
    /// Whether the viewer's quest log lists a quest from each visit's end on that told or changed
    /// one (E24 L9b, R-l9-2: a record's, as its session told the log; play's button is its host's).
    pub logs: Vec<(usize, bool)>,
    /// A recording's Quest Log's button by its millisecond (`[[quest_log]]`).
    pub lit: Vec<(u32, bool)>,
    /// The first pickup's sound's place among the pickups' in a recording
    /// ([`crate::sequence::Drew::pickup`]); the next in turn from it.
    pub pickup: usize,
}

/// A hero put on another tile at once by its visit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leap {
    /// The exit's tile.
    pub to: Pos,
    /// The tiles shown there: a recording's; the engine's where no walk is under way any more (after
    /// a battle, at Space's visit: the reveal after its `HeroTeleported`), else they come with the
    /// walk, the visit's own ([`super::Move::revealed`]'s last).
    pub revealed: Vec<Pos>,
    /// What else that reveal shows (the objects, heroes and boats there); none in a recording.
    pub sighted: Sighted,
    /// A recording's hero's army there (a Whirlpool's losses, which the engine tells itself).
    pub army: [Option<Stack>; 7],
}

impl Took {
    /// A recording's, over its `live` part at 0: `[[freed]]` with the `hero` come as a row of the
    /// live part's, its `id`, whether its name is its `own_name` and the `kingdom` with it, last in
    /// its list; `[[leap]]` with `to` and `revealed`, `[x, y, level]` each, and the hero's `army`
    /// there, `[creature, count]` a slot (-1 none); `[[quest_log]]` with `at` and `lit` (0 or 1).
    /// None for a table that is none of them.
    #[must_use]
    pub fn read(table: &toml::Table, live: &Live) -> Option<Self> {
        let rows = |key: &str| table.get(key).and_then(toml::Value::as_array);
        let freed = (rows("freed").into_iter().flatten())
            .map(|row| freed(row, live).map(|after| (RECORDED, Arc::new(after))))
            .collect::<Option<_>>();
        let leaps = (rows("leap").into_iter().flatten())
            .map(|row| {
                let to = row.get("to").and_then(tile);
                let shown = row.get("revealed").and_then(toml::Value::as_array);
                let shown = shown.and_then(|tiles| tiles.iter().map(tile).collect());
                let army = row.get("army").and_then(army);
                let leap = to.zip(shown).zip(army);
                leap.map(|((to, revealed), army)| {
                    let sighted = Sighted::default();
                    let leap = Leap {
                        to,
                        revealed,
                        sighted,
                        army,
                    };
                    (RECORDED, leap)
                })
            })
            .collect::<Option<_>>();
        let lit = (rows("quest_log").into_iter().flatten())
            .map(|row| {
                let number = |key: &str| row.get(key).and_then(toml::Value::as_integer);
                let at = number("at").and_then(|at| u32::try_from(at).ok());
                at.zip(number("lit").map(|lit| lit == 1))
            })
            .collect::<Option<_>>();
        (freed.zip(leaps).zip(lit)).map(|((freed, leaps), lit)| Self {
            towns: Vec::new(),
            freed,
            leaps,
            logs: Vec::new(),
            lit,
            pickup: 0,
        })
    }
}

/// A `[x, y, level]`.
fn tile(value: &toml::Value) -> Option<Pos> {
    let at = |k: usize| {
        let v = value.get(k).and_then(toml::Value::as_integer);
        v.and_then(|v| u8::try_from(v).ok())
    };
    (at(0).zip(at(1)).zip(at(2))).map(|((x, y), z)| Pos { x, y, z })
}

/// An army's seven slots, `[creature, count]` each, -1 none.
fn army(value: &toml::Value) -> Option<[Option<Stack>; 7]> {
    let slots = value.as_array()?.iter().map(|slot| {
        let of = |k: usize| slot.get(k).and_then(toml::Value::as_integer);
        let creature = of(0).and_then(|v| u16::try_from(v).ok());
        let count = of(1).and_then(|v| i32::try_from(v).ok());
        (creature.zip(count)).map(|(creature, count)| Stack { creature, count })
    });
    slots.collect::<Vec<_>>().try_into().ok()
}

impl Leap {
    /// What a recording's Whirlpool's visit leaves of the army (ADVEVENT 168's): each slot as it is
    /// at the exit.
    #[must_use]
    pub fn left(&self) -> Gain {
        let mut gain = Gain {
            army: self.army,
            slotted: true,
            ..Gain::default()
        };
        for (slot, stack) in self.army.iter().enumerate() {
            gain.emptied |= u8::from(stack.is_none()) << slot;
        }
        gain
    }
}

/// A `[[freed]]` row's change: the hero come, the kingdom's heroes with it, each known by the hero
/// list's own, its status window the one shown for the hero selected (no other's shows).
fn freed(row: &toml::Value, live: &Live) -> Option<TownAfter> {
    let number = |key: &str| {
        let v = row.get(key).and_then(toml::Value::as_integer);
        v.and_then(|v| u8::try_from(v).ok())
    };
    let hero = row.get("hero").and_then(LiveHero::read);
    let kingdom = row.get("kingdom").and_then(Kingdom::read);
    let (id, own_name) = number("id").zip(number("own_name"))?;
    let (hero, kingdom) = hero.zip(kingdom)?;
    let known = live.hover.iter().flat_map(|facts| &facts.hero_list);
    let ids = known.map(|&(id, ..)| id);
    let status = |i: usize, id: u8| match (&live.kingdom.status, live.kingdom.selected) {
        (Some(Status::Hero(shown)), Selected::Hero(k)) if k == i => shown.clone(),
        _ => HeroStatus {
            hero: id,
            own_name: false,
            skills: [0; 4],
            morale: 0,
            luck: 0,
            army: [None; 7],
            mana: None,
        },
    };
    let heroes: Vec<(u8, KingdomHero, HeroStatus)> = (ids.chain([id]))
        .zip(kingdom.heroes)
        .enumerate()
        .map(|(i, (id, row))| (id, row, status(i, id)))
        .collect();
    Some(TownAfter {
        came: [SeenHero {
            hero,
            id,
            own_name: own_name == 1,
        }]
        .into(),
        heroes,
        ..TownAfter::default()
    })
}

impl Found {
    /// A visit on the tile `at` that tells nothing itself (a recording's jump alone).
    #[must_use]
    pub fn bare(at: Pos) -> Self {
        Self {
            marked: None,
            at,
            first: Vec::new(),
            again: None,
            gain: Gain::default(),
            found: None,
            taken: None,
            event: false,
            lists: Lists::Kept,
            blocks: None,
            ask: None,
            flag: None,
            fight: None,
            walk: None,
            levels: Vec::new(),
            town: None,
            thieves: None,
            puzzle: false,
        }
    }
}

impl Loop {
    /// The walk find `find` is told at the end of; a recording's row's.
    fn told_at(&self, find: usize) -> Option<usize> {
        self.finds.get(find).map(|f| f.walk.unwrap_or(RECORDED))
    }

    /// What the Prison's visit of find `find` changed.
    pub(super) fn freed(&self, find: usize) -> Option<Arc<TownAfter>> {
        let walk = self.told_at(find);
        let mut freed = self.took.freed.iter();
        freed
            .find(|(w, _)| Some(*w) == walk)
            .map(|(_, after)| Arc::clone(after))
    }

    /// The jump at the end of find `find`'s visit.
    pub(super) fn leaps(&self, find: usize) -> Option<Leap> {
        let walk = self.told_at(find);
        let mut leaps = self.took.leaps.iter();
        leaps
            .find(|(w, _)| Some(*w) == walk)
            .map(|(_, leap)| leap.clone())
    }

    /// Whether the Quest Log's button is lit after the visit told last, at `t`, where the visits
    /// themselves say so (no host's: [`super::Loop::log_button`]): a recording's by its millisecond;
    /// a record's by the last log its session told up to that visit, the ones Space told so far
    /// among them (their keys lie past every walk's: [`REVISIT`]), one that goes on after a guard's
    /// only once it was told ([`rank`]).
    pub(super) fn logged(&self, t: u32) -> Option<bool> {
        let timed = self.took.lit.iter().rev().find(|(at, _)| *at <= t);
        let timed = timed.map(|(_, lit)| *lit);
        let ranks = || {
            self.told
                .iter()
                .filter_map(|&find| self.told_at(find))
                .map(rank)
        };
        let told = |of: fn(&usize) -> bool| ranks().filter(|(visit, _)| of(visit)).max();
        // The last by Space, which may have told nothing.
        let silent = self.revisits.checked_sub(1).map(|k| (REVISIT + k, 0));
        let last = [
            told(|visit| *visit < OPENED),
            told(|visit| *visit == OPENED).max(Some((OPENED, 0))),
            told(|visit| *visit > OPENED).max(silent),
        ];
        let past = |key: usize| {
            let at = rank(key);
            Some(at) <= last[usize::from(at.0 >= OPENED) + usize::from(at.0 > OPENED)]
        };
        let log = || self.took.logs.iter().rev().find(|(key, _)| past(*key));
        timed.or_else(|| log().map(|(_, lit)| *lit))
    }

    /// The hero a Prison's visit freed, `after` it, on the map at `t` as the Prison leaves it
    /// (`visit_prison` 0x4A3EB0: after `remove_map_object` its place the entrance, facing 2, last in
    /// the player's list, `hero_show` 0x4D75D0, then the view drawn again into the dissolve): drawn in
    /// it, the kingdom's list memory's until the dissolve's end draws it.
    pub(super) fn let_out(&mut self, t: u32, after: &TownAfter) {
        for seen in &after.came {
            self.see(seen);
        }
        self.relist(after, &[]);
        self.draw(t);
    }
}
