//! Tests of what an agent sees at a goal question (E13 T4): the layout, each block against the
//! game it was read from, at every question of played games, and the player's world of the game
//! giving the same numbers: nothing it may not know.

use std::sync::Arc;

use h3_game::GameSetup;
use proptest::prelude::*;

use super::*;
use crate::adventure::Players;
use crate::computer::tests::{FAITHFUL, MAPS, any_row, gift, random_towns, setup};
use crate::goals::GoalEnv;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HARD: u8 = 2;

type Numbers = Box<[f32; GOAL_OBSERVATION_LEN]>;

fn blank() -> Numbers {
    vec![f32::NAN; GOAL_OBSERVATION_LEN].try_into().unwrap()
}

/// What the asked player of `env` sees.
fn seen(env: &GoalEnv) -> Numbers {
    let mut out = blank();
    assert!(env.observe_into(&mut out));
    out
}

/// Row `row` of a block.
fn row(out: &Numbers, start: usize, features: usize, row: usize) -> &[f32] {
    &out[start + row * features..][..features]
}

/// How many rows of a block hold something; the rows after them are zeros.
fn filled(out: &Numbers, start: usize, features: usize, rows: usize) -> usize {
    let held = |at: &usize| row(out, start, features, *at)[0] == 1.0;
    let filled = (0..rows).take_while(held).count();
    let rest = &out[start + filled * features..start + rows * features];
    assert!(rest.iter().all(|&n| n == 0.0));
    filled
}

/// What the questions of the games showed, by the kind of what a goal is or a row tells: a test
/// of a column that never came up tests nothing.
#[derive(Debug, Default)]
struct Shown {
    monsters: usize,
    towns: usize,
    foes: usize,
    boats: usize,
    open: usize,
    visited: usize,
    guarded: usize,
    armies: usize,
    flagged: usize,
    garrisoned: usize,
    foreign_towns: usize,
    stays: usize,
    lasts: usize,
    lost: usize,
}

/// The open question of `env` as its player sees it, checked against the game, and its world of
/// the game, of another seed, seen the same.
fn check(env: &GoalEnv, shown: &mut Shown) {
    let (state, question) = (&env.state, env.question().unwrap());
    let player = env.asked().unwrap();
    let out = seen(env);
    assert!(out.iter().all(|n| n.is_finite() && n.abs() < 1e8));
    let world = state.world(&FAITHFUL, player, 0x5EED);
    let mut twin = blank();
    encode(&world, &FAITHFUL, player, question, &mut twin);
    // The world's gap (E12 T32, ADV-INF-007; `GameState::world`'s module): it guesses another
    // player's hero's primary skills, which a quick view shows at its top level.
    for at in
        (0..OTHER_ROWS).filter(|&at| row(&out, OTHERS, other::FEATURES, at)[other::SEEN] == 2.0)
    {
        let skills = OTHERS + at * other::FEATURES + other::ATTACK
            ..=OTHERS + at * other::FEATURES + other::KNOWLEDGE;
        twin[skills.clone()].copy_from_slice(&out[skills]);
    }
    let differs = out.iter().zip(twin.iter()).position(|(a, b)| a != b);
    assert_eq!(differs, None, "day {}: {question:?}", state.day());

    let adventure = state.adventure();
    let asked = adventure.hero(question.hero).unwrap();
    let value = |army: &[ArmyStack]| -> f32 {
        let one = |s: &ArmyStack| FAITHFUL.core().creature(s.creature).unwrap().ai_value;
        army.iter().map(|s| (one(s) * s.count) as f32).sum()
    };
    let relative = |pos: Pos| {
        [
            f32::from(pos.x) - f32::from(asked.pos.x),
            f32::from(pos.y) - f32::from(asked.pos.y),
            f32::from(pos.level) - f32::from(asked.pos.level),
        ]
    };

    // The globals.
    assert_eq!(out[global::DAY], state.day() as f32);
    assert_eq!(out[global::WEEKDAY], ((state.day() - 1) % 7 + 1) as f32);
    assert_eq!(out[global::DIFFICULTY], f32::from(adventure.difficulty()));
    let treasury: Vec<f32> = (state.treasury(player).unwrap().iter())
        .map(|&n| n as f32)
        .collect();
    assert_eq!(out[global::TREASURY..global::INCOME], treasury);
    assert_eq!(out[global::ROWS], question.rows() as f32);
    assert_eq!((out[global::ENEMIES], out[global::WIDTH]), (1.0, 36.0));
    let foe = PlayerId::new(1 - player.raw());
    let computers = flag(!env.learners().contains(foe));
    assert_eq!(out[global::COMPUTERS], computers);

    // The own heroes: the asked one first, each once.
    let garrisons = adventure.town_heroes().iter().map(|(_, hero)| hero);
    let own = (adventure.heroes().iter()).chain(garrisons.clone());
    let own = own.filter(|hero| hero.owner == player).count();
    let heroes = filled(&out, HEROES, hero::FEATURES, HERO_ROWS);
    assert_eq!((heroes, out[global::OWN_HEROES]), (own, own as f32));
    let first = row(&out, HEROES, hero::FEATURES, 0);
    assert_eq!(first[hero::DX..=hero::DLEVEL], [0.0; 3]);
    assert_eq!(first[hero::ARMY], value(&asked.army));
    assert_eq!(first[hero::MOVEMENT], asked.movement as f32);
    let details = state.hero(question.hero).unwrap();
    assert_eq!(first[hero::LEVEL], f32::from(details.level));
    assert_eq!(first[hero::TYPE], handle(details.hero_type.raw()));
    for at in 0..heroes {
        let row = row(&out, HEROES, hero::FEATURES, at);
        assert_eq!(row[hero::ASKED], flag(at == 0));
        assert!(row[hero::TYPE] > 0.0 && row[hero::SPEED] > 0.0 && row[hero::MANA_MAX] > 0.0);
        shown.garrisoned += usize::from(row[hero::GARRISON] == 1.0);
    }

    // The other heroes: enemies, each on a hero's tile.
    for at in 0..filled(&out, OTHERS, other::FEATURES, OTHER_ROWS) {
        let row = row(&out, OTHERS, other::FEATURES, at);
        let there = (adventure.heroes().iter())
            .find(|hero| relative(hero.pos) == row[other::DX..=other::DLEVEL])
            .unwrap();
        assert_eq!((there.owner, row[other::ENEMY]), (foe, 1.0));
        assert_eq!(row[other::COMPUTER], computers);
        assert!(row[other::SEEN] < 1.0 || row[other::ARMY] > 0.0);
        shown.foes += 1;
    }

    // The towns: its own first, theirs in full.
    let towns = filled(&out, TOWNS, town::FEATURES, TOWN_ROWS);
    assert_eq!(out[global::SEEN_TOWNS], towns as f32);
    for at in 0..towns {
        let row = row(&out, TOWNS, town::FEATURES, at);
        let own = row[town::OWN] == 1.0;
        assert_eq!(own, at < out[global::OWN_TOWNS] as usize);
        assert!(!own || (row[town::HALL] > 0.0 && row[town::GOLD] > 0.0));
        assert!(own || row[town::HIRE] == 0.0);
        shown.foreign_towns += usize::from(!own);
    }

    // The question's rows: each the question's numbers and what the game has on its tile.
    assert_eq!(
        filled(&out, GOALS, goal::FEATURES, GOAL_ROWS),
        question.rows()
    );
    for at in 0..question.rows() {
        let row = row(&out, GOALS, goal::FEATURES, at);
        let place = match at {
            OWN => question.own.as_ref(),
            STAY => None,
            _ => Some(&question.places[at - PLACES]),
        };
        let Some(place) = place else {
            let choice = flag(question.own.is_none());
            assert_eq!(row[..=goal::STAY], [1.0, choice, 1.0]);
            assert!(row[goal::STAY + 1..].iter().all(|&n| n == 0.0));
            shown.stays += usize::from(at == OWN);
            continue;
        };
        assert_eq!(row[goal::STAY], 0.0);
        let choice = question.own.is_some_and(|own| own.pos == place.pos);
        assert_eq!(row[goal::CHOICE], flag(choice));
        assert_eq!(row[goal::DX..=goal::DLEVEL], relative(place.pos));
        assert_eq!(
            row[goal::COST..=goal::DAYS],
            [place.cost, place.days].map(|n| n as f32)
        );
        for (at, lost, number) in [
            (goal::VALUE, goal::VALUE_LOST, place.value),
            (goal::DANGER, goal::DANGER_LOST, place.danger),
            (goal::FIGHT, goal::FIGHT_LOST, place.fight),
        ] {
            let beaten = number < -500_000_000;
            let kept = if beaten { 0.0 } else { number as f32 };
            assert_eq!((row[at], row[lost]), (kept, flag(beaten)));
            shown.lost += usize::from(beaten);
        }
        shown.lasts += usize::from(row[goal::LAST] == 1.0);
        let hero = (adventure.heroes().iter())
            .find(|hero| hero.pos == place.pos && hero.id != question.hero);
        let object = (adventure.tile_index(place.pos)).and_then(|index| adventure.object(index));
        let kinds = [goal::HERO, goal::BOAT, goal::OPEN].map(|column| row[column]);
        if let Some(hero) = hero {
            assert_eq!((kinds, row[goal::OBJECT]), ([1.0, 0.0, 0.0], 0.0));
            assert_eq!(row[goal::OWN], flag(hero.owner == player));
        } else if adventure.is_empty_boat(place.pos) {
            assert_eq!((kinds, row[goal::OBJECT]), ([0.0, 1.0, 0.0], 0.0));
            shown.boats += 1;
        } else if let Some(object) = object {
            assert_eq!(kinds, [0.0; 3]);
            assert_eq!(row[goal::OBJECT], handle(object.object_type.unwrap().raw()));
            let monster = object.monster.is_some();
            assert!(!monster || row[goal::CREATURE] > 0.0);
            shown.monsters += usize::from(monster);
            shown.guarded += usize::from(!monster && row[goal::COUNT] > 0.0);
            shown.armies += usize::from(
                row[goal::COUNT] == 0.0 && row[goal::TOWN] == 0.0 && row[goal::ARMY] > 0.0,
            );
            shown.towns += usize::from(row[goal::TOWN] == 1.0);
            shown.visited += usize::from(row[goal::VISITED] == 1.0);
            shown.flagged += usize::from(row[goal::ENEMY] == 1.0);
        } else {
            assert_eq!((kinds, row[goal::OBJECT]), ([0.0, 0.0, 1.0], 0.0));
            shown.open += 1;
        }
        // A monster's value is its creature's, times the middle of its count's word.
        if row[goal::CREATURE] > 0.0 && row[goal::COUNT] > 0.0 {
            assert!(row[goal::ARMY] >= row[goal::COUNT], "{row:?}");
        }
    }
}

/// `setup`'s game with `learners` to day `days`, each question answered by `answer` and checked.
fn played(
    setup: GameSetup,
    learners: Players,
    (seed, days): (u64, u32),
    mut answer: impl FnMut(usize) -> usize,
    shown: &mut Shown,
) {
    let mut env = GoalEnv::new(FAITHFUL.clone(), Arc::new(setup), learners, seed, days).unwrap();
    while let Some(question) = env.question() {
        let rows = question.rows();
        check(&env, shown);
        env.step(answer(rows)).unwrap();
    }
    assert_eq!(env.fault(), None);
    let mut out = blank();
    assert!(!env.observe_into(&mut out));
    assert!(out.iter().all(|&n| n == 0.0));
}

#[test]
fn the_layout_is_version_1_s() {
    assert_eq!(GOAL_OBSERVATION_VERSION, 1);
    let features = [
        global::FEATURES,
        hero::FEATURES,
        other::FEATURES,
        town::FEATURES,
        goal::FEATURES,
    ];
    assert_eq!(features, [34, 22, 15, 18, 27]);
    assert_eq!(
        [GLOBALS, HEROES, OTHERS, TOWNS, GOALS],
        [0, 34, 386, 506, 794]
    );
    assert_eq!(GOAL_OBSERVATION_LEN, 4_250);
    // The question's longest list has its rows, and the ruleset's gold is the last resource.
    assert_eq!(GOAL_ROWS, PLACES + 126);
    let gold = FAITHFUL.core().resources().last().unwrap();
    assert_eq!(
        (gold.key.as_str(), RESOURCES),
        ("base:gold", FAITHFUL.core().resources().len())
    );
}

/// More of the committed maps, for what the towns' maps have none of: marks, banks, mines and
/// their guards, map garrisons, boats, dwellings.
const OBJECT_MAPS: [&[u8]; 7] = [
    include_bytes!("../../../../../fixtures/maps/e08-rewards-36.h3m"),
    include_bytes!("../../../../../fixtures/maps/e08-bonuses-36.h3m"),
    include_bytes!("../../../../../fixtures/maps/e08-banks-36.h3m"),
    include_bytes!("../../../../../fixtures/maps/e08-economy-36.h3m"),
    include_bytes!("../../../../../fixtures/maps/e08-garrisons-36.h3m"),
    include_bytes!("../../../../../fixtures/maps/e08-sea-36.h3m"),
    include_bytes!("../../../../../fixtures/maps/e08-dwellings-36.h3m"),
];

fn both() -> Players {
    Players::NONE.with(RED).with(BLUE)
}

#[test]
fn every_question_of_the_town_maps_is_seen_as_the_game_and_as_the_player_s_world_have_it() {
    let mut shown = Shown::default();
    for map in 0..MAPS.len() {
        let rows = any_row(map as u64);
        played(setup(map, HARD), both(), (5, 8), rows, &mut shown);
    }
    let all = [
        shown.monsters,
        shown.towns,
        shown.foes,
        shown.open,
        shown.flagged,
        shown.garrisoned,
        shown.foreign_towns,
        shown.stays,
        shown.lost,
    ];
    assert!(all.iter().all(|&n| n > 0), "{shown:?}");
}

#[test]
fn every_question_of_the_object_maps_is_seen_as_the_game_and_as_the_player_s_world_have_it() {
    let mut shown = Shown::default();
    for (map, seed) in OBJECT_MAPS.into_iter().zip(0..) {
        let raw = h3_map::read(map, &h3_map::Limits::default()).unwrap();
        let setup = h3_map::import(&raw, &FAITHFUL).unwrap();
        played(setup, both(), (seed, 4), |_| OWN, &mut shown);
    }
    let all = [
        shown.monsters,
        shown.visited,
        shown.boats,
        shown.guarded,
        shown.armies,
        shown.lasts,
    ];
    assert!(all.iter().all(|&n| n > 0), "{shown:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    #[test]
    fn two_games_alike_to_a_player_are_seen_alike(
        map in 1..MAPS.len(),
        difficulty in 0_u8..5,
        seed in any::<u64>(),
        days in 1_u32..8,
        learner in 0_u8..2,
        built in proptest::collection::vec(any::<u64>(), 1..6),
        garrisons in proptest::collection::vec(
            proptest::collection::vec((1_u8..=7, any::<bool>(), 1_u32..40), 0..5),
            1..6,
        ),
        gifts in proptest::collection::vec(gift(), 8),
    ) {
        let setup = random_towns(map, difficulty, &built, &garrisons, &gifts);
        prop_assume!(GameState::new(&FAITHFUL, &setup, seed).is_ok());
        let learners = Players::NONE.with(PlayerId::new(learner));
        played(setup, learners, (seed, days), any_row(seed), &mut Shown::default());
    }
}
