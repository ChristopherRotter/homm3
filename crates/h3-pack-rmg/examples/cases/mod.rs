//! The cases E30's examples measure (`layouts`, `lab`): per template and settings that keep it, a
//! number of seeds whose own draw takes the template. They depend on their index alone.

use std::collections::BTreeMap;
use std::thread;

use h3_rmg::{
    Choices, CrtRand, Fit, MapFormat, MapSize, Monsters, RmgRuleset, SEA_TARGETS, Settings,
    StepState, Water, kept_templates, resolve_random, sea_target,
};

pub const SIZES: [(MapSize, &str); 4] = [
    (MapSize::Small, "S"),
    (MapSize::Medium, "M"),
    (MapSize::Large, "L"),
    (MapSize::ExtraLarge, "XL"),
];
pub const WATERS: [(Water, &str); 3] = [
    (Water::None, "none"),
    (Water::Normal, "normal"),
    (Water::Islands, "islands"),
];

/// splitmix64.
pub fn mix(k: u64) -> u64 {
    let mut z = k.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One map to make: the template asked for, the settings, the seed.
#[derive(Clone, Copy)]
pub struct Case {
    pub template: usize,
    pub size: usize,
    pub levels: usize,
    pub water: usize,
    /// The human or computer players, and the computer-only ones.
    pub players: (u8, u8),
    pub seed: u32,
}

pub fn settings(size: MapSize, two_levels: bool, water: Water, players: (u8, u8)) -> Settings {
    let mut humans = [false; 8];
    humans[0] = true;
    let choices = Choices {
        size,
        two_levels,
        humans,
        towns: [None; 8],
        players: Some(players.0),
        teams: Some(0),
        computers: Some(players.1),
        computer_teams: Some(0),
        water,
        monsters: Some(Monsters::Normal),
        format: MapFormat::SoD,
    };
    resolve_random(&choices, &mut CrtRand::new(0)).expect("the tab gives them")
}

/// The templates kept for a case's settings, as `generate` keeps them in `base:faithful`.
pub fn kept(
    part: &RmgRuleset,
    size: usize,
    levels: usize,
    water: usize,
    players: (u8, u8),
) -> Vec<usize> {
    let (side, levels) = (SIZES[size].0.side(), 1 + levels as i32);
    let (humans, computers) = (i32::from(players.0), i32::from(players.1));
    let fit = Fit::new(side, levels, WATERS[water].0, humans, computers);
    kept_templates(part.templates(), fit)
}

/// A seed from `id` whose draw among the `kept` templates is `template`: water being set, that is
/// the generation's first draw.
fn seed(kept: &[usize], template: usize, id: u64) -> u32 {
    (0..)
        .map(|t: u64| (mix(id ^ mix(t)) & 0x7FFF_FFFF) as u32)
        .find(|&s| kept[CrtRand::new(s).rand() as usize % kept.len()] == template)
        .expect("a seed for every template kept")
}

/// Every case: per template and settings that keep it, `seeds` seeds.
pub fn cases(part: &RmgRuleset, seeds: u64, players: Option<u8>) -> Vec<Case> {
    let mut out = Vec::new();
    // The counts asked for: without computer-only players first, then with them.
    let alone: Vec<(u8, u8)> = match players {
        Some(only) => vec![(only, 0)],
        None => (2..=8).map(|p| (p, 0)).collect(),
    };
    let beside: Vec<(u8, u8)> = match players {
        Some(_) => Vec::new(),
        None => (1..8)
            .flat_map(|p| (1..=8 - p).map(move |c| (p, c)))
            .collect(),
    };
    for (size, levels, water) in (0..24).map(|k| (k / 6, k / 3 % 2, k % 3)) {
        let lists: BTreeMap<(u8, u8), Vec<usize>> = alone
            .iter()
            .chain(&beside)
            .map(|&p| (p, kept(part, size, levels, water, p)))
            .collect();
        for template in 0..part.templates().len() {
            let of = |counts: &[(u8, u8)]| -> Vec<(u8, u8)> {
                let keeps = |p: &&(u8, u8)| lists[*p].contains(&template);
                counts.iter().filter(keeps).copied().collect()
            };
            let mut counts = of(&alone);
            if counts.is_empty() {
                counts = of(&beside);
            }
            if counts.is_empty() {
                continue;
            }
            for k in 0..seeds {
                let id = (((template * 24 + size * 6 + levels * 3 + water) as u64) << 32) + k;
                let players = counts[(k % counts.len() as u64) as usize];
                let list = &lists[&players];
                let seed = seed(list, template, id);
                out.push(Case {
                    template,
                    size,
                    levels,
                    water,
                    players,
                    seed,
                });
            }
        }
    }
    out
}

impl Case {
    /// The generation's settings.
    pub fn settings(&self) -> Settings {
        let (size, water) = (SIZES[self.size].0, WATERS[self.water].0);
        settings(size, self.levels == 1, water, self.players)
    }

    /// The sea's default target (RMG-AIM-012).
    #[allow(dead_code)] // Not `objective`'s.
    pub fn sea(&self) -> Option<u16> {
        sea_target(WATERS[self.water].0, SEA_TARGETS)
    }
}

/// Water's terrain, as the cells hold it.
#[allow(dead_code)] // Not `balance`'s.
pub const WATER_LAND: u32 = 8;

/// Level 0's share of water.
#[allow(dead_code)] // Not `balance`'s.
pub fn water(state: &StepState<'_>) -> f64 {
    let (w, h, _) = state.cells.size();
    let level = &state.cells.cells()[..(w * h) as usize];
    let water = level.iter().filter(|c| c.land() == WATER_LAND).count();
    water as f64 / level.len() as f64
}

#[allow(dead_code)] // The lab's alone.
impl Case {
    /// The `k`-th other seed of the same template and settings.
    pub fn again(&self, part: &RmgRuleset, k: u64) -> u32 {
        let kept = kept(part, self.size, self.levels, self.water, self.players);
        seed(&kept, self.template, mix(u64::from(self.seed) << 16 | k))
    }
}

/// `work` on every item, shared out over the machine's threads, the results in the items' order.
#[allow(dead_code)] // Not `fair`'s.
pub fn shared_out<I: Sync, O: Send>(items: &[I], work: impl Fn(&I) -> O + Sync) -> Vec<O> {
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let mut out: Vec<Option<O>> = items.iter().map(|_| None).collect();
    thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let work = &work;
                scope.spawn(move || {
                    (t..items.len())
                        .step_by(threads)
                        .map(|k| (k, work(&items[k])))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for handle in handles {
            for (k, o) in handle.join().expect("no panic") {
                out[k] = Some(o);
            }
        }
    });
    out.into_iter().flatten().collect()
}
