//! Check.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]
use std::process::ExitCode;
use std::sync::Arc;
use h3_adventure::{NoAsks, Pos, SearchFog, SearchJumps, SearchMode, SearchStart};
use h3_game::{GameRuleset, GameState};
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{NEVER, NoTrace, Pace, Prize, Travels, generate};
#[allow(dead_code)]
mod cases;
use cases::{SIZES, WATERS, cases, shared_out};

fn main() -> ExitCode {
    let a: Vec<u64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let profile = "base:faithful";
    let (core, part) = compile_with_core(&ORIGINAL_PACKS, profile).unwrap();
    let fixed = "base:strict-fixed";
    let (game_core, adventure) = h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, fixed).unwrap();
    let battle = h3_pack_battle::compile(&[h3_pack_battle::BASE_PACK, h3_pack_battle::AB_PACK, h3_pack_battle::SOD_PACK], fixed).unwrap();
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, fixed).unwrap();
    let game = GameRuleset::new(Arc::new(game_core), Arc::new(adventure), Arc::new(battle), Arc::new(towns)).unwrap();
    let all: Vec<_> = cases(&part, a[0], Some(2)).into_iter().enumerate().filter(|(k, _)| k % a[1] as usize == 0).collect();
    let free = Pace { beats: [u32::MAX; 5], boats: false, pickup: 1, ..Pace::default() };
    let walls = Pace { pickup: 10_000, ..free };
    let shut = Pace { beats: [0; 5], ..walls };
    let out = shared_out(&all, |(id, case)| {
        let Ok(map) = generate(&core, &part, &case.settings(), case.seed, &mut NoTrace) else { return String::new() };
        let bytes = h3_map::generated::write(&map, &core, &part).unwrap();
        let raw = h3_map::read(&h3_map::writer::gzip(&bytes), &h3_map::Limits::default()).unwrap();
        let setup = h3_map::import(&raw, &game).unwrap();
        let mut lines = format!("case {id} {:?} {} L{} {}\n", map.template_name, SIZES[case.size].1, case.levels + 1, WATERS[case.water].1);
        let (w, h, _) = map.cells.size();
        let pos = |i: usize| { let i = i as i32; Pos::new((i % w) as u16, (i / w % h) as u16, (i / (w * h)) as u8) };
        for (what, monsters, pickups) in [("all", true, true), ("no monsters", false, true), ("no pickups", false, false)] {
            let mut s = setup.clone();
            let part_a = game.adventure();
            s.map.objects.retain(|o| {
                let ty = o.object_type.and_then(|t| part_a.object_type(t));
                (monsters || o.monster.is_none()) && (pickups || !ty.is_some_and(|t| t.visit == h3_adventure::Visit::Neighbour && !matches!(t.kind, h3_adventure::ObjectKind::Prison)))
            });
            let state = match GameState::new(&game, &s, 1) { Ok(s) => s, Err(e) => { lines += &format!("  setup {what}: {e}\n"); continue } };
            let t = Travels::new(&map, if monsters { &shut } else if pickups { &walls } else { &free });
            let adv = state.adventure();
            for (k, start) in t.starts.iter().enumerate() {
                let Some(hero) = adv.heroes().iter().find(|h| h.pos == pos(start.cell)) else { lines += "  no hero\n"; continue };
                let ask = SearchStart { player: hero.owner, hero: hero.id, from: hero.pos, boat: false, bound: 0, points: 60_000, mode: SearchMode::Threat, fog: SearchFog::Computer, window: None, jumps: SearchJumps::default(), open: false };
                let found = adv.computer_search_as(game.core(), part_a, &[], (&ask, hero), &NoAsks);
                let (mut same, mut less, mut more, mut only_me, mut only_game, mut none) = (0, 0, 0, 0, 0, 0);
                let mut eg = String::new();
                for site in &t.sites {
                    let mine = if site.when[k] >= 500_000 { NEVER } else { site.when[k] };
                    let theirs = found.node(pos(site.cell)).map(|n| u32::from(n.cost));
                    match (mine, theirs) {
                        (NEVER, None) => none += 1,
                        (NEVER, Some(_)) => { only_game += 1; if eg.len() < 200 { eg += &format!(" G{:?}@{:?}", site.prize, pos(site.cell)); } }
                        (_, None) => { only_me += 1; if eg.len() < 200 { eg += &format!(" M{:?}@{:?}:{mine}", site.prize, pos(site.cell)); } }
                        (m, Some(g)) if m == g => same += 1,
                        (m, Some(g)) if m < g => { less += 1; if eg.len() < 200 { eg += &format!(" {:?}@{:?}:{m}<{g}", site.prize, pos(site.cell)); } }
                        (m, Some(g)) => { more += 1; if eg.len() < 200 { eg += &format!(" {:?}@{:?}:{m}>{g}", site.prize, pos(site.cell)); } }
                    }
                }
                if std::env::var_os("DIG").is_some() {
                    let (w, h, _) = map.cells.size();
                    let mut firsts: Vec<(u32, usize, u32)> = Vec::new();
                    for (i, &m) in t.times[k].iter().enumerate() {
                        let m = if m >= 500_000 { NEVER } else { m };
                        let g = found.node(pos(i)).map_or(NEVER, |n| u32::from(n.cost));
                        let worse = g == NEVER || m > g && m != NEVER;
                        if worse && t.times[k][i] < 500_000 { firsts.push((m.min(g), i, m)); }
                    }
                    firsts.sort_unstable();
                    for &(_, i, m) in firsts.iter().take(2) {
                        let j = i as i32;
                        let (x, y, z) = (j % w, j / w % h, j / (w * h));
                        lines += &format!("    {what} first at {x},{y},{z}: mine {m} game {:?}\n", found.node(pos(i)).map(|n| (n.cost, n.from)));
                        for v in y - 2..=y + 2 {
                            lines += "     ";
                            for u in x - 2..=x + 2 {
                                let Some(c) = map.cells.get(u, v, z) else { lines += " [off]"; continue };
                                let i = ((z * h + v) * w + u) as usize;
                                let class = map.cells.objects_at(u, v, z).first().map(|&o| map.objects.placed()[o as usize].class);
                                let e = if c.tile_data >> 22 & 1 == 1 { format!("{class:?}").replace("Some", "") } else { String::from("-") };
                                lines += &format!(" [{} {}{} {} {}/{:?}]", c.land(), if c.tile_data >> 25 & 1 == 1 { "f" } else { "#" }, e, c.tile >> 26 & 15, t.times[k][i] as i32, found.node(pos(i)).map(|n| n.cost));
                            }
                            lines += "\n";
                        }
                    }
                }
                let _ = Prize::Treasure;
                lines += &format!("  {what} start {k}: same {same} less {less} more {more} only mine {only_me} only game {only_game} neither {none}{eg}\n");
            }
        }
        lines
    });
    for l in out { print!("{l}"); }
    ExitCode::SUCCESS
}
