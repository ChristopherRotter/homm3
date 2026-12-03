//! Tests of the scenario's moments inside play (E10 T10b1b; increment 2's design note
//! `E10-design.md` §26, §28): an object visit's end and a map event's test the creatures and
//! resources goals once whatever they opened is over (a rest held below the visit's, on a game
//! whose goal it may meet alone); an artifact a rule gives tests the artifact goal at once, the
//! battle's spoils and the hero screen's changes never; a dwelling's or a mine's flag tests the
//! dwellings or mines goal (the Lighthouses with the mines, D-85).

use std::boxed::Box;

use h3_adventure::{EventSetup, Holds, ObjectKindDef, ObjectSetup, RewardRecord};
use h3_heroes::HeroChange;

use super::decisions::{GOLD, RED, move_hero, play};
use super::rewards::{AT, HERO, answered, reward_at};
use super::*;
use crate::GoalKind;
use crate::state::Moment;

const BLUE: PlayerId = PlayerId::new(1);
const RING: ArtifactTypeId = ArtifactTypeId::from_raw(4);
/// A tile beside none of the others, for an object that only stands there.
const FAR: Pos = Pos::new(3, 3, 0);

fn special(goal: Goal) -> Victory {
    Victory::Special {
        goal,
        standard_also: true,
        computers_too: false,
    }
}

/// [`setup`] (2 000 gold each; red's hero at (0, 0), blue's at (2, 2), two teams) with `objects`
/// and `victory`, built.
fn game(rules: &GameRuleset, objects: Vec<ObjectSetup>, victory: Victory) -> GameState {
    game_with(rules, objects, victory, |_| ())
}

/// [`game`] with `edit` made to the setup.
fn game_with(
    rules: &GameRuleset,
    objects: Vec<ObjectSetup>,
    victory: Victory,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup = setup();
    setup.map.objects = objects;
    setup.victory = victory;
    edit(&mut setup);
    GameState::new(rules, &setup, 7).unwrap()
}

/// An object of type `k` at `anchor`, `owner`'s or neutral.
fn owned(rules: &GameRuleset, k: &str, anchor: Pos, owner: Option<PlayerId>) -> ObjectSetup {
    ObjectSetup {
        anchor,
        owner,
        ..reward_at(rules, k, Holds::Nothing)
    }
}

/// Why the game ended, if it did.
fn why(state: &GameState) -> Option<EndReason> {
    state.result().map(|result| result.why)
}

/// Red's win by `goal`.
fn red_won(goal: GoalKind) -> Option<EndReason> {
    Some(EndReason::Goal { goal, player: RED })
}

// covers: GAM-VIC-006, GAM-DEC-007
#[test]
fn a_visits_test_waits_for_the_decision_it_opened() {
    let rules = rules();
    let rich = |amount| {
        special(Goal::Resources {
            resource: GOLD,
            amount,
        })
    };
    let chest = || reward_at(&rules, "t:chest", Holds::Nothing);
    let gold = answered(Answer::Chest(ChestChoice::Gold));
    // The chest's 1 500 gold reach 3 500: held below the choice, the test meets once it closes.
    let mut met = game(&rules, vec![chest()], rich(3_500));
    play(&mut met, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert!(met.choice(RED).is_some());
    assert_eq!((met.held_rests(), met.latches()), (1, (None, None)));
    // The held test is state: in the hash (its kind 5).
    let mut bare = met.clone();
    bare.drop_rests();
    assert_ne!(met.state_hash(), bare.state_hash());
    play(&mut met, &rules, RED, gold.clone()).unwrap();
    assert_eq!(why(&met), red_won(GoalKind::Resources));
    // One short: tested, not met, the rest gone.
    let mut short = game(&rules, vec![chest()], rich(3_501));
    play(&mut short, &rules, RED, move_hero(0, &[AT])).unwrap();
    play(&mut short, &rules, RED, gold).unwrap();
    assert_eq!((short.held_rests(), short.latches()), (0, (None, None)));
    assert_eq!(short.result(), None);
    // A game whose goal no visit may meet holds nothing.
    for victory in [Victory::Standard, special(Goal::Artifact(RING))] {
        let mut other = game(&rules, vec![chest()], victory);
        play(&mut other, &rules, RED, move_hero(0, &[AT])).unwrap();
        assert_eq!(other.held_rests(), 0, "{victory:?}");
    }
}

// covers: GAM-VIC-006
#[test]
fn an_events_rewards_test_the_resources_goal_after_them() {
    let rules = rules();
    let event = ObjectSetup {
        holds: Holds::Event(Box::new(EventSetup {
            record: RewardRecord {
                resources: vec![(GOLD, 300)],
                ..RewardRecord::default()
            },
            colours: 0b01,
            computer: false,
            remove: true,
        })),
        ..reward_at(&rules, "t:event", Holds::Nothing)
    };
    let goal = |amount| {
        special(Goal::Resources {
            resource: GOLD,
            amount,
        })
    };
    let mut met = game(&rules, vec![event.clone()], goal(2_300));
    play(&mut met, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(why(&met), red_won(GoalKind::Resources));
    let mut short = game(&rules, vec![event], goal(2_301));
    play(&mut short, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!((short.held_rests(), short.result()), (0, None));
}

// covers: GAM-VIC-004
#[test]
fn a_rules_artifact_tests_the_artifact_goal_at_once_the_hero_screens_never() {
    let rules = rules();
    let ring = special(Goal::Artifact(RING));
    // A pickup: met at the step, the game over with it.
    let pickup = reward_at(&rules, "t:artifact", Holds::Artifact(RING.into()));
    let mut picked = game(&rules, vec![pickup], ring);
    play(&mut picked, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(why(&picked), red_won(GoalKind::Artifact));
    // The battle's spoils and the hero screen's changes are untested: held, not latched until
    // the turn's end.
    let add = HeroChange::AddArtifact(RING.into());
    let core = rules.core();
    let mut quiet = game(&rules, vec![], ring);
    quiet.change_hero_untested(core, HERO, Some(RED), add, &mut Vec::new());
    assert_eq!(quiet.latches(), (None, None));
    quiet.moment(&rules, Moment::TurnEnd, RED);
    assert_eq!(quiet.latches(), (Some(RED), None));
    // A rule's gain: tested for the hero's owner; none without one.
    let mut gained = game(&rules, vec![], ring);
    gained.change_hero(core, HERO, None, add, &mut Vec::new());
    assert_eq!(gained.latches(), (None, None));
    gained.change_hero(
        core,
        HERO,
        Some(RED),
        HeroChange::GainExperience(1),
        &mut Vec::new(),
    );
    assert_eq!(gained.latches(), (None, None));
    let mut owned_gain = game(&rules, vec![], ring);
    owned_gain.change_hero(core, HERO, Some(RED), add, &mut Vec::new());
    assert_eq!(owned_gain.latches(), (Some(RED), None));
    // Another goal is not the artifact moment's, whatever the treasury.
    let rich = special(Goal::Resources {
        resource: GOLD,
        amount: 100,
    });
    let mut other = game(&rules, vec![], rich);
    other.change_hero(core, HERO, Some(RED), add, &mut Vec::new());
    assert_eq!(other.latches(), (None, None));
}

// covers: GAM-VIC-013
#[test]
fn a_mines_flag_tests_every_mine_and_lighthouse_of_the_team() {
    let rules = dwellings::rules_edited(5, |_, part| {
        part.object_types.push(entered(
            "t:lighthouse",
            ObjectKindDef::Lighthouse { sea_points: 500 },
        ));
    });
    let mines = special(Goal::Mines);
    let objects = |at: Option<PlayerId>, lighthouse: Option<PlayerId>| {
        vec![
            owned(&rules, "t:mine", AT, at),
            owned(&rules, "t:mine", FAR, Some(RED)),
            owned(&rules, "t:lighthouse", Pos::new(3, 0, 0), lighthouse),
            // A dwelling of another team is not the goal's.
            owned(&rules, "t:hut", Pos::new(0, 3, 0), Some(BLUE)),
        ]
    };
    // The Lighthouse red's: red's flag of the last mine meets it at the step.
    let mut met = game(&rules, objects(None, Some(RED)), mines);
    play(&mut met, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(why(&met), red_won(GoalKind::Mines));
    // A Lighthouse of another team or of none fails it (D-85: the original's mines vector).
    for lighthouse in [Some(BLUE), None] {
        let mut short = game(&rules, objects(None, lighthouse), mines);
        play(&mut short, &rules, RED, move_hero(0, &[AT])).unwrap();
        assert_eq!((short.latches(), short.result()), ((None, None), None));
    }
    // An ally's counts as the team's.
    let ally = |setup: &mut GameSetup| setup.players[1].team = 0;
    let mut allied = game_with(&rules, objects(None, Some(BLUE)), mines, ally);
    play(&mut allied, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(why(&allied), red_won(GoalKind::Mines));
    // Only a mine's flag tests it, for the current player.
    let mut all = game(&rules, objects(Some(RED), Some(RED)), mines);
    for moment in [Moment::DwellingOwner, Moment::TurnEnd, Moment::Visit] {
        all.moment(&rules, moment, RED);
        assert_eq!(all.latches(), (None, None), "{moment:?}");
    }
    all.moment(&rules, Moment::MineOwner, BLUE);
    assert_eq!(all.latches(), (None, None));
    all.moment(&rules, Moment::MineOwner, RED);
    assert_eq!(all.latches(), (Some(RED), None));
}

// covers: GAM-VIC-012
#[test]
fn a_dwellings_flag_tests_every_dwelling_of_the_team() {
    let rules = dwellings::rules();
    let dwellings = special(Goal::Dwellings);
    let objects = |at: Option<PlayerId>, other: Option<PlayerId>| {
        vec![
            owned(&rules, "t:hut", AT, at),
            owned(&rules, "t:hut", FAR, other),
            // A mine of another team is not the goal's.
            owned(&rules, "t:mine", Pos::new(3, 0, 0), Some(BLUE)),
        ]
    };
    let mut met = game(&rules, objects(None, Some(RED)), dwellings);
    play(&mut met, &rules, RED, move_hero(0, &[AT])).unwrap();
    assert_eq!(why(&met), red_won(GoalKind::Dwellings));
    for other in [Some(BLUE), None] {
        let mut short = game(&rules, objects(None, other), dwellings);
        play(&mut short, &rules, RED, move_hero(0, &[AT])).unwrap();
        assert_eq!((short.latches(), short.result()), ((None, None), None));
    }
    // Only a dwelling's flag tests it.
    let mut all = game(&rules, objects(Some(RED), Some(RED)), dwellings);
    for moment in [Moment::MineOwner, Moment::TurnEnd, Moment::Event] {
        all.moment(&rules, moment, RED);
        assert_eq!(all.latches(), (None, None), "{moment:?}");
    }
    all.moment(&rules, Moment::DwellingOwner, RED);
    assert_eq!(all.latches(), (Some(RED), None));
}
