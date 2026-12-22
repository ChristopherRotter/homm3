//! Tests of the original computer's moves into the fog (ADV-MOV-015, `ADV-QUIRK-89`; E12 T38,
//! design note `E12-design.md` §55): `MoveHero`, `Walk` and the points of a move for a computer's
//! seat and a human's, with the flag on (`faithful`) and off, on foot, over water, in the air and
//! in a boat; what lies on the hidden tile met as on an explored one; the reachable tiles unmoved.

use alloc::sync::Arc;

use h3_heroes::HeroDetails;

use super::*;
use crate::command::{AdventureCommand, AdventureCommandError};
use crate::setup::ObjectSetup;
use crate::testing::{
    FLYING, PEASANT, WATER_WALKING, coasted, hero_at, hero_details, hero_rules, hero_skills,
    movement_rules_with, stream, walks_as_it_moved, world,
};

type Rules = (Ruleset, AdventureRuleset);
type Store = Vec<Arc<HeroDetails>>;

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(1);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// The tiles from (1, 0) to (`x`, 0).
fn row(x: u16) -> Vec<Pos> {
    (1..=x).map(|x| p(x, 0)).collect()
}

/// The store of heroes' details, hero 1 with `skill` at Expert, if any.
fn store(skill: Option<h3_content::SkillId>) -> Store {
    let skills: Vec<_> = skill.map(|skill| (skill, 3)).into_iter().collect();
    vec![Arc::new(hero_details(&[])), Arc::new(hero_details(&skills))]
}

/// The started state of `rows`, red's hero 1 (1300 points, scouting radius 5: the columns 0 to 5
/// of row 0 explored) on (0, 0), red's seat a human's or a computer's.
fn state(rules: &Rules, rows: &[&str], human: bool) -> AdventureState {
    let mut setup = world(rows, 1, vec![hero_at(1, 0, p(0, 0), &[PEASANT])]);
    setup.seats[0].human = human;
    crate::testing::started(rules, &setup).unwrap()
}

/// Red's hero 1's move along `path` with `store`, its answer [`AdventureState::move_points`]'
/// too, its effect the same path's walked; a refused one leaves the state as it was.
fn moved(
    state: &mut AdventureState,
    (core, part): &Rules,
    store: &Store,
    path: &[Pos],
) -> Result<AdventureOutcome, AdventureCommandError> {
    let before = state.clone();
    let from = state.hero(HERO).unwrap().movement;
    let priced = state.move_points((core, part, store), (RED, HERO), path, from);
    let mut events = Vec::new();
    let turn = (RED, Weekday::FIRST, &mut stream());
    let command = AdventureCommand::MoveHero {
        hero: HERO,
        path: path.to_vec(),
    };
    let result = state.apply(core, part, store, turn, &command, &mut events);
    match &result {
        Ok(outcome) => {
            assert!(priced.is_ok());
            let after = (&*state, outcome, &events[..]);
            let whom = (RED, HERO, Weekday::FIRST);
            walks_as_it_moved(&before, (core, part, store), whom, path, after);
        }
        Err(error) => {
            assert_eq!(priced.err(), Some(*error));
            assert!(events.is_empty());
            assert_eq!(*state, before);
        }
    }
    result
}

/// The tiles red's hero 1 may move to by the reachable-tiles query.
fn reached(state: &AdventureState, rules: &Rules, store: &Store) -> Vec<(Pos, u32)> {
    let reach = state.reach(&rules.0, &rules.1, store, HERO).unwrap();
    reach.tiles().collect()
}

// covers: ADV-MOV-015, ADV-MOV-008
#[test]
fn a_computer_s_hero_moves_into_the_fog_and_a_human_s_does_not() {
    // §55 (A-74: `ai_hero_step` 0x42FC50, `hero_move_step` 0x4805E0 and `hero_step_allowed`
    // 0x481BE0 test no explored bit), four ways: a computer's seat with the flag on alone. A
    // walk, a water walk onto the far shore, a flight onto a hidden tile and a boat out at sea,
    // each from the first hidden tile (6, 0) on. The reachable tiles are the human's.
    let unexplored = |step| AdventureCommandError::Unexplored { step };
    let no_stop = |step| AdventureCommandError::NoStop { step };
    // The rows, the skill, aboard or not, the path's end, the points left, the refusal.
    let cases = [
        ("gggggggggggggggg", None, 8, 500, unexplored(5)),
        (
            "g~~~~~~~gggggggg",
            Some(WATER_WALKING),
            8,
            500,
            unexplored(5),
        ),
        ("gBBBBBBBgggggggg", Some(FLYING), 8, 500, no_stop(7)),
        ("gb~~~~~~~~~~~~~~", None, 8, 600, unexplored(4)),
    ];
    for (row_of, skill, to, left, refusal) in cases {
        let rows = [row_of];
        let store = store(skill);
        let aboard = row_of.contains('b');
        for (faithful, human) in [(true, false), (true, true), (false, false), (false, true)] {
            let case = (row_of, faithful, human);
            let rules = hero_rules(faithful);
            let mut state = state(&rules, &rows, human);
            if aboard {
                state.put_aboard(HERO, 0);
            }
            assert!(state.is_explored(RED, p(5, 0)) && !state.is_explored(RED, p(6, 0)));
            let computer = faithful && !human;
            assert_eq!(
                state.computer_moves_into_the_fog(&rules.0, RED),
                computer,
                "{case:?}"
            );
            // The query offers nothing in the fog, and to both seats the same.
            let tiles = reached(&state, &rules, &store);
            assert!(tiles.iter().all(|&(pos, _)| state.is_explored(RED, pos)));
            let mut other = state.clone();
            other.set_human(RED, !human);
            assert_eq!(tiles, reached(&other, &rules, &store), "{case:?}");
            let path = if aboard {
                row(to)[1..].to_vec()
            } else {
                row(to)
            };
            let from = state.hero(HERO).unwrap().movement;
            let reads = (&rules.0, &rules.1, &store[..]);
            let priced = state.move_points(reads, (RED, HERO), &path, from);
            let result = moved(&mut state, &rules, &store, &path);
            if computer {
                let priced = priced.unwrap();
                assert_eq!(priced.left(priced.len() - 1), Some(left), "{case:?}");
                assert_eq!(result, Ok(AdventureOutcome::default()), "{case:?}");
                let hero = state.hero(HERO).unwrap();
                assert_eq!((hero.pos, hero.movement), (p(to, 0), left), "{case:?}");
                assert!(state.is_explored(RED, p(12, 0)));
            } else {
                assert_eq!(result, Err(refusal), "{case:?}");
            }
        }
    }
}

// covers: ADV-MOV-015
#[test]
fn the_seat_as_it_stands_now_decides() {
    // A take-over ends it at once, a hand-over starts it (`docs/06-security.md`): the game's own
    // mark of the seat, whatever the setup's was. A player not in the game never.
    let rules = hero_rules(true);
    let mut state = state(&rules, &["gggggggggggggggg"], false);
    state.set_human(RED, true);
    let refused = Err(AdventureCommandError::Unexplored { step: 5 });
    assert_eq!(moved(&mut state, &rules, &store(None), &row(8)), refused);
    state.set_human(RED, false);
    assert!(moved(&mut state, &rules, &store(None), &row(8)).is_ok());
    for player in [PlayerId::new(1), PlayerId::new(2), PlayerId::new(200)] {
        assert!(!state.computer_moves_into_the_fog(&rules.0, player));
    }
}

// covers: ADV-MOV-015, ADV-MOV-007, ADV-OBJ-003, ADV-MON-006
#[test]
fn what_lies_in_the_fog_is_met_as_on_an_explored_tile() {
    // Checked as if every tile were explored, no further: hidden rock and an object's hidden
    // blocked tile refuse a walk (told as the unexplored tile a human's is), as a step off the map
    // does; a hidden object is visited and a hidden monster's guard attacks, each the path's end.
    let rules = hero_rules(true);
    let on = |rows: &[&str]| state(&rules, rows, false);
    let refused = Err(AdventureCommandError::Unexplored { step: 5 });
    let walker = store(None);
    // Rock, an obstacle, the map's end.
    for (rows, to) in [("gggggg#ggggg", 6), ("ggggggBggggg", 6), ("gggggggg", 8)] {
        let mut state = on(&[rows]);
        assert_eq!(moved(&mut state, &rules, &walker, &row(to)), refused);
        assert!(moved(&mut state, &rules, &walker, &row(to - 1)).is_ok());
    }
    let mut pile = on(&["gggggggPgggg"]);
    assert_eq!(moved(&mut pile, &rules, &walker, &row(8)), refused);
    let visited = moved(&mut pile, &rules, &walker, &row(7)).unwrap();
    assert_ne!(visited, AdventureOutcome::default());
    assert_eq!(pile.hero(HERO).unwrap().pos, p(6, 0));
    let mut guarded = on(&["ggggggggMggg"]);
    assert_eq!(moved(&mut guarded, &rules, &walker, &row(8)), refused);
    let attacked = moved(&mut guarded, &rules, &walker, &row(7)).unwrap();
    assert_ne!(attacked, AdventureOutcome::default());
    assert_eq!(guarded.hero(HERO).unwrap().pos, p(7, 0));
}

// covers: ADV-MOV-015, ADV-MOV-011, ADV-SEA-002, ADV-SEA-003, GAM-BAT-004
#[test]
fn boats_landings_events_and_heroes_in_the_fog_are_met_as_in_sight() {
    // On hidden tiles, a computer's hero as on explored ones, a human's refused before the first:
    // an empty boat boarded, a landing (none onto a coastal tile an event lies on), an event that
    // fires and ends the walk on its tile, another player's hero met in a battle from the tile
    // before.
    let rules = rewards::rules(true);
    let walker = store(None);
    let event = |x: u16| {
        let record = crate::RewardRecord {
            resources: vec![(rewards::GOLD, 100)],
            ..Default::default()
        };
        let holds = Holds::Event(alloc::boxed::Box::new(EventSetup {
            record,
            colours: 1,
            computer: true,
            remove: true,
        }));
        draws::object(&rules, x, "t:event", holds)
    };
    let on = |row_of: &str, event: Option<ObjectSetup>, blue: u16, human: bool| {
        let heroes = vec![
            hero_at(1, 0, p(0, 0), &[PEASANT]),
            hero_at(2, 1, p(blue, 0), &[PEASANT]),
        ];
        let mut setup = coasted(&[row_of], heroes);
        setup.map.objects.extend(event);
        setup.seats[0].human = human;
        crate::testing::started(&rules, &setup).unwrap()
    };
    let unexplored = |step| Err(AdventureCommandError::Unexplored { step });
    for human in [false, true] {
        let mut shore = on("gggggggb~~~~~~~g", None, 15, human);
        let boarded = moved(&mut shore, &rules, &walker, &row(7));
        let sea = "gb~~~~~~gggggggg";
        let mut sailor = on(sea, None, 15, human);
        sailor.put_aboard(HERO, 0);
        let landed = moved(&mut sailor, &rules, &walker, &row(8)[1..]);
        let mut barred = on(sea, Some(event(8)), 15, human);
        barred.put_aboard(HERO, 0);
        let refused = moved(&mut barred, &rules, &walker, &row(8)[1..]);
        assert_eq!(refused, unexplored(4));
        let mut finder = on("gggggggggggggggg", Some(event(7)), 15, human);
        let fired = moved(&mut finder, &rules, &walker, &row(9));
        let mut foe = on("gggggggggggggggg", None, 8, human);
        assert!(!foe.is_explored(RED, p(8, 0)));
        let fought = moved(&mut foe, &rules, &walker, &row(8));
        if human {
            assert_eq!((boarded, landed), (unexplored(5), unexplored(4)));
            assert_eq!((fired, fought), (unexplored(5), unexplored(5)));
            continue;
        }
        let at = |state: &AdventureState| {
            let hero = state.hero(HERO).unwrap();
            (hero.pos, hero.boat)
        };
        assert!(boarded.is_ok() && landed.is_ok());
        assert_eq!(at(&shore), (p(7, 0), Some(0)));
        assert_eq!(at(&sailor), (p(8, 0), None));
        let fired = fired.unwrap();
        assert_eq!(fired.gains, vec![(rewards::GOLD, 100)]);
        assert_eq!((fired.dropped, at(&finder)), (2, (p(7, 0), None)));
        assert!(fought.unwrap().battle.is_some());
        assert_eq!(at(&foe), (p(7, 0), None));
    }
}

// covers: ADV-MOV-015, ADV-MOV-009, ADV-OBJ-004
#[test]
fn a_move_the_explored_rule_takes_stays_as_the_query_offers_it() {
    // The explored rule first: a flight the reachable tiles offer over the fog is a computer's as
    // it is a human's, its course, points and events the same. With `ADV-QUIRK-15` on it passes a
    // hidden chart not visited from above at (8, 1), which no hero enters from above on an
    // explored tile; with it off (the compromise) a hidden rock at (8, 1) cuts it short, where
    // the check as if explored would refuse it. A stop in the fog no query offers is taken by
    // either.
    let fog = "quirk.adventure.computer_moves_into_the_fog";
    let edit = |core: &mut h3_content::ContentPack| {
        core.skills = hero_skills();
        core.profiles[1].quirks.push((fog.into(), true));
    };
    let flyer = store(Some(FLYING));
    let over = [&row(7)[..], &[p(8, 1)], &[p(9, 1), p(10, 1)]].concat();
    for (faithful, below) in [(true, "ggggggggCggggggg"), (false, "gggggggg#ggggggg")] {
        let rules = movement_rules_with(faithful, 16, edit, |_| {});
        let rows = ["gggggggggggggggg", below];
        let on = |human: bool| {
            let far = hero_at(2, 0, p(15, 1), &[PEASANT]);
            let mut setup = world(&rows, 1, vec![hero_at(1, 0, p(0, 0), &[PEASANT]), far]);
            setup.seats[0].human = human;
            crate::testing::started(&rules, &setup).unwrap()
        };
        let (mut computer, mut human) = (on(false), on(true));
        assert!(!computer.is_explored(RED, p(8, 1)) && computer.is_explored(RED, p(10, 1)));
        assert!(computer.computer_moves_into_the_fog(&rules.0, RED));
        let taken = moved(&mut computer, &rules, &flyer, &over);
        assert!(taken.is_ok());
        assert_eq!(taken, moved(&mut human, &rules, &flyer, &over));
        assert_eq!(computer.heroes(), human.heroes());
        let ends = if faithful { p(10, 1) } else { p(5, 0) };
        assert_eq!(computer.hero(HERO).unwrap().pos, ends);
        // A stop in the fog: the computer's alone.
        let (mut computer, mut human) = (on(false), on(true));
        assert!(moved(&mut computer, &rules, &flyer, &row(7)).is_ok());
        assert_eq!(computer.hero(HERO).unwrap().pos, p(7, 0));
        let refused = Err(AdventureCommandError::NoStop { step: 6 });
        assert_eq!(moved(&mut human, &rules, &flyer, &row(7)), refused);
    }
}
