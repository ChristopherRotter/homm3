//! Tests of an ally's heroes told with a town's screen (E24 M7 T9; TWN-VEW-009, GAM-SPL-002):
//! [`town_screen`]'s `allies` are the other players' heroes of the bars, for whoever may open the
//! town's screen and only while they stand there: a visitor with its facts and army, a garrison
//! hero whole as its owner sees it, its book told to the same player and no other.

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::super::learn::{
    BESIDE_T1, BLUE_HERO, ENTRANCE, GUILD_SLOT, T1_ENTRANCE, rules, rules_with,
    visit_under_garrison,
};
use super::super::town_object;
use h3_adventure::{ArmyCommand, ArmyRef, ArmySlot, Holds, Mission, MissionView, QuestSetup};
use h3_content::Formation;
use h3_towns::BuildingRoles;

use super::*;
use crate::{Actor, AllyHeroView, AllySeen, HeroArtifactsSetup, Manage, Viewer, observe};

/// The allies' heroes `player`'s screen of `town` tells; asking changes nothing.
fn told(
    (rules, game): (&GameRuleset, &GameState),
    player: PlayerId,
    town: TownId,
) -> Vec<AllyHeroView> {
    let before = game.state_hash();
    let screen = town_screen(game, rules, player, town);
    assert_eq!(game.state_hash(), before);
    screen.map_or_else(Vec::new, |screen| screen.allies)
}

/// `hero` told is what `owner`'s own view shows of it, on the map or in the garrison; whether it is
/// a visitor offered a book, none a garrison hero.
fn seen(
    (rules, game): (&GameRuleset, &GameState),
    hero: &AllyHeroView,
    owner: PlayerId,
) -> Option<bool> {
    let view = observe(game, rules, Viewer::Player(owner));
    let own = view.heroes.iter().find(|info| info.id == hero.id).unwrap();
    let adventure = game.adventure();
    let held = adventure.town_heroes().iter().map(|(_, on)| on);
    let on = (adventure.heroes().iter().chain(held))
        .find(|on| on.id == hero.id)
        .unwrap();
    assert_eq!((on.owner, &on.army), (owner, &hero.army));
    assert_eq!(own.hero_type, hero.hero_type);
    match &hero.seen {
        AllySeen::Held {
            details,
            facts,
            formation,
            tactics,
            quests,
        } => {
            // Its owner's quest log (E24 L5, MCL-Q331 (b)).
            assert_eq!(quests, &view.quests);
            assert_eq!(own.details.as_ref(), Some(details));
            assert_eq!(own.facts.as_ref(), Some(facts));
            assert_eq!((*formation, *tactics), (on.formation, on.tactics));
            None
        }
        AllySeen::Visitor {
            stacks,
            book,
            screen,
        } => {
            // What its hero screen shows, the Kingdom Overview's portrait's.
            assert_eq!(own.details.as_ref(), Some(&screen.details));
            assert_eq!(own.facts.as_ref(), Some(&screen.facts));
            let own_flags = (on.formation, on.tactics);
            assert_eq!((screen.formation, screen.tactics), own_flags);
            assert_eq!(screen.quests, view.quests);
            // The tests' towns give no morale and no luck: the owner's own numbers.
            assert_eq!(Some(stacks), own.facts.as_ref().map(|facts| &facts.stacks));
            Some(*book)
        }
    }
}

/// Blue on red's team or not (`team`), blue's hero on red's T0's entrance, red's beside T1.
fn visited(rules: &GameRuleset, team: bool) -> GameState {
    let mut setup = allied_setup(rules, (&[GUILD_SLOT], &[GUILD_SLOT]), team, false);
    setup.heroes[1].pos = ENTRANCE;
    game(rules, &setup)
}

// covers: TWN-VEW-009, GAM-SPL-002, GAM-HER-004, TWN-GLD-007
#[test]
fn an_ally_s_visitor_is_told_to_the_town_s_owner_alone_while_it_stands_there() {
    let rules = rules();
    let mut game = visited(&rules, true);
    let allies = told((&rules, &game), RED, T0);
    assert_eq!(allies.iter().map(|a| a.id).collect::<Vec<_>>(), [BLUE_HERO]);
    // Its army, its stacks' numbers and what its hero screen shows, which the Kingdom Overview's
    // portrait opens, its book with it; it wears a book, so the guild offers none.
    assert_eq!(seen((&rules, &game), &allies[0], BLUE), Some(false));
    let open = town_command(TownCommand::Open { town: T0 });
    run(&rules, &mut game, RED, open).unwrap();
    let book = game.book_spells(&rules, BLUE, BLUE_HERO);
    assert!(book.as_ref().is_some_and(|book| !book.is_empty()));
    assert_eq!(game.book_spells(&rules, RED, BLUE_HERO), book);
    // On blue's turn too; red's hero to nobody at red's own town.
    assert_eq!(told((&rules, &game), BLUE, T0), []);
    end_turn(&rules, &mut game, RED);
    let allies = told((&rules, &game), RED, T0);
    assert_eq!(allies.iter().map(|a| a.id).collect::<Vec<_>>(), [BLUE_HERO]);
    assert_eq!(seen((&rules, &game), &allies[0], BLUE), Some(false));
    // Blue's hero steps off: red is told nothing more of it.
    let away = AdventureCommand::MoveHero {
        hero: BLUE_HERO,
        path: [Pos::new(1, 2, 0)].to_vec(),
    };
    run(&rules, &mut game, BLUE, GameCommand::Adventure(away)).unwrap();
    assert_eq!(told((&rules, &game), RED, T0), []);
    assert_eq!(game.book_spells(&rules, RED, BLUE_HERO), None);
}

// covers: TWN-VEW-009, TWN-GLD-007
#[test]
fn an_ally_s_visitor_without_a_book_is_told_so_where_the_guild_stands() {
    // What the guild's offer asks (`mage_guild_open` 0x5CE560), whatever the owner's gold; none
    // without the guild, and once the owner bought it.
    let rules = rules();
    for guild in [true, false] {
        let own: &[u8] = if guild { &[GUILD_SLOT] } else { &[] };
        let mut setup = allied_setup(&rules, (own, &[]), true, false);
        setup.heroes[1].pos = ENTRANCE;
        setup.heroes[1].details.artifacts = Some(HeroArtifactsSetup {
            worn: h3_heroes::wearing(rules.core(), &[]),
            backpack: Vec::new(),
        });
        let mut game = game(&rules, &setup);
        let offered = |game: &GameState| {
            let hero = &told((&rules, game), RED, T0)[0];
            seen((&rules, game), hero, BLUE).unwrap()
        };
        assert_eq!(offered(&game), guild);
        game.set_resource(RED, h3_content::ResourceId::from_raw(0), 0);
        assert_eq!(offered(&game), guild);
        if guild {
            game.set_resource(RED, h3_content::ResourceId::from_raw(0), 500);
            let buy = town_command(TownCommand::BuySpellBook { town: T0 });
            run(&rules, &mut game, RED, buy).unwrap();
            assert!(!offered(&game));
        }
    }
}

// covers: TWN-VEW-009, GAM-SPL-002
#[test]
fn an_ally_s_town_tells_its_garrison_hero_whole_at_the_visit_and_its_owner_the_visitor() {
    let rules = rules();
    let mut setup = allied_setup(&rules, (&[], &[GUILD_SLOT]), true, false);
    setup.heroes[1].pos = T1_ENTRANCE;
    let mut game = game(&rules, &setup);
    // Red's hero beside the town: no screen, no hero of it.
    assert_eq!(told((&rules, &game), RED, T1), []);
    visit_under_garrison(&rules, &mut game);
    let allies = told((&rules, &game), RED, T1);
    assert_eq!(allies.iter().map(|a| a.id).collect::<Vec<_>>(), [BLUE_HERO]);
    // Its hero screen opens from its portrait: its details and its book.
    assert_eq!(seen((&rules, &game), &allies[0], BLUE), None);
    let book = game.book_spells(&rules, RED, BLUE_HERO);
    assert!(book.as_ref().is_some_and(|book| !book.is_empty()));
    assert_eq!(book, game.book_spells(&rules, BLUE, BLUE_HERO));
    // The owner's screen: its garrison hero its own, red's the ally's told as a visitor.
    let owner = told((&rules, &game), BLUE, T1);
    assert_eq!(owner.iter().map(|a| a.id).collect::<Vec<_>>(), [RED_HERO]);
    assert_eq!(seen((&rules, &game), &owner[0], RED), Some(false));
    let visitor_s = game.book_spells(&rules, BLUE, RED_HERO);
    assert_eq!(visitor_s, game.book_spells(&rules, RED, RED_HERO));
    // The visit over, no hero of the town's is told to red.
    step(&rules, &mut game, BESIDE_T1);
    assert_eq!(told((&rules, &game), RED, T1), []);
    assert_eq!(game.book_spells(&rules, RED, BLUE_HERO), None);
}

// covers: TWN-VEW-009, ADV-QST-011
#[test]
fn an_ally_s_garrison_hero_is_told_with_its_owner_s_quest_log_during_the_visit() {
    // E24 L5, MCL-Q331 (b): the hero screen's Quest Log opens the log of the hero's owner
    // (`quest_log_open` 0x52E430 given the hero's +0x22 at 0x4DD5BB); a visitor's of one's own town
    // with it (E24 L10, [`seen`]), an ally's nowhere else.
    let rules = rules();
    let mut setup = allied_setup(&rules, (&[], &[]), true, false);
    setup.heroes[1].pos = T1_ENTRANCE;
    let hut = Pos::new(2, 0, 0);
    setup.map.objects.push(h3_adventure::ObjectSetup {
        anchor: hut,
        object_type: rules.adventure().object_type_by_key("t:seer"),
        scenery: Default::default(),
        holds: Holds::Quest(Box::new(QuestSetup {
            mission: Mission::Level(30),
            deadline: Some(20),
            reward: None,
        })),
        owner: None,
        ..town_object(&rules, (2, 0), None)
    });
    let mut game = game(&rules, &setup);
    // Blue's hero visits the hut beside its town and returns; red's never does.
    end_turn(&rules, &mut game, RED);
    for to in [hut, T1_ENTRANCE] {
        let step = AdventureCommand::MoveHero {
            hero: BLUE_HERO,
            path: [to].to_vec(),
        };
        run(&rules, &mut game, BLUE, GameCommand::Adventure(step)).unwrap();
    }
    end_turn(&rules, &mut game, BLUE);
    assert_eq!(told((&rules, &game), RED, T1), []);
    visit_under_garrison(&rules, &mut game);
    let log = |game: &GameState| match &told((&rules, game), RED, T1)[..] {
        [
            AllyHeroView {
                seen: AllySeen::Held { quests, .. },
                ..
            },
        ] => quests.clone(),
        other => panic!("{other:?}"),
    };
    let quests = log(&game);
    assert_eq!(quests.len(), 1);
    assert_eq!((quests[0].anchor, quests[0].deadline), (hut, Some(20)));
    assert_eq!(quests[0].mission, MissionView::Level(30));
    // Red's own log holds none of it, and the visit over red is told nothing.
    let own = |player| observe(&game, &rules, Viewer::Player(player)).quests;
    assert_eq!((own(RED), own(BLUE)), (Vec::new(), quests));
    step(&rules, &mut game, BESIDE_T1);
    assert_eq!(told((&rules, &game), RED, T1), []);
}

// covers: TWN-VEW-009, GAM-TEM-003
#[test]
fn another_team_s_hero_is_never_told_and_an_ally_s_never_managed() {
    let rules = rules();
    let game = visited(&rules, false);
    assert_eq!(told((&rules, &game), RED, T0), []);
    assert_eq!(game.book_spells(&rules, RED, BLUE_HERO), None);
    // What the original's hero screen would let red change of its ally's hero the engine refuses
    // (MCL-Q330): its formation, its flag, a stack moved within its army.
    let mut game = visited(&rules, true);
    assert_eq!(
        crate::legal_management(&game, &rules, Actor::Player(RED), BLUE_HERO),
        []
    );
    let slot = |slot| ArmySlot {
        army: ArmyRef::Hero(BLUE_HERO),
        slot,
    };
    let before = game.state_hash();
    for manage in [
        Manage::Formation {
            hero: BLUE_HERO,
            formation: Formation::Tight,
        },
        Manage::Tactics {
            hero: BLUE_HERO,
            on: true,
        },
        Manage::Army(ArmyCommand::Move {
            from: slot(0),
            to: slot(1),
        }),
    ] {
        let refused = run(&rules, &mut game, RED, GameCommand::Manage(manage.clone()));
        assert!(refused.is_err(), "{manage:?}");
        assert_eq!(game.state_hash(), before);
    }
}

// covers: TWN-VEW-009, GAM-HER-005, TWN-SIE-003
#[test]
fn a_visitor_s_numbers_hold_the_town_s_morale_and_luck() {
    // `creature_dialog` with the hero and the town (`stack_base_morale` 0x44AE60): the town's
    // building's morale 2 and luck 1 over the owner's own numbers.
    let slot = 30;
    let rules = rules_with(
        |_| {},
        |buildings| {
            let mut shrine = buildings[0].clone();
            shrine.key = "shrine".into();
            shrine.slot = Some(slot);
            shrine.roles = BuildingRoles::default();
            (shrine.roles.morale, shrine.roles.luck) = (2, 1);
            shrine.requires.clear();
            shrine.auto_with.clear();
            shrine.supersedes.clear();
            buildings.push(shrine);
        },
        |_| {},
    );
    for built in [false, true] {
        let own: &[u8] = if built { &[slot] } else { &[] };
        let mut setup = allied_setup(&rules, (own, &[]), true, false);
        setup.heroes[1].pos = ENTRANCE;
        let game = game(&rules, &setup);
        let allies = told((&rules, &game), RED, T0);
        let AllySeen::Visitor { stacks, .. } = &allies[0].seen else {
            panic!("{allies:?}");
        };
        let view = observe(&game, &rules, Viewer::Player(BLUE));
        let own = view.heroes.iter().find(|info| info.id == BLUE_HERO);
        let own = &own.unwrap().facts.as_ref().unwrap().stacks;
        let (morale, luck) = if built { (2, 1) } else { (0, 0) };
        let pairs: Vec<_> = stacks.iter().map(|s| (s.morale, s.luck)).collect();
        let expected: Vec<_> = (own.iter())
            .map(|s| (s.morale + morale, s.luck + luck))
            .collect();
        assert_eq!(pairs, expected);
        assert!(!pairs.is_empty());
    }
}
