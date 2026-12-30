//! The quest log in the game's observation (E12 T17; ADV-QST-011, E12's increment 2 design note
//! §29): a player's visited quests still held, its own and never another's; a quest another
//! player completes leaves the log of every player that visited it. The log's order, facts and
//! the property that no view tells another player's visits or the records: `h3_adventure`'s
//! `state::tests::quest_log`.

use alloc::boxed::Box;

use h3_adventure::{
    Holds, Known, KnownObject, Mission, MissionView, QUEST_VARIANTS, QuestLogEntry, QuestSetup,
    SEER_NAMES,
};

use super::decisions::{ACCEPT, BLUE, DECLINE, RED, move_hero, play, revisit};
use super::rewards::{AT, game, reward_at};
use super::*;

/// What `viewer` sees of the game.
fn seen(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> GameObservation {
    observe(state, rules, Viewer::Player(viewer))
}

// covers: ADV-QST-011, ADV-QST-014
#[test]
fn the_log_shows_the_viewer_s_visited_quests_until_anyone_completes_them() {
    let rules = rules();
    let seer = rules.adventure().object_type_by_key("t:seer").unwrap();
    let holds = Holds::Quest(Box::new(QuestSetup {
        mission: Mission::Player(BLUE),
        deadline: Some(9),
        reward: None,
    }));
    let mut state = game(&rules, reward_at(&rules, "t:seer", holds));
    assert_eq!(seen(&state, &rules, RED).quests, []);
    // Red's hero visits: blue's quest, so red is told the proposal and the hut is in red's log
    // alone; blue's log stays empty (red's visit is in no view of blue's).
    play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
    // Its words are the game's draw (ADV-QST-014), the same in every log below.
    let words = seen(&state, &rules, RED).quests[0].clone();
    assert!(words.variant < QUEST_VARIANTS && words.seer.is_some_and(|seer| seer < SEER_NAMES));
    let logged = QuestLogEntry {
        object_type: seer,
        anchor: AT,
        mission: MissionView::Player(BLUE),
        deadline: Some(9),
        reward: None,
        variant: words.variant,
        seer: words.seer,
        hero: None,
    };
    assert_eq!(
        seen(&state, &rules, RED).quests,
        core::slice::from_ref(&logged)
    );
    assert_eq!(seen(&state, &rules, BLUE).quests, []);
    world::holds(&state, &rules);
    // Red's hero steps off the hut, out of blue's way.
    play(&mut state, &rules, RED, move_hero(0, &[Pos::new(0, 0, 0)])).unwrap();
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    // Blue's hero visits and is asked: declined, the quest is in blue's log too.
    play(
        &mut state,
        &rules,
        BLUE,
        move_hero(1, &[Pos::new(1, 1, 0), AT]),
    )
    .unwrap();
    play(&mut state, &rules, BLUE, DECLINE).unwrap();
    assert_eq!(
        seen(&state, &rules, BLUE).quests,
        core::slice::from_ref(&logged)
    );
    assert_eq!(seen(&state, &rules, RED).quests, [logged]);
    // Blue completes it from where it stands: it leaves both logs, red's too though red was told
    // nothing (the original's).
    play(&mut state, &rules, BLUE, revisit(1)).unwrap();
    play(&mut state, &rules, BLUE, ACCEPT).unwrap();
    assert_eq!(seen(&state, &rules, BLUE).quests, []);
    assert_eq!(seen(&state, &rules, RED).quests, []);
    // Its seer both still know, whose heroes visited it (ADV-QST-014), and their worlds with them.
    for player in [RED, BLUE] {
        let known = seen(&state, &rules, player).adventure.known;
        let hut = KnownObject {
            object_type: seer,
            anchor: AT,
            known: Known::Seer(words.seer.unwrap()),
        };
        assert_eq!(known, [hut]);
    }
    world::holds(&state, &rules);
}

// covers: ADV-QST-011, GAM-HER-006
#[test]
fn a_quest_s_hero_is_told_by_its_id_only_where_the_map_gives_it_a_look() {
    let rules = rules();
    // The tests' Gunner and Sage.
    let [gunner, sage] = [3, 4].map(HeroTypeId::from_raw);
    let told = |mission: Mission, named: bool| {
        let holds = Holds::Quest(Box::new(QuestSetup {
            mission,
            deadline: None,
            reward: None,
        }));
        let mut setup = setup();
        setup.map.objects = vec![reward_at(&rules, "t:seer", holds)];
        setup.heroes[1].hero_type = Some(sage);
        setup.heroes[1].details.look.name = named.then(|| "Ser Bob".into());
        let mut state = GameState::new(&rules, &setup, 7).unwrap();
        play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
        // Red's world tells the same log (E31 T6e4a).
        world::holds(&state, &rules);
        seen(&state, &rules, RED).quests[0].hero
    };
    let blue_s = HeroId::new(1);
    assert_eq!(told(Mission::DefeatHero(Some(blue_s)), true), Some(blue_s));
    assert_eq!(told(Mission::Hero(sage), true), Some(blue_s));
    // No look of its own, a type no hero of the game has, no hero named.
    assert_eq!(told(Mission::DefeatHero(Some(blue_s)), false), None);
    assert_eq!(told(Mission::Hero(gunner), true), None);
    assert_eq!(told(Mission::DefeatHero(None), true), None);
    assert_eq!(told(Mission::Level(9), true), None);
}
