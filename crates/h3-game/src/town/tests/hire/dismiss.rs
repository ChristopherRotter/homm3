//! Tests of the dismissal (E09 T38b2, design note `E09-design.md` §69; GAM-MAN-003, TWN-TAV-006):
//! a player's hero on the map, or since E24 L10 in its town's garrison, leaves the game at its
//! command, its type free with its record and every artifact, one creature, its spell points full,
//! no draw, told as the adventure's removal, a garrison hero's with its town's changed views; each
//! refusal (`NotYourHero`, `InTown`, `Critical`, `LastHero`, `DecisionOpen`, outside the turn)
//! changing nothing, and the listing giving the dismissal exactly where it passes. On the hire
//! tests' game: red's hero 0 on (0, 0), blue's hero 1 on (2, 2), red's T0 on (1, 1).

use h3_adventure::AdventureEvent;
use h3_content::ArtifactTypeId;
use h3_contracts::HeroId;
use h3_heroes::ArtifactInstance;
use h3_towns::TownHeroChange;

use super::super::telling;
use super::*;
use crate::{Manage, ManageError, TownView, legal_management};

const RED_HERO: HeroId = HeroId::new(0);
const BLUE_HERO: HeroId = HeroId::new(1);

fn dismiss(hero: HeroId) -> GameCommand {
    GameCommand::Manage(Manage::Dismiss { hero })
}

fn refusal(error: ManageError) -> Result<Vec<GameEvent>, GameCommandError> {
    Err(GameCommandError::Manage(error))
}

/// The players that have explored `pos`, `owner` among them: whom a hero's removal there is told
/// (ADV-FOG-004).
fn seers_of(game: &GameState, owner: PlayerId, pos: Pos) -> Viewers {
    [RED, BLUE]
        .into_iter()
        .filter(|&p| p == owner || game.adventure().explored(p).unwrap().get(pos))
        .fold(Viewers::NONE, Viewers::with)
}

/// Whether `player`'s listing for `hero` gives its dismissal.
fn listed(rules: &GameRuleset, game: &GameState, player: PlayerId, hero: HeroId) -> bool {
    legal_management(game, rules, Actor::Player(player), hero).contains(&Manage::Dismiss { hero })
}

// covers: GAM-MAN-003, TWN-TAV-006
#[test]
fn a_dismissed_hero_leaves_the_game_its_type_free_with_every_artifact() {
    let rules = rules_in(("t:faithful", true), |_| {});
    let mut game = game(&rules, &towns_setup(&rules), 5000);
    let hero_type = game.hero(RED_HERO).unwrap().hero_type;
    let scroll = ArtifactTypeId::from_index(0)
        .map(ArtifactInstance::from)
        .unwrap();
    game.set_backpack(RED_HERO, vec![scroll; 2]);
    game.set_mana(RED_HERO, 0);
    // Listed last of its management commands, as `apply` takes it.
    let listing = legal_management(&game, &rules, Actor::Player(RED), RED_HERO);
    assert_eq!(listing.last(), Some(&Manage::Dismiss { hero: RED_HERO }));
    let before = game.clone();
    let pos = before.adventure().hero(RED_HERO).unwrap().pos;
    let events = run(&rules, &mut game, RED, dismiss(RED_HERO)).unwrap();
    // Told as its removal, to its owner and the players that see its tile, nothing more (the
    // pool is hidden); no draw.
    let removed = AdventureEvent {
        kind: AdventureEventKind::HeroRemoved {
            hero: RED_HERO,
            pos,
        },
        seen_by: seers_of(&before, RED, pos),
    };
    assert_eq!(events, [GameEvent::Adventure(removed)]);
    assert!(game.adventure().hero(RED_HERO).is_none());
    assert_eq!(game.stream(RED), before.stream(RED));
    assert_eq!(slots(&game, RED), slots(&before, RED));
    // Its type free, its record kept with every artifact and its spell points full; its away
    // record one creature of its first starting stack.
    let pool = game.pool();
    assert_eq!(pool.status(hero_type), Some(HeroStatus::Free));
    assert_eq!(pool.record(hero_type), Some(RED_HERO));
    let details = game.hero(RED_HERO).unwrap();
    assert_eq!(details.backpack, [scroll; 2]);
    assert_eq!(details.mana, max_mana(details, rules.core()));
    let ty = rules.core().hero_type(hero_type).unwrap();
    let one = ArmyStack {
        slot: 0,
        creature: ty.army[0].creature,
        count: 1,
    };
    assert_eq!(pool.away(hero_type).unwrap().army, [one]);
    // Gone from its owner's view; red keeps its turn and its town, with no hero on the map.
    let seen = observe(&game, &rules, Viewer::Player(RED));
    assert!(seen.adventure.heroes.iter().all(|h| h.id != RED_HERO));
    assert!(game.adventure().heroes().iter().all(|h| h.owner != RED));
    assert_eq!(
        run(&rules, &mut game, RED, dismiss(RED_HERO)),
        refusal(ManageError::NotYourHero(RED_HERO))
    );
}

// covers: GAM-MAN-003
#[test]
fn a_dismissal_is_refused_for_a_hero_of_another_in_a_town_or_the_last() {
    let rules = rules_with(|_| {});
    let mut game = game(&rules, &towns_setup(&rules), 5000);
    let tavern_hero = game.pool().record(slots(&game, RED)[0].unwrap()).unwrap();
    // Another player's hero, a tavern hero, a hero out of the game: not the player's.
    for hero in [BLUE_HERO, tavern_hero, HeroId::new(99)] {
        assert_eq!(
            run(&rules, &mut game, RED, dismiss(hero)),
            refusal(ManageError::NotYourHero(hero))
        );
        assert!(!listed(&rules, &game, RED, hero));
    }
    // Outside its turn.
    assert_eq!(
        run(&rules, &mut game, BLUE, dismiss(BLUE_HERO)),
        Err(GameCommandError::NotYourTurn(BLUE))
    );
    assert!(!listed(&rules, &game, BLUE, BLUE_HERO));
    // The hired hero on T0's entrance, its visitor (TD-22); in T0's garrison it may go (E24 L10).
    // Red's other hero passes beside either.
    run(&rules, &mut game, RED, hire(T0, 0)).unwrap();
    assert_eq!(
        run(&rules, &mut game, RED, dismiss(tavern_hero)),
        refusal(ManageError::InTown)
    );
    assert!(!listed(&rules, &game, RED, tavern_hero));
    assert!(listed(&rules, &game, RED, RED_HERO));
    let enter = GameCommand::Town(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, RED, enter).unwrap();
    assert!(listed(&rules, &game, RED, tavern_hero));
    // Red's last hero on the map passes while red owns T0; blue's last does not without a town.
    assert!(listed(&rules, &game, RED, RED_HERO));
    let mut setup = towns_setup(&rules);
    setup.map.objects[1].owner = None;
    let mut townless = self::game(&rules, &setup, 5000);
    run(&rules, &mut townless, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(
        run(&rules, &mut townless, BLUE, dismiss(BLUE_HERO)),
        refusal(ManageError::LastHero)
    );
    assert!(!listed(&rules, &townless, BLUE, BLUE_HERO));
    run(&rules, &mut game, RED, GameCommand::EndTurn).unwrap();
    assert!(listed(&rules, &game, BLUE, BLUE_HERO));
    // Each refusal says why, the one no command is given any more too (the wire's).
    let said = [
        ManageError::NotOnMap,
        ManageError::InTown,
        ManageError::LastHero,
    ]
    .map(|error| error.to_string());
    assert_eq!(
        said,
        [
            "the hero is in a town's garrison, not on the map",
            "the hero visits a town",
            "the hero is the player's last on the map, and it owns no town",
        ]
    );
}

// covers: GAM-MAN-003, GAM-DEC-001, GAM-DEC-003
#[test]
fn a_dismissal_waits_for_an_open_meeting() {
    let rules = rules_with(|_| {});
    let mut game = game(&rules, &towns_setup(&rules), 5000);
    // Red's hero steps onto its hired hero on T0's entrance: a meeting holds both.
    let hired = game.pool().record(slots(&game, RED)[0].unwrap()).unwrap();
    run(&rules, &mut game, RED, hire(T0, 0)).unwrap();
    let step = GameCommand::Adventure(h3_adventure::AdventureCommand::MoveHero {
        hero: RED_HERO,
        path: [ENTRANCE].to_vec(),
    });
    run(&rules, &mut game, RED, step).unwrap();
    assert!(game.meeting(RED).is_some());
    for hero in [RED_HERO, hired] {
        assert_eq!(
            run(&rules, &mut game, RED, dismiss(hero)),
            Err(GameCommandError::DecisionOpen)
        );
        assert!(!listed(&rules, &game, RED, hero));
        assert!(!legal_management(&game, &rules, Actor::Player(RED), hero).is_empty());
    }
}

// covers: GAM-MAN-003, GAM-LOS-002, TWN-TAV-006
#[test]
fn a_garrison_hero_is_dismissed_out_of_its_town() {
    // The Kingdom Overview's portrait of it opens its hero screen with Dismiss (0x51F55B: no town
    // under a hero on no tile): it leaves the garrison, told to its owner alone, its type free; the
    // town's bar is empty with it, told to each player that sees the garrison (R-l10-1).
    let rules = rules_with(|_| {});
    let mut setup = towns_setup(&rules);
    setup.heroes[0].pos = ENTRANCE;
    let garrisoned = |setup: &GameSetup| {
        let mut game = game(&rules, setup, 5000);
        let enter = GameCommand::Town(TownCommand::Heroes {
            town: T0,
            change: TownHeroChange::Enter,
        });
        run(&rules, &mut game, RED, enter).unwrap();
        game
    };
    let mut free = garrisoned(&setup);
    assert!(listed(&rules, &free, RED, RED_HERO));
    assert!(!listed(&rules, &free, BLUE, RED_HERO));
    let hero_type = free.hero(RED_HERO).unwrap().hero_type;
    let town = |game: &GameState, player| {
        let towns = observe(game, &rules, Viewer::Player(player)).towns;
        towns.into_iter().find(|view| view.town == T0)
    };
    let before = [RED, BLUE].map(|player| town(&free, player));
    let army = |view: &TownView| view.garrison.army.clone();
    let held = free.adventure().town_hero(T0).unwrap().army.clone();
    assert!(!held.is_empty());
    assert_eq!(before[0].as_ref().and_then(army), Some(held));
    let events = run(&rules, &mut free, RED, dismiss(RED_HERO)).unwrap();
    let removed = AdventureEvent {
        kind: AdventureEventKind::HeroRemoved {
            hero: RED_HERO,
            pos: ENTRANCE,
        },
        seen_by: Viewers::NONE.with(RED),
    };
    let mut told = vec![GameEvent::Adventure(removed)];
    for (player, before) in [RED, BLUE].into_iter().zip(before) {
        let after = town(&free, player);
        let changed = after.filter(|view| before.as_ref() != Some(view));
        told.extend(changed.iter().flat_map(|view| telling(player, view)));
    }
    assert_eq!(events, told);
    let empty = town(&free, RED).unwrap();
    assert_eq!(army(&empty), Some(Vec::new()));
    let facts = empty.owner_facts.as_ref().unwrap();
    assert!(!facts.garrison_hero);
    assert!(events.contains(&telling(RED, &empty)[0]));
    assert!(free.adventure().town_hero(T0).is_none());
    assert_eq!(free.pool().status(hero_type), Some(HeroStatus::Free));
    // Not the hero whose loss loses the scenario.
    setup.loss = crate::Loss::Hero(Some(RED_HERO));
    setup.players[1].human = false;
    let mut kept = garrisoned(&setup);
    assert!(!listed(&rules, &kept, RED, RED_HERO));
    let refused = run(&rules, &mut kept, RED, dismiss(RED_HERO));
    assert_eq!(refused, refusal(ManageError::Critical));
}
