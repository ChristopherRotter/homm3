//! Tests of the hires (E31 T3d) on the build fixture (`build::tests::rules_with`: the gold and
//! the wood weighed 1 and 250 by [`even`], the imp worth 10 and 10 gold) with a Tavern (the
//! original's 5, 500 gold) in `t:town`'s record and every hero type's starting army 2 to 3 imps.
//! Red (a computer) holds T0 at (1, 1) and its hero at (0, 0); blue (human unless a test says) T1
//! at (3, 0) and its hero at (2, 2); both tavern slots hold a hero at the start.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::Patrol;
use h3_adventure::search::marks::REACHED;
use h3_content::{ArtifactTypeId, HeroTypeId};
use h3_towns::{BuildingDef, BuildingRoles, TownCommand};

use super::*;
use crate::command::AdventureSink;
use crate::computer::build::tests::{even, on_day, players, rules_with as build_rules};
use crate::computer::errand::{Errand, Routine};
use crate::computer::memory::{Marks, Memory, Pass};
use crate::computer::start::Record;
use crate::computer::towns::tests::built;
use crate::computer::trades::tests::{RED, T0, drive, run};
use crate::tests::key;
use crate::town::leave::{Leave, leave};
use crate::{GameCommand, GameRuleset, GameSetup, GameState, NoopSink};

const BLUE: PlayerId = PlayerId::new(1);

/// The fixture's rules (see the module's doc).
fn rules() -> GameRuleset {
    rules_by(true)
}

/// [`rules`], with AI-QUIRK-1 when `slips` (without it each slip's fixed side).
fn rules_by(slips: bool) -> GameRuleset {
    build_rules(|core, towns| {
        if !slips {
            crate::computer::tests::without_slips(core);
        }
        for ty in &mut core.heroes {
            ty.army = vec![h3_content::StartingStackDef {
                creature: key("t:imp"),
                count: [2, 3],
            }];
        }
        let record = &mut towns.towns[0];
        record.tavern = vec![(key("t:knight"), 3), (key("t:cleric"), 2)];
        record.buildings.push(BuildingDef {
            key: "tavern".into(),
            name: "Tavern".into(),
            slot: Some(5),
            original_id: Some(TAVERN),
            supersedes: vec![],
            forbidden_with: None,
            auto_with: vec![],
            requires: vec![],
            cost: vec![(key("t:gold"), 500)],
            roles: BuildingRoles {
                tavern: true,
                ..BuildingRoles::default()
            },
            war_machine: None,
        });
    })
}

/// The Tavern's building in `t:town`'s record (the last added).
fn tavern(rules: &GameRuleset) -> BuildingId {
    let record = &rules.towns().towns()[0];
    record.building_by_original_id(TAVERN).unwrap()
}

/// The game on day 1, red given `gold` and 20 wood, at `difficulty`, T0 with its Tavern when
/// `with_tavern`, `edit` made after.
fn hiring_game(
    rules: &GameRuleset,
    (gold, difficulty, with_tavern): (u32, u8, bool),
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    on_day(rules, 1, (gold, 20), |s| {
        players(difficulty)(s);
        let mut slots = vec![0, 1, 2, 22, 30, 31];
        if with_tavern {
            slots.push(5);
        }
        s.towns[0].buildings = built(&slots);
        edit(s);
    })
}

/// Red's turn in its middle's hire with `record`.
fn turn_of(state: &GameState, record: Record) -> Turn {
    Turn {
        day: state.day(),
        pass: Pass::Hire,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record,
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    }
}

/// The hire of red's day on `state` in `turn`, no kept plans.
fn hire_on(state: &GameState, rules: &GameRuleset, turn: &Turn) -> Option<Hire> {
    let plans = Plans::default();
    let hiring = Hiring {
        state,
        rules,
        player: RED,
        turn,
        plans: &plans,
        fog: SearchFog::Computer,
    };
    choice(&hiring)
}

/// Red's tavern slots set to `slots`.
fn set_slots(state: &mut GameState, slots: [Option<HeroTypeId>; 2]) {
    let parts = state.taverns();
    Arc::make_mut(parts.pool).tavern_mut(RED).unwrap().slots = slots;
}

/// The details of the hero in red's tavern `slot` changed by `edit`.
fn edit_offer(state: &mut GameState, slot: usize, edit: impl FnOnce(&mut HeroDetails)) {
    let ty = state.player_tavern(RED).unwrap().slots[slot].unwrap();
    let hero = state.hero_record(ty).unwrap();
    let parts = state.taverns();
    let heroes = Arc::make_mut(parts.heroes);
    edit(Arc::make_mut(&mut heroes[usize::from(hero.raw())]));
}

/// A hire of `slot` at T0, its Tavern built first when `tavern` is some.
fn hire_at(slot: u8, tavern: Option<BuildingId>) -> Hire {
    Hire {
        town: T0,
        tavern,
        slot: Some(slot),
    }
}

/// More heroes of `owner` on `tiles`, of the last knight types (the taverns keep their clerics).
fn more_heroes(s: &mut GameSetup, owner: PlayerId, tiles: &[(u16, u16)]) {
    let types = s.allowed_heroes.len();
    for (i, &(x, y)) in tiles.iter().enumerate() {
        let mut hero = s.heroes[0].clone();
        hero.owner = owner;
        hero.pos = Pos::new(x, y, 0);
        hero.hero_type = HeroTypeId::from_index(types - 1 - i);
        s.heroes.push(hero);
    }
}

// covers: CPU-TWN-012
#[test]
fn a_hire_needs_the_price_and_the_heroes_below_the_limits() {
    let rules = rules();
    assert_eq!(price(&rules), 2_500);
    // Normal: red's one hero, 2 500 gold: the first offer at T0.
    let state = hiring_game(&rules, (2_500, 1, true), |_| {});
    let turn = turn_of(&state, even());
    assert_eq!(hire_on(&state, &rules, &turn), Some(hire_at(0, None)));
    // Less gold than the price: none.
    let poor = hiring_game(&rules, (2_499, 1, true), |_| {});
    assert_eq!(hire_on(&poor, &rules, &turn_of(&poor, even())), None);
    // Easy allows two heroes: red's second, none.
    let two = hiring_game(&rules, (9_000, 0, true), |s| {
        more_heroes(s, RED, &[(2, 0)]);
    });
    assert_eq!(hire_on(&two, &rules, &turn_of(&two, even())), None);
    // Easy: eight heroes of the living computers (red's one, blue's seven) stop red's hire;
    // blue human, its heroes do not count.
    let crowded = |human: bool| {
        hiring_game(&rules, (9_000, 0, true), |s| {
            let tiles = [(2, 0), (0, 1), (2, 1), (3, 1), (0, 3), (1, 3)];
            more_heroes(s, BLUE, &tiles);
            s.players[1].human = human;
        })
    };
    let computers = crowded(false);
    assert_eq!(
        hire_on(&computers, &rules, &turn_of(&computers, even())),
        None
    );
    let human = crowded(true);
    let hired = hire_on(&human, &rules, &turn_of(&human, even()));
    assert_eq!(hired, Some(hire_at(0, None)));
}

// covers: CPU-TWN-012
#[test]
fn the_offer_worth_more_by_its_artifacts_then_by_its_primary_sum() {
    let rules = rules();
    let base = hiring_game(&rules, (9_000, 1, true), |_| {});
    let hire = |state: &GameState| hire_on(state, &rules, &turn_of(state, even()));
    // Equal worth (no artifacts) and equal sums: the first.
    assert_eq!(hire(&base), Some(hire_at(0, None)));
    // The second's artifact (at least 10): the second; one each, a worn one too: the first.
    let mut carried = base.clone();
    edit_offer(&mut carried, 1, |d| {
        d.backpack
            .push(ArtifactInstance::from(ArtifactTypeId::from_raw(20)));
    });
    assert_eq!(hire(&carried), Some(hire_at(1, None)));
    let mut both = carried.clone();
    let worn = ArtifactTypeId::from_raw(21);
    edit_offer(&mut both, 0, |d| {
        let at = h3_heroes::first_position(d, rules.core(), worn).unwrap();
        d.worn[at.0] = Some(ArtifactInstance::from(worn));
    });
    assert_eq!(hire(&both), Some(hire_at(0, None)));
    // Equal worth: the larger primary sum, the first on ties.
    let mut stronger = base.clone();
    edit_offer(&mut stronger, 1, |d| {
        d.primary[0] = d.primary[0].saturating_add(1)
    });
    assert_eq!(hire(&stronger), Some(hire_at(1, None)));
    // No second offer: none (survey §5.5 #25), without AI-QUIRK-1 the first; no first: the second.
    let mut alone = base.clone();
    let [first, second] = alone.player_tavern(RED).unwrap().slots;
    set_slots(&mut alone, [first, None]);
    assert_eq!(hire(&alone), None);
    let fixed = rules_by(false);
    assert_eq!(
        hire_on(&alone, &fixed, &turn_of(&alone, even())),
        Some(hire_at(0, None))
    );
    set_slots(&mut alone, [None, second]);
    assert_eq!(hire(&alone), Some(hire_at(1, None)));
    set_slots(&mut alone, [None, None]);
    assert_eq!(hire(&alone), None);
}

/// The worth of red's offer in `slot` (its artifacts and its imps at 10 gold, the gold weighed
/// 1): what the bar compares.
fn worth_of(state: &GameState, rules: &GameRuleset, slot: u8) -> i32 {
    let turn = turn_of(state, even());
    let plans = Plans::default();
    let hiring = Hiring {
        state,
        rules,
        player: RED,
        turn: &turn,
        plans: &plans,
        fog: SearchFog::Computer,
    };
    let offer = hiring.offered(slot).unwrap();
    let weights = even().weights(rules);
    let heroes = artifacts::players_heroes(state, rules, (&turn.record, &weights), (RED, &[]));
    let artifacts = carried_worth(&heroes, offer.details);
    let imps: u32 = offer.away.0.iter().map(|s| s.count).sum();
    artifacts + i32::try_from(imps * 10).unwrap()
}

// covers: CPU-TWN-013
#[test]
fn the_bar_and_the_towns_score_with_the_taverns_cost_and_the_prospects() {
    let rules = rules();
    // Normal, red with two heroes: the bar 2 x 1 x 2 500 = 5 000 above the offer's worth:
    // with less gold than 5 000 no hire; with 5 000 the hire.
    let two = |gold: u32| {
        hiring_game(&rules, (gold, 1, true), |s| {
            more_heroes(s, RED, &[(2, 0)]);
        })
    };
    let short = two(4_999);
    assert!(worth_of(&short, &rules, 0) < 5_000);
    assert_eq!(hire_on(&short, &rules, &turn_of(&short, even())), None);
    let enough = two(5_000);
    let turn = turn_of(&enough, even());
    assert_eq!(hire_on(&enough, &rules, &turn), Some(hire_at(0, None)));
    // T1 red's too, of `t:town` with its Tavern: the town of the larger prospects (the first on
    // ties), the other's score not above it.
    let towns = hiring_game(&rules, (9_000, 1, true), |s| {
        s.map.objects[1].owner = Some(RED);
        s.towns[1].faction = h3_towns::TownFaction::Fixed(h3_content::FactionId::from_raw(0));
        s.towns[1].buildings = built(&[0, 5, 30]);
    });
    let worth = worth_of(&towns, &rules, 0);
    let turn = turn_of(&towns, even());
    let plans = Plans::default();
    let hiring = Hiring {
        state: &towns,
        rules: &rules,
        player: RED,
        turn: &turn,
        plans: &plans,
        fog: SearchFog::Computer,
    };
    let offer = hiring.offered(0).unwrap();
    let t1 = TownId::new(1);
    let (at0, at1) = (
        prospects(&hiring, &offer, T0),
        prospects(&hiring, &offer, t1),
    );
    let best = if at1 > at0 { (t1, at1) } else { (T0, at0) };
    let chosen = (worth + best.1 > 2_500).then_some(best.0);
    assert_eq!(choice(&hiring).map(|h| h.town), chosen);
    // A hero on T0's entrance: no town to hire in.
    let held = hiring_game(&rules, (9_000, 1, true), |s| {
        s.heroes[0].pos = Pos::new(1, 1, 0);
    });
    assert_eq!(hire_on(&held, &rules, &turn_of(&held, even())), None);
    // No Tavern: the hall offers it and the treasury pays it, so its cost (500 at the gold's
    // weight 1) is taken from the score and the hire builds it first.
    let bare = hiring_game(&rules, (9_000, 1, false), |_| {});
    let turn = turn_of(&bare, even());
    let with_tavern = hire_at(0, Some(tavern(&rules)));
    assert_eq!(hire_on(&bare, &rules, &turn), Some(with_tavern));
    // The day's mark kept on T0 (CPU-TWN-011): the Tavern not offered, no town.
    let mut kept = turn_of(&bare, even());
    kept.marks.kept = vec![T0];
    assert_eq!(hire_on(&bare, &rules, &kept), None);
}

// covers: CPU-TWN-013
#[test]
fn the_hire_builds_the_tavern_then_hires_while_the_gold_pays() {
    let rules = rules();
    let mut state = hiring_game(&rules, (9_000, 1, false), |_| {});
    let slot = state.player_tavern(RED).unwrap().slots[0];
    let errand = Errand::of(Routine::Hire(hire_at(0, Some(tavern(&rules)))));
    let commands = drive(&mut state, &rules, &mut even(), errand);
    assert_eq!(
        commands,
        [
            Step::Build(T0, tavern(&rules)).command(),
            Step::Hire(T0, 0).command(),
        ]
    );
    let hired = state.adventure().town_visitor(T0);
    assert_eq!(hired, slot.and_then(|ty| state.hero_record(ty)));
    // 2 600 gold: 2 100 after the Tavern, below the price: the build alone.
    let mut poor = hiring_game(&rules, (2_600, 1, false), |_| {});
    let errand = Errand::of(Routine::Hire(hire_at(1, Some(tavern(&rules)))));
    let commands = drive(&mut poor, &rules, &mut even(), errand);
    assert_eq!(commands, [Step::Build(T0, tavern(&rules)).command()]);
}

/// A search node of `marks`, `guard` and `key`.
fn node(pos: Pos, (marks, guard, key): (u32, Option<Pos>, i32)) -> SearchNode {
    SearchNode {
        pos,
        marks,
        from: pos,
        guard,
        key,
        danger: 0,
        cost: 0,
        cost2: 0,
        points: 0,
    }
}

// covers: CPU-TWN-014
#[test]
fn the_tally_counts_the_candidates_their_guards_and_the_heroes_reached() {
    let p = |x: u16| Pos::new(x, 0, 0);
    let (g1, g2, g3) = (p(20), p(21), p(22));
    let (h1, h2, h3, h5, h6) = (p(30), p(31), p(32), p(34), p(35));
    let nodes = [
        (p(1), (REACHED, None, 0)),
        (p(2), (REACHED, None, -5)),
        (p(3), (REACHED, Some(g1), -5)),
        (p(4), (REACHED, Some(g1), -1)),
        (p(5), (REACHED, Some(g2), -1)),
        (p(6), (REACHED, Some(g3), -3)),
        (g1, (REACHED, Some(g1), -30)),
        (g2, (0, None, -100)),
        (g3, (REACHED, None, -100)),
        (h1, (REACHED, Some(g2), 0)),
        (h2, (REACHED, None, -8)),
        (h3, (0, None, 50)),
        (h5, (REACHED, Some(g1), 0)),
        (h6, (REACHED, None, 40)),
    ];
    let at = |pos: Pos| {
        let found = nodes.iter().find(|&&(at, _)| at == pos);
        node(pos, found.map_or((0, None, 0), |&(_, n)| n))
    };
    // 1 and 2 whole (no guard behind 2: the fix of survey §5.5 #83); 3 and 4 raise g1 to 10
    // and 15, which is taken once; 5 lowers g2 (not reached) to -50; g1 itself counts whole
    // (its key now 15); h1's own hero's tile keeps 33; 6 raises g3 to -40, taken, adding none.
    let candidates = [
        (p(1), 10, false),
        (p(2), 20, false),
        (p(3), 40, false),
        (p(4), 5, false),
        (p(5), 50, false),
        (g1, 7, false),
        (h1, 33, true),
        (p(6), 60, false),
    ];
    // S = 10 + 20 + 7 + g1's 15 = 52. The heroes: h1 33 less g2's 50, h2 -8, h3 not reached,
    // one on g1 (taken: not reached), h5 0 (g1's 15 not below 0), h6 40: n = 5, M = 40.
    let heroes = [h1, h2, h3, g1, h5, h6];
    assert_eq!(tally(&candidates, at, heroes.into_iter()), (52 + 40) / 5);
    assert_eq!(tally(&[], at, core::iter::empty()), 0);
}

// covers: CPU-TWN-014
#[test]
fn the_prospects_play_the_hire_on_the_policys_copies() {
    let rules = rules();
    let state = hiring_game(&rules, (9_000, 1, true), |_| {});
    let turn = turn_of(&state, even());
    let plans = Plans::default();
    let hiring = Hiring {
        state: &state,
        rules: &rules,
        player: RED,
        turn: &turn,
        plans: &plans,
        fog: SearchFog::Computer,
    };
    let offer = hiring.offered(0).unwrap();
    // From T0's entrance: blue's T1 and blue's hero; red's hero reached (n = 2, M = 0: no
    // candidate at the cost 10 000, beyond the offer's day).
    let prospects = prospects(&hiring, &offer, T0);
    let hero = HeroOnMap {
        id: offer.hero,
        owner: RED,
        pos: Pos::new(1, 1, 0),
        army: offer.away.0.to_vec(),
        formation: offer.away.1,
        tactics: offer.away.2,
        movement: offer.away.3.0,
        boat: None,
        max_movement: offer.away.3.1,
        listed: u32::MAX,
    };
    let fighter = Fighter {
        on_map: &hero,
        details: offer.details,
    };
    let weights = even().weights(&rules);
    let caster = spells::record(&state, &rules, fighter);
    let valued = Valued::with(&state, &rules, (&turn.record, &weights), (fighter, caster));
    let danger = Danger::default();
    let planner = Planner {
        mode: SearchMode::Replan,
        fixed_cost: true,
        ..Planner::new((&state, &rules), &valued, (&turn.record, &danger, false))
    };
    let search = planner.placed_search(PROSPECT_BUDGET, planner.asking(None));
    let (_, candidates) = planner.candidates(&search, &plans, planner.asking(None));
    let at: Vec<Pos> = candidates.iter().filter_map(|c| c.pos).collect();
    assert_eq!(at, [Pos::new(3, 0, 0), Pos::new(2, 2, 0)]);
    assert!(candidates.iter().all(|c| c.cost == 10_000));
    let sum: i32 = candidates.iter().map(|c| c.value).sum();
    assert!(sum > 0);
    assert_eq!(prospects, sum / 2);
    // An own hero's tile: red's at (0, 0), not blue's at (2, 2) nor an empty tile.
    let own = |pos| own_hero_at(&state, &rules, (RED, pos));
    assert!(own(Pos::new(0, 0, 0)));
    assert!(!own(Pos::new(2, 2, 0)) && !own(Pos::new(1, 0, 0)));
    // The values read the treasury the run left: the overlay replaces the game's.
    let caster = spells::record(&state, &rules, fighter);
    let paid = Valued::with(&state, &rules, (&turn.record, &weights), (fighter, caster));
    let paid = paid.paying(vec![7, 8]);
    let asked = towns::Asked {
        hero: &paid,
        record: &turn.record,
    };
    assert_eq!(asked.treasury(), [7, 8]);
}

// covers: CPU-TWN-014, GAM-HER-007
#[test]
fn a_beaten_heros_prospects_lie_inside_the_patrol_it_keeps() {
    // Blue's hero on (2, 2), beaten, in red's first tavern slot (A-78, `ADV-QUIRK-93`): from T0's
    // entrance nothing but blue's T1 on (3, 0), three tiles from its old centre.
    let rules = rules();
    let beaten = HeroId::new(1);
    let of = |radius: Option<u8>| {
        let mut state = hiring_game(&rules, (9_000, 1, true), |s| {
            let centre = s.heroes[1].pos;
            s.heroes[1].patrol = radius.map(|radius| Patrol { centre, radius });
        });
        let (adventure, _) = state.adventure_with_heroes();
        let mut sink = AdventureSink(&mut NoopSink);
        let removed = adventure.remove_hero(rules.core(), (BLUE, beaten), &mut sink);
        leave(&mut state, &rules, &removed.unwrap(), Leave::Gone);
        let ty = state.hero(beaten).unwrap().hero_type;
        let [_, other] = state.player_tavern(RED).unwrap().slots;
        set_slots(&mut state, [Some(ty), other]);
        let turn = turn_of(&state, even());
        let hiring = Hiring {
            state: &state,
            rules: &rules,
            player: RED,
            turn: &turn,
            plans: &Plans::default(),
            fog: SearchFog::Computer,
        };
        let offer = hiring.offered(0).unwrap();
        assert_eq!(offer.hero, beaten);
        prospects(&hiring, &offer, T0)
    };
    let free = of(None);
    assert!(free > 0);
    assert_eq!(of(Some(3)), free);
    assert_eq!((of(Some(2)), of(Some(0))), (0, 0));
}

// covers: CPU-TWN-014
#[test]
fn the_prospects_army_takes_the_garrison_and_buys_with_the_treasury() {
    let rules = rules();
    let weights = even().weights(&rules);
    let imp = h3_content::CreatureTypeId::from_raw(0);
    let gog = h3_content::CreatureTypeId::from_raw(1);
    let stack = |slot, creature, count| ArmyStack {
        slot,
        creature,
        count,
    };
    let offers = vec![armies::Offer {
        creature: imp,
        count: 5,
        free: false,
    }];
    let mut plan = Plan::new(&rules, &weights, offers);
    let army = [stack(0, imp, 3)];
    let shown = [stack(2, gog, 2)];
    let (led, left) = plan.prospect((&army, &shown), vec![100, 0], (&[], 0, 4));
    let stacks = led.to_stacks();
    // The gogs forced into the imps' slot (a swap: their worth 80 at the advantage 4 / 40), the
    // imps taken back but one (the shown army keeps a stack), the formation (the slower gogs
    // first); then five imps bought for 50 gold. Without the shown army only the five imps.
    assert_eq!(stacks, [stack(0, gog, 2), stack(1, imp, 7)]);
    assert_eq!(left, [50, 0]);
    let mut alone = Plan::new(&rules, &weights, plan.offers.clone());
    alone.offers[0].count = 5;
    let (led, left) = alone.prospect((&army, &[]), vec![100, 0], (&[], 0, 4));
    assert_eq!(led.to_stacks(), [stack(0, imp, 8)]);
    assert_eq!(left, [50, 0]);
}

// covers: CPU-TWN-012, CPU-TRN-002
#[test]
fn the_middle_hires_after_its_builds() {
    let rules = rules();
    // T0's Marketplace too: the gifts' window, no ally to give to.
    let mut state = hiring_game(&rules, (9_000, 1, true), |s| {
        s.towns[0].buildings = built(&[0, 1, 2, 5, 14, 22, 30, 31]);
    });
    let mut turn = turn_of(&state, even());
    turn.pass = Pass::First;
    turn.asleep = vec![HeroId::new(0)];
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    let mut rng = h3_kernel::Rng::for_stream(9, h3_kernel::StreamId::AGENT);
    let mut commands = Vec::new();
    // The middle's recruits and build, its hire, then the hired hero's walk to blue's hero: the
    // battle, which red's battle seat plays.
    while let Some(command) = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng) {
        run(&mut state, &rules, command.clone());
        commands.push(command);
    }
    let hired = |c: &GameCommand| matches!(c, GameCommand::Town(TownCommand::Hire { town, .. }) if *town == T0);
    let built = |c: &GameCommand| matches!(c, GameCommand::Town(TownCommand::Build { .. }));
    let hire = commands.iter().position(hired);
    assert!(hire.is_some(), "{commands:?}");
    assert!(commands.iter().rposition(built) < hire, "{commands:?}");
}

// covers: CPU-TRN-005, CPU-TWN-013
#[test]
fn the_memory_holds_a_hire_and_refuses_any_other_bytes() {
    let rules = rules();
    let state = hiring_game(&rules, (9_000, 1, false), |_| {});
    for hire in [
        hire_at(1, Some(tavern(&rules))),
        hire_at(0, None),
        Hire {
            town: T0,
            tavern: None,
            slot: None,
        },
    ] {
        let mut turn = turn_of(&state, even());
        turn.errand = Some(Errand::of(Routine::Hire(hire.clone())));
        let mut memory = Memory::new();
        let _ = memory.turn_of(state.day(), |_| turn, |_| true);
        let bytes = memory.encode();
        assert_eq!(Memory::decode(&bytes), Ok(memory), "{hire:?}");
        for end in 0..bytes.len() {
            assert!(Memory::decode(&bytes[..end]).is_err(), "{end}");
        }
        let mut out = Vec::new();
        Errand::of(Routine::Hire(hire.clone())).encode(&mut out);
        let at = bytes.len() - crate::computer::errand::tests::TAIL - out.len();
        // The queue's count (4), the routine's tag, the town (2), the Tavern's flag, then its
        // building or the slot's flag.
        let refused = |offset: usize, value: u8| {
            let mut edited = bytes.clone();
            edited[at + offset] = value;
            assert!(Memory::decode(&edited).is_err(), "{offset}: {value}");
        };
        refused(4, 7);
        refused(7, 2);
        if hire.tavern.is_some() {
            refused(8, 64);
            refused(9, 2);
            refused(10, 2);
        } else if hire.slot.is_some() {
            refused(8, 2);
            refused(9, 2);
        }
    }
}
