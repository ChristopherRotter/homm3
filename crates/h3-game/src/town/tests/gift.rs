//! Tests of a visitor's gift into an ally's town's upper bar (E24 M7 T4d2, MCL-Q307, the user,
//! `cross-lane`; ADV-GAR-003, TWN-ROW-001): the original's `town_garrison_hover` 0x5C7400 offers
//! a move or split of the visitor's stack into an empty slot of another owner's bar, testing no
//! owner on that path, and nothing else of it (no merge, no swap, nothing taken). On the learning
//! tests' allied game (two army slots): red's hero on the entrance of blue's T1, blue red's ally.

use alloc::vec;

use h3_adventure::{ArmyCommand, ArmyCommandError};
use h3_contracts::ArmyStack;

use super::command::{BLUE, RED, T1, run};
use super::learn::{
    BLUE_HERO, RED_HERO, T1_ENTRANCE, allied_setup, game, rules, visit_under_garrison,
};
use crate::{
    Actor, ArmyRef, ArmySlot, GameCommand, GameCommandError, GameEvent, HeroArmy, Manage,
    ManageError, legal_management, split_range,
};

fn slot(army: ArmyRef, slot: u8) -> ArmySlot {
    ArmySlot { army, slot }
}

fn army(command: ArmyCommand) -> GameCommand {
    GameCommand::Manage(Manage::Army(command))
}

fn gift(to: ArmyRef, at: u8) -> ArmyCommand {
    ArmyCommand::Move {
        from: slot(ArmyRef::Hero(RED_HERO), 0),
        to: slot(to, at),
    }
}

// covers: ADV-GAR-003, TWN-ROW-001
#[test]
fn an_ally_s_town_garrison_takes_its_visitor_s_stacks_into_its_empty_slots_alone() {
    let rules = rules();
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    let stack = |slot, count| ArmyStack {
        slot,
        creature: imp,
        count,
    };
    let mut setup = allied_setup(&rules, (&[], &[]), true, true);
    setup.heroes[0].army = HeroArmy::Custom(vec![stack(0, 9), stack(1, 2)]);
    let mut game = game(&rules, &setup);
    let (adventure, _) = game.adventure_with_heroes();
    adventure.set_town_garrison(T1, vec![stack(0, 4)]);
    let garrison = ArmyRef::Garrison(T1);
    // Listed for the visitor: a gift into each empty slot, none onto the ally's stack.
    let listed = legal_management(&game, &rules, Actor::Player(RED), RED_HERO);
    assert!(listed.contains(&Manage::Army(gift(garrison, 1))));
    assert!(!listed.contains(&Manage::Army(gift(garrison, 0))));
    let red = Actor::Player(RED);
    assert_eq!(
        split_range(
            &game,
            &rules,
            red,
            (slot(ArmyRef::Hero(RED_HERO), 0), slot(garrison, 1))
        ),
        Some(1..=8)
    );
    assert_eq!(
        split_range(
            &game,
            &rules,
            red,
            (slot(ArmyRef::Hero(RED_HERO), 0), slot(garrison, 0))
        ),
        None
    );
    // Onto the ally's stack (a merge), or taken from its garrison: refused, nothing changed.
    assert_eq!(
        run(&rules, &mut game.clone(), RED, army(gift(garrison, 0))).unwrap_err(),
        GameCommandError::Manage(ManageError::Army(ArmyCommandError::OnlyEmpty))
    );
    let take = ArmyCommand::Move {
        from: slot(garrison, 0),
        to: slot(ArmyRef::Hero(RED_HERO), 1),
    };
    assert_eq!(
        run(&rules, &mut game.clone(), RED, army(take)).unwrap_err(),
        GameCommandError::Manage(ManageError::Army(ArmyCommandError::Garrison(T1)))
    );
    // The gift: the visitor's slot and the garrison's told to red, the town's view to blue.
    let events = run(&rules, &mut game, RED, army(gift(garrison, 1))).unwrap();
    assert!(events.contains(&GameEvent::StackChanged {
        player: RED,
        at: slot(garrison, 1),
        stack: Some(stack(1, 9)),
    }));
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::TownChanged { player, town, .. } if *player == BLUE && *town == T1
    )));
    let index = game.adventure().map().town_object(T1).unwrap();
    assert_eq!(
        game.adventure().town_garrison(index),
        Some(&[stack(0, 4), stack(1, 9)][..])
    );
    // Not an ally: blue's garrison is not red's to name.
    let setup = allied_setup(&rules, (&[], &[]), false, true);
    let mut apart = game_of_enemies(&rules, &setup);
    assert_eq!(
        run(&rules, &mut apart, RED, army(gift(garrison, 1))).unwrap_err(),
        GameCommandError::Manage(ManageError::Army(ArmyCommandError::Garrison(T1)))
    );
}

/// The game of `setup` without the allied pair's endless rule (blue not red's ally).
fn game_of_enemies(rules: &crate::GameRuleset, setup: &crate::GameSetup) -> crate::GameState {
    crate::GameState::new(rules, setup, 9).unwrap()
}

// covers: ADV-GAR-003, TWN-ROW-001
#[test]
fn an_ally_s_garrison_hero_takes_its_visitor_s_gift_told_to_its_owner() {
    let rules = rules();
    let mut setup = allied_setup(&rules, (&[], &[]), true, false);
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    let stack = |slot, count| ArmyStack {
        slot,
        creature: imp,
        count,
    };
    setup.heroes[0].army = HeroArmy::Custom(vec![stack(0, 9), stack(1, 2)]);
    setup.heroes[1].pos = T1_ENTRANCE;
    setup.heroes[1].army = HeroArmy::Custom(vec![stack(0, 3)]);
    let mut game = game(&rules, &setup);
    visit_under_garrison(&rules, &mut game);
    let upper = ArmyRef::Hero(BLUE_HERO);
    let free = 1;
    let events = run(&rules, &mut game, RED, army(gift(upper, free))).unwrap();
    for player in [RED, BLUE] {
        assert!(events.contains(&GameEvent::StackChanged {
            player,
            at: slot(upper, free),
            stack: Some(stack(free, 9)),
        }));
    }
    // Nothing taken from the garrison hero: not red's hero to name as a source.
    let take = ArmyCommand::Move {
        from: slot(upper, 0),
        to: slot(ArmyRef::Hero(RED_HERO), 0),
    };
    assert_eq!(
        run(&rules, &mut game.clone(), RED, army(take)).unwrap_err(),
        GameCommandError::Manage(ManageError::NotYourHero(BLUE_HERO))
    );
}
