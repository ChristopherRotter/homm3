//! E30 increment 4's check of the balance's travel model (`h3_rmg::Travels`, RMG-AIM-020)
//! against the game's own pathfinding: generated maps written, read and set up as games, then
//! the computer's search (`h3_adventure`'s `computer_search_as`, the threat mode: no fog, no
//! fight) from each start's first hero against the model, at every mine, treasure and town.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example travel -- [--seeds 1] [--every 1]
//! ```
//!
//! `--seeds` two-player maps per template × size × levels × water, each `--every`-th of them. Twice
//! per map: without its monsters, and with them, unbeatable. The search steps onto no
//! object picked up on the way and buys no boat, so the model is asked the same (the pace's
//! `pickup` too dear, no `boats`): what a boat reaches is not checked here.
//!
//! Left out, and counted:
//! - maps with a Sanctuary, which the threat mode never enters, or a Border Guard, which it
//!   passes only with a key already held, where the model fetches the key on the way;
//! - starts whose hero is not at home on its town's terrain: where a template gives a player
//!   several start zones, its alignment may be another zone's than the main town's;
//! - places inside a monster's zone (the search gives the step into it, the model the fight's
//!   end) and a start's own towns (its own without a walk).
//!
//! Past a teleporter the search does not always find the cheapest way, which is the model's:
//! - it orders its places by a second cost, for each teleporter passed 100 dearer per tile of the
//!   channel past the first (CPU-PTH-006), and keeps a place's way with the least of that;
//! - it holds one way per tile. Who walks onto a monolith is carried off and who arrives on it
//!   walks on, but a monolith walked onto first is no arrival any more, and what lies beyond it
//!   is reached the long way round or not at all.
//!
//! So on a map with teleporters the search's ways may be dearer, or missing. Any other difference
//! fails the run.
// An adapter's tool: threads.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::process::ExitCode;
use std::sync::Arc;

use h3_adventure::{NoAsks, Pos, SearchFog, SearchJumps, SearchMode, SearchStart, native_terrain};
use h3_content::Ruleset;
use h3_game::{GameRuleset, GameState};
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{GeneratedMap, NEVER, NoTrace, Pace, RmgRuleset, Travels, generate};
use std::collections::BTreeMap;

#[allow(dead_code)] // The names are `balance`'s.
mod cases;

use cases::{Case, cases, shared_out};

const PROFILE: &str = "base:faithful";

/// The classes of the monsters, of what carries a hero away, and of what the search and the model
/// treat apart: a Border Guard and a Sanctuary.
const MONSTER: u32 = 54;
const TELEPORTERS: [u32; 3] = [43, 45, 103];
const APART: [(u32, &str); 2] = [(9, "a Border Guard"), (80, "a Sanctuary")];

/// Past this the model's way led through something picked up.
const WALLED: u32 = 200_000;

fn rules() -> GameRuleset {
    let (core, adventure) =
        h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, PROFILE).expect("the packs");
    let packs = [
        h3_pack_battle::BASE_PACK,
        h3_pack_battle::AB_PACK,
        h3_pack_battle::SOD_PACK,
    ];
    let battle = h3_pack_battle::compile(&packs, PROFILE).expect("the packs");
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, PROFILE).expect("the packs");
    GameRuleset::new(
        Arc::new(core),
        Arc::new(adventure),
        Arc::new(battle),
        Arc::new(towns),
    )
    .expect("one game")
}

/// The places compared.
#[derive(Default, Clone, Copy)]
struct Tally {
    same: u64,
    /// Reached by neither.
    neither: u64,
    /// The search's way dearer, by how much in all and at most.
    dearer: u64,
    excess: u64,
    most: u64,
    /// Reached by the model alone.
    missed: u64,
    /// Anything else: the search's way cheaper, or found by it alone.
    wrong: u64,
}

impl Tally {
    fn add(&mut self, model: u32, game: u32) {
        match (model, game) {
            (NEVER, NEVER) => self.neither += 1,
            (m, g) if m == g => self.same += 1,
            (m, g) if m < g && g != NEVER => {
                let by = u64::from(g - m);
                self.dearer += 1;
                self.excess += by;
                self.most = self.most.max(by);
            }
            (_, NEVER) => self.missed += 1,
            _ => self.wrong += 1,
        }
    }

    fn join(&mut self, other: &Self) {
        self.same += other.same;
        self.neither += other.neither;
        self.dearer += other.dearer;
        self.excess += other.excess;
        self.most = self.most.max(other.most);
        self.missed += other.missed;
        self.wrong += other.wrong;
    }
}

/// A map's tallies: without and with the monsters; whether anything on it carries a hero away.
struct Checked {
    teleports: bool,
    tallies: [Tally; 2],
    /// The starts whose hero is at home elsewhere.
    foreign: usize,
}

fn check(
    (core, part, game): (&Ruleset, &RmgRuleset, &GameRuleset),
    case: &Case,
) -> Result<Checked, String> {
    let map = generate(core, part, &case.settings(), case.seed, &mut NoTrace)
        .map_err(|e| format!("{e}"))?;
    let bytes = h3_map::generated::write(&map, core, part).map_err(|e| format!("{e:?}"))?;
    let raw = h3_map::read(&h3_map::writer::gzip(&bytes), &h3_map::Limits::default())
        .map_err(|e| format!("{e:?}"))?;
    let mut setup = h3_map::import(&raw, game).map_err(|e| format!("{e:?}"))?;
    let class = |classes: &[u32]| {
        let mut placed = map.objects.placed().iter();
        placed.any(|o| classes.contains(&o.class))
    };
    if let Some((_, name)) = APART.iter().find(|(c, _)| class(&[*c])) {
        return Err((*name).to_owned());
    }
    let mut foreign = 0;
    let mut tallies = [Tally::default(); 2];
    // The guarded game first: the other is it without its monsters.
    for guarded in [true, false] {
        if !guarded {
            setup.map.objects.retain(|o| o.monster.is_none());
        }
        let state = GameState::new(game, &setup, 1).map_err(|e| format!("{e:?}"))?;
        (tallies[usize::from(guarded)], foreign) = compare(&map, game, &state, guarded)?;
    }
    Ok(Checked {
        teleports: class(&TELEPORTERS),
        tallies,
        foreign,
    })
}

fn compare(
    map: &GeneratedMap,
    game: &GameRuleset,
    state: &GameState,
    guarded: bool,
) -> Result<(Tally, usize), String> {
    let pace = Pace {
        pickup: 10_000,
        boats: false,
        beats: [if guarded { 0 } else { u32::MAX }; 5],
        ..Pace::default()
    };
    let travels = Travels::new(map, &pace);
    let (w, h, _) = map.cells.size();
    let at = |cell: usize| {
        let i = cell as i32;
        [i % w, i / w % h, i / (w * h)]
    };
    let pos = |cell: usize| {
        let [x, y, z] = at(cell);
        Pos::new(x as u16, y as u16, z as u8)
    };
    let placed = map.objects.placed();
    let monsters: Vec<[i32; 3]> = placed
        .iter()
        .filter(|o| guarded && o.class == MONSTER)
        .map(|o| {
            let [x, y, z] = o.position;
            let [ex, ey] = map.objects.prototypes()[o.prototype].shape.entrance;
            [x - ex, y - ey, z]
        })
        .collect();
    let held = |cell: usize| {
        let [x, y, z] = at(cell);
        monsters
            .iter()
            .any(|&[u, v, l]| l == z && (u - x).abs() <= 1 && (v - y).abs() <= 1)
    };
    let sites: Vec<_> = travels.sites.iter().filter(|s| !held(s.cell)).collect();
    let adventure = state.adventure();
    let (mut tally, mut foreign) = (Tally::default(), 0);
    for (k, start) in travels.starts.iter().enumerate() {
        let from = pos(start.cell);
        let hero = adventure.heroes().iter().find(|h| h.pos == from);
        let hero = hero.ok_or(format!("no hero at start {k}"))?;
        let native = native_terrain(game.core(), &hero.army);
        if native.map(|t| t.index() as u32) != Some(start.home) {
            foreign += 1;
            continue;
        }
        let ask = SearchStart {
            player: hero.owner,
            hero: hero.id,
            from,
            boat: false,
            bound: 0,
            points: 60_000,
            mode: SearchMode::Threat,
            fog: SearchFog::Computer,
            window: None,
            jumps: SearchJumps::default(),
            open: false,
        };
        // Without its details in the store a hero has no skill, no spell and no creature.
        let found =
            adventure.computer_search_as(game.core(), game.adventure(), &[], (&ask, hero), &NoAsks);
        // A start's own towns are its from the first day, whatever the way.
        for site in sites.iter().filter(|s| s.times[k] > 0) {
            let model = Some(site.times[k]).filter(|&t| t < WALLED);
            let node = found.node(pos(site.cell));
            tally.add(
                model.unwrap_or(NEVER),
                node.map_or(NEVER, |n| u32::from(n.cost)),
            );
        }
    }
    Ok((tally, foreign))
}

fn args() -> Result<(u64, usize), String> {
    let (mut seeds, mut every) = (1, 1);
    let mut given = std::env::args().skip(1);
    while let Some(name) = given.next() {
        let value = given.next().ok_or(format!("{name}: no value"))?;
        let bad = |e| format!("{name} {value}: {e}");
        match name.as_str() {
            "--seeds" => seeds = value.parse().map_err(bad)?,
            "--every" => every = value.parse().map_err(bad)?,
            _ => return Err(format!("unknown argument {name}")),
        }
    }
    if every == 0 {
        return Err("at least one step".to_owned());
    }
    Ok((seeds, every))
}

fn main() -> ExitCode {
    let (seeds, every) = match args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let (core, part) = compile_with_core(&ORIGINAL_PACKS, PROFILE).expect("the packs");
    let game = rules();
    let cases: Vec<Case> = cases(&part, seeds, Some(2))
        .into_iter()
        .step_by(every)
        .collect();
    let results = shared_out(&cases, |case| check((&core, &part, &game), case));
    let mut rows = [[Tally::default(); 2]; 2];
    let mut maps = [0; 2];
    let (mut failed, mut foreign) = (false, 0);
    let mut out: BTreeMap<&str, usize> = BTreeMap::new();
    for (case, result) in cases.iter().zip(&results) {
        match result {
            Ok(checked) => {
                let kind = usize::from(checked.teleports);
                maps[kind] += 1;
                foreign += checked.foreign;
                for (sum, tally) in rows[kind].iter_mut().zip(&checked.tallies) {
                    sum.join(tally);
                }
                let wrong = checked
                    .tallies
                    .iter()
                    .any(|t| t.wrong > 0 || (t.dearer + t.missed > 0 && !checked.teleports));
                if wrong {
                    failed = true;
                    println!("differs: template {}, seed {}", case.template, case.seed);
                }
            }
            Err(e) => *out.entry(e).or_default() += 1,
        }
    }
    println!(
        "\n| maps | monsters | equal | reached by neither | the search's dearer | on average | at most | by the model alone | otherwise |"
    );
    println!("|---|---|{}", "---:|".repeat(7));
    for (kind, name) in ["no teleporter", "teleporters"].iter().enumerate() {
        for (tally, monsters) in rows[kind].iter().zip(["taken away", "unbeaten"]) {
            println!(
                "| {} with {name} | {monsters} | {} | {} | {} | {:.0} | {} | {} | {} |",
                maps[kind],
                tally.same,
                tally.neither,
                tally.dearer,
                tally.excess as f64 / tally.dearer.max(1) as f64,
                tally.most,
                tally.missed,
                tally.wrong
            );
        }
    }
    println!();
    for (why, maps) in &out {
        println!("left out: {maps} maps, {why}");
    }
    println!("left out: {foreign} starts, their hero at home elsewhere");
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
