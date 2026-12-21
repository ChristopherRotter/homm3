//! The Castle Gate's answers (E31 T6c2a; CPU-PLN-010) on the town fixture (`town::tests`: a 4 × 4
//! map, red's T0 on (1, 1), T1 on (3, 0), red's hero on T0's entrance) with a Castle Gate in
//! `t:town`'s record (map slot 22, role `castle_gate`): each town's gate as the threat fold and the
//! planning read it, the purse, and the planner's search through the gate.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::search::marks::CASTLE_GATE;
use h3_adventure::search::{GatePurse, GateTown};
use h3_adventure::{Pos, SearchAsks};
use h3_content::{ResourceId, TerrainId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{BuildingDef, BuildingRoles, BuildingsSetup, SlotSet, TownCommand};

use super::{Gates, Threat};
use crate::computer::objects::tests::{Case, play};
use crate::computer::plan::Planner;
use crate::computer::plan::tests::Reads;
use crate::tests::key;
use crate::{Actor, GameCommand, GameRuleset, GameSetup, GameState, legal_commands};

pub(in crate::computer) const RED: PlayerId = PlayerId::new(0);
pub(in crate::computer) const BLUE: PlayerId = PlayerId::new(1);
pub(in crate::computer) const T0: TownId = TownId::new(0);
pub(in crate::computer) const T1: TownId = TownId::new(1);
/// T0's and T1's entrances.
pub(in crate::computer) const T0_ENTRANCE: Pos = Pos::new(1, 1, 0);
pub(in crate::computer) const T1_ENTRANCE: Pos = Pos::new(3, 0, 0);
/// The Castle Gate's map slot.
const GATE_SLOT: u8 = 22;

/// The town fixture's rules with a Castle Gate (slot 22, no requirement) costing `price` gold in
/// `t:town`'s record; the original computer's slips on when `slips` (AI-QUIRK-1,
/// `computer::tests::with_slips`).
pub(in crate::computer) fn gate_rules(price: u32, slips: bool) -> GameRuleset {
    let mut towns = crate::town::tests::town_pack(false);
    for town in &mut towns.towns {
        town.buildings.push(BuildingDef {
            key: "gate".into(),
            name: "Building".into(),
            slot: Some(GATE_SLOT),
            original_id: None,
            supersedes: Vec::new(),
            forbidden_with: None,
            auto_with: Vec::new(),
            requires: Vec::new(),
            cost: (price > 0)
                .then(|| (key("t:gold"), price))
                .into_iter()
                .collect(),
            roles: BuildingRoles {
                castle_gate: true,
                ..BuildingRoles::default()
            },
            war_machine: None,
        });
    }
    let mut core = crate::town::tests::towns_core_pack(false);
    if slips {
        crate::computer::tests::with_slips(&mut core);
    }
    crate::town::tests::rules_with_adventure(core, &towns, |_| ())
}

/// A town's buildings: the gate built or not.
fn gated(built: bool) -> BuildingsSetup {
    let slots = if built {
        SlotSet::EMPTY.with(GATE_SLOT)
    } else {
        SlotSet::EMPTY
    };
    BuildingsSetup::Custom {
        built: slots,
        forbidden: SlotSet::EMPTY,
    }
}

/// The town fixture on `rules` with T0's gate built or not and T1's, T1 owned by `owner`, red a
/// computer player, its hero on T0's entrance and its `gold` gold.
pub(in crate::computer) fn gate_game(
    rules: &GameRuleset,
    towns: (bool, bool),
    owner: PlayerId,
    gold: u32,
) -> GameState {
    gate_game_with(rules, towns, (owner, gold), |_| ())
}

/// [`gate_game`] with `edit` made to the setup.
pub(in crate::computer) fn gate_game_with(
    rules: &GameRuleset,
    (t0, t1): (bool, bool),
    (owner, gold): (PlayerId, u32),
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup = crate::town::tests::towns_setup(rules);
    setup.towns[0].buildings = gated(t0);
    setup.towns[1].buildings = gated(t1);
    setup.map.objects[1].owner = Some(owner);
    setup.heroes[0].pos = T0_ENTRANCE;
    setup.players[0].human = false;
    edit(&mut setup);
    let mut state = GameState::new(rules, &setup, 9).unwrap();
    state.set_resource(RED, ResourceId::from_raw(0), gold);
    state
}

/// Red's planner's gates of `state` with the kept marks `kept`.
fn read(state: &GameState, rules: &GameRuleset, kept: &[TownId]) -> [Option<GateTown>; 3] {
    let gates = Gates::of(state, rules, RED, kept);
    [T0, T1, TownId::new(2)].map(|town| gates.town(town))
}

// covers: CPU-PLN-010
#[test]
fn the_threat_fold_reads_each_gate_built_or_closed() {
    let rules = gate_rules(0, true);
    let state = gate_game(&rules, (true, false), BLUE, 0);
    let gates = Gates::built(&state, &rules);
    let threat = Threat {
        gates: &gates,
        lifted: Some(HeroId::new(3)),
    };
    assert_eq!(threat.castle_gate(T0), Some(GateTown::Built));
    // Never built, however buyable: closed (mode 3 covers no purchase).
    assert_eq!(threat.castle_gate(T1), Some(GateTown::Closed));
    // No such town.
    assert_eq!(threat.castle_gate(TownId::new(2)), None);
    // The hero lifted meanwhile, as given (CPU-WLK-015).
    assert_eq!(threat.lifted(), Some(HeroId::new(3)));
    // Mode 3 asks no fight: 0.
    assert_eq!(threat.fight_answer(T0_ENTRANCE), 0);
    // A record without a gate: none.
    let plain = crate::town::tests::rules_with_adventure(
        crate::town::tests::towns_core_pack(false),
        &crate::town::tests::town_pack(false),
        |_| (),
    );
    let state = gate_game(&plain, (false, false), RED, 0);
    assert_eq!(Gates::built(&state, &plain), Gates::default_of(2));
}

// covers: CPU-PLN-010, CPU-TWN-011
#[test]
fn the_planning_reads_an_own_gate_buyable_where_the_buy_test_allows_it() {
    let rules = gate_rules(1000, true);
    let built = Some(GateTown::Built);
    let (buyable, closed) = (Some(GateTown::Buyable), Some(GateTown::Closed));
    // Red's two towns: T0's built, T1's buyable, the price not read.
    let state = gate_game(&rules, (true, false), RED, 0);
    assert_eq!(read(&state, &rules, &[]), [built, buyable, None]);
    // T1's day's mark kept by the policy (CPU-TWN-011): closed.
    assert_eq!(read(&state, &rules, &[T1]), [built, closed, None]);
    // T1 built in today: closed.
    let mut today = gate_game(&rules, (true, false), RED, 10_000);
    let other = legal_commands(&today, &rules, Actor::Player(RED))
        .into_iter()
        .find(|c| {
            matches!(c, GameCommand::Town(TownCommand::Build { town, building })
                if *town == T1 && building.index() != gate_index(&rules))
        })
        .unwrap();
    play(&mut today, &rules, other);
    assert_eq!(read(&today, &rules, &[]), [built, closed, None]);
    // An ally's (or an enemy's) town: never buyable (TWN-QUIRK-39), a built gate read built.
    for (t1, read_t1) in [(false, closed), (true, built)] {
        let state = gate_game(&rules, (true, t1), BLUE, 0);
        assert_eq!(read(&state, &rules, &[]), [built, read_t1, None]);
    }
}

/// The gate's index in T0's record.
fn gate_index(rules: &GameRuleset) -> usize {
    let state = gate_game(rules, (false, false), RED, 0);
    let record = rules.towns().town(state.towns().get(T0).unwrap().faction());
    let buildings = &record.unwrap().buildings;
    buildings.iter().position(|b| b.roles.castle_gate).unwrap()
}

/// Red's purse of `state` through its planner (the fixture's weights: gold 0.1).
fn purse_of(state: &GameState, rules: &GameRuleset) -> GatePurse {
    let case = Case::new(state, rules);
    Reads::of(&case).red((state, rules), |planner| {
        Gates::of(state, rules, RED, &[]).purse(planner.asking(None).asked)
    })
}

// covers: CPU-PLN-010
#[test]
fn the_purse_counts_the_gate_s_cost_at_most_twice_and_values_it() {
    let rules = gate_rules(1000, true);
    let covers = |gold| purse_of(&gate_game(&rules, (false, false), RED, gold), &rules);
    // The cost's worth: 1 000 gold at the weight 0.1.
    for (gold, count) in [
        (0, 0),
        (999, 0),
        (1000, 1),
        (1999, 1),
        (2000, 2),
        (50_000, 2),
    ] {
        assert_eq!(
            covers(gold),
            GatePurse {
                covers: count,
                value: 100
            },
            "{gold}"
        );
    }
    // A free gate: every cover, worth nothing.
    let free = gate_rules(0, true);
    let state = gate_game(&free, (false, false), RED, 0);
    assert_eq!(
        purse_of(&state, &free),
        GatePurse {
            covers: 2,
            value: 0
        }
    );
}

/// Rock round T1's entrance ((2, 0), (2, 1), (3, 1)): T1 reached through the gate alone.
pub(in crate::computer) fn walled(setup: &mut GameSetup) {
    for at in [2, 6, 7] {
        setup.map.tiles[at].terrain = TerrainId::from_raw(1);
    }
}

/// The planner's search from red's hero (mode 4, the budget 1 000) of `state`: the marks of the
/// node on T1's entrance and its key.
fn through(state: &GameState, rules: &GameRuleset, kept: &[TownId]) -> Option<(u32, i32)> {
    let case = Case::new(state, rules);
    Reads::of(&case).red((state, rules), |planner| {
        let planner = Planner { kept, ..*planner };
        let search = planner.search(1000, planner.asking(None)).unwrap();
        search.node(T1_ENTRANCE).map(|node| (node.marks, node.key))
    })
}

// covers: CPU-PLN-010, CPU-PTH-008
#[test]
fn the_planner_s_search_passes_the_gates_it_reads_and_its_purse_pays_for() {
    let rules = gate_rules(1000, true);
    let gate = |state: &GameState, kept: &[TownId]| {
        through(state, &rules, kept).map(|(marks, key)| (marks & CASTLE_GATE != 0, key))
    };
    let game = |towns, gold| gate_game_with(&rules, towns, (RED, gold), walled);
    // Both built: the jump at no change of the key.
    let both = game((true, true), 0);
    assert_eq!(gate(&both, &[]), Some((true, 0)));
    // T1's buyable with one cover: the jump, its key lowered by the cost's worth (100).
    let one = game((true, false), 1000);
    assert_eq!(gate(&one, &[]), Some((true, -100)));
    // Without a cover, or T1's mark kept: not reached.
    let poor = game((true, false), 999);
    for (state, kept) in [(&poor, &[][..]), (&one, &[T1][..])] {
        assert_eq!(gate(state, kept), None);
    }
    // Both missing: two covers needed, each gate's worth off the key.
    for (gold, jump) in [(1999, None), (2000, Some((true, -200)))] {
        let state = game((false, false), gold);
        assert_eq!(gate(&state, &[]), jump, "{gold}");
    }
    // Unwalled, the dearer key loses to the walk: T1 reached on foot.
    let open = gate_game(&rules, (true, false), RED, 1000);
    assert_eq!(gate(&open, &[]), Some((false, 0)));
}

impl Gates {
    /// `count` towns without a gate, no cost.
    fn default_of(count: usize) -> Self {
        Self {
            towns: vec![None; count],
            cost: Vec::new(),
        }
    }
}

// covers: CPU-PLN-010
#[test]
fn a_town_the_hero_left_by_a_free_jump_is_closed_to_its_planning() {
    // E31 T6g (AI-Q93): the turn's towns its hero left by a free jump close their gates in its own
    // planning, the gate it would leave from or arrive at alike; another hero's leave nothing.
    let rules = gate_rules(1000, false);
    let both = gate_game_with(&rules, (true, true), (RED, 0), walled);
    let case = Case::new(&both, &rules);
    let jumps = |left: &[TownId], by_red: bool| {
        Reads::of(&case).red((&both, &rules), |planner| {
            let hero = planner.on_map().id;
            let by = if by_red {
                hero
            } else {
                HeroId::new(hero.raw() + 1)
            };
            let gated: Vec<(HeroId, TownId)> = left.iter().map(|&town| (by, town)).collect();
            let planner = Planner {
                gated: &gated,
                ..*planner
            };
            let search = planner.search(1000, planner.asking(None)).unwrap();
            search
                .node(T1_ENTRANCE)
                .is_some_and(|node| node.marks & CASTLE_GATE != 0)
        })
    };
    // A town with no gate in the list (an id past the map's) closes nothing.
    assert!(jumps(&[], true) && jumps(&[TownId::new(9)], true));
    for left in [T0, T1] {
        assert!(!jumps(&[left], true), "{left:?}");
        assert!(jumps(&[left], false), "{left:?}");
    }
}
