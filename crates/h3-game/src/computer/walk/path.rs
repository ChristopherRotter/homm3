//! The walk's path (`pathfinder_build_path` 0x56A0D0 and `ai_walk_path` 0x430610, read at T2j;
//! survey §1.10; CPU-WLK-002).

use alloc::vec::Vec;

use h3_adventure::search::marks::{FLY, FROM_PLACE};
use h3_adventure::{ComputerSearch, Pos};
use h3_contracts::HeroId;

use super::super::memory::{Plan, Plans};
use super::super::plan::Candidate;
use super::Node;

impl Node {
    /// The copy of the search's node `node` (`ai_walk_path` 0x430610's 30-byte copy).
    pub(super) fn from_search(node: &h3_adventure::SearchNode) -> Self {
        Self {
            pos: node.pos,
            marks: node.marks,
            cost: node.cost,
        }
    }
}

/// The second cost the first node back is compared with (0x56A138: 3 200 000).
const FIRST_COST2: i32 = 3_200_000;

/// A path as `ai_walk_path` 0x430610 builds it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Built {
    /// The nodes in walking order, up to the cut.
    pub(super) path: Vec<Node>,
    /// The tile the path was cut at (0x430906): the source of the flight it stops before.
    pub(super) cut: Option<Pos>,
}

impl Built {
    /// Whether the pathfinder built no path (`ai_walk_path` 0x43066E..0x43067C, which sets the
    /// points to 0 then), a cut aside.
    pub(super) fn empty(&self) -> bool {
        self.path.is_empty() && self.cut.is_none()
    }

    /// The cut's rewrite of the destination (0x430906..0x430987): the walk's `destination` and
    /// the hero's kept plan (+0x35 to +0x3D, its cost beyond and must-go kept) its tile.
    pub(super) fn cut(&self, hero: HeroId, (destination, plans): (&mut Candidate, &mut Plans)) {
        self.cut.into_iter().for_each(|tile| {
            destination.pos = Some(tile);
            let kept = plans.get(hero).map(|plan| Plan {
                destination: tile,
                ..plan
            });
            kept.into_iter()
                .for_each(|plan| plans.set(hero, Some(plan)));
        });
    }
}

/// The path to `destination` in the hero's last search `search` from its tile `from`
/// (CPU-WLK-002). `pathfinder_build_path` 0x56A0D0 with the bound 99 999 (every node's cost is
/// below it): from the destination's place back along each node's source, the source's place
/// when the node's [`FROM_PLACE`] mark says its source is one, else its pass node, until the
/// hero's tile; no path when a node is not reached (or off the map), when a node's second cost
/// is above the one before it (the first compared with 3 200 000) or when a node is its own
/// source. Then `ai_walk_path` 0x430610 copies the nodes in walking order, stopping before a
/// node marked [`FLY`] whose source is more than one column or row away or on another level (a
/// flight entered by a jump): its source the cut, the walk's new destination. No destination,
/// no search: no path.
// rule: CPU-WLK-002
pub(super) fn build(search: Option<&ComputerSearch>, from: Pos, destination: Option<Pos>) -> Built {
    let (Some(search), Some(mut at)) = (search, destination) else {
        return Built::default();
    };
    let mut back = Vec::new();
    let mut place = true;
    let mut cost2 = FIRST_COST2;
    while at != from {
        let node = if place {
            search.node(at)
        } else {
            search.pass_node(at)
        };
        let Some(node) = node.filter(|n| i32::from(n.cost2) <= cost2 && n.from != at) else {
            return Built::default();
        };
        cost2 = i32::from(node.cost2);
        place = node.marks & FROM_PLACE != 0;
        at = node.from;
        back.push(node);
    }
    let mut built = Built::default();
    for node in back.into_iter().rev() {
        let beside = node.pos.x.abs_diff(node.from.x) <= 1
            && node.pos.y.abs_diff(node.from.y) <= 1
            && node.pos.level == node.from.level;
        if node.marks & FLY != 0 && !beside {
            built.cut = Some(node.from);
            break;
        }
        built.path.push(Node::from_search(&node));
    }
    built
}
