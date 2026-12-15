//! The quests' defeat records at a battle's end (E12 T16; ADV-QST-008, E12's increment 2 design
//! note §23; `GameState::end_battle`, the original's `adventure_battle_quest_hooks` 0x4AE45A):
//! unless the attacker won, the attacking hero's type for the defender's owner; unless the
//! defender won, the defending hero's type, or with none the monster at the battle's tile, for
//! the attacker's owner. A neutral side records nothing; a battle with no human side records as
//! any other (A-69 fixed, `ADV-QUIRK-78`). The adventure's own records (a monster let go or
//! joined, the first player, a fork): `h3_adventure`'s `state::tests::quest_records`.

use alloc::boxed::Box;

use h3_adventure::{
    AdventureEvent, AdventureEventKind, Holds, Mission, MonsterSetup, ObjectSetup, QuestRecord,
    QuestSetup,
};
use h3_contracts::{Army, BattleOutcome, BattleResult, BattleSide, HeroOutcome};

use super::decisions::{ACCEPT, BLUE, RED, move_hero, play};
use super::mines::fight;
use super::rewards::reward_at;
use super::*;

/// Red's hero 0, an Orrin, at (0, 0) with nine imps; blue's hero 1, a Loner (type 1), at (2, 2).
const RED_HERO: HeroId = HeroId::new(0);
const BLUE_HERO: HeroId = HeroId::new(1);
/// The quests' huts: one for red's hero, one for blue's, one for the monster.
const FOR_RED: Pos = Pos::new(1, 0, 0);
const FOR_BLUE: Pos = Pos::new(3, 0, 0);
const FOR_MONSTER: Pos = Pos::new(3, 1, 0);
/// The wandering monster, object 3: one savage gog beside red's hero.
const MONSTER_AT: Pos = Pos::new(1, 1, 0);
const MONSTER: usize = 3;
/// A tile where nothing stands (a hero-less defender's, a garrison's battle).
const EMPTY: Pos = Pos::new(2, 1, 0);

/// A Seer's Hut at `at` with `mission`, no reward.
fn hut(rules: &GameRuleset, at: Pos, mission: Mission) -> ObjectSetup {
    let holds = Holds::Quest(Box::new(QuestSetup {
        mission,
        deadline: None,
        reward: None,
    }));
    ObjectSetup {
        anchor: at,
        ..reward_at(rules, "t:seer", holds)
    }
}

/// [`setup`] with blue's hero a [`bystander`] at (2, 2), the three huts (objects 0 to 2) and the monster (object
/// 3); both players human or both computers.
fn game(rules: &GameRuleset, humans: bool) -> GameState {
    let mut setup = setup();
    let loner = bystander(BLUE, Pos::new(2, 2, 0));
    setup.heroes[1] = loner;
    setup.players.iter_mut().for_each(|p| p.human = humans);
    let monster = ObjectSetup {
        anchor: MONSTER_AT,
        object_type: rules.adventure().object_type_by_key("t:monster"),
        monster: Some(MonsterSetup {
            creature: Some(CreatureTypeId::from_raw(1)),
            count: 1,
            disposition: 4,
            never_flees: true,
            no_growth: true,
            treasure: vec![],
            artifact: None,
        }),
        ..reward_at(rules, "t:monster", Holds::Nothing)
    };
    setup.map.objects = vec![
        hut(rules, FOR_RED, Mission::DefeatHero(Some(RED_HERO))),
        hut(rules, FOR_BLUE, Mission::DefeatHero(Some(BLUE_HERO))),
        hut(rules, FOR_MONSTER, Mission::DefeatMonster(Some(3))),
        monster,
    ];
    GameState::new(rules, &setup, 7).unwrap()
}

/// The three quests' records: red's hero's, blue's hero's, the monster's.
fn records(state: &GameState) -> [QuestRecord; 3] {
    [0, 1, 2].map(|index| state.adventure().quest(index).unwrap().record)
}

/// An outcome of `result`, one imp left to each side that won, none after a draw.
fn outcome(result: BattleResult, heroes: [bool; 2]) -> BattleOutcome {
    let left = |side: BattleSide| Army {
        stacks: (result.winner() == Some(side))
            .then_some(ArmyStack {
                slot: 0,
                creature: IMP,
                count: 1,
            })
            .into_iter()
            .collect(),
    };
    BattleOutcome {
        result,
        survivors: BattleSide::BOTH.map(left),
        war_machines: [vec![], vec![]],
        stacks: [vec![], vec![]],
        surrender_cost: None,
        heroes: heroes.map(|hero| {
            hero.then(|| HeroOutcome {
                mana: 0,
                learned: vec![],
            })
        }),
        rounds: 1,
    }
}

/// `state` after a battle between the sides of these `owners` and `heroes` at `tile` ended with
/// `result`: the quests' records.
fn ended(
    rules: &GameRuleset,
    state: &GameState,
    (owners, heroes, tile): ([Option<PlayerId>; 2], [Option<HeroId>; 2], Pos),
    result: BattleResult,
) -> [QuestRecord; 3] {
    let mut after = state.clone();
    let outcome = outcome(result, heroes.map(|hero| hero.is_some()));
    after.end_battle(
        rules,
        (owners, heroes, tile),
        None,
        &outcome,
        &mut Vec::new(),
    );
    // A beaten hero off the map stays in the worlds: the quest naming it shows its type.
    world::holds(&after, rules);
    records(&after)
}

// covers: ADV-QST-008
#[test]
fn a_battle_between_heroes_records_each_beaten_type_for_the_other_side_s_owner() {
    let rules = rules();
    let (red, blue) = (QuestRecord::Heroes(0b01), QuestRecord::Heroes(0b10));
    let none = QuestRecord::Heroes(0);
    let untouched = QuestRecord::Monster(None);
    // A battle with no human side records as any other (`ADV-QUIRK-78`).
    for humans in [true, false] {
        let state = game(&rules, humans);
        assert_eq!(records(&state), [none, none, untouched]);
        let tile = state.adventure().hero(BLUE_HERO).unwrap().pos;
        let sides = (
            [Some(RED), Some(BLUE)],
            [Some(RED_HERO), Some(BLUE_HERO)],
            tile,
        );
        // Red's hero attacks blue's: the loser's type for the winner's owner, both after a draw;
        // a retreat or a surrender is the other side's win.
        for (result, expected) in [
            (BattleResult::Victory(BattleSide::Attacker), [none, red]),
            (BattleResult::Victory(BattleSide::Defender), [blue, none]),
            (BattleResult::Draw, [blue, red]),
            (BattleResult::Retreat(BattleSide::Attacker), [blue, none]),
            (BattleResult::Surrender(BattleSide::Defender), [none, red]),
        ] {
            let [for_red, for_blue, monster] = ended(&rules, &state, sides, result);
            assert_eq!([for_red, for_blue], expected, "{humans} {result:?}");
            assert_eq!(monster, untouched);
        }
    }
}

// covers: ADV-QST-008
#[test]
fn a_neutral_side_records_nothing_and_a_hero_less_defender_its_tile_s_monster() {
    let rules = rules();
    let state = game(&rules, true);
    let start = records(&state);
    let none = QuestRecord::Heroes(0);
    // Against the monster: won or drawn, red's; lost or retreated, nothing (neutral).
    let at_monster = ([Some(RED), None], [Some(RED_HERO), None], MONSTER_AT);
    for (result, monster) in [
        (BattleResult::Victory(BattleSide::Attacker), Some(RED)),
        (BattleResult::Draw, Some(RED)),
        (BattleResult::Victory(BattleSide::Defender), None),
        (BattleResult::Retreat(BattleSide::Attacker), None),
    ] {
        let records = ended(&rules, &state, at_monster, result);
        assert_eq!(records, [none, none, QuestRecord::Monster(monster)]);
    }
    // Against blue's hero-less side (a garrison's battle): blue's win records red's type; red's
    // win finds no monster on the tile.
    let garrison = ([Some(RED), Some(BLUE)], [Some(RED_HERO), None], EMPTY);
    let lost = BattleResult::Victory(BattleSide::Defender);
    let records = ended(&rules, &state, garrison, lost);
    assert_eq!(records, [QuestRecord::Heroes(0b10), none, start[2]]);
    let won = BattleResult::Victory(BattleSide::Attacker);
    assert_eq!(ended(&rules, &state, garrison, won), start);
}

// covers: ADV-QST-008, ADV-QST-004
#[test]
fn a_monster_beaten_in_its_battle_lets_its_beater_complete_the_quest() {
    let rules = rules();
    let mut state = game(&rules, true);
    play(&mut state, &rules, RED, move_hero(0, &[MONSTER_AT])).unwrap();
    assert!(state.battle(RED).is_some());
    let events = fight(&mut state, &rules);
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::BattleEnded {
            result: BattleResult::Victory(BattleSide::Attacker),
            ..
        }
    )));
    assert!(state.adventure().is_removed(MONSTER));
    assert_eq!(records(&state)[2], QuestRecord::Monster(Some(RED)));
    // Red's hero visits the monster's hut: met, its question, accepted, completed.
    play(
        &mut state,
        &rules,
        RED,
        move_hero(0, &[MONSTER_AT, EMPTY, FOR_MONSTER]),
    )
    .unwrap();
    assert!(state.has_decision(RED));
    let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::QuestCompleted { .. },
            ..
        })
    )));
    assert!(!state.adventure().quest(2).unwrap().held);
}
