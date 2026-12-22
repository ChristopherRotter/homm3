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
//! `pickup` too dear, no `boats`). Not compared: a place inside a monster's zone (the search
//! gives the step into it, the model the fight's end) and a Sanctuary (the threat mode enters
//! none), nor a start's own towns (its own without a walk).
//!
//! The search orders its places by a second cost, 100 dearer for each exit of a teleporter past
//! the first (CPU-PTH-006), so past a teleporter it may keep a way dearer than the cheapest: the
//! one difference expected. Any other fails the run.
// An adapter's tool: threads.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::process::ExitCode;
use std::sync::Arc;

use h3_adventure::{NoAsks, Pos, SearchFog, SearchJumps, SearchMode, SearchStart};
use h3_content::Ruleset;
use h3_game::{GameRuleset, GameState};
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{GeneratedMap, NEVER, NoTrace, Pace, RmgRuleset, Travels, generate};

#[allow(dead_code)] // The names are `balance`'s.
mod cases;

use cases::{Case, cases, shared_out};

const PROFILE: &str = "base:faithful";

/// The classes of the monsters, of what carries a hero away and of a Sanctuary.
const MONSTER: u32 = 54;
const TELEPORTERS: [u32; 3] = [43, 45, 103];
const SANCTUARY: u32 = 80;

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
    /// Anything else: the search's cheaper, or reached by one alone.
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
            _ => self.wrong += 1,
        }
    }

    fn join(&mut self, other: &Self) {
        self.same += other.same;
        self.neither += other.neither;
        self.dearer += other.dearer;
        self.excess += other.excess;
        self.most = self.most.max(other.most);
        self.wrong += other.wrong;
    }
}

/// A map's tallies: without and with the monsters; whether anything on it carries a hero away.
struct Checked {
    teleports: bool,
    tallies: [Tally; 2],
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
    let mut tallies = [Tally::default(); 2];
    // The guarded game first: the other is it without its monsters.
    for guarded in [true, false] {
        if !guarded {
            setup.map.objects.retain(|o| o.monster.is_none());
        }
        let state = GameState::new(game, &setup, 1).map_err(|e| format!("{e:?}"))?;
        tallies[usize::from(guarded)] = compare(&map, game, &state, guarded)?;
    }
    Ok(Checked {
        teleports: class(&TELEPORTERS),
        tallies,
    })
}

fn compare(
    map: &GeneratedMap,
    game: &GameRuleset,
    state: &GameState,
    guarded: bool,
) -> Result<Tally, String> {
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
    let sites: Vec<_> = travels
        .sites
        .iter()
        .filter(|s| placed[s.object].class != SANCTUARY && !held(s.cell))
        .collect();
    let adventure = state.adventure();
    let mut tally = Tally::default();
    for (k, start) in travels.starts.iter().enumerate() {
        let from = pos(start.cell);
        let hero = adventure.heroes().iter().find(|h| h.pos == from);
        let hero = hero.ok_or(format!("no hero at start {k}"))?;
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
    Ok(tally)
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
    let mut failed = false;
    for (case, result) in cases.iter().zip(&results) {
        match result {
            Ok(checked) => {
                let kind = usize::from(checked.teleports);
                maps[kind] += 1;
                for (sum, tally) in rows[kind].iter_mut().zip(&checked.tallies) {
                    sum.join(tally);
                }
                let wrong = checked
                    .tallies
                    .iter()
                    .any(|t| t.wrong > 0 || (t.dearer > 0 && !checked.teleports));
                if wrong {
                    failed = true;
                    println!("differs: template {}, seed {}", case.template, case.seed);
                }
            }
            Err(e) => println!(
                "left out: template {}, seed {}: {e}",
                case.template, case.seed
            ),
        }
    }
    println!(
        "\n| maps | monsters | equal | reached by neither | the search's dearer | on average | at most | otherwise |"
    );
    println!("|---|---|{}", "---:|".repeat(6));
    for (kind, name) in ["no teleporter", "teleporters"].iter().enumerate() {
        for (tally, monsters) in rows[kind].iter().zip(["taken away", "unbeaten"]) {
            println!(
                "| {} with {name} | {monsters} | {} | {} | {} | {:.0} | {} | {} |",
                maps[kind],
                tally.same,
                tally.neither,
                tally.dearer,
                tally.excess as f64 / tally.dearer.max(1) as f64,
                tally.most,
                tally.wrong
            );
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
