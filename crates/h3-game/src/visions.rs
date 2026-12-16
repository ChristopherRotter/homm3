//! Visions' reach in the game (ADV-INF-005; E12 T29a, increment 3's design note §43, E12
//! decisions 20 and 70): the reaches of a viewer's heroes ([`seers`]) and the best level among
//! those that hold a tile ([`best`]), the popups' rule. The town and garrison popups read them
//! since E12 T29b (TWN-VEW-003, ADV-GAR-006: [`top`], [`best`] at Expert; design note §47), the
//! hero popups from E12 T31 (ADV-INF-006) and the hero quick view from E12 T32 (ADV-INF-007:
//! `every`, `crate::glance`). The reach itself is the adventure's
//! ([`VisionsReach`]). Since E12 T30 a change of the reach is told ([`Moved`], §47's "The reach
//! told"): each view whose top level it flipped.
//!
//! Public since T29a (*agent's call*): a client's or the computer's reading of the popups' rule.

use alloc::vec::Vec;

use h3_adventure::{AdventureState, ObjectTypeId, Pos, VisionsReach};
use h3_contracts::{PlayerId, TownId};

use crate::command::{GameEvent, Sink};
use crate::town::view::OWNER_LEVEL;
use crate::{GameRuleset, GameState};

/// The reaches of every hero on the map that sees by Visions, with its owner, in the heroes'
/// order ([`VisionsReach::of`]); [`seers`]' for every viewer at once.
fn reaches<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
) -> impl Iterator<Item = (PlayerId, VisionsReach)> + 'a {
    let adventure = state.adventure();
    let rules = (rules.core(), rules.adventure());
    adventure.heroes().iter().filter_map(move |hero| {
        VisionsReach::of(rules, adventure, state.heroes(), hero).map(|reach| (hero.owner, reach))
    })
}

/// The reaches of `viewer`'s heroes on the map that see by Visions (ADV-INF-005), in the heroes'
/// order ([`VisionsReach::of`]: a level from the day's cast or a Visions creature, the hero's
/// Power from the game's store). Only the viewer's own heroes, as the original's popups ask
/// (`town_popup` 0x4167A0, `garrison_popup` 0x416F80): an ally's hero sees nothing for it.
// rule: ADV-INF-005
pub fn seers(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Vec<VisionsReach> {
    reaches(state, rules)
        .filter(|&(owner, _)| owner == viewer)
        .map(|(_, reach)| reach)
        .collect()
}

/// Every viewer's seers at once, by player index ([`seers`]' of each player of the game): one pass
/// over the heroes on the map (E12 T32: every viewer's hero quick views, `crate::glance`).
pub(crate) fn every(state: &GameState, rules: &GameRuleset) -> Vec<Vec<VisionsReach>> {
    let all: Vec<(PlayerId, VisionsReach)> = reaches(state, rules).collect();
    let of = |player: usize| {
        let owned = all.iter().filter(move |(owner, _)| owner.index() == player);
        owned.map(|&(_, reach)| reach).collect()
    };
    (0..state.players()).map(of).collect()
}

/// The best Visions level among `seers` whose reach holds `at` ([`VisionsReach::holds`]), none
/// when none does (ADV-INF-005; the hero, town and garrison popups' rule, increment 3's design
/// note §43).
// rule: ADV-INF-005
pub fn best(seers: &[VisionsReach], at: Pos) -> Option<u8> {
    seers
        .iter()
        .filter(|reach| reach.holds(at))
        .map(|reach| reach.level)
        .max()
}

/// The level of [`best`] that shows a town or a map garrison at the popup's top level: Expert.
const TOP: u8 = 3;

/// Whether `seers` show the town or map garrison whose entrance is `at` at the popup's top level
/// (TWN-VEW-003, ADV-GAR-006; E12 T29b, increment 3's design note §47; `town_popup` 0x4167A0 at
/// 0x416E63, `garrison_popup` 0x416F80, both from the entrance): the best level among those that
/// hold it ([`best`]) is Expert, an Expert cast's or a Visions creature's (AB's Rogue); a Basic or
/// Advanced cast reaches no town or garrison.
// rule: TWN-VEW-003, ADV-GAR-006
pub(crate) fn top(seers: &[VisionsReach], at: Pos) -> bool {
    best(seers, at) == Some(TOP)
}

/// Every viewer's seers before a command ([`Self::of`]), kept to tell each viewer the views of
/// towns and map garrisons whose top level the command's change of its Visions' reach flipped
/// ([`Self::tell`]; E12 T30, increment 3's design note §47, "The reach told"; `TWN-STUB-13`
/// lifted; SRV-Q26: a server keeps a viewer's views by events alone). The causes: a seer's step, a
/// cast, a Visions creature joining or leaving its army (a hire, a join, a merge, a battle's
/// losses), its Power changing (a level, an artifact), its defeat, the new day's clear. Taken
/// and told by `crate::command::apply` for a sink that keeps events only.
#[derive(Debug)]
pub(crate) struct Moved(Vec<(PlayerId, VisionsReach)>);

impl Moved {
    /// Every hero's reach now, with its owner ([`seers`]' for every viewer: one pass over the
    /// heroes on the map); empty in a game where no hero holds Visions, the common case.
    pub(crate) fn of(state: &GameState, rules: &GameRuleset) -> Self {
        Self(reaches(state, rules).collect())
    }

    /// Tells each viewer whose seers the command changed its view of each town, then of each map
    /// garrison, it sees (an explored tile), not of its team, whose top level ([`top`], from the
    /// entrance) the change flipped, unless the command told that view already at the level it
    /// has now (`shown`: the command's own `Told`, a build or a battle that moved it too): viewers
    /// in player order, towns in `TownId` and garrisons in object order. Nothing more when no
    /// hero held Visions before and none holds it now.
    // rule: TWN-VEW-003, ADV-GAR-006
    pub(crate) fn tell<S: Sink>(
        self,
        state: &GameState,
        rules: &GameRuleset,
        shown: &Shown,
        sink: &mut S,
    ) {
        let now = Self::of(state, rules);
        if now.0 == self.0 {
            return;
        }
        let of = |moved: &Self, viewer| -> Vec<VisionsReach> {
            let owned = moved.0.iter().filter(|&&(owner, _)| owner == viewer);
            owned.map(|&(_, reach)| reach).collect()
        };
        let viewers = (0..state.players()).filter_map(|p| u8::try_from(p).ok().map(PlayerId::new));
        let changed: Vec<_> = viewers
            .map(|viewer| (viewer, of(&self, viewer), of(&now, viewer)))
            .filter(|(_, before, after)| before != after)
            .collect();
        let adventure = state.adventure();
        let map = adventure.map();
        for (viewer, before, after) in &changed {
            let flip = Flip::new(adventure, *viewer, before, after);
            let towns: Vec<TownId> = (0..=u16::MAX)
                .map(TownId::new)
                .zip(map.towns())
                .filter(|&(town, &index)| {
                    flip.at(index)
                        .is_some_and(|top| !shown.town(*viewer, town, top))
                })
                .map(|(town, _)| town)
                .collect();
            crate::town::view::tell_views(state, rules, *viewer, &towns, sink);
        }
        for (viewer, before, after) in &changed {
            let flip = Flip::new(adventure, *viewer, before, after);
            let garrisons: Vec<usize> = crate::garrisons::indices(state)
                .filter(|&index| {
                    let object = &map.objects()[index];
                    let shown = |top| {
                        object.object_type.is_some_and(|object_type| {
                            shown.garrison(*viewer, (object_type, object.anchor), top)
                        })
                    };
                    flip.at(index).is_some_and(|top| !shown(top))
                })
                .collect();
            crate::garrisons::tell_views(state, rules, *viewer, &garrisons, sink);
        }
    }
}

/// A viewer's seers before and after a command, asked of a town or map garrison ([`Moved::tell`]).
struct Flip<'a> {
    adventure: &'a AdventureState,
    viewer: PlayerId,
    before: &'a [VisionsReach],
    after: &'a [VisionsReach],
}

impl<'a> Flip<'a> {
    const fn new(
        adventure: &'a AdventureState,
        viewer: PlayerId,
        before: &'a [VisionsReach],
        after: &'a [VisionsReach],
    ) -> Self {
        Self {
            adventure,
            viewer,
            before,
            after,
        }
    }

    /// Whether the object at index `index` (a town or a map garrison) is shown at the top level
    /// after, where that flipped: none for one of the viewer's team (always at the top level) or
    /// without an entrance, and where the seers before and after agree on it.
    fn at(&self, index: usize) -> Option<bool> {
        let adventure = self.adventure;
        let map = adventure.map();
        let ours = adventure
            .owner(index)
            .is_some_and(|owner| adventure.allied(owner, self.viewer));
        let entrance = map.objects()[index].entrance(map).filter(|_| !ours)?;
        let after = top(self.after, entrance);
        (top(self.before, entrance) != after).then_some(after)
    }
}

/// The views of towns and map garrisons a command told while it ran (`crate::command::apply`'s
/// watch; E12 T30): each viewer's, with whether the view told was at the top level, in the order
/// told. [`Moved::tell`] leaves out a flipped view the command told already at the level it has
/// now (increment 3's design note §47: a town built and brought into reach by one command is told
/// once).
#[derive(Debug, Default)]
pub(crate) struct Shown(Vec<(PlayerId, Viewed, bool)>);

/// A told view's object: a town, or a map garrison by type and anchor (as `GarrisonChanged` names
/// it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Viewed {
    Town(TownId),
    Garrison(ObjectTypeId, Pos),
}

impl Shown {
    /// Notes `event` where it tells a view of a town or a map garrison (`TownChanged`,
    /// `GarrisonChanged`: the garrison's level [`OWNER_LEVEL`] at the top level).
    pub(crate) fn note(&mut self, event: &GameEvent) {
        let told = match *event {
            GameEvent::TownChanged {
                player,
                town,
                level,
                ..
            } => (player, Viewed::Town(town), level),
            GameEvent::GarrisonChanged {
                player,
                object_type,
                anchor,
                level,
                ..
            } => (player, Viewed::Garrison(object_type, anchor), level),
            _ => return,
        };
        let (player, viewed, level) = told;
        self.0.push((player, viewed, level == OWNER_LEVEL));
    }

    /// Whether the last view of `viewed` told to `viewer` was at the top level `top` (none told:
    /// no).
    fn told(&self, viewer: PlayerId, viewed: Viewed, top: bool) -> bool {
        self.0
            .iter()
            .rev()
            .find(|&&(player, seen, _)| player == viewer && seen == viewed)
            .is_some_and(|&(_, _, told)| told == top)
    }

    /// [`Self::told`] of a town.
    fn town(&self, viewer: PlayerId, town: TownId, top: bool) -> bool {
        self.told(viewer, Viewed::Town(town), top)
    }

    /// [`Self::told`] of a map garrison by type and anchor.
    fn garrison(
        &self,
        viewer: PlayerId,
        (object_type, anchor): (ObjectTypeId, Pos),
        top: bool,
    ) -> bool {
        self.told(viewer, Viewed::Garrison(object_type, anchor), top)
    }
}
