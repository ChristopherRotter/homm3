//! Tests of the Transformer at an ally's visit (E10 T3c2, the adventure lane's, `cross-lane`;
//! E10's design note §7, decisions 23, 24; survey `E09-trades.md` §7.7): red on blue's team, red's
//! visitor's army transformed at blue's T1, never T1's upper bar (the ally's garrison or its
//! garrison hero's army; TWN-TRF-001); an ally's town without red's visitor and an enemy's refuse
//! it; an ally's visitor's army at an own town is never transformed.

use h3_adventure::Pos;

use super::super::learn::{BLUE_HERO, ENTRANCE, T1_ENTRANCE, allied_setup, visit_under_garrison};
use super::*;

/// [`allied_setup`] with T1 built with a Transformer (T0 by `own`), each hero 4 gogs in slot 0
/// and 2 elves in slot 3, each town's garrison 3 gogs in slot 2.
fn allied(rules: &GameRuleset, own: &[u8], (team, visiting): (bool, bool)) -> crate::GameSetup {
    let mut setup = allied_setup(rules, (own, &[TRANSFORMER_SLOT]), team, visiting);
    let (gog, elf) = (creature(rules, "t:gog"), creature(rules, "t:elf"));
    for hero in &mut setup.heroes {
        hero.army = HeroArmy::Custom(vec![stack(0, gog, 4), stack(3, elf, 2)]);
    }
    for town in &mut setup.towns {
        town.garrison = Some(vec![GarrisonStack {
            slot: 2,
            creature: GarrisonCreature::Creature(gog),
            count: 3,
        }]);
    }
    setup
}

// covers: TWN-TRF-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_transforms_its_own_army_never_the_ally_s_garrison() {
    let rules = rules();
    let (imp, ent) = (creature(&rules, "t:imp"), creature(&rules, "t:ent"));
    let mut game = game(&rules, &allied(&rules, &[], (true, true)));
    // The visitor's army alone listed, never the upper bar's.
    assert_eq!(
        listed(&rules, &game),
        [
            transform(T1, TownArmy::Visitor, 0),
            transform(T1, TownArmy::Visitor, 3),
        ]
    );
    refused(
        &rules,
        &mut game,
        (RED, transform(T1, TownArmy::Garrison, 2)),
        TownCommandError::NotOwner,
    );
    let events = run(&rules, &mut game, RED, transform(T1, TownArmy::Visitor, 3)).unwrap();
    assert_eq!(
        events[0],
        changed(ArmyRef::Hero(RED_HERO), 3, stack(3, ent, 2))
    );
    assert_eq!(army(&game)[1], stack(3, ent, 2));
    run(&rules, &mut game, RED, transform(T1, TownArmy::Visitor, 0)).unwrap();
    assert_eq!(army(&game)[0], stack(0, imp, 4));
    // The ents change again (the tests' table: every creature but the elf into imps).
    assert_eq!(listed(&rules, &game), [transform(T1, TownArmy::Visitor, 3)]);
    // Blue's garrison hero in T1: its army is the upper bar, never red's to transform.
    let mut setup = allied(&rules, &[], (true, false));
    setup.heroes[1].pos = T1_ENTRANCE;
    let mut game = super::game(&rules, &setup);
    visit_under_garrison(&rules, &mut game);
    assert!(listed(&rules, &game).iter().all(|c| matches!(
        c,
        GameCommand::Town(TownCommand::Transform {
            town: T1,
            army: TownArmy::Visitor,
            ..
        })
    )));
    refused(
        &rules,
        &mut game,
        (RED, transform(T1, TownArmy::Garrison, 0)),
        TownCommandError::NotOwner,
    );
    let garrisoned = game.adventure().town_hero(T1).unwrap();
    assert_eq!(garrisoned.id, BLUE_HERO);
}

// covers: TWN-TRF-001, GAM-TEM-001
#[test]
fn an_ally_s_town_transforms_nothing_without_the_player_s_visitor_nor_an_enemy_s() {
    let rules = rules();
    for (team, visiting) in [(true, false), (false, true)] {
        let mut game = game(&rules, &allied(&rules, &[], (team, visiting)));
        assert!(listed(&rules, &game).is_empty());
        for army in [TownArmy::Visitor, TownArmy::Garrison] {
            refused(
                &rules,
                &mut game,
                (RED, transform(T1, army, 0)),
                TownCommandError::NotOwner,
            );
        }
    }
}

// covers: TWN-TRF-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_s_army_is_never_transformed_at_an_own_town() {
    let rules = rules();
    let mut setup = allied(&rules, &[TRANSFORMER_SLOT], (true, false));
    setup.heroes[0].pos = Pos::new(0, 0, 0);
    setup.heroes[1].pos = ENTRANCE;
    let mut game = game(&rules, &setup);
    assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
    // T0's own garrison alone.
    assert_eq!(
        listed(&rules, &game),
        [transform(T0, TownArmy::Garrison, 2)]
    );
    refused(
        &rules,
        &mut game,
        (RED, transform(T0, TownArmy::Visitor, 0)),
        TownCommandError::NoVisitor,
    );
}
