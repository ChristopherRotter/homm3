//! Tests of the upgrade at an ally's visit (E09 T70; design note §131, survey
//! `E09-hero-buildings.md` §8.3: an ally's visitor upgrades its own stacks by the host town's
//! dwellings and pays from its own treasury): red on blue's team, red's visitor's imps upgraded
//! at blue's T1, never T1's upper bar (TWN-UPG-001); an ally's town without red's visitor and an
//! enemy's refuse it; an ally's visitor's army at an own town is never upgraded.

use h3_adventure::Pos;

use super::super::command::BLUE;
use super::super::learn::{BLUE_HERO, ENTRANCE, allied_setup};
use super::*;

/// [`allied_setup`] with T1 built with the upgraded dwelling (T0 by `own`), each hero 4 imps in
/// slot 0, each town's garrison 3 imps in slot 2.
fn allied(rules: &GameRuleset, own: &[u8], (team, visiting): (bool, bool)) -> crate::GameSetup {
    let mut setup = allied_setup(rules, (own, &[UPGRADED_SLOT]), team, visiting);
    let imp = creature(rules, "t:imp");
    for hero in &mut setup.heroes {
        hero.army = HeroArmy::Custom(vec![stack(0, imp, 4)]);
    }
    for town in &mut setup.towns {
        town.garrison = Some(vec![GarrisonStack {
            slot: 2,
            creature: GarrisonCreature::Creature(imp),
            count: 3,
        }]);
    }
    setup
}

// covers: TWN-UPG-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_upgrades_its_own_army_at_the_host_s_dwellings_and_pays_itself() {
    let rules = rules();
    let ent = creature(&rules, "t:ent");
    let mut game = game(&rules, &allied(&rules, &[], (true, true)));
    let blue = game.treasury(BLUE).unwrap().to_vec();
    // The visitor's army alone listed, never the upper bar's.
    assert_eq!(
        listed(&rules, &game),
        [upgrade(T1, TownArmy::Visitor, 0, ent)]
    );
    refused(
        &rules,
        &mut game,
        (RED, upgrade(T1, TownArmy::Garrison, 2, ent)),
        GameCommandError::Town(TownCommandError::NotOwner),
    );
    let events = run(
        &rules,
        &mut game,
        RED,
        upgrade(T1, TownArmy::Visitor, 0, ent),
    )
    .unwrap();
    // The ally sees red's hero's changed quick view, its army by slot (GAM-TEM-004; since E12 T32
    // ADV-INF-007's `HeroGlanced`).
    let view = crate::tests::glance::quick(&game, &rules, BLUE, RED_HERO);
    assert_eq!(view.army, Some(vec![stack(0, ent, 4)]));
    let mut expected = vec![
        paid(120),
        changed(ArmyRef::Hero(RED_HERO), 0, stack(0, ent, 4)),
    ];
    expected.extend(crate::tests::glance::glanced(BLUE, RED_HERO, &view));
    assert_eq!(events, expected);
    assert_eq!(gold(&game), 10_000 - 120);
    assert_eq!(game.treasury(BLUE).unwrap(), &blue[..]);
}

// covers: TWN-UPG-001, GAM-TEM-001
#[test]
fn an_ally_s_town_upgrades_nothing_without_the_player_s_visitor_nor_an_enemy_s() {
    let rules = rules();
    let ent = creature(&rules, "t:ent");
    for (team, visiting) in [(true, false), (false, true)] {
        let mut game = game(&rules, &allied(&rules, &[], (team, visiting)));
        assert!(listed(&rules, &game).is_empty());
        for army in [TownArmy::Visitor, TownArmy::Garrison] {
            refused(
                &rules,
                &mut game,
                (RED, upgrade(T1, army, 0, ent)),
                GameCommandError::Town(TownCommandError::NotOwner),
            );
        }
    }
}

// covers: TWN-UPG-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_s_army_is_never_upgraded_at_an_own_town() {
    let rules = rules();
    let ent = creature(&rules, "t:ent");
    let mut setup = allied(&rules, &[UPGRADED_SLOT], (true, false));
    setup.heroes[0].pos = Pos::new(0, 0, 0);
    setup.heroes[1].pos = ENTRANCE;
    let mut game = game(&rules, &setup);
    assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
    // T0's own garrison alone.
    assert_eq!(
        listed(&rules, &game),
        [upgrade(T0, TownArmy::Garrison, 2, ent)]
    );
    refused(
        &rules,
        &mut game,
        (RED, upgrade(T0, TownArmy::Visitor, 0, ent)),
        GameCommandError::Town(TownCommandError::NotOwner),
    );
}
