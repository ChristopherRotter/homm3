//! A finished map as the look's measure reads it: the ground, the roads and rivers, the objects with
//! the cells they block and are entered by, the zones where they are known. Made from a generated map
//! ([`Canvas::generated`]) or from a map file ([`Canvas::file`]: the way a second corpus, the shipped
//! hand-made maps, comes in), so nothing of the measure hangs on the generator.

use h3_map::model::RawMap;
use h3_rmg::{GeneratedMap, RmgRuleset};

/// Water's and rock's land types; below 8 the lands.
pub const WATER: u8 = 8;
pub const ROCK: u8 = 9;
/// No zone, or a zone not known (a map file's).
pub const NO_ZONE: u8 = 0xFF;

/// What an object is to the eye.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    /// Trees, mountains, lakes, reefs: step 13's.
    Obstacle,
    Town,
    Mine,
    Dwelling,
    Monster,
    /// Picked up: resources, chests, artifacts.
    Treasure,
    /// Gates, monoliths, shipyards, Border Guards.
    Way,
    /// Every other building.
    Building,
}

impl Kind {
    pub const OBJECTS: [Self; 7] = [
        Self::Town,
        Self::Mine,
        Self::Dwelling,
        Self::Monster,
        Self::Treasure,
        Self::Way,
        Self::Building,
    ];

    /// The kind of an object class (`Objects.txt`).
    pub fn of(class: u32) -> Self {
        match class {
            // `rmg_obstacle_types`, step 13's classes, and the editor's other scenery.
            114..=161 | 165..=211 => Self::Obstacle,
            77 | 98 => Self::Town,
            53 | 220 => Self::Mine,
            17..=20 | 216..=218 => Self::Dwelling,
            54 | 71..=75 | 162..=164 => Self::Monster,
            5 | 6 | 12 | 29 | 59 | 65..=69 | 76 | 79 | 81 | 82 | 86 | 93 | 101 => Self::Treasure,
            8..=10 | 43..=45 | 87 | 103 | 212 => Self::Way,
            _ => Self::Building,
        }
    }
}

/// An object on the map.
#[derive(Clone, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub class: u32,
    /// Its picture: the template's index in the part's object table.
    pub template: usize,
    /// Its level.
    pub z: i32,
    /// Its anchor, which may lie off the map.
    pub at: [i32; 2],
    /// The offsets from the anchor of the cells it blocks (its further entrances among them), and of
    /// its first entrance.
    pub body: Vec<[i32; 2]>,
    pub entrance: Option<[i32; 2]>,
}

impl Thing {
    /// Where the eye puts it: its entrance, or its body's middle.
    pub fn place(&self) -> [i32; 2] {
        let [dx, dy] = self.entrance.unwrap_or_else(|| {
            let n = self.body.len().max(1) as i32;
            let sum = (self.body.iter()).fold([0, 0], |s, b| [s[0] + b[0], s[1] + b[1]]);
            [sum[0].div_euclid(n), sum[1].div_euclid(n)]
        });
        [self.at[0] + dx, self.at[1] + dy]
    }
}

/// What covers a cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover {
    Open,
    /// An obstacle's body, or rock.
    Wall,
    /// Another object's body or entrance.
    Object,
}

#[derive(Clone, Debug)]
pub struct Canvas {
    pub side: i32,
    pub levels: i32,
    /// The settings' water: 0 none, 1 normal, 2 islands (a map file's by its share of water).
    pub water: usize,
    /// By level, row and column.
    pub land: Vec<u8>,
    pub road: Vec<u8>,
    pub river: Vec<u8>,
    pub zone: Vec<u8>,
    pub things: Vec<Thing>,
    /// A lab's layout's factor on the zones' size words.
    pub factor: Option<f64>,
}

impl Canvas {
    /// The share of the surface's outermost cells that are water while the next one inwards is land: a
    /// strip one cell wide along the map's edge.
    pub fn rim(&self) -> f64 {
        let last = self.side - 1;
        let water = |x: i32, y: i32| self.land[(y * self.side + x) as usize] == WATER;
        let edge = (0..self.side)
            .flat_map(|y| (0..self.side).map(move |x| (x, y)))
            .filter(|&(x, y)| x % last == 0 || y % last == 0);
        let rim = edge
            .filter(|&(x, y)| water(x, y) && !water(x.clamp(1, last - 1), y.clamp(1, last - 1)));
        rim.count() as f64 / f64::from(4 * last)
    }

    pub fn generated(map: &GeneratedMap) -> Self {
        let (side, _, levels) = map.cells.size();
        let cells = map.cells.cells();
        let things = (map.objects.placed().iter())
            .map(|o| {
                let shape = &map.objects.prototypes()[o.prototype].shape;
                let (mut body, mut entrance) = (Vec::new(), None);
                for r in 0..shape.height {
                    for c in 0..shape.width {
                        match shape.cell(c, r) {
                            Some((_, true)) if entrance.is_none() => entrance = Some([-c, -r]),
                            Some((false, _) | (_, true)) => body.push([-c, -r]),
                            _ => {}
                        }
                    }
                }
                Thing {
                    kind: Kind::of(o.class),
                    class: o.class,
                    template: o.template,
                    z: o.position[2],
                    at: [o.position[0], o.position[1]],
                    body,
                    entrance,
                }
            })
            .collect();
        Self {
            side,
            levels,
            water: match map.settings.water {
                h3_rmg::Water::Islands => 2,
                h3_rmg::Water::Normal => 1,
                _ => 0,
            },
            land: cells.iter().map(|c| c.land() as u8).collect(),
            road: cells.iter().map(|c| (c.tile >> 26 & 0xF) as u8).collect(),
            river: cells.iter().map(|c| (c.tile >> 14 & 0xF) as u8).collect(),
            zone: cells.iter().map(|c| c.zone_byte()).collect(),
            things,
            factor: None,
        }
    }

    /// A map file read (`h3_map::read`). Its templates' colour masks, which a file does not hold, come
    /// from the part's object table by their picture; its zones are not known.
    pub fn file(map: &RawMap, part: &RmgRuleset) -> Self {
        let side = map.terrain.size as i32;
        let table = part.object_templates();
        let shapes: Vec<_> = (map.templates.iter())
            .map(|t| {
                let name = String::from_utf8_lossy(&t.def.0).to_lowercase();
                let known = (table.iter()).position(|k| {
                    k.picture.to_lowercase() == name
                        && (k.class, k.subclass) == (t.class, t.subclass)
                });
                let bits = |b: &[u8; 6]| {
                    (0..48).fold(0u64, |m, k| {
                        m | u64::from(b[5 - k / 8] >> (7 - k % 8) & 1) << k
                    })
                };
                let colour = known.map_or(u64::MAX, |k| table[k].colour);
                let passable = bits(&t.passable) | !colour;
                let entrances = bits(&t.visitable) & !passable;
                let cell = |k: i32| [-(k % 8), -(k / 8)];
                let entrance = (0..48).find(|&k| entrances >> k & 1 != 0);
                let body = |&k: &i32| passable >> k & 1 == 0 && entrance != Some(k);
                let body: Vec<[i32; 2]> = (0..48).filter(body).map(cell).collect();
                let entrance = entrance.map(cell);
                (known.unwrap_or(usize::MAX), t.class, body, entrance)
            })
            .collect();
        let things = (map.objects.iter())
            .map(|o| {
                let (template, class, body, entrance) = shapes[o.template as usize].clone();
                Thing {
                    kind: Kind::of(class),
                    class,
                    template,
                    z: i32::from(o.pos.z),
                    at: [i32::from(o.pos.x), i32::from(o.pos.y)],
                    body,
                    entrance,
                }
            })
            .collect();
        let tiles = &map.terrain.tiles;
        let level = &tiles[..(side * side) as usize];
        let sea = level.iter().filter(|t| t.terrain == WATER).count() as f64 / level.len() as f64;
        Self {
            side,
            levels: map.terrain.levels as i32,
            water: match sea {
                s if s < 0.002 => 0,
                s if s < 0.35 => 1,
                _ => 2,
            },
            land: tiles.iter().map(|t| t.terrain).collect(),
            road: tiles.iter().map(|t| t.road).collect(),
            river: tiles.iter().map(|t| t.river).collect(),
            zone: vec![NO_ZONE; tiles.len()],
            things,
            factor: None,
        }
    }

    /// The cell's index, none off the map.
    pub fn index(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let on = |v: i32| (0..self.side).contains(&v);
        (on(x) && on(y)).then(|| ((z * self.side + y) * self.side + x) as usize)
    }

    /// The cells of a level.
    pub fn level(&self, z: i32) -> std::ops::Range<usize> {
        let n = (self.side * self.side) as usize;
        z as usize * n..(z as usize + 1) * n
    }

    /// What covers each cell of the map.
    pub fn cover(&self) -> Vec<Cover> {
        let wall = |&l: &u8| if l == ROCK { Cover::Wall } else { Cover::Open };
        let mut out: Vec<Cover> = self.land.iter().map(wall).collect();
        for t in &self.things {
            let cover = match t.kind {
                Kind::Obstacle => Cover::Wall,
                _ => Cover::Object,
            };
            for [dx, dy] in t.body.iter().chain(&t.entrance) {
                if let Some(i) = self.index(t.at[0] + dx, t.at[1] + dy, t.z)
                    && out[i] != Cover::Object
                {
                    out[i] = cover;
                }
            }
        }
        out
    }
}
