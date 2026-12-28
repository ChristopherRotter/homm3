//! Tests of an ally's town as its owner's team sees it (E24 M8, MCL-Q195; TWN-VEW-004): its
//! buildings are every team-mate's from anywhere and at any time, on every turn, but the Mana
//! Vortex's flag, which is its owner's and a visiting ally's; an enemy, a player outside the game
//! and, once the town changed hands, its former team see none. Each change is told to every player
//! of the team as the owner's is. Three players on the learning tests' game: red and blue one team,
//! green the other; red's T0 on (1, 1) with red's hero on its entrance, blue's T1 on (3, 0) without
//! a garrison, each with Mage Guild 1.

use h3_adventure::AdventureCommand;
use h3_towns::BuildingId;

use super::super::learn::{
    BESIDE_T1, GUILD_SLOT, RED_HERO, T1_ENTRANCE, TAVERN_SLOT, building, game, rules, setup,
};
use super::*;
use crate::{Answer, HireAnswer, thieves_guild, town_screen};

const GREEN: PlayerId = PlayerId::new(2);

/// The three players' game, blue's T1 built by `slots`.
fn three(rules: &GameRuleset, slots: &[u8]) -> GameState {
    let mut setup = setup(rules, &[GUILD_SLOT]);
    setup.towns[1].buildings = super::super::learn::setup(rules, slots).towns[1].buildings;
    setup.towns[1].garrison = Some(Vec::new());
    setup.players[1].team = 0;
    let mut green = setup.players[1];
    (green.colour, green.team, green.start) = (2, 1, Default::default());
    setup.players.push(green);
    let hero = crate::tests::bystander(GREEN, BESIDE_T1);
    setup.heroes.push(hero);
    game(rules, &setup)
}

/// `viewer`'s view of `town`'s buildings, none without them or without a view.
fn buildings(
    rules: &GameRuleset,
    game: &GameState,
    viewer: PlayerId,
    town: TownId,
) -> Option<TownBuildingsView> {
    let towns = observe(game, rules, Viewer::Player(viewer)).towns;
    let view = towns.into_iter().find(|view| view.town == town)?;
    view.buildings
}

/// `buildings` as the owner's team sees them from afar: without the Mana Vortex's flag.
fn afar(buildings: Option<TownBuildingsView>) -> Option<TownBuildingsView> {
    buildings.map(|view| TownBuildingsView {
        vortex: false,
        ..view
    })
}

/// `player`'s `command` played, each player's view of each town's buildings moving as it is told
/// (SRV-Q26): the last told is its view now, one not told is as it was. Its events.
fn played(
    rules: &GameRuleset,
    game: &mut GameState,
    player: PlayerId,
    command: GameCommand,
) -> Vec<GameEvent> {
    let seen = |game: &GameState| {
        [RED, BLUE, GREEN].map(|viewer| [T0, T1].map(|town| buildings(rules, game, viewer, town)))
    };
    let before = seen(game);
    let events = run(rules, game, player, command);
    for (viewer, (before, after)) in [RED, BLUE, GREEN].iter().zip(before.iter().zip(seen(game))) {
        for ((town, before), after) in [T0, T1].into_iter().zip(before).zip(after) {
            let told = told_buildings(&events, town);
            let mut told = told.iter().rev().filter(|(to, _)| to == viewer);
            let last = told.next().map_or(*before, |&(_, told)| told);
            assert_eq!(last, after, "{viewer:?} {town:?}");
        }
    }
    events
}

/// The next player's turn.
fn end(rules: &GameRuleset, game: &mut GameState, player: PlayerId) -> Vec<GameEvent> {
    played(rules, game, player, GameCommand::EndTurn)
}

fn walk(hero: u16, to: Pos) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: h3_contracts::HeroId::new(hero),
        path: vec![to],
    })
}

// covers: TWN-VEW-004, TWN-VEW-008, GAM-TEM-001
#[test]
fn every_player_of_the_owner_s_team_sees_the_buildings_from_anywhere_and_no_other() {
    let rules = rules();
    let mut game = three(&rules, &[GUILD_SLOT]);
    // Red far from T1: blue's own view but the Vortex's flag; no slot the guild does not show.
    for turn in [RED, BLUE, GREEN] {
        let own = buildings(&rules, &game, BLUE, T1);
        assert!(own.is_some_and(|view| view.vortex && view.guild.level(1).flatten().count() == 1));
        assert_eq!(buildings(&rules, &game, RED, T1), afar(own), "{turn:?}");
        assert_eq!(
            buildings(&rules, &game, BLUE, T0),
            afar(buildings(&rules, &game, RED, T0))
        );
        for other in [GREEN, PlayerId::new(5)] {
            for town in [T0, T1] {
                assert_eq!(buildings(&rules, &game, other, town), None);
                assert_eq!(town_screen(&game, &rules, other, town), None);
            }
        }
        // The screen's facts beside the view: the owner's, nothing of its bars'.
        let screen = town_screen(&game, &rules, RED, T1).unwrap();
        assert!(screen.upgrades.is_empty() && screen.merchants.is_none());
        // Never the legal builds.
        assert_eq!(game.town_offer(&rules, RED, T1), None);
        // The computer's world of red's shows red the same.
        let world = game.world(&rules, RED, 3);
        let towns = |game: &GameState| observe(game, &rules, Viewer::Player(RED)).towns;
        assert_eq!(towns(&world), towns(&game));
        end(&rules, &mut game, turn);
    }
}

// covers: TWN-VEW-004, GAM-TEM-001
#[test]
fn each_change_of_an_ally_s_town_is_told_to_the_whole_team() {
    let rules = rules();
    let mut game = three(&rules, &[GUILD_SLOT]);
    let told = |events: &[GameEvent], to| {
        let told = told_buildings(events, T1).into_iter();
        told.filter(|&(viewer, _)| viewer == to).count()
    };
    // Blue's Library, then its first dwelling: the guild's spare and the creatures told to red.
    let dwelling = BuildingId::from_index(super::super::growth::DWELLING_1).unwrap();
    for (day, build_of) in [building(&rules, "library"), dwelling]
        .into_iter()
        .enumerate()
    {
        end(&rules, &mut game, RED);
        let events = played(&rules, &mut game, BLUE, build(T1, build_of));
        assert_eq!((told(&events, RED), told(&events, BLUE)), (1, 1), "{day}");
        if day == 0 {
            end(&rules, &mut game, BLUE);
            end(&rules, &mut game, GREEN);
        }
    }
    let view = buildings(&rules, &game, RED, T1).unwrap();
    assert_eq!(view.guild.level(1).flatten().count(), 2);
    let grown = view.available.as_slice()[0];
    assert!(grown > 1);
    // A purchase: the count left.
    game.set_resource(BLUE, GOLD, 10_000);
    let recruit = TownCommand::Recruit {
        town: T1,
        building: dwelling,
    };
    played(&rules, &mut game, BLUE, GameCommand::Town(recruit));
    let hire = HireAnswer::Buy {
        creature: IMP,
        amount: 1,
    };
    let events = played(
        &rules,
        &mut game,
        BLUE,
        GameCommand::Answer(Answer::Hire(hire)),
    );
    assert_eq!(told(&events, RED), 1);
    let left = || buildings(&rules, &game, RED, T1).map(|view| view.available.as_slice()[0]);
    assert_eq!(left(), Some(grown - 1));
    // The week's growth.
    end(&rules, &mut game, BLUE);
    while game.day() < 8 {
        end(&rules, &mut game, GREEN);
        if game.day() < 8 {
            end(&rules, &mut game, RED);
            end(&rules, &mut game, BLUE);
        }
    }
    let view = buildings(&rules, &game, RED, T1).unwrap();
    assert!(view.available.as_slice()[0] > grown);
}

// covers: TWN-VEW-004, TWN-CAP-001, GAM-TEM-001
#[test]
fn a_town_taken_is_its_new_owner_s_team_s_and_its_former_one_s_no_more() {
    let rules = rules();
    let mut game = three(&rules, &[GUILD_SLOT]);
    end(&rules, &mut game, RED);
    end(&rules, &mut game, BLUE);
    // Green takes T1: neither red nor blue sees its buildings nor may open its screen.
    let hero = game.adventure().heroes().iter().find(|h| h.owner == GREEN);
    let hero = hero.unwrap().id.raw();
    played(&rules, &mut game, GREEN, walk(hero, T1_ENTRANCE));
    assert!(buildings(&rules, &game, GREEN, T1).is_some());
    for lost in [RED, BLUE] {
        assert_eq!(buildings(&rules, &game, lost, T1), None);
        assert_eq!(town_screen(&game, &rules, lost, T1), None);
    }
    played(&rules, &mut game, GREEN, walk(hero, Pos::new(3, 1, 0)));
    played(&rules, &mut game, GREEN, walk(hero, Pos::new(3, 2, 0)));
    end(&rules, &mut game, GREEN);
    // Red takes it from green: blue, its former owner, sees it as red's ally.
    played(
        &rules,
        &mut game,
        RED,
        walk(RED_HERO.raw(), Pos::new(2, 1, 0)),
    );
    played(&rules, &mut game, RED, walk(RED_HERO.raw(), T1_ENTRANCE));
    let own = buildings(&rules, &game, RED, T1);
    assert!(own.is_some());
    assert_eq!(buildings(&rules, &game, BLUE, T1), afar(own));
    assert_eq!(buildings(&rules, &game, GREEN, T1), None);
}

// covers: TWN-TAV-007, GAM-RUM-005, GAM-TEM-001
#[test]
fn an_ally_s_tavern_opens_the_guild_at_the_viewer_s_own_level() {
    let rules = rules();
    // Neither red nor green has a Tavern, blue has: red's guild opens there at level 0.
    let mut game = three(&rules, &[TAVERN_SLOT]);
    let level = |game: &GameState, viewer| thieves_guild(game, &rules, viewer).map(|g| g.level);
    assert_eq!(level(&game, RED), Some(0));
    // Not on another's turn; green's own turn shows an enemy's Tavern opens nothing.
    end(&rules, &mut game, RED);
    assert_eq!((level(&game, RED), level(&game, BLUE)), (None, Some(1)));
    end(&rules, &mut game, BLUE);
    assert_eq!(level(&game, GREEN), None);
    // No Tavern in the team: none.
    let game = three(&rules, &[GUILD_SLOT]);
    assert_eq!(level(&game, RED), None);
}
