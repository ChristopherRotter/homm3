//! Tests of the computer's fights (E31 T4c) on the build fixture (`build::tests::rules_with`)
//! with a Tavern (the original's 5) in `t:town`'s record and the core's fourth artifact
//! (`t:scroll`, carried only, made no scroll: the original's 3, the Catapult, of no effect, so
//! worth the least, 10, to a player) at a gold cost. Red (a computer) holds T0 and its hero, blue (human unless a test
//! says) T1 and its hero.

use alloc::vec;

use h3_adventure::{BattleStart, Combatant, Defender};
use h3_content::CreatureTypeId;
use h3_contracts::{BattleSide, PlayerId};
use h3_heroes::ArtifactInstance;
use h3_towns::{BuildingDef, BuildingRoles};

use super::*;
use crate::computer::build::tests::{on_day, players, red_hero, rules_with as build_rules};
use crate::computer::objects::tests as fixture;
use crate::computer::start::tests::T1;
use crate::computer::towns::tests::built;
use crate::computer::trades::tests::{RED, T0};
use crate::tests::key;
use crate::{GameRuleset, GameState, HeroArtifactsSetup};

const BLUE: PlayerId = PlayerId::new(1);

/// The fixture's rules (the module's doc), `t:scroll` at `cost` gold.
fn rules(cost: u32) -> GameRuleset {
    build_rules(|core, towns| {
        core.artifacts[3].cost = vec![(key("t:gold"), cost)];
        core.artifacts[3].effects = vec![];
        towns.towns[0].buildings.push(BuildingDef {
            key: "tavern".into(),
            name: "Tavern".into(),
            slot: Some(5),
            original_id: Some(5),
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

/// The game on day 1, T0 with its Tavern when `tavern`, red's hero with `experience` and
/// `carried` scrolls in its backpack, nothing worn; blue human when `blue_human`.
fn game(
    rules: &GameRuleset,
    (experience, carried, tavern): (u32, usize, bool),
    blue_human: bool,
) -> GameState {
    let positions = h3_heroes::positions(rules.core()).len();
    on_day(rules, 1, (0, 0), |s| {
        players(1)(s);
        s.players[1].human = blue_human;
        let mut slots = vec![0, 1, 2, 22, 30, 31];
        if tavern {
            slots.push(5);
        }
        s.towns[0].buildings = built(&slots);
        let hero = &mut s.heroes[0];
        hero.details.experience = Some(experience);
        hero.details.artifacts = Some(HeroArtifactsSetup {
            worn: vec![None; positions],
            backpack: vec![ArtifactInstance::from(ArtifactTypeId::from_raw(3)); carried],
        });
    })
}

/// The retreat facts of red's hero on `state`, the battle at `town`.
fn facts_of(state: &GameState, rules: &GameRuleset, town: Option<TownId>) -> RetreatFacts {
    retreat_facts(state, rules, (RED, RED, red_hero(state)), town)
}

// covers: CPU-ANS-011
#[test]
fn a_computer_heros_facts_are_its_experience_its_artifacts_and_a_tavern_town() {
    let rules = rules(2_001);
    let state = game(&rules, (5_000, 3, true), true);
    assert_eq!(state.hero(red_hero(&state)).unwrap().backpack.len(), 3);
    let facts = RetreatFacts {
        experience: 5_000,
        artifacts: 3_000,
        tavern: true,
        wanted: false,
    };
    assert_eq!(facts_of(&state, &rules, None), facts);
    // The battle's town is no town to be hired again from: T0 is red's only one.
    let besieged = facts_of(&state, &rules, Some(T0));
    assert_eq!((besieged.tavern, besieged.artifacts), (false, 3_000));
    // No Tavern in red's towns.
    let state = game(&rules, (5_000, 3, false), true);
    assert!(!facts_of(&state, &rules, None).tavern);
}

// covers: CPU-ANS-011
#[test]
fn an_artifact_is_worth_its_value_to_the_player_or_half_its_cost_the_larger() {
    // The scroll is worth 10 to red: half its cost counts from 21 gold up, toward zero.
    for (cost, worth) in [(0, 30), (21, 30), (22, 33), (51, 75), (2_001, 3_000)] {
        let rules = rules(cost);
        let state = game(&rules, (0, 3, true), true);
        assert_eq!(facts_of(&state, &rules, None).artifacts, worth, "{cost}");
    }
    let rules = rules(0);
    let state = game(&rules, (0, 0, true), true);
    assert_eq!(facts_of(&state, &rules, None).artifacts, 0);
    // A hero not in the store: nothing known.
    let none = retreat_facts(&state, &rules, (RED, RED, HeroId::new(99)), None);
    assert_eq!(none, RetreatFacts::default());
}

/// The battle of red's hero against blue's on `state`: the setup's retreat facts and leave
/// question of each side, by side.
fn battle(state: &mut GameState, rules: &GameRuleset) -> ([RetreatFacts; 2], [bool; 2]) {
    fought(state, rules, None)
}

/// [`battle`], a siege of `town` at its entrance when one is given.
fn fought(
    state: &mut GameState,
    rules: &GameRuleset,
    town: Option<TownId>,
) -> ([RetreatFacts; 2], [bool; 2]) {
    let adventure = state.adventure();
    let combatant = |owner: PlayerId| {
        let hero = adventure
            .heroes()
            .iter()
            .find(|h| h.owner == owner)
            .unwrap();
        Combatant {
            hero: hero.id,
            owner,
            army: hero.army.clone(),
            formation: hero.formation,
            tactics: hero.tactics,
        }
    };
    let blue = combatant(BLUE);
    let map = adventure.map();
    let entrance = |town| map.objects()[map.town_object(town).unwrap()].entrance(map);
    let start = BattleStart {
        attacker: combatant(RED),
        tile: town
            .map_or_else(|| adventure.hero(blue.hero).map(|h| h.pos), entrance)
            .unwrap(),
        defender: Defender::Hero(blue),
        terrain: h3_content::TerrainId::from_raw(0),
        battlefield: None,
        background: 0,
        attacker_ground: None,
        town,
        newly: h3_adventure::Viewers::NONE,
    };
    state.start_battle(rules, RED, start, &mut vec![]);
    let battle = state.battle(RED).unwrap().state();
    let facts = BattleSide::BOTH.map(|side| h3_battle::computer::retreat_facts(battle, side));
    (facts, battle.leave_question())
}

// covers: GAM-BAT-015
#[test]
fn a_battle_gives_each_computer_sides_hero_its_facts_and_the_leave_question() {
    let rules = rules(2_001);
    let mut state = game(&rules, (5_000, 3, true), true);
    let red = facts_of(&state, &rules, None);
    let (facts, asked) = battle(&mut state, &rules);
    assert_eq!(facts, [red, RetreatFacts::default()]);
    assert_eq!(asked, [true, false]);
    // Blue a computer too: its hero's facts (no Tavern in its towns) and the question.
    let mut state = game(&rules, (5_000, 3, true), false);
    let (facts, asked) = battle(&mut state, &rules);
    assert_eq!(facts[0], red);
    assert!(!facts[1].tavern);
    assert_eq!(asked, [true, true]);
    // Red taken over by a human (GAM-END-009): neither its facts nor its question.
    let mut state = game(&rules, (5_000, 3, true), true);
    let take_over = crate::GameCommand::System(crate::SystemCommand::TakeOver { player: RED });
    crate::apply(
        &mut state,
        &rules,
        crate::Actor::System,
        take_over,
        &mut vec![],
    )
    .unwrap();
    assert_eq!(state.human(RED), Some(true));
    let (facts, asked) = battle(&mut state, &rules);
    assert_eq!(facts, [RetreatFacts::default(); 2]);
    assert_eq!(asked, [false, false]);
}

// covers: GAM-BAT-015
#[test]
fn a_human_sides_facts_are_computed_for_its_host_at_its_decision() {
    // E24 M8 T6c (MCL-Q111 as the user refined it): the battle keeps a human side's default;
    // the query gives its hero's facts as the start gives a computer side's.
    let rules = rules(2_001);
    let mut state = game(&rules, (5_000, 3, true), true);
    assert_eq!(state.battle_retreat_facts(&rules, BLUE), None);
    let red = facts_of(&state, &rules, None);
    let (facts, _) = battle(&mut state, &rules);
    assert_eq!(facts[1], RetreatFacts::default());
    let blue = state.battle_retreat_facts(&rules, BLUE).unwrap();
    assert!(!blue.tavern && blue.experience > 0);
    assert_eq!(state.battle_retreat_facts(&rules, RED), Some(red));
    // Blue a computer: the query's facts are those its battle keeps.
    let mut state = game(&rules, (5_000, 3, true), false);
    let (facts, _) = battle(&mut state, &rules);
    assert_eq!(facts[1], blue);
    assert_eq!(state.battle_retreat_facts(&rules, BLUE), Some(blue));
    // A siege of blue's T1 with a Tavern: the battle's town is no town to be hired again from.
    let state = |rules: &GameRuleset| {
        on_day(rules, 1, (0, 0), |s| {
            players(1)(s);
            s.towns[1].buildings = built(&[0, 1, 2, 5, 22, 30, 31]);
        })
    };
    let mut open = state(&rules);
    battle(&mut open, &rules);
    assert!(open.battle_retreat_facts(&rules, BLUE).unwrap().tavern);
    let mut siege = state(&rules);
    fought(&mut siege, &rules, Some(T1));
    assert!(h3_battle::computer::siege(siege.battle(BLUE).unwrap().state()).is_some());
    assert!(!siege.battle_retreat_facts(&rules, BLUE).unwrap().tavern);
}

// The attacker's split (CPU-ANS-012), on the artifact values' rules (the imp worth 10, the gog
// 40, the cart 50 and a shooter; creatures past them are worth nothing and do not shoot).

const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const CART: CreatureTypeId = CreatureTypeId::from_raw(2);
/// Both heroes' factors 1.
const EVEN: (X87, X87) = (X87::ONE, X87::ONE);

fn split_rules() -> GameRuleset {
    artifacts::tests::rules_of(5, |_| {})
}

/// An army of `stacks` (slot, creature, count).
fn army(stacks: &[(usize, CreatureTypeId, i32)]) -> Army {
    let mut slots = [None; SLOTS];
    for &(slot, creature, count) in stacks {
        slots[slot] = Some((creature, count));
    }
    Army(slots)
}

/// Red's hero's slot `slot`.
fn at(slot: u8) -> At {
    At(Bar::Hero(HERO), slot)
}

fn split_of(
    rules: &GameRuleset,
    own: Army,
    against: &Army,
    factors: (X87, X87),
) -> (Army, Vec<Step>) {
    split(rules, HERO, (own, against), factors)
}

// covers: CPU-ANS-012
#[test]
fn the_split_merges_then_cuts_the_shooters_into_parts_of_five_times_the_strongest() {
    let rules = split_rules();
    // M: 25 gogs, 1 000; the carts merged (300, 15 000) into 3 parts of 5 000; the parts met again
    // in their slots are worth one part each.
    let own = army(&[(0, CART, 200), (1, IMP, 5), (2, CART, 100)]);
    let (after, steps) = split_of(&rules, own, &army(&[(0, GOG, 25)]), EVEN);
    let expected = [(0, CART, 100), (1, IMP, 5), (2, CART, 100), (3, CART, 100)];
    assert_eq!(after, army(&expected));
    assert_eq!(
        steps,
        [
            Step::Move(at(2), at(0)),
            Step::Split(at(0), at(2), 100),
            Step::Split(at(0), at(3), 100),
        ]
    );
    // The enemy factor over the own (0.5): M 500, ten parts of 2 500, held to the free slots' 6.
    let half = (X87::int(2), X87::ONE);
    let (after, steps) = split_of(
        &rules,
        army(&[(0, CART, 300)]),
        &army(&[(0, GOG, 25)]),
        half,
    );
    assert_eq!(
        after.0.iter().flatten().map(|s| s.1).collect::<Vec<_>>(),
        [50; 6]
    );
    assert_eq!(steps.len(), 5);
    // The threshold as a 16-bit word: 5 × 13 110 is 65 550, read as 14, so 1 071 parts, held to
    // 7 of 300 carts: 42, then 43 each and 43 left.
    let (after, _) = split_of(
        &rules,
        army(&[(0, CART, 300)]),
        &army(&[(0, IMP, 1311)]),
        EVEN,
    );
    let counts: Vec<i32> = after.0.iter().flatten().map(|s| s.1).collect();
    assert_eq!(counts, [43, 42, 43, 43, 43, 43, 43]);
}

// covers: CPU-ANS-012
#[test]
fn without_ai_quirk_1_the_threshold_is_read_whole() {
    // Survey §5.5 #37's attacker half: 65 550 whole cuts 300 carts (15 000) into no part; 5 × 6 600
    // (660 imps), 33 000 read as −32 536 with the flag, cuts 3 000 carts (150 000) into none with
    // it and into four parts without.
    let fixed = artifacts::tests::rules_in("t:fixed", 5, |_| {}, |_| {});
    let carts = army(&[(0, CART, 300)]);
    assert_eq!(
        split_of(&fixed, carts, &army(&[(0, IMP, 1311)]), EVEN).0,
        carts
    );
    let many = army(&[(0, CART, 3000)]);
    let imps = army(&[(0, IMP, 660)]);
    assert_eq!(split_of(&split_rules(), many, &imps, EVEN).0, many);
    let (after, steps) = split_of(&fixed, many, &imps, EVEN);
    assert_eq!(
        after,
        army(&[
            (0, CART, 750),
            (1, CART, 750),
            (2, CART, 750),
            (3, CART, 750)
        ])
    );
    assert_eq!(steps.len(), 3);
}

// covers: CPU-ANS-012
#[test]
fn the_others_are_cut_against_enemy_shooters_the_own_shooters_fall_short_of() {
    let rules = split_rules();
    // M 2 000, S 6 000 of three shooters; no own shooter (A 0) and one other stack:
    // k = (3 − 0 + 1) / 2 − 1 = 1 slot, so the 1 000 imps (10 000, five parts of M) in two.
    let carts = army(&[(0, CART, 40), (1, CART, 40), (2, CART, 40)]);
    let (after, steps) = split_of(&rules, army(&[(0, IMP, 1000)]), &carts, EVEN);
    assert_eq!(after, army(&[(0, IMP, 500), (1, IMP, 500)]));
    assert_eq!(steps, [Step::Split(at(0), at(1), 500)]);
    // Two other stacks: k 0, nothing.
    let own = army(&[(0, IMP, 1000), (1, GOG, 10)]);
    assert_eq!(split_of(&rules, own, &carts, EVEN).0, own);
    // Own shooters worth S or more (200 carts, 10 000, one part of 5 M): nothing.
    let own = army(&[(0, IMP, 1000), (1, CART, 200)]);
    assert_eq!(split_of(&rules, own, &carts, EVEN).0, own);
}

// covers: CPU-ANS-012
#[test]
fn the_split_stops_with_no_free_slot_and_never_divides_by_zero() {
    let rules = split_rules();
    // Seven stacks of seven creatures: no free slot, nothing but the merges.
    let seven: Vec<_> = (0..7)
        .map(|i| (i, CreatureTypeId::from_raw(i as u16), 1))
        .collect();
    let own = army(&seven);
    assert_eq!(
        split_of(&rules, own, &army(&[(0, GOG, 25)]), EVEN),
        (own, vec![])
    );
    // An empty enemy army: M 0, no threshold, no part (the original divides by 0).
    let own = army(&[(0, CART, 300)]);
    assert_eq!(split_of(&rules, own, &army(&[]), EVEN).0, own);
    // AI-QUIRK-4: M 65 536 (1 024 gogs worth 64), so 5 M's low half 0, a division by 0 with
    // AI-QUIRK-1; without it the threshold 327 680 whole, which cuts 15 000 into no part either.
    let rich = artifacts::tests::rules_of(5, |pack| pack.creatures[1].info.ai_value = 64);
    assert_eq!(split_of(&rich, own, &army(&[(0, GOG, 1024)]), EVEN).0, own);
    let rich_fixed = artifacts::tests::rules_in(
        "t:fixed",
        5,
        |pack| pack.creatures[1].info.ai_value = 64,
        |_| {},
    );
    assert_eq!(
        split_of(&rich_fixed, own, &army(&[(0, GOG, 1024)]), EVEN).0,
        own
    );
    // A shooter of no count: S 0, and the own shooters' 32-bit sum below it (50 000 000 carts
    // wrap): no division by S.
    let own = army(&[(0, CART, 50_000_000)]);
    assert_eq!(split_of(&rules, own, &army(&[(0, CART, 0)]), EVEN).0, own);
    // The free slots used up by the first shooter: the parts met later are not cut.
    let blockers: Vec<_> = (1..5)
        .map(|i| (i, CreatureTypeId::from_raw(i as u16 + 2), 1))
        .collect();
    let mut stacks = vec![(0, CART, 300)];
    stacks.extend(blockers);
    let (after, steps) = split_of(&rules, army(&stacks), &army(&[(0, GOG, 25)]), EVEN);
    assert_eq!((after.stacks(), steps.len()), (7, 2));
}

// The side a computer hero's move attacks (CPU-ANS-012), on the object value's fixture: red (a
// computer) on (0, 0), blue (human unless a test says) on (2, 2), a garrison on (7, 8) and the
// objects of `objects::tests::OBJECTS`.

/// The shared game with red a computer, blue human when `blue_human`, `edit` made after.
fn sides_game(
    rules: &GameRuleset,
    blue_human: bool,
    edit: impl FnOnce(&mut crate::GameSetup),
) -> GameState {
    fixture::shared(rules, |s| {
        s.players[0].human = false;
        s.players[1].human = blue_human;
        edit(s);
    })
}

/// The object `k` of the shared game owned by `owner`.
fn owned(k: &'static str, owner: Option<PlayerId>) -> impl FnOnce(&mut crate::GameSetup) {
    move |s| s.map.objects[fixture::index(k)].owner = owner
}

// covers: CPU-ANS-012
#[test]
fn the_side_attacked_is_a_human_hero_a_garrison_or_a_mine_of_another_team() {
    let rules = fixture::rules();
    let blue = PlayerId::new(1);
    let state = sides_game(&rules, true, |_| {});
    let hero = state.adventure().hero(HeroId::new(1)).unwrap();
    let side = defending(&state, &rules, RED, hero.pos);
    assert_eq!(side, Some((Army::of(&hero.army), Some(hero.id))));
    // Blue a computer: no human side.
    let state = sides_game(&rules, false, |_| {});
    assert_eq!(defending(&state, &rules, RED, Pos::new(2, 2, 0)), None);
    // Blue's garrison: its army, no hero; neutral, none.
    let garrison = fixture::tile("t:garrison");
    let state = sides_game(&rules, true, owned("t:garrison", Some(blue)));
    let gogs = Army::of(
        state
            .adventure()
            .garrison_army(fixture::index("t:garrison")),
    );
    assert_eq!(defending(&state, &rules, RED, garrison), Some((gogs, None)));
    let state = sides_game(&rules, true, |_| {});
    assert_eq!(defending(&state, &rules, RED, garrison), None);
    // Blue's mine without guards and blue's dwelling: no battle; a plain tile: none.
    let state = sides_game(&rules, true, owned("t:mine", Some(blue)));
    assert_eq!(
        defending(&state, &rules, RED, fixture::tile("t:mine")),
        None
    );
    let state = sides_game(&rules, true, owned("t:hut_dwelling", Some(blue)));
    let dwelling = fixture::tile("t:hut_dwelling");
    assert_eq!(defending(&state, &rules, RED, dwelling), None);
    assert_eq!(defending(&state, &rules, RED, Pos::new(1, 1, 0)), None);
    // Blue's abandoned mine with its drawn guards.
    let mut abandoned = fixture::object(&rules, "t:abandoned", Pos::new(1, 0, 0));
    abandoned.holds = h3_adventure::Holds::Resources(vec![h3_content::ResourceId::from_raw(0)]);
    abandoned.owner = Some(blue);
    let state = fixture::game(&rules, vec![abandoned], |s| {
        s.players[0].human = false;
        s.players[1].human = true;
    });
    let guards = Army::of(&state.adventure().mine_guards(rules.adventure(), 0));
    assert_eq!(
        defending(&state, &rules, RED, Pos::new(1, 0, 0)),
        Some((guards, None))
    );
}

// covers: CPU-ANS-012
#[test]
fn the_side_attacked_at_a_human_town_is_its_upper_bar_or_its_visitor() {
    let rules = rules(0);
    let entrance = |state: &GameState| state.adventure().map().town_entrance(T1).unwrap();
    let garrison = |s: &mut crate::GameSetup| {
        s.towns[1].garrison = Some(vec![h3_towns::GarrisonStack {
            slot: 0,
            creature: h3_towns::GarrisonCreature::Creature(CreatureTypeId::from_raw(0)),
            count: 7,
        }]);
    };
    let state = on_day(&rules, 1, (0, 0), |s| {
        players(1)(s);
        garrison(s);
    });
    let at = entrance(&state);
    let imps = Army(
        state
            .adventure()
            .upper_bar(T1)
            .iter()
            .fold([None; SLOTS], |mut a, s| {
                a[usize::from(s.slot)] = Some((s.creature, 7));
                a
            }),
    );
    assert_eq!(defending(&state, &rules, RED, at), Some((imps, None)));
    // No garrison: the town is taken, no battle.
    let state = on_day(&rules, 1, (0, 0), players(1));
    assert_eq!(defending(&state, &rules, RED, entrance(&state)), None);
    // Blue's hero visiting it: the hero's army after the garrison's merge the siege makes first
    // (TWN-SIE-002, `AdventureState::merged_visitor`): the garrison's seven join its three.
    let imp = CreatureTypeId::from_raw(0);
    let state = on_day(&rules, 1, (0, 0), |s| {
        players(1)(s);
        garrison(s);
        s.heroes[1].pos = at;
        s.heroes[1].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 3)]));
    });
    let hero = state.adventure().hero(HeroId::new(1)).unwrap();
    assert_eq!(hero.pos, at);
    let mut merged = [None; SLOTS];
    merged[0] = Some((imp, 10));
    assert_eq!(
        defending(&state, &rules, RED, at),
        Some((Army(merged), Some(hero.id)))
    );
}

// covers: CPU-ANS-012
#[test]
fn the_split_is_a_computer_attackers_errand_of_merges_splits_and_its_formation() {
    let rules = fixture::rules();
    let imp = CreatureTypeId::from_raw(0);
    let state = sides_game(&rules, true, |s| {
        s.heroes[0].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 5), (GOG, 3), (imp, 4)]));
    });
    let blue = Pos::new(2, 2, 0);
    let errand = before_attack(&state, &rules, (RED, HERO), blue).unwrap();
    assert_eq!(errand.queue.first(), Some(&Step::Move(at(2), at(0))));
    assert!(matches!(errand.routine, Routine::Formation(_)));
    // Against blue's garrison, no hero: the factor 1.
    let state = sides_game(&rules, true, owned("t:garrison", Some(PlayerId::new(1))));
    assert!(before_attack(&state, &rules, (RED, HERO), fixture::tile("t:garrison")).is_some());
    // Red human: no split; no battle with a human side: none.
    let state = fixture::shared(&rules, |s| s.players[1].human = true);
    assert_eq!(state.human(RED), Some(true));
    assert_eq!(before_attack(&state, &rules, (RED, HERO), blue), None);
    let state = sides_game(&rules, false, |_| {});
    assert_eq!(before_attack(&state, &rules, (RED, HERO), blue), None);
}
