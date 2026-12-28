//! Tests of a hero with a patrol from the map (GAM-HER-007; E12 T40, E12's increment 4 design
//! note §61) in the turn's frame: it plays after the free ones, at radius 0 it visits the town it
//! stands on and never moves nor goes in; no command is refused or left out for a patrol, on a
//! computer's or a human's seat under either profile; a hand-over and a take-over leave it as it
//! is; the fair variant keeps to its own heroes'. The planning's own: `plan::tests::patrol`.

use h3_adventure::Patrol;

use super::objects::tests as fixture;
use super::trace::TraceEvent;
use super::*;
use crate::{SystemCommand, Viewer, observe};

const HERO: HeroId = HeroId::new(0);

const fn patrol(centre: Pos, radius: u8) -> Option<Patrol> {
    Some(Patrol { centre, radius })
}

/// A turn of day 1 in the first pass, nothing done yet.
fn first() -> Turn {
    Turn {
        day: 1,
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: Record::default(),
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

// covers: GAM-HER-007, CPU-TRN-003
#[test]
fn a_hero_without_a_patrol_plays_before_one_with_whatever_its_skills() {
    let order = |patrols: [Option<Patrol>; 4]| {
        let (rules, game) = town_game(|setup| {
            for (x, primary) in [(0, 0), (1, 3), (2, 0)] {
                red_hero(setup, Pos::new(x, 3, 0), 1);
                setup.heroes.last_mut().unwrap().details.primary = Some([primary; 4]);
            }
            setup.heroes[0].details.primary = Some([5; 4]);
            // Red's heroes: 0, then 2 to 4 (1 is blue's).
            for (id, patrol) in [0, 2, 3, 4].into_iter().zip(patrols) {
                setup.heroes[id].patrol = patrol;
            }
        });
        let mut turn = first();
        let mut order = Vec::new();
        while let Pick::Hero(hero, alone) = next_hero(&game, &rules, RED, &mut turn) {
            order.push((hero.id.raw(), alone));
            turn.sleep(hero.id);
        }
        order
    };
    let at = Pos::new(0, 0, 0);
    // The least sum first, a tie to the earlier.
    assert_eq!(
        order([None; 4]),
        [(2, false), (4, false), (3, false), (0, true)]
    );
    // Hero 2 and hero 4 (whose radius of 0 makes no difference) after the free ones, among them
    // the same order; the alone flag counts them.
    assert_eq!(
        order([None, patrol(at, 5), None, patrol(at, 0)]),
        [(3, false), (0, false), (2, false), (4, true)]
    );
    // Every one patrolling: the skills' order again.
    assert_eq!(
        order([patrol(at, 1); 4]),
        [(2, false), (4, false), (3, false), (0, true)]
    );
}

// covers: GAM-HER-007, CPU-TRN-004
#[test]
fn a_radius_of_0_ends_the_turn_after_the_visit_of_the_town_it_stands_on() {
    for human in [false, true] {
        let played = |held| {
            let (rules, mut game) = town_game(|setup| {
                setup.players[0].human = human;
                setup.heroes[0].pos = ENTRANCE;
                setup.heroes[0].patrol = held;
            });
            let mut memory = Memory::new();
            memory.record(true);
            let commands = turn(&mut game, &rules, &mut memory);
            let hero = game.adventure().town_hero(T0).map(|hero| hero.id);
            let events = memory.take_record();
            let searches = (events.iter())
                .filter(|event| matches!(event, TraceEvent::Search(_)))
                .count();
            (commands, hero, searches, frame(&mut memory, 1))
        };
        // Free, or patrolling farther: the visit, a search that finds nothing, the garrison step.
        for held in [None, patrol(ENTRANCE, 2)] {
            let (commands, inside, searches, frame) = played(held);
            let end = [open(), heroes(TownHeroChange::Enter), GameCommand::EndTurn];
            assert!(commands.ends_with(&end), "{commands:?}");
            assert_eq!((inside, searches > 0), (Some(HERO), true));
            assert_eq!((frame.asleep, frame.spent), (vec![HERO], vec![]));
        }
        // A radius of 0: the visit still, then its points 0 and its turn over, no selection, no
        // search and no garrison step; not picked again in the second pass.
        let (commands, inside, searches, frame) = played(patrol(ENTRANCE, 0));
        assert!(
            commands.ends_with(&[open(), GameCommand::EndTurn]),
            "{commands:?}"
        );
        assert_eq!((inside, searches), (None, 0));
        assert_eq!(frame.spent, [(HERO, memory::ZEROED)]);
        assert_eq!((frame.asleep, frame.selected.is_none()), (vec![], true));
    }
}

/// The object value fixture's 12 × 12 map in `profile`, red's seat a human's or a computer's, a
/// campfire on (2, 0) and red's hero on (0, 0) with `held`.
fn game_of(profile: &str, human: bool, held: Option<Patrol>) -> (GameRuleset, GameState) {
    let rules = fixture::rules_in(profile);
    let fire = fixture::object(&rules, "t:campfire", Pos::new(2, 0, 0));
    let state = fixture::game(&rules, vec![fire], |setup| {
        setup.players[0].human = human;
        setup.heroes[0].patrol = held;
    });
    (rules, state)
}

// covers: GAM-HER-007
#[test]
fn no_command_is_refused_or_left_out_for_a_patrol() {
    let red = Actor::Player(RED);
    for profile in ["t:faithful", "t:fixed"] {
        for human in [false, true] {
            let (rules, mut still) = game_of(profile, human, patrol(Pos::new(0, 0, 0), 0));
            let (_, mut free) = game_of(profile, human, None);
            // The listing and the hero's moves are a free hero's.
            let listed = crate::legal_commands(&still, &rules, red);
            assert!(!listed.is_empty());
            assert_eq!(listed, crate::legal_commands(&free, &rules, red));
            let moves = crate::legal_moves(&still, &rules, red, HERO).unwrap();
            assert!(moves.tiles().count() > 20);
            assert_eq!(Some(moves), crate::legal_moves(&free, &rules, red, HERO));
            // A move out of it is taken as a free hero's, its events alike.
            let step = fixture::walk(&[Pos::new(1, 0, 0), Pos::new(2, 0, 0)]);
            let told: Vec<Vec<GameEvent>> = [&mut still, &mut free]
                .into_iter()
                .map(|state| {
                    let mut events = Vec::new();
                    apply(state, &rules, red, step.clone(), &mut events).unwrap();
                    events
                })
                .collect();
            assert_eq!(told[0], told[1]);
            assert_eq!(still.adventure().heroes(), free.adventure().heroes());
            // Its patrol where it was: around the tile it left.
            let kept = still.adventure().patrol(HERO);
            assert_eq!(kept, patrol(Pos::new(0, 0, 0), 0));
        }
    }
}

// covers: GAM-HER-007, GAM-END-008, GAM-END-009
#[test]
fn a_hand_over_and_a_take_over_leave_a_patrol_as_it_is() {
    let held = patrol(Pos::new(0, 0, 0), 0);
    let (rules, mut game) = game_of("t:faithful", true, held);
    let system = |game: &mut GameState, command| {
        let command = GameCommand::System(command);
        apply(game, &rules, Actor::System, command, &mut Vec::new()).unwrap();
    };
    let shown = |game: &GameState, viewer| {
        let seen = observe(game, &rules, Viewer::Player(viewer)).adventure;
        let own = seen.hero(HERO)?.own.clone()?;
        Some(own.patrol)
    };
    let choice =
        |game: &GameState| choose(game, &rules, RED, &mut Memory::new(), &mut stream()).unwrap();
    // A human's hero of radius 0 is free to move; whoever plays its seat as the original's
    // computer does keeps it where it stands, before and after the seat changes hands.
    assert_eq!(choice(&game), GameCommand::EndTurn);
    assert_eq!((shown(&game, RED), shown(&game, BLUE)), (Some(held), None));
    system(&mut game, SystemCommand::HandOver { player: RED });
    assert_eq!(game.human(RED), Some(false));
    assert_eq!(game.adventure().patrol(HERO), held);
    assert_eq!(choice(&game), GameCommand::EndTurn);
    assert_eq!((shown(&game, RED), shown(&game, BLUE)), (Some(held), None));
    system(&mut game, SystemCommand::TakeOver { player: RED });
    assert_eq!(game.human(RED), Some(true));
    assert_eq!((shown(&game, RED), shown(&game, BLUE)), (Some(held), None));
    // The person moves it out of its patrol.
    let step = fixture::walk(&[Pos::new(0, 1, 0)]);
    run(&mut game, &rules, RED, step);
    assert_eq!(game.adventure().hero(HERO).unwrap().pos, Pos::new(0, 1, 0));
    // Without one it would have walked to the campfire.
    let (_, free) = game_of("t:faithful", true, None);
    assert_ne!(choice(&free), GameCommand::EndTurn);
}

// covers: GAM-HER-007, CPU-TRN-007
#[test]
fn the_fair_variant_keeps_its_own_heroes_to_their_patrols() {
    let chosen = |held| {
        let (rules, state) = game_of("t:faithful", false, held);
        choose_fair(&state, &rules, RED, &mut Memory::new(), &mut stream()).unwrap()
    };
    let centre = Pos::new(0, 0, 0);
    assert_eq!(chosen(None), chosen(patrol(centre, 40)));
    assert_ne!(chosen(None), GameCommand::EndTurn);
    assert_eq!(chosen(patrol(centre, 0)), GameCommand::EndTurn);
    assert_eq!(chosen(patrol(centre, 1)), GameCommand::EndTurn);
}
