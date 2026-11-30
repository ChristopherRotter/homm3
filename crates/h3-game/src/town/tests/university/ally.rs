//! Tests of the University at an ally's visit (E10 T3c2, the adventure lane's, `cross-lane`;
//! E10's design note §7, decisions 23, 24; survey `E09-trades.md` §6.5): red on blue's team, red's
//! hero on the entrance of blue's T1 studies there at red's treasury, never blue's garrison hero
//! (TWN-UNI-001); an ally's town without red's visitor and an enemy's refuse it; an ally's visitor
//! at an own town is never the student.

use h3_adventure::Pos;

use super::super::command::BLUE;
use super::super::learn::{ENTRANCE, T1_ENTRANCE, allied_setup, visit_under_garrison};
use super::*;

// covers: TWN-UNI-001, GAM-DEC-006, GAM-TEM-001
#[test]
fn an_ally_s_visitor_studies_at_the_ally_s_university_at_its_own_treasury() {
    let rules = rules();
    let lore = skill(&rules, "t:lore");
    // Blue's hero in T1's garrison, red's the visitor.
    let mut setup = allied_setup(&rules, (&[], &[UNIVERSITY_SLOT]), true, false);
    setup.heroes[1].pos = T1_ENTRANCE;
    let mut game = game(&rules, &setup);
    visit_under_garrison(&rules, &mut game);
    let blue_gold = game.treasury(BLUE).unwrap()[GOLD.index()];
    // The visitor alone is listed and studies; the ally's garrison hero never.
    assert_eq!(listed(&rules, &game), [university(T1, RED_HERO)]);
    refused(
        &rules,
        &mut game,
        (RED, T1, BLUE_HERO),
        TownCommandError::NotTownHero,
    );
    let events = run(&rules, &mut game, RED, university(T1, RED_HERO)).unwrap();
    assert_eq!(
        events,
        [GameEvent::UniversityOpened {
            player: RED,
            hero: RED_HERO,
            place: UniversityPlace::Town(T1),
        }]
    );
    let gold = game.treasury(RED).unwrap()[GOLD.index()];
    let events = run(&rules, &mut game, RED, answer(UniversityAnswer::Buy(1))).unwrap();
    assert_eq!(
        events,
        [
            GameEvent::ResourcePaid {
                player: RED,
                resource: GOLD,
                amount: 2000,
            },
            GameEvent::HeroChanged {
                player: RED,
                hero: RED_HERO,
                change: HeroChange::RaiseSkill {
                    skill: lore,
                    level: 1,
                },
            },
        ]
    );
    assert_eq!(game.treasury(RED).unwrap()[GOLD.index()], gold - 2000);
    assert_eq!(game.treasury(BLUE).unwrap()[GOLD.index()], blue_gold);
}

// covers: TWN-UNI-001, GAM-TEM-001
#[test]
fn an_ally_s_town_teaches_nothing_without_the_player_s_visitor_nor_an_enemy_s() {
    let rules = rules();
    for (team, visiting) in [(true, false), (false, true)] {
        let setup = allied_setup(&rules, (&[], &[UNIVERSITY_SLOT]), team, visiting);
        let mut game = game(&rules, &setup);
        assert!(listed(&rules, &game).is_empty());
        refused(
            &rules,
            &mut game,
            (RED, T1, RED_HERO),
            TownCommandError::NotOwner,
        );
    }
}

// covers: TWN-UNI-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_is_never_an_own_town_s_student() {
    let rules = rules();
    let mut setup = allied_setup(&rules, (&[UNIVERSITY_SLOT], &[]), true, false);
    setup.heroes[0].pos = Pos::new(0, 0, 0);
    setup.heroes[1].pos = ENTRANCE;
    let mut game = game(&rules, &setup);
    assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
    assert!(listed(&rules, &game).is_empty());
    refused(
        &rules,
        &mut game,
        (RED, T0, BLUE_HERO),
        TownCommandError::NotTownHero,
    );
}
