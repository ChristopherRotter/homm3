//! How far a finished map is from the look of the original's (E30 increment 4; the measure's
//! survey: `docs/rules/surveys/E30-look.md`): [`LookStatistic`]s of its walls, borders, obstacles,
//! objects, roads and coast, compared with the original's own maps in a table of pack data
//! ([`LookTable`]), and one score, 0 an ordinary map of the original's, 1 000 what one in twenty
//! of them reaches.
//!
//! A limit on finished maps and never an aim (E30's epic, the user, 2026-12-22): it notices a map
//! that does not look like the original's, it does not say which of two is prettier. Integers
//! only, as the layout's measures ([`crate::objective`]): a verdict is the same on every platform
//! (ADR-0003).

use alloc::vec::Vec;

use crate::generate::GeneratedMap;
use crate::settings::{MapSize, Water};

mod course;
mod ground;
mod table;

use ground::Ground;
pub use table::{
    LOOK_BLOCKS, LookColumn, LookFault, LookPlace, LookRow, LookScale, LookScales, LookScore,
    LookTable,
};
#[cfg(feature = "lab")]
pub mod scene {
    //! What the look is measured on, for the lab's spoiled maps.
    pub use super::ground::{LookKind, LookLevel, LookScene, LookThing};
}
#[cfg(not(feature = "lab"))]
use ground::LookScene;
#[cfg(feature = "lab")]
use scene::LookScene;

/// The measure's version: bumped whenever a statistic of the same map, or the score of the same
/// statistics, can change. A table is written for one ([`LookFault::Version`]).
pub const LOOK_VERSION: u32 = 1;

/// The number of statistics.
pub const LOOK_STATISTICS: usize = LookStatistic::ALL.len();

/// One level's statistics by [`LookStatistic::ALL`]; none where the level has nothing to measure
/// it on.
pub type LookValues = [Option<u32>; LOOK_STATISTICS];

/// What a statistic is of. The families are judged one by one beside the whole: a map without its
/// roads is not excused by its good walls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LookFamily {
    /// The walls and the space they leave.
    Mask,
    /// The zones' borders and the lands'.
    Border,
    /// The obstacles' kinds.
    Kind,
    /// The other objects.
    Object,
    /// The roads.
    Road,
    /// The sea and its coast, on the surface only.
    Coast,
}

impl LookFamily {
    /// Every family.
    pub const ALL: [Self; 6] = [
        Self::Mask,
        Self::Border,
        Self::Kind,
        Self::Object,
        Self::Road,
        Self::Coast,
    ];
}

/// A statistic of a finished map's level: shares in ten-thousandths, rates for ten thousand cells of
/// land, lengths in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LookStatistic {
    /// RMG-AIM-041: the walls' share of the land.
    Density,
    /// RMG-AIM-041: the open ground in parts cut off from the rest.
    Pockets,
    /// RMG-AIM-041: the open squares of 2 × 2 cells, for each open cell.
    Width2,
    /// RMG-AIM-041: those of 3 × 3.
    Width3,
    /// RMG-AIM-041: those of 7 × 7.
    Width7,
    /// RMG-AIM-041: the side of the greatest open square.
    Widest,
    /// RMG-AIM-041: the walls' share of the land in the window with the least.
    Sparsest,
    /// RMG-AIM-041: the walls' open sides in the window with the fewest.
    LeastBroken,
    /// RMG-AIM-041: those in the window with the most.
    MostBroken,
    /// RMG-AIM-042: how much of the zones' borders' turns are teeth.
    ZonesTeeth,
    /// RMG-AIM-042: how often the borders between two lands turn.
    LandsTurns,
    /// RMG-AIM-042: how much of these turns are teeth.
    LandsTeeth,
    /// RMG-AIM-043: the obstacles.
    Obstacles,
    /// RMG-AIM-043: the cells of obstacles of one cell, of all obstacles'.
    SmallObstacles,
    /// RMG-AIM-043: how often two obstacles on one land have one picture.
    SamePicture,
    /// RMG-AIM-044: the objects against a wall.
    Backed,
    /// RMG-AIM-044: the guards without an object beside them.
    LoneGuards,
    /// RMG-AIM-045: the roads' cells.
    Roads,
    /// RMG-AIM-045: the ends among them.
    RoadEnds,
    /// RMG-AIM-045: the bends among them.
    RoadBends,
    /// RMG-AIM-045: the median goal's distance to a road.
    GoalsToRoad,
    /// RMG-AIM-046: the water's share of the level.
    Sea,
    /// RMG-AIM-046: how much of the coast's turns are teeth.
    CoastTeeth,
    /// RMG-AIM-046: how much of the coast runs straight.
    CoastStraight,
    /// RMG-AIM-046: the map's edge that is water with land right behind it.
    Rim,
}

impl LookStatistic {
    /// Every statistic, the families' one after the other.
    pub const ALL: [Self; 25] = [
        Self::Density,
        Self::Pockets,
        Self::Width2,
        Self::Width3,
        Self::Width7,
        Self::Widest,
        Self::Sparsest,
        Self::LeastBroken,
        Self::MostBroken,
        Self::ZonesTeeth,
        Self::LandsTurns,
        Self::LandsTeeth,
        Self::Obstacles,
        Self::SmallObstacles,
        Self::SamePicture,
        Self::Backed,
        Self::LoneGuards,
        Self::Roads,
        Self::RoadEnds,
        Self::RoadBends,
        Self::GoalsToRoad,
        Self::Sea,
        Self::CoastTeeth,
        Self::CoastStraight,
        Self::Rim,
    ];

    /// Its name, as tables and reports give it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Density => "density",
            Self::Pockets => "pockets",
            Self::Width2 => "width_2",
            Self::Width3 => "width_3",
            Self::Width7 => "width_7",
            Self::Widest => "widest",
            Self::Sparsest => "sparsest",
            Self::LeastBroken => "least_broken",
            Self::MostBroken => "most_broken",
            Self::ZonesTeeth => "zones_teeth",
            Self::LandsTurns => "lands_turns",
            Self::LandsTeeth => "lands_teeth",
            Self::Obstacles => "obstacles",
            Self::SmallObstacles => "small_obstacles",
            Self::SamePicture => "same_picture",
            Self::Backed => "backed",
            Self::LoneGuards => "lone_guards",
            Self::Roads => "roads",
            Self::RoadEnds => "road_ends",
            Self::RoadBends => "road_bends",
            Self::GoalsToRoad => "goals_to_road",
            Self::Sea => "sea",
            Self::CoastTeeth => "coast_teeth",
            Self::CoastStraight => "coast_straight",
            Self::Rim => "rim",
        }
    }

    /// What it is of.
    pub const fn family(self) -> LookFamily {
        match self {
            Self::Density
            | Self::Pockets
            | Self::Width2
            | Self::Width3
            | Self::Width7
            | Self::Widest
            | Self::Sparsest
            | Self::LeastBroken
            | Self::MostBroken => LookFamily::Mask,
            Self::ZonesTeeth | Self::LandsTurns | Self::LandsTeeth => LookFamily::Border,
            Self::Obstacles | Self::SmallObstacles | Self::SamePicture => LookFamily::Kind,
            Self::Backed | Self::LoneGuards => LookFamily::Object,
            Self::Roads | Self::RoadEnds | Self::RoadBends | Self::GoalsToRoad => LookFamily::Road,
            Self::Sea | Self::CoastTeeth | Self::CoastStraight | Self::Rim => LookFamily::Coast,
        }
    }
}

/// A finished map's statistics, and what it is compared by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookMeasure {
    /// Its size.
    pub size: MapSize,
    /// Its water, drawn.
    pub water: Water,
    /// The surface's, then the underground's.
    pub levels: Vec<LookValues>,
}

impl LookMeasure {
    /// Measures `map`.
    pub fn new(map: &GeneratedMap) -> Self {
        Self::measure(&LookScene::new(&map.settings, &map.cells, &map.objects))
    }

    /// Measures a scene.
    fn measure(scene: &LookScene) -> Self {
        let side = scene.size.side().cast_unsigned() as usize;
        let levels = scene.levels.iter().enumerate();
        Self {
            size: scene.size,
            water: scene.water,
            levels: levels
                .map(|(z, level)| Ground::measure(side, level, z == 0))
                .collect(),
        }
    }

    /// Measures a scene the lab made.
    #[cfg(feature = "lab")]
    pub fn of(scene: &LookScene) -> Self {
        Self::measure(scene)
    }
}

#[cfg(test)]
pub(crate) mod tests;
