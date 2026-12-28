//! Tests of a network game's meeting of two humans' heroes (GAM-TEM-005; E24 M6 T9, design note
//! `docs/epics/E24-design-m6.md` §6.61): told to both players, each seeing the other's hero; one
//! acts at a time, the visitor's owner first, and passes the action; each gives its own hero's
//! things alone, by one rule (MCL-Q256 (b)); the visitor's owner closes it; a seat
//! handed over ends it. In every other game the meeting is the visitor's alone (`allies.rs`).

use h3_adventure::ArmyCommandError;
use h3_content::CreatureTypeId;
use h3_heroes::{ArtifactPlace, Position};

use super::allies::{every_command, meet, setup_of};
use super::decisions::{CLOSE, move_hero};
use super::manage::{
    BLUE, BLUE_HERO, RED, RED_HERO, SECOND, accepts, army, artifact_move, imp, manage_error,
    manage_rules, refused, run, slot,
};
use super::system::system;
use super::*;

const RED_ACTOR: Actor = Actor::Player(RED);
const BLUE_ACTOR: Actor = Actor::Player(BLUE);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const PASS: GameCommand = GameCommand::Manage(Manage::Pass);

const fn trade(visited: bool) -> Trade {
    Trade {
        heroes: [RED_HERO, SECOND],
        players: [RED, BLUE],
        visited,
    }
}

/// [`setup_of`]'s allies in a network game, red's hero beside blue's, `human` red and blue.
fn apart(rules: &GameRuleset, human: [bool; 2]) -> GameState {
    networked(rules, setup_of(rules, true), human)
}

/// The network game of `setup`, `human` red and blue.
fn networked(rules: &GameRuleset, mut setup: GameSetup, human: [bool; 2]) -> GameState {
    for (player, human) in setup.players.iter_mut().zip(human) {
        player.human = human;
    }
    GameState::new(rules, &setup, 1)
        .unwrap()
        .endless_if_one_team()
        .networked()
}

/// `player`'s action passed to the other.
pub(super) fn pass(game: &mut GameState, rules: &GameRuleset, player: PlayerId) {
    run(game, rules, Actor::Player(player), PASS).unwrap();
}

/// [`apart`]'s two humans met: red's hero the visitor.
pub(super) fn met(rules: &GameRuleset) -> GameState {
    let mut game = apart(rules, [true, true]);
    meet(&mut game, rules);
    game
}

fn told(events: &[GameEvent], player: PlayerId) -> Vec<GameEvent> {
    (events.iter())
        .filter_map(|event| project(event, Viewer::Player(player)))
        .collect()
}

// covers: GAM-TEM-005, GAM-TEM-003
#[test]
fn two_humans_heroes_meet_on_both_machines_of_a_network_game() {
    let rules = manage_rules();
    let mut game = apart(&rules, [true, true]);
    assert!(game.is_networked());
    let alone = observe(&game, &rules, Viewer::Player(BLUE));
    assert_eq!((alone.trade, game.trade(BLUE)), (None, None));
    let events = meet(&mut game, &rules);
    world::holds(&game, &rules);
    let parts = |player, hero| -> Vec<GameEvent> {
        let on = game.adventure().hero(hero).unwrap();
        MeetingPart::of(&on.army, game.hero(hero).unwrap())
            .map(|part| GameEvent::MeetingPartSeen { player, hero, part })
            .collect()
    };
    let opened = |player| GameEvent::TradeOpened {
        player,
        trade: trade(false),
    };
    let heroes = [RED_HERO, SECOND];
    let mut red = vec![GameEvent::MeetingOpened {
        player: RED,
        heroes,
    }];
    red.extend(parts(RED, SECOND));
    red.push(opened(RED));
    let mut blue = vec![opened(BLUE)];
    blue.extend(parts(BLUE, RED_HERO));
    assert_eq!(told(&events, RED), red);
    assert_eq!(told(&events, BLUE), blue);
    assert_eq!(events.len(), red.len() + blue.len());
    // The decision is red's alone; both see the trade, and the other's hero whole.
    for (player, other) in [(RED, SECOND), (BLUE, RED_HERO)] {
        assert_eq!(game.trade(player), Some(trade(false)));
        assert_eq!(game.meeting_ally_of(player), Some(other));
        let seen = observe(&game, &rules, Viewer::Player(player));
        assert_eq!(seen.trade, Some(trade(false)));
        let decision = (player == RED).then_some(DecisionView::Meeting { heroes });
        assert_eq!(seen.decision, decision);
        let info = seen.heroes.iter().find(|info| info.id == other).unwrap();
        assert_eq!(info.details.as_deref(), game.hero(other));
        assert!(info.facts.is_some());
    }
    assert_eq!(legal_commands(&game, &rules, BLUE_ACTOR), []);
    // Closed by red alone; blue's view of red's hero ends.
    assert_eq!(
        refused(&mut game, &rules, BLUE_ACTOR, CLOSE),
        GameCommandError::NoDecision
    );
    let events = run(&mut game, &rules, RED_ACTOR, CLOSE).unwrap();
    assert_eq!(
        events,
        [
            GameEvent::DecisionClosed { player: RED },
            GameEvent::TradeClosed { player: RED },
            GameEvent::TradeClosed { player: BLUE },
        ]
    );
    // Each is told its own close alone.
    assert_eq!(told(&events, RED), events[..2]);
    assert_eq!(told(&events, BLUE), events[2..]);
    assert_eq!((game.trade(RED), game.trade(BLUE)), (None, None));
    let seen = observe(&game, &rules, Viewer::Player(BLUE));
    let info = seen.heroes.iter().find(|info| info.id == RED_HERO).unwrap();
    assert_eq!((seen.trade, info.details.as_ref()), (None, None));
}

// covers: GAM-TEM-005
#[test]
fn no_trade_without_a_network_without_two_humans_or_without_allies() {
    let rules = manage_rules();
    let pass = |game: &mut GameState| refused(game, &rules, RED_ACTOR, PASS);
    for human in [[true, false], [false, true]] {
        let mut game = apart(&rules, human);
        meet(&mut game, &rules);
        assert_eq!(game.meeting(RED), Some([RED_HERO, SECOND]));
        assert_eq!((game.trade(RED), game.trade(BLUE)), (None, None));
        assert_eq!(game.meeting_ally_of(BLUE), None);
        assert_eq!(pass(&mut game), manage_error(ManageError::NoTrade));
    }
    let setup = setup_of(&rules, true);
    let mut hot_seat = GameState::new(&rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    meet(&mut hot_seat, &rules);
    assert_eq!(
        (hot_seat.trade(RED), hot_seat.is_networked()),
        (None, false)
    );
    let setup = setup_of(&rules, false);
    let mut foes = GameState::new(&rules, &setup, 1).unwrap().networked();
    assert!(!foes.is_networked());
    assert_eq!(pass(&mut foes), manage_error(ManageError::NoTrade));
    // An own meeting in a network game is no trade either.
    let mut setup = setup_of(&rules, true);
    setup.heroes[2].owner = RED;
    let mut own = GameState::new(&rules, &setup, 1)
        .unwrap()
        .endless_if_one_team()
        .networked();
    meet(&mut own, &rules);
    assert_eq!((own.meeting(RED).is_some(), own.trade(RED)), (true, None));
    assert_eq!(own.meeting_ally_of(RED), None);
    // Only a network game's hash knows it.
    let plain = apart(&rules, [true, true]);
    let setup = setup_of(&rules, true);
    let other = GameState::new(&rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    assert_ne!(plain.state_hash(), other.state_hash());
    assert_eq!(foes.state_hash(), {
        let setup = setup_of(&rules, false);
        GameState::new(&rules, &setup, 1).unwrap().state_hash()
    });
}

// covers: GAM-TEM-005, GAM-TEM-003, GAM-MAN-001
#[test]
fn each_gives_its_own_hero_s_things_while_it_acts() {
    let rules = manage_rules();
    let mut game = met(&rules);
    let ally = |hero| GameCommandError::AllyHero(hero);
    let waiting = manage_error(ManageError::NotActing);
    let carried = |hero| (hero, ArtifactPlace::Backpack(0));
    let end = |hero| (hero, ArtifactPlace::Backpack(2));
    // Red acts first: blue moves nothing and cannot take the action.
    for command in [artifact_move(carried(SECOND), end(RED_HERO)), PASS] {
        assert_eq!(refused(&mut game, &rules, BLUE_ACTOR, command), waiting);
    }
    assert_eq!(waiting.to_string(), "the meeting's other player acts");
    let none = manage_error(ManageError::NoTrade).to_string();
    assert_eq!(none, "no meeting with another player's hero to pass");
    // Red splits its stack onto blue's hero: its own slot told blue too, blue's to both.
    let split = army(ArmyCommand::Split {
        from: slot(RED_HERO, 1),
        to: slot(SECOND, 1),
        count: 4,
    });
    let stack = |player, at, stack| GameEvent::StackChanged { player, at, stack };
    let events = run(&mut game, &rules, RED_ACTOR, split).unwrap();
    let own = (slot(RED_HERO, 1), Some(imp(1, 5)));
    let given = (slot(SECOND, 1), Some(imp(1, 4)));
    assert_eq!(
        events,
        [
            stack(RED, own.0, own.1),
            stack(BLUE, own.0, own.1),
            stack(RED, given.0, given.1),
            stack(BLUE, given.0, given.1),
        ]
    );
    // An artifact given and one of its own moved: every change told to both.
    for (from, to) in [
        (carried(RED_HERO), end(SECOND)),
        (
            (RED_HERO, ArtifactPlace::Worn(Position(2))),
            (RED_HERO, ArtifactPlace::Backpack(1)),
        ),
    ] {
        let events = run(&mut game, &rules, RED_ACTOR, artifact_move(from, to)).unwrap();
        let changes = |player| -> Vec<(HeroId, HeroChange)> {
            let of = |event: &GameEvent| match *event {
                GameEvent::HeroChanged {
                    player: p,
                    hero,
                    change,
                } if p == player => Some((hero, change)),
                _ => None,
            };
            events.iter().filter_map(of).collect()
        };
        assert!(!changes(RED).is_empty());
        assert_eq!(changes(RED), changes(BLUE));
    }
    // Red's other changes of its hero stay its own.
    let flag = GameCommand::Manage(Manage::Tactics {
        hero: RED_HERO,
        on: false,
    });
    let events = run(&mut game, &rules, RED_ACTOR, flag).unwrap();
    assert_eq!(told(&events, BLUE), []);
    // Nothing is taken from blue's hero.
    let take = artifact_move(carried(SECOND), end(RED_HERO));
    assert_eq!(refused(&mut game, &rules, RED_ACTOR, take), ally(SECOND));
    // The action passed: told both, red's to wait.
    let events = run(&mut game, &rules, RED_ACTOR, PASS).unwrap();
    let passed = |visited| [RED, BLUE].map(|player| GameEvent::TradePassed { player, visited });
    assert_eq!(events, passed(true));
    for player in [RED, BLUE] {
        let visited = true;
        let own = GameEvent::TradePassed { player, visited };
        assert_eq!(told(&events, player), [own]);
        let seen = observe(&game, &rules, Viewer::Player(player)).trade;
        assert_eq!(seen, Some(trade(true)));
        assert_eq!(seen.unwrap().acts(), BLUE);
    }
    for command in [artifact_move(carried(RED_HERO), end(SECOND)), PASS] {
        assert_eq!(refused(&mut game, &rules, RED_ACTOR, command), waiting);
    }
    assert_eq!(legal_management(&game, &rules, RED_ACTOR, RED_HERO), []);
    // Blue gives an artifact in red's turn; it takes nothing, and no setting or other hero of its is
    // touched, no stack dismissed.
    let give = artifact_move(carried(SECOND), end(RED_HERO));
    let events = run(&mut game, &rules, BLUE_ACTOR, give).unwrap();
    assert_eq!(told(&events, RED).len(), told(&events, BLUE).len());
    let take = artifact_move(carried(RED_HERO), end(SECOND));
    assert_eq!(refused(&mut game, &rules, BLUE_ACTOR, take), ally(RED_HERO));
    let not_yours = GameCommandError::NotYourTurn(BLUE);
    for command in [
        army(ArmyCommand::Move {
            from: slot(SECOND, 1),
            to: slot(BLUE_HERO, 5),
        }),
        army(ArmyCommand::Move {
            from: slot(BLUE_HERO, 0),
            to: slot(SECOND, 5),
        }),
        army(ArmyCommand::Dismiss {
            at: slot(SECOND, 1),
        }),
        artifact_move(carried(BLUE_HERO), carried(BLUE_HERO)),
        artifact_move(carried(SECOND), carried(BLUE_HERO)),
        GameCommand::Manage(Manage::Assemble {
            hero: BLUE_HERO,
            at: Position(2),
        }),
        GameCommand::Manage(Manage::Dismiss { hero: SECOND }),
        GameCommand::Manage(Manage::Tactics {
            hero: SECOND,
            on: false,
        }),
        GameCommand::EndTurn,
        move_hero(2, &[Pos::new(1, 1, 0)]),
    ] {
        assert_eq!(refused(&mut game, &rules, BLUE_ACTOR, command), not_yours);
    }
    // Its own combination's assembly is its hero's to refuse.
    let nothing = GameCommand::Manage(Manage::Assemble {
        hero: SECOND,
        at: Position(0),
    });
    assert!(matches!(
        refused(&mut game, &rules, BLUE_ACTOR, nothing),
        GameCommandError::Manage(ManageError::Combine(_))
    ));
    let range = (slot(BLUE_HERO, 0), slot(SECOND, 4));
    assert_eq!(split_range(&game, &rules, BLUE_ACTOR, range), None);
    // Passed back, red moves again.
    let events = run(&mut game, &rules, BLUE_ACTOR, PASS).unwrap();
    assert_eq!(events, passed(false));
    let range = (slot(RED_HERO, 1), slot(SECOND, 4));
    assert_eq!(split_range(&game, &rules, RED_ACTOR, range), Some(1..=4));
    let last = army(ArmyCommand::Move {
        from: slot(RED_HERO, 1),
        to: slot(SECOND, 4),
    });
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, last),
        manage_error(ManageError::Army(ArmyCommandError::LastStack))
    );
}

// covers: GAM-TEM-005, GAM-TEM-003
#[test]
fn the_visited_hero_s_owner_gives_its_stacks_by_the_visitor_s_owner_s_rule() {
    let rules = manage_rules();
    let gogs = |slot, count| ArmyStack {
        creature: GOG,
        ..imp(slot, count)
    };
    let mut setup = setup_of(&rules, true);
    setup.heroes[2].army = HeroArmy::Custom(vec![gogs(0, 3)]);
    let mut game = networked(&rules, setup, [true, true]);
    meet(&mut game, &rules);
    let split = |from: ArmySlot, to: ArmySlot, count| army(ArmyCommand::Split { from, to, count });
    let moved = |from: ArmySlot, to: ArmySlot| army(ArmyCommand::Move { from, to });
    let red = |at| slot(RED_HERO, at);
    let blue = |at| slot(SECOND, at);
    let army_of = |game: &GameState, hero| game.adventure().hero(hero).unwrap().army.to_vec();
    // Red gives four of its nine imps, then the action.
    run(&mut game, &rules, RED_ACTOR, split(red(1), blue(1), 4)).unwrap();
    run(&mut game, &rules, RED_ACTOR, PASS).unwrap();
    // Blue moves a stack within its army, and splits one onto an empty slot of red's: told both.
    let ranges = [(blue(1), blue(4)), (blue(1), red(5))];
    for range in ranges {
        assert_eq!(split_range(&game, &rules, BLUE_ACTOR, range), Some(1..=3));
    }
    for command in [moved(blue(0), blue(6)), split(blue(1), red(5), 1)] {
        let events = run(&mut game, &rules, BLUE_ACTOR, command).unwrap();
        let seen = |player| {
            let stack = |event: &GameEvent| match *event {
                GameEvent::StackChanged {
                    player: p,
                    at,
                    stack,
                } if p == player => Some((at, stack)),
                _ => None,
            };
            events.iter().filter_map(stack).collect::<Vec<_>>()
        };
        assert_eq!((seen(RED).len(), seen(RED)), (2, seen(BLUE)));
    }
    // Onto a stack of its creature it merges; onto another's, or red's own taken, it is refused.
    run(&mut game, &rules, BLUE_ACTOR, moved(blue(1), red(1))).unwrap();
    assert_eq!(army_of(&game, SECOND), [gogs(6, 3)]);
    assert!(army_of(&game, RED_HERO).contains(&imp(1, 8)));
    let ally = GameCommandError::AllyHero(RED_HERO);
    for command in [
        moved(blue(6), red(1)),
        moved(red(1), blue(1)),
        moved(red(1), red(6)),
        split(red(1), blue(1), 1),
        split(blue(6), red(1), 1),
    ] {
        assert_eq!(refused(&mut game, &rules, BLUE_ACTOR, command), ally);
    }
    // Its last stack stays, though a part of it goes.
    let last = manage_error(ManageError::Army(ArmyCommandError::LastStack));
    let command = moved(blue(6), red(6));
    assert_eq!(refused(&mut game, &rules, BLUE_ACTOR, command), last);
    let part = split(blue(6), red(6), 1);
    run(&mut game, &rules, BLUE_ACTOR, part).unwrap();
    // A full army takes only what merges.
    run(&mut game, &rules, BLUE_ACTOR, PASS).unwrap();
    for at in [0, 2, 3, 4] {
        run(&mut game, &rules, RED_ACTOR, split(red(1), red(at), 1)).unwrap();
    }
    assert_eq!(army_of(&game, RED_HERO).len(), 7);
    run(&mut game, &rules, RED_ACTOR, PASS).unwrap();
    for at in 0..7 {
        let command = split(blue(6), red(at), 1);
        assert_eq!(refused(&mut game, &rules, BLUE_ACTOR, command), ally);
    }
}

// covers: GAM-TEM-005, GAM-MAN-002
#[test]
fn a_trade_lists_what_each_of_its_players_may_do_now() {
    let rules = manage_rules();
    let mut game = met(&rules);
    for visited in [false, true] {
        for (actor, hero, other) in [
            (RED_ACTOR, RED_HERO, SECOND),
            (BLUE_ACTOR, SECOND, RED_HERO),
        ] {
            let listed = legal_management(&game, &rules, actor, hero);
            let mut accepted: Vec<Manage> = every_command(&game)
                .into_iter()
                // (Never listed: HER-ART-009, `held.rs`.)
                .filter(|command| !matches!(command, Manage::Held { .. }))
                .filter(|command| accepts(&game, &rules, actor, command))
                .collect();
            let acts = visited == (actor == BLUE_ACTOR);
            assert_eq!(accepts(&game, &rules, actor, &Manage::Pass), acts);
            accepted.extend(acts.then_some(Manage::Pass));
            assert_eq!(accepted.len() > 1, acts);
            assert_eq!(listed.len(), accepted.len(), "{actor:?} {visited}");
            assert!(accepted.iter().all(|command| listed.contains(command)));
            assert_eq!(legal_management(&game, &rules, actor, other), []);
        }
        // Blue's other hero is not the trade's.
        assert_eq!(legal_management(&game, &rules, BLUE_ACTOR, BLUE_HERO), []);
        let hash = game.state_hash();
        run(
            &mut game,
            &rules,
            if visited { BLUE_ACTOR } else { RED_ACTOR },
            PASS,
        )
        .unwrap();
        assert_ne!(game.state_hash(), hash);
    }
}

// covers: GAM-TEM-005, GAM-END-008
#[test]
fn a_seat_handed_over_ends_the_trade() {
    let rules = manage_rules();
    let closed = [RED, BLUE].map(|player| GameEvent::TradeClosed { player });
    // The visited hero's owner left: the meeting closes, whoever acted.
    let mut game = met(&rules);
    run(&mut game, &rules, RED_ACTOR, PASS).unwrap();
    let left = SystemCommand::HandOver { player: BLUE };
    let events = system(&mut game, &rules, left).unwrap();
    let mut expected = vec![
        GameEvent::PlayerHandedOver { player: BLUE },
        GameEvent::DecisionClosed { player: RED },
    ];
    expected.extend(closed);
    assert_eq!(events, expected);
    assert_eq!((game.meeting(RED), game.trade(RED)), (None, None));
    // The visitor's owner left: its meeting stays whoever plays it now, with an ally's hero.
    let mut game = met(&rules);
    let left = SystemCommand::HandOver { player: RED };
    let events = system(&mut game, &rules, left).unwrap();
    let mut expected = vec![GameEvent::PlayerHandedOver { player: RED }];
    expected.extend(closed);
    assert_eq!(events, expected);
    assert_eq!(game.meeting(RED), Some([RED_HERO, SECOND]));
    assert_eq!((game.trade(RED), game.trade(BLUE)), (None, None));
    assert_eq!(game.meeting_ally_of(RED), Some(SECOND));
    // Neither in one: nothing of it.
    let mut game = apart(&rules, [true, true]);
    let events = system(&mut game, &rules, left).unwrap();
    assert_eq!(events, [GameEvent::PlayerHandedOver { player: RED }]);
}
