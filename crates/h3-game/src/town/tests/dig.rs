//! Tests of the dig in the game (TWN-DIG-001, GAM-SCO-001; E09 T82, the town epic's design note
//! §149; `ADV-STUB-23` lifted): the listing, the Grail given as the outcome's artifact (the
//! hero's `HeroChanged`), the finder set by a human current player's find alone, the score's
//! + 25. The dig's own rules are `h3_adventure`'s `town/dig` tests'.

use alloc::vec::Vec;

use h3_adventure::{
    AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind, GrailSetup, Pos,
};
use h3_content::{ArtifactClass, ArtifactDef, ContentKey};
use h3_contracts::HeroId;
use h3_heroes::HeroChange;

use super::command::{RED, run};
use super::growth::rules_with;
use super::towns_setup;
use crate::{
    Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameState, legal_commands,
};

const HERO: HeroId = HeroId::new(0);

/// The growth tests' rules with the core's Grail (`t:grail`, the core's `grail` flag, carried in
/// the backpack only).
fn rules() -> GameRuleset {
    rules_with(
        [1, 0, 0],
        |core| {
            core.artifacts.push(ArtifactDef {
                key: ContentKey::parse("t:grail").unwrap(),
                name: "Grail".into(),
                class: ArtifactClass::Relic,
                cost: Vec::new(),
                slot: None,
                war_machine: None,
                needs_skill: None,
                effects: Vec::new(),
                parts: Vec::new(),
                grail: true,
            });
        },
        |_| {},
    )
}

/// The town tests' game, the Grail of radius 0 on red's hero's tile, red human or not.
fn game(rules: &GameRuleset, human: bool) -> GameState {
    let mut setup = towns_setup(rules);
    setup.players[0].human = human;
    let probe = GameState::new(rules, &setup, 3).unwrap();
    let at = probe.adventure().hero(HERO).unwrap().pos;
    setup.map.grail = Some(GrailSetup {
        anchor: at,
        radius: 0,
    });
    GameState::new(rules, &setup, 3).unwrap()
}

fn dig() -> GameCommand {
    GameCommand::Adventure(AdventureCommand::Dig { hero: HERO })
}

/// Whether `events` tell red's dig and what it found.
fn found(events: &[GameEvent]) -> Option<Option<bool>> {
    events.iter().find_map(|e| match e {
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::Dug { found, .. },
            ..
        }) => Some(*found),
        _ => None,
    })
}

// covers: TWN-DIG-001, GAM-SCO-001
#[test]
fn a_human_s_dig_on_the_grail_gives_it_and_makes_its_player_the_finder() {
    let rules = rules();
    let mut game = game(&rules, true);
    let grail = rules.core().grail_artifact().unwrap();
    assert!(legal_commands(&game, &rules, Actor::Player(RED)).contains(&dig()));
    assert_eq!(game.grail_finder(), None);
    let events = run(&rules, &mut game, RED, dig()).unwrap();
    assert_eq!(found(&events), Some(Some(true)));
    // The Grail in the backpack, told to the owner after the dig.
    let given = events.iter().position(|e| {
        matches!(e, GameEvent::HeroChanged { hero, change: HeroChange::AddArtifact(item), .. }
            if *hero == HERO && item.artifact == grail)
    });
    let dug = events
        .iter()
        .position(|e| found(core::slice::from_ref(e)).is_some());
    assert!(dug < given && given.is_some(), "{events:?}");
    assert!(
        game.hero(HERO)
            .unwrap()
            .backpack
            .iter()
            .any(|i| i.artifact == grail)
    );
    assert!(!game.adventure().grail_buried());
    assert_eq!(game.grail_finder(), Some(RED));
    // One dig a day: no longer listed, refused.
    assert!(!legal_commands(&game, &rules, Actor::Player(RED)).contains(&dig()));
    let refused = run(&rules, &mut game, RED, dig());
    assert_eq!(
        refused.unwrap_err(),
        GameCommandError::Adventure(AdventureCommandError::NotFullDay)
    );
}

// covers: TWN-DIG-001, GAM-SCO-001
#[test]
fn a_computer_s_find_leaves_the_finder_and_a_dig_elsewhere_finds_nothing() {
    let rules = rules();
    let mut game = game(&rules, false);
    let events = run(&rules, &mut game, RED, dig()).unwrap();
    assert_eq!(found(&events), Some(Some(true)));
    assert!(!game.adventure().grail_buried());
    assert_eq!(game.grail_finder(), None);
    // Without a Grail there: nothing found, no finder; no Hole, the test part having no type of
    // the kind (the dug Hole's own tests are the adventure's).
    let mut setup = towns_setup(&rules);
    setup.map.grail = Some(GrailSetup {
        anchor: Pos::new(0, 3, 0),
        radius: 0,
    });
    let mut game = GameState::new(&rules, &setup, 3).unwrap();
    let events = run(&rules, &mut game, RED, dig()).unwrap();
    assert_eq!(found(&events), Some(Some(false)));
    assert!(game.adventure().grail_buried());
    assert_eq!(game.grail_finder(), None);
    assert!(game.adventure().added_objects().is_empty());
    let hole = events.iter().find_map(|e| match e {
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::Dug { hole, .. },
            ..
        }) => Some(*hole),
        _ => None,
    });
    assert_eq!(hole, Some(None));
}
