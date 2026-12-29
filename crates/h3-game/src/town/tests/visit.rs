//! Tests of the town's buildings a hero visits (E09 T67a, design note `E09-design.md` §121 call 1,
//! §123, §124; TWN-STB-001, TWN-ONC-001): at the opening, the visit's end, a build and a hire, for
//! each hero (the garrison hero, then the visitor; the hired hero alone) the Stables' points under
//! the part's Stables' week mark and the building visited once's gain under the town's mark, each
//! once, told to the hero's owner; an ally's heroes take them too; the opening listed only while
//! one would give; since E09 T90b none of them at a switch (TWN-GLD-005). On [`super::learn`]'s
//! game with the Stables (map slot 19) and a building visited once (slot 20) in `t:town`'s record
//! and a Stables `t:stables` (400 points) in the adventure part.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{
    AdventureCommand, AdventureEventKind, AdventurePack, ObjectKindDef, ObjectTypeDef, Pos, Visit,
};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::HeroChange;
use h3_towns::{
    BuildingDef, BuildingRoles, PrimarySkill, SlotSet, TownCommand, TownEventSetup, TownHeroChange,
    VisitPrimary,
};

use super::command::{BLUE, RED, T0, T1, end_turn, run};
use super::learn::{
    BLUE_HERO, ENTRANCE, GUILD_SLOT, RED_HERO, T1_ENTRANCE, TAVERN_SLOT, VORTEX_SLOT, allied_setup,
    building, game, next_day, rules_with, setup, step, town_command,
};
use crate::tests::key;
use crate::{Actor, GameCommand, GameEvent, GameRuleset, GameState, Manage};

/// The map slots of the Stables and of the building visited once.
const STABLES_SLOT: u8 = 19;
const ONCE_SLOT: u8 = 20;

/// The Wall of Knowledge's role: Knowledge +1.
const WALL: VisitPrimary = VisitPrimary {
    skill: PrimarySkill::Knowledge,
    amount: 1,
};

/// The learning tests' rules with the Stables and a building visited once of `once` in
/// `t:town`'s record, and the adventure part's Stables when `stables`.
fn rules(once: impl FnOnce(&mut BuildingRoles), stables: bool) -> GameRuleset {
    let def = |k: &str, slot, roles| BuildingDef {
        key: k.into(),
        name: "Building".into(),
        slot: Some(slot),
        original_id: None,
        supersedes: Vec::new(),
        forbidden_with: None,
        auto_with: Vec::new(),
        requires: Vec::new(),
        cost: Vec::new(),
        roles,
        war_machine: None,
    };
    let mut roles = BuildingRoles::default();
    once(&mut roles);
    let more = |buildings: &mut Vec<BuildingDef>| {
        buildings.extend([
            def(
                "stables",
                STABLES_SLOT,
                BuildingRoles {
                    stables: true,
                    ..BuildingRoles::default()
                },
            ),
            def("once", ONCE_SLOT, roles),
        ]);
    };
    let adventure = |pack: &mut AdventurePack| {
        if stables {
            pack.object_types.push(ObjectTypeDef {
                key: key("t:stables"),
                name: "Stables".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: true,
                kind: ObjectKindDef::Stables {
                    points: 400,
                    from: key("t:imp"),
                    to: key("t:gog"),
                },
            });
        }
    };
    rules_with(|_| {}, more, adventure)
}

/// [`rules`] with the Wall of Knowledge and the part's Stables.
fn wall_rules() -> GameRuleset {
    rules(|r| r.visit_primary = Some(WALL), true)
}

fn open(town: TownId) -> GameCommand {
    town_command(TownCommand::Open { town })
}

/// Whether red's legal commands list `town`'s opening.
fn listed(rules: &GameRuleset, game: &GameState, town: TownId) -> bool {
    crate::legal_commands(game, rules, Actor::Player(RED)).contains(&open(town))
}

/// The primary skills and the experience `events` give, as (owner, hero, change) in order.
fn gains(events: &[GameEvent]) -> Vec<(PlayerId, HeroId, HeroChange)> {
    events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::HeroChanged {
                player,
                hero,
                change: change @ (HeroChange::GainPrimary(_) | HeroChange::GainExperience(_)),
            } => Some((player, hero, change)),
            _ => None,
        })
        .collect()
}

/// The heroes whose movement `events` tell, in order.
fn moved(events: &[GameEvent]) -> Vec<(HeroId, u32)> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Adventure(e) => match e.kind {
                AdventureEventKind::MovementChanged {
                    hero, max_movement, ..
                } => Some((hero, max_movement)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// `hero`'s day's maximum, on the map or in a garrison.
fn max_movement(game: &GameState, hero: HeroId) -> u32 {
    let adventure = game.adventure();
    adventure
        .hero(hero)
        .or_else(|| adventure.garrisoned(hero).map(|(_, on)| on))
        .unwrap()
        .max_movement
}

// covers: TWN-STB-001, TWN-EVT-001, TWN-EVT-003
#[test]
fn day_1_s_event_s_stables_are_told_to_the_visitor_s_owner_at_the_start() {
    // E24 M7 R6: a town event of day 1 that builds the Stables and the Wall gives red's visitor
    // both inside the build; the start's events tell them as day 2's turn start does, the points
    // and the week mark last (`OwnHeroes::tell`'s).
    let rules = wall_rules();
    let on = |day: u16| {
        let mut setup = setup(&rules, &[]);
        setup.towns[0].events = vec![TownEventSetup {
            players: vec![RED],
            human: true,
            computer: false,
            first_day: day,
            interval: 0,
            resources: Vec::new(),
            buildings: SlotSet::EMPTY.with(STABLES_SLOT).with(ONCE_SLOT),
            creatures: vec![0; 7],
        }];
        setup
    };
    let first = GameState::new(&rules, &on(1), 9).unwrap();
    let start = first.start_events();
    let points = max_movement(&game(&rules, &on(2)), RED_HERO);
    assert_eq!(gains(start), [(RED, RED_HERO, KNOWLEDGE)]);
    assert_eq!(moved(start), [(RED_HERO, points + 400)]);
    assert_eq!(max_movement(&first, RED_HERO), points + 400);
    let stables = rules.adventure().object_type_by_key("t:stables").unwrap();
    let mark = GameEvent::Adventure(h3_adventure::AdventureEvent {
        kind: AdventureEventKind::TimedMarkChanged {
            hero: RED_HERO,
            object_type: stables,
            held: true,
        },
        seen_by: h3_adventure::Viewers::NONE.with(RED),
    });
    // Last, since E24 L5, the mark of the town's building it visited once.
    let [.., told, last] = start else {
        panic!("{start:?}");
    };
    assert_eq!(told, &mark);
    assert!(matches!(
        last,
        GameEvent::Adventure(h3_adventure::AdventureEvent {
            kind: AdventureEventKind::HeroMarked { hero: RED_HERO, .. },
            ..
        })
    ));
    // Day 2's of the same event: its turn start's events are the same.
    let mut later = game(&rules, &on(2));
    assert!(later.start_events().is_empty());
    let events = next_day(&rules, &mut later);
    let turn = |e: &GameEvent| *e == GameEvent::TurnStarted { player: RED };
    let at = events.iter().position(turn).unwrap();
    assert_eq!(start, &events[at + 1..]);
}

/// The Knowledge +1 of the Wall.
const KNOWLEDGE: HeroChange = HeroChange::GainPrimary([0, 0, 0, 1]);

// covers: TWN-STB-001, TWN-ONC-001, TWN-GLD-006
#[test]
fn an_opening_gives_the_visitor_the_stables_and_the_wall_once_listed_until_then() {
    let rules = wall_rules();
    let mut game = game(&rules, &setup(&rules, &[STABLES_SLOT, ONCE_SLOT]));
    let (points, knowledge) = (
        max_movement(&game, RED_HERO),
        game.hero(RED_HERO).unwrap().primary[3],
    );
    assert!(!game.adventure().holds_town_mark(T0, RED_HERO));
    assert!(listed(&rules, &game, T0));
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    assert_eq!(gains(&events), [(RED, RED_HERO, KNOWLEDGE)]);
    assert_eq!(moved(&events), [(RED_HERO, points + 400)]);
    assert_eq!(game.hero(RED_HERO).unwrap().primary[3], knowledge + 1);
    let on = game.adventure().hero(RED_HERO).unwrap();
    assert_eq!((on.movement, on.max_movement), (points + 400, points + 400));
    assert!(game.adventure().holds_town_mark(T0, RED_HERO));
    let stables = rules.adventure().object_type_by_key("t:stables").unwrap();
    assert_eq!(game.adventure().visit_marks(RED_HERO).timed(), [stables]);
    // Both marks held: not listed, an opening accepted and changing nothing.
    assert!(!listed(&rules, &game, T0));
    let hash = game.state_hash();
    assert_eq!(run(&rules, &mut game, RED, open(T0)).unwrap(), []);
    assert_eq!(game.state_hash(), hash);
    // A new week clears the Stables' mark (the week's land points kept to day 7): listed again,
    // the Stables again, the Wall never again.
    for _ in 0..7 {
        next_day(&rules, &mut game);
    }
    assert!(game.adventure().visit_marks(RED_HERO).timed().is_empty());
    assert!(listed(&rules, &game, T0));
    let points = max_movement(&game, RED_HERO);
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    assert_eq!(gains(&events), []);
    assert_eq!(moved(&events), [(RED_HERO, points + 400)]);
}

// covers: TWN-GLD-005, TWN-STB-001, TWN-ONC-001
#[test]
fn a_switch_teaches_but_visits_no_building() {
    let rules = wall_rules();
    let slots = [GUILD_SLOT, STABLES_SLOT, ONCE_SLOT, VORTEX_SLOT];
    let mut game = game(&rules, &setup(&rules, &slots));
    game.set_mana(RED_HERO, 0);
    let (points, knowledge) = (
        max_movement(&game, RED_HERO),
        game.hero(RED_HERO).unwrap().primary[3],
    );
    let switch = town_command(TownCommand::Switch { town: T0 });
    let mut opened = game.clone();
    // The placed visitor learns the guild's spell and nothing else (E09 T90b, design §168.3): no
    // Vortex, no Stables, no Wall, no mark.
    let events = run(&rules, &mut game, RED, switch).unwrap();
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(matches!(
        events[0],
        GameEvent::HeroChanged {
            player: RED,
            hero: RED_HERO,
            change: HeroChange::LearnSpell(_),
        }
    ));
    let hero = game.hero(RED_HERO).unwrap();
    assert_eq!((hero.mana, hero.primary[3]), (0, knowledge));
    assert_eq!(max_movement(&game, RED_HERO), points);
    assert!(!game.adventure().holds_town_mark(T0, RED_HERO));
    assert!(game.adventure().visit_marks(RED_HERO).timed().is_empty());
    assert!(game.towns().get(T0).unwrap().vortex());
    // The opening on the same state gives them all.
    let events = run(&rules, &mut opened, RED, open(T0)).unwrap();
    assert_eq!(gains(&events), [(RED, RED_HERO, KNOWLEDGE)]);
    assert_eq!(moved(&events), [(RED_HERO, points + 400)]);
    assert!(opened.hero(RED_HERO).unwrap().mana > 0);
    assert!(!opened.towns().get(T0).unwrap().vortex());
    // Still listed after the switch: the opening gives the rest.
    assert!(listed(&rules, &game, T0));
}

// covers: TWN-ONC-001, TWN-VIS-001
#[test]
fn a_step_into_the_town_gives_the_academy_s_experience_with_its_levels_once() {
    let rules = rules(|r| r.visit_experience = Some(1000), true);
    let mut setup = setup(&rules, &[ONCE_SLOT]);
    setup.heroes[0].pos = Pos::new(0, 1, 0);
    let mut game = game(&rules, &setup);
    let (level, experience) = {
        let hero = game.hero(RED_HERO).unwrap();
        (hero.level, hero.experience)
    };
    let gained = h3_heroes::learning_experience(game.hero(RED_HERO).unwrap(), rules.core(), 1000);
    assert_eq!(gained, 1000);
    let events = step(&rules, &mut game, ENTRANCE);
    assert_eq!(
        gains(&events),
        [(RED, RED_HERO, HeroChange::GainExperience(gained))]
    );
    let hero = game.hero(RED_HERO).unwrap();
    assert_eq!(hero.experience, experience + gained);
    // Its levels follow the experience: gained at once, or the first with two offers opened.
    let given = events
        .iter()
        .position(|e| {
            matches!(
                e,
                GameEvent::HeroChanged {
                    change: HeroChange::GainExperience(_),
                    ..
                }
            )
        })
        .unwrap();
    let levelled = events.iter().position(|e| {
        matches!(
            e,
            GameEvent::LevelGained { .. } | GameEvent::LevelUpOpened { .. }
        )
    });
    assert!(levelled.is_some_and(|at| at > given), "{events:?}");
    assert!(hero.level > level || game.level_up(RED).is_some());
    assert!(game.adventure().holds_town_mark(T0, RED_HERO));
}

// covers: TWN-STB-001, TWN-ONC-001, TWN-BLD-005
#[test]
fn a_build_gives_the_garrison_hero_then_the_visitor_and_a_hire_the_hired_hero_alone() {
    let rules = wall_rules();
    // Red's hero into T0's garrison, a hired visitor: nothing stands to visit yet.
    let mut game = game(&rules, &setup(&rules, &[TAVERN_SLOT]));
    let enter = town_command(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, RED, enter).unwrap();
    let hire = town_command(TownCommand::Hire { town: T0, slot: 0 });
    let events = run(&rules, &mut game, RED, hire.clone()).unwrap();
    assert_eq!(gains(&events), []);
    let hired = game.adventure().town_visitor(T0).unwrap();
    // The Wall's build: the garrison hero's gain, then the visitor's.
    let build = |k| {
        town_command(TownCommand::Build {
            town: T0,
            building: building(&rules, k),
        })
    };
    let events = run(&rules, &mut game, RED, build("once")).unwrap();
    assert_eq!(
        gains(&events),
        [(RED, RED_HERO, KNOWLEDGE), (RED, hired, KNOWLEDGE)]
    );
    // The Stables' build: both heroes' points, the garrison hero's too.
    next_day(&rules, &mut game);
    let points = [RED_HERO, hired].map(|hero| max_movement(&game, hero));
    let events = run(&rules, &mut game, RED, build("stables")).unwrap();
    let mut told = moved(&events);
    told.sort_unstable();
    assert_eq!(
        told,
        [(RED_HERO, points[0] + 400), (hired, points[1] + 400)]
    );
    // A hire where both stand: the hired hero alone, the garrison hero untouched.
    let mut game = self::game(
        &rules,
        &setup(&rules, &[TAVERN_SLOT, STABLES_SLOT, ONCE_SLOT]),
    );
    let enter = town_command(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, RED, enter).unwrap();
    let events = run(&rules, &mut game, RED, hire).unwrap();
    let hired = game.adventure().town_visitor(T0).unwrap();
    assert_eq!(gains(&events), [(RED, hired, KNOWLEDGE)]);
    assert!(!game.adventure().holds_town_mark(T0, RED_HERO));
    assert!(game.adventure().visit_marks(RED_HERO).timed().is_empty());
    // The opening then gives the garrison hero its own.
    let events = run(&rules, &mut game, RED, open(T0)).unwrap();
    assert_eq!(gains(&events), [(RED, RED_HERO, KNOWLEDGE)]);
}

// covers: TWN-STB-001, TWN-ONC-001, GAM-TEM-001
#[test]
fn an_ally_s_garrison_hero_and_visitor_take_the_visit_each_told_to_its_owner() {
    let rules = wall_rules();
    // Blue's T1 with both buildings; blue's hero into its garrison in blue's turn, then red's
    // (blue's ally) onto its entrance: the garrison hero's gain, then the visitor's.
    let mut setup = allied_setup(&rules, (&[], &[STABLES_SLOT, ONCE_SLOT]), true, false);
    setup.heroes[1].pos = T1_ENTRANCE;
    let mut game = game(&rules, &setup);
    end_turn(&rules, &mut game, RED);
    let enter = town_command(TownCommand::Heroes {
        town: T1,
        change: TownHeroChange::Enter,
    });
    let events = run(&rules, &mut game, BLUE, enter).unwrap();
    assert_eq!(gains(&events), []);
    end_turn(&rules, &mut game, BLUE);
    let events = step(&rules, &mut game, T1_ENTRANCE);
    assert_eq!(
        gains(&events),
        [(BLUE, BLUE_HERO, KNOWLEDGE), (RED, RED_HERO, KNOWLEDGE)]
    );
    assert!(game.adventure().holds_town_mark(T1, BLUE_HERO));
    assert!(game.adventure().holds_town_mark(T1, RED_HERO));
}

// covers: TWN-ONC-001, GAM-MAN-003
#[test]
fn a_dismissed_and_re_hired_hero_keeps_the_town_s_mark() {
    // E09 T72 (increment 7's audit, criterion 2; design §123): red's hero beside T0 steps in and
    // takes the Wall, steps out; a hired hero takes its own; red's first hero dismissed, its type
    // put back in red's tavern and hired again: the same hero, marked, given nothing.
    let rules = wall_rules();
    let beside = Pos::new(0, 1, 0);
    let mut setup = setup(&rules, &[TAVERN_SLOT, ONCE_SLOT]);
    setup.heroes[0].pos = beside;
    let mut game = game(&rules, &setup);
    let knowledge = game.hero(RED_HERO).unwrap().primary[3];
    let events = step(&rules, &mut game, ENTRANCE);
    assert_eq!(gains(&events), [(RED, RED_HERO, KNOWLEDGE)]);
    step(&rules, &mut game, beside);
    let hire = town_command(TownCommand::Hire { town: T0, slot: 0 });
    let events = run(&rules, &mut game, RED, hire.clone()).unwrap();
    let hired = game.adventure().town_visitor(T0).unwrap();
    assert_eq!(gains(&events), [(RED, hired, KNOWLEDGE)]);
    let dismiss = GameCommand::Manage(Manage::Dismiss { hero: RED_HERO });
    run(&rules, &mut game, RED, dismiss).unwrap();
    assert!(game.adventure().hero(RED_HERO).is_none());
    // The entrance freed for the hire, red's first hero's type in red's first tavern slot.
    let away = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: hired,
        path: Vec::from([beside]),
    });
    run(&rules, &mut game, RED, away).unwrap();
    let hero_type = game.hero(RED_HERO).unwrap().hero_type;
    let parts = game.taverns();
    Arc::make_mut(parts.pool).tavern_mut(RED).unwrap().slots[0] = Some(hero_type);
    let events = run(&rules, &mut game, RED, hire).unwrap();
    assert_eq!(game.adventure().town_visitor(T0), Some(RED_HERO));
    assert_eq!(gains(&events), []);
    assert!(game.adventure().holds_town_mark(T0, RED_HERO));
    assert_eq!(game.hero(RED_HERO).unwrap().primary[3], knowledge + 1);
}

// covers: TWN-STB-001, TWN-GLD-006
#[test]
fn without_the_part_s_stables_the_town_s_give_nothing_and_no_opening_is_listed() {
    let rules = rules(|_| {}, false);
    let mut game = game(&rules, &setup(&rules, &[STABLES_SLOT, ONCE_SLOT]));
    assert!(!listed(&rules, &game, T0));
    let hash = game.state_hash();
    assert_eq!(run(&rules, &mut game, RED, open(T0)).unwrap(), []);
    assert_eq!(game.state_hash(), hash);
}
