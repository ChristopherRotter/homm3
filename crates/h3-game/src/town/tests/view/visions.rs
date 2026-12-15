//! Tests of Visions' reach told (E12 T30, increment 3's design note §47, "The reach told";
//! `TWN-STUB-13` lifted): a change of a viewer's Visions' reach that flips its top level of a town
//! or a map garrison tells its view after the command (`crate::visions::Moved`), once.

use h3_adventure::AdventureCommand;
use h3_contracts::HeroId;

use super::*;
use crate::visions::{Moved, Shown};

const RED_HERO: HeroId = HeroId::new(0);
const BLUE_HERO: HeroId = HeroId::new(1);

/// [`seer`]'s game with red's hero on (2, 1) with a gog and Power 1 (Expert's 3: blue's town's
/// entrance (4, 0) and a map garrison of blue's on (3, 0) within reach) and blue's hero on `blue`.
fn reached(rules: &GameRuleset, blue: (u16, u16)) -> GameState {
    let mut setup = seer(rules, (2, 1), 1, &[GOG]);
    setup.heroes[1].pos = Pos::new(blue.0, blue.1, 0);
    setup.map.objects.push(map_garrison(rules, (3, 0), Some(1)));
    GameState::new(rules, &setup, 7).unwrap()
}

/// Red's hero's step onto `(x, y)`.
fn step((x, y): (u16, u16)) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: RED_HERO,
        path: vec![Pos::new(x, y, 0)],
    })
}

/// The views of towns and map garrisons `events` tell, with their viewer and level.
fn views(events: &[GameEvent]) -> Vec<(PlayerId, &'static str, u8)> {
    events
        .iter()
        .filter_map(|event| match *event {
            GameEvent::TownChanged { player, level, .. } => Some((player, "town", level)),
            GameEvent::GarrisonChanged { player, level, .. } => Some((player, "garrison", level)),
            _ => None,
        })
        .collect()
}

// covers: TWN-VEW-003, ADV-GAR-006
#[test]
fn a_step_out_of_visions_reach_tells_the_lower_views_and_a_step_back_the_top_ones() {
    let rules = visions_rules(3, 3);
    let mut game = reached(&rules, (10, 10));
    let red = |game: &GameState| observe(game, &rules, Viewer::Player(RED));
    assert_eq!(red(&game).towns[1].garrison.level, OWNER_LEVEL);
    // Within reach (the entrances √8 and √5 away): nothing told.
    assert_eq!(views(&run(&rules, &mut game, RED, step((2, 2)))), []);
    // Out of it (√13 and √10): the town's lower view, then the garrison's, to red alone.
    let events = run(&rules, &mut game, RED, step((2, 3)));
    assert_eq!(views(&events), [(RED, "town", 0), (RED, "garrison", 0)]);
    let seen = red(&game);
    let told = events
        .iter()
        .position(|e| matches!(e, GameEvent::TownChanged { .. }))
        .unwrap();
    assert_eq!(
        events[told],
        GameEvent::TownChanged {
            player: RED,
            town: T1,
            owner: Some(BLUE),
            fort: seen.towns[1].fort,
            capitol: seen.towns[1].capitol,
            built_today: false,
            level: 0,
            slots: false,
            hall: None,
            garrison_hero: false,
            buildings: None,
        }
    );
    assert_eq!(seen.towns[1].garrison, shown(0));
    assert_eq!(seen.garrisons[0].garrison, shown(0));
    // Back within reach: the top views, the counts and the owner's facts (the hall, the income).
    let events = run(&rules, &mut game, RED, step((2, 2)));
    let top = [(RED, "town", OWNER_LEVEL), (RED, "garrison", OWNER_LEVEL)];
    assert_eq!(views(&events), top);
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::TownIncomeSeen {
            player: RED,
            town: T1,
            ..
        }
    )));
    let stacks = |events: &[GameEvent]| {
        let counts = events.iter().filter_map(|e| match e {
            GameEvent::TownStackSeen { stack, .. } | GameEvent::GarrisonStackSeen { stack, .. } => {
                Some(stack.count)
            }
            _ => None,
        });
        counts.collect::<Vec<_>>()
    };
    let counts = [Some(12), Some(4)];
    assert_eq!(stacks(&events), [counts, counts].concat());
}

// covers: TWN-VEW-003
#[test]
fn a_seer_lost_in_another_players_battle_tells_its_players_lower_view() {
    // Blue's hero attacks red's on its turn: the command that ends the battle (red's hero lost)
    // tells red its lower view of blue's town and garrison; blue's own views are not told.
    let rules = visions_rules(3, 3);
    let mut game = reached(&rules, (2, 2));
    run(&rules, &mut game, RED, GameCommand::EndTurn);
    let attack = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: BLUE_HERO,
        path: vec![Pos::new(2, 1, 0)],
    });
    let mut events = run(&rules, &mut game, BLUE, attack);
    for _ in 0..500 {
        let Some(battle) = game.battle(BLUE) else {
            break;
        };
        let side = battle.state().side_to_act().unwrap();
        let actor = battle.owners()[side.index()].map_or(Actor::System, Actor::Player);
        let listed = crate::legal_commands(&game, &rules, actor);
        let fights = |c: &&GameCommand| !matches!(c, GameCommand::Battle(c) if c.leaves_battle());
        let command = listed.iter().rfind(fights).unwrap().clone();
        events = Vec::new();
        apply(&mut game, &rules, actor, command, &mut events).unwrap();
    }
    assert!(game.battle(BLUE).is_none() && game.adventure().hero(RED_HERO).is_none());
    assert_eq!(views(&events), [(RED, "town", 0), (RED, "garrison", 0)]);
    let red = observe(&game, &rules, Viewer::Player(RED));
    assert_eq!(red.towns[1].garrison, shown(0));
}

// covers: TWN-VEW-003
#[test]
fn a_view_the_command_told_at_its_new_level_is_not_told_again() {
    // Increment 3's design note §47: a town a command's own `Told` told (a build, a battle) and
    // whose top level the same command flipped is told once. The step out of reach's flip, told
    // after a view the command told: at the new level nothing more, at the old one again.
    let rules = visions_rules(3, 3);
    let game = reached(&rules, (10, 10));
    let moved = || Moved::of(&game, &rules);
    let mut after = game.clone();
    run(&rules, &mut after, RED, step((2, 2)));
    run(&rules, &mut after, RED, step((2, 3)));
    let told = |level| {
        let mut shown = Shown::default();
        shown.note(&GameEvent::TownChanged {
            player: RED,
            town: T1,
            owner: Some(BLUE),
            fort: FortLevel::None,
            capitol: false,
            built_today: false,
            level,
            slots: false,
            hall: None,
            garrison_hero: false,
            buildings: None,
        });
        // Another viewer's and another town's views do not count.
        for (player, town) in [(BLUE, T1), (RED, T0)] {
            shown.note(&GameEvent::TownChanged {
                player,
                town,
                owner: Some(BLUE),
                fort: FortLevel::None,
                capitol: false,
                built_today: false,
                level: OWNER_LEVEL,
                slots: false,
                hall: None,
                garrison_hero: false,
                buildings: None,
            });
        }
        let mut events = Vec::new();
        moved().tell(&after, &rules, &shown, &mut events);
        views(&events)
    };
    assert_eq!(told(0), [(RED, "garrison", 0)]);
    assert_eq!(told(OWNER_LEVEL), [(RED, "town", 0), (RED, "garrison", 0)]);
    let mut events = Vec::new();
    moved().tell(&after, &rules, &Shown::default(), &mut events);
    assert_eq!(views(&events), [(RED, "town", 0), (RED, "garrison", 0)]);
    // The reach unchanged: nothing told.
    let mut events = Vec::new();
    moved().tell(&game, &rules, &Shown::default(), &mut events);
    assert!(events.is_empty());
}

// covers: TWN-VEW-003
#[test]
fn an_allys_town_and_garrison_are_never_told_by_visions() {
    // Blue on red's team: its town and garrison are red's to see at the top level whatever the
    // reach (TWN-VEW-003), so a step out of it tells nothing. Green, a third team with a hero far
    // off, keeps the game going (a game of one team ends at its first check, GAM-END-001).
    let rules = visions_rules(3, 3);
    let mut setup = seer(&rules, (2, 1), 1, &[GOG]);
    setup.players[1].team = 0;
    let mut green = setup.players[1].clone();
    (green.colour, green.team, green.start) = (2, 1, Default::default());
    setup.players.push(green);
    setup.heroes[1].pos = Pos::new(10, 10, 0);
    let green = PlayerId::new(2);
    setup
        .heroes
        .push(crate::tests::bystander(green, Pos::new(15, 15, 0)));
    setup
        .map
        .objects
        .push(map_garrison(&rules, (3, 0), Some(1)));
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    run(&rules, &mut game, RED, step((2, 2)));
    assert_eq!(views(&run(&rules, &mut game, RED, step((2, 3)))), []);
    let red = observe(&game, &rules, Viewer::Player(RED));
    assert_eq!(red.towns[1].garrison.level, OWNER_LEVEL);
}

/// A sink that keeps nothing ([`crate::Sink::RECORDS`]) but holds what it is given.
#[derive(Default)]
struct Quiet(Vec<GameEvent>);

impl crate::Sink for Quiet {
    const RECORDS: bool = false;

    fn emit(&mut self, event: GameEvent) {
        self.0.push(event);
    }
}

// covers: TWN-VEW-003
#[test]
fn a_sink_that_keeps_nothing_is_told_no_reach() {
    // Increment 3's design note §47: the seers are taken only for a sink that keeps events.
    let rules = visions_rules(3, 3);
    let mut game = reached(&rules, (10, 10));
    let mut quiet = Quiet::default();
    for to in [(2, 2), (2, 3)] {
        apply(&mut game, &rules, Actor::Player(RED), step(to), &mut quiet).unwrap();
    }
    assert_eq!(views(&quiet.0), []);
}
