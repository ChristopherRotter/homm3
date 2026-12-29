//! Tests of the original computer's Town Portal (TWN-TPT-004; E09 T92c, `TWN-QUIRK-38`, under
//! AI-QUIRK-1's flag): for a computer red with the flag on, the walk's jump (`ai_hero_walk`
//! 0x4304DD..0x430539) with no points minimum, no ground test, red's own towns (below Advanced the
//! nearest on the hero's level, the caster an obstacle), the points and the cost at the mastery on
//! the destination and no arrival (no learning, no goal test); for a human red with the flag on
//! and a computer red without it (`strict-fixed`) the human's cast (TWN-TPT-001 to -003). On
//! [`super`]'s game: red's T0 on (1, 1) and blue's T1 on (3, 0), both with Mage Guild 1.

use alloc::vec;

use h3_adventure::{AdventureEventKind, CastError, Holds, ObjectSetup, Pos, Scenery, TileMask};
use h3_contracts::HeroId;
use h3_heroes::ArtifactInstance;
use h3_towns::{TownCommand, TownHeroChange};

use super::super::command::{RED, T0, run};
use super::super::learn::{
    BESIDE_T1, ENTRANCE, RED_HERO, T1_ENTRANCE, game, level_1, taught, town_command,
};
use super::{RING, cast, caster, listed, rules_of, setup, targets};
use crate::{
    GameCommandError, GameEvent, GameRuleset, GameSetup, GameState, Goal, MapCastError, Victory,
};

/// Red's seat and the flag, `(human, slips)`: the computer's form for the first alone (a human
/// with the flag, a computer under `strict-fixed` cast the human's).
const FORMS: [(bool, bool); 3] = [(false, true), (true, true), (false, false)];

/// T1 red's on the level below, at (3, 0): nearer red's hero beside T1 (1) than T0 (4).
const UNDER: Pos = Pos::new(3, 0, 1);

/// A ground of type `k` lying on `tile`.
fn ground(rules: &GameRuleset, k: &str, tile: Pos) -> ObjectSetup {
    ObjectSetup {
        anchor: tile,
        blocked: TileMask::default(),
        visitable: TileMask::default(),
        object_type: rules.adventure().object_type_by_key(k),
        amount: None,
        drawn: TileMask::from_bits(1),
        monster: None,
        guards: None,
        scenery: Scenery::Other,
        class: 0,
        holds: Holds::Nothing,
        owner: None,
    }
}

/// Red's game in `form` ([`FORMS`]): [`setup`] at `mastery` (blue no ally), red human or not,
/// `edit`ed, its hero with 100 spell points.
fn red(
    (human, slips): (bool, bool),
    mastery: u8,
    edit: impl FnOnce(&GameRuleset, &mut GameSetup),
) -> (GameRuleset, GameState) {
    let rules = rules_of(slips);
    let mut setup = setup(&rules, false, mastery);
    setup.players[0].human = human;
    edit(&rules, &mut setup);
    let mut game = game(&rules, &setup);
    game.set_mana(RED_HERO, 100);
    (rules, game)
}

// covers: TWN-TPT-004
#[test]
fn twn_tpt_004_a_computer_s_portal_makes_no_arrival() {
    // Red's second hero in T0's garrison and the transport goal's artifact on the traveller: the
    // human's cast teaches the garrison hero and meets the goal (TWN-TPT-003); the computer's jump
    // neither (`hero_relocate` 0x41D930 alone: no `town_heroes_learn_spells` 0x41D867, no
    // `town_portal_transport_test` 0x41D905).
    for form in FORMS {
        let computer = form == FORMS[0];
        let keeper = HeroId::new(2);
        let (rules, mut game) = red(form, 1, |_, setup| {
            let mut second = setup.heroes[0].clone();
            second.pos = ENTRANCE;
            setup.heroes.push(second);
            setup.victory = Victory::Special {
                goal: Goal::Transport {
                    artifact: RING,
                    town: T0,
                },
                standard_also: true,
                computers_too: true,
            };
        });
        game.set_backpack(RED_HERO, vec![ArtifactInstance::from(RING)]);
        let enter = town_command(TownCommand::Heroes {
            town: T0,
            change: TownHeroChange::Enter,
        });
        run(&rules, &mut game, RED, enter).unwrap();
        let [slot, _] = level_1(&game, T0);
        assert!(!game.hero(keeper).unwrap().spells.contains(&slot));
        assert_eq!(listed(&rules, &game), [cast(&rules, None)]);
        let (_, points, mana) = caster(&game);
        let events = run(&rules, &mut game, RED, cast(&rules, None)).unwrap();
        assert_eq!(
            caster(&game),
            (ENTRANCE, points - 300, mana - 3),
            "{form:?}"
        );
        assert_eq!(game.adventure().town_visitor(T0), Some(RED_HERO));
        let learnt = if computer {
            vec![]
        } else {
            vec![(RED, keeper, slot)]
        };
        assert_eq!(taught(&events), learnt, "{form:?}");
        assert_eq!(game.is_over(), !computer, "{form:?}");
    }
}

// covers: TWN-TPT-004
#[test]
fn twn_tpt_004_a_computer_s_portal_jumps_short_of_its_points_to_0() {
    // Both towns red's, from Advanced: back and forth, 300 points and 3 spell points a jump. The
    // human's lists the caster's own town (MCL-Q218) and refuses below 300 (GENRLTXT 126); the
    // computer's lists only a town without a hero on it and jumps with what is left, at least 0
    // (0x430520..0x430539), at 0 too.
    for form in FORMS {
        let computer = form == FORMS[0];
        let (rules, mut game) = red(form, 2, |_, setup| setup.map.objects[1].owner = Some(RED));
        let both = vec![ENTRANCE, T1_ENTRANCE];
        assert_eq!(targets(&rules, &game), both);
        let (_, mut points, mut mana) = caster(&game);
        let mut to = ENTRANCE;
        while points >= 300 {
            run(&rules, &mut game, RED, cast(&rules, Some(to))).unwrap();
            (points, mana) = (points - 300, mana - 3);
            assert_eq!(caster(&game), (to, points, mana), "{form:?}");
            to = if to == ENTRANCE {
                T1_ENTRANCE
            } else {
                ENTRANCE
            };
            let listed = match (computer, points >= 300) {
                (true, _) => vec![to],
                (false, true) => both.clone(),
                (false, false) => vec![],
            };
            assert_eq!(targets(&rules, &game), listed, "{form:?}");
        }
        let was = game.clone();
        let result = run(&rules, &mut game, RED, cast(&rules, Some(to)));
        if computer {
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(caster(&game), (to, 0, mana - 3));
            let back = if to == ENTRANCE {
                T1_ENTRANCE
            } else {
                ENTRANCE
            };
            run(&rules, &mut game, RED, cast(&rules, Some(back))).unwrap();
            assert_eq!(caster(&game), (back, 0, mana - 6));
        } else {
            assert_eq!(
                result,
                Err(GameCommandError::Cast(MapCastError::Adventure(
                    CastError::NoPoints
                )))
            );
            assert_eq!(game, was);
            assert!(targets(&rules, &game).is_empty());
        }
    }
}

// covers: TWN-TPT-004
#[test]
fn twn_tpt_004_no_ground_and_the_owner_s_nearest_town_on_the_level() {
    // Basic, red's hero beside T1. The computer's jump makes no ground test (the walk calls none:
    // Cursed Ground under the hero refuses the human's, GAM-SPL-001); below Advanced it goes to
    // red's own town on the hero's level nearest it (0x56B18F..0x56B23E), where the human's goes
    // to the team's nearest whatever its level (TWN-TPT-002): T1 an ally's, or red's below.
    let to = |form, edit: fn(&GameRuleset, &mut GameSetup)| {
        let (rules, mut game) = red(form, 1, edit);
        let was = game.clone();
        let listed = listed(&rules, &game);
        let result = run(&rules, &mut game, RED, cast(&rules, None));
        assert_eq!(listed.is_empty(), result.is_err(), "{form:?}");
        if result.is_err() {
            assert_eq!(game, was);
        }
        result.map(|_| caster(&game).0)
    };
    let cursed: fn(&GameRuleset, &mut GameSetup) = |rules, setup| {
        let cursed = ground(rules, "t:cursed_ground", BESIDE_T1);
        setup.map.objects.push(cursed);
    };
    let allied: fn(&GameRuleset, &mut GameSetup) = |_, setup| setup.players[1].team = 0;
    let below: fn(&GameRuleset, &mut GameSetup) = |_, setup| {
        setup.map.levels = 2;
        let level = setup.map.tiles.clone();
        setup.map.tiles.extend(level);
        setup.map.objects[1].anchor = UNDER;
        setup.map.objects[1].owner = Some(RED);
    };
    for form in FORMS {
        let computer = form == FORMS[0];
        let on_cursed = if computer {
            Ok(ENTRANCE)
        } else {
            Err(GameCommandError::Cast(MapCastError::Ground))
        };
        assert_eq!(to(form, cursed), on_cursed, "{form:?}");
        let elsewhere = if computer { ENTRANCE } else { T1_ENTRANCE };
        assert_eq!(to(form, allied), Ok(elsewhere), "{form:?}");
        let elsewhere = if computer { ENTRANCE } else { UNDER };
        assert_eq!(to(form, below), Ok(elsewhere), "{form:?}");
    }
    // From Advanced the computer's lists its own towns on either level, never an ally's.
    let (rules, game) = red(FORMS[0], 2, below);
    assert_eq!(targets(&rules, &game), [ENTRANCE, UNDER]);
    let (rules, game) = red(FORMS[0], 2, allied);
    assert_eq!(targets(&rules, &game), [ENTRANCE]);
}

// covers: TWN-TPT-004
#[test]
fn twn_tpt_004_a_computer_s_points_and_cost_are_the_destination_s() {
    // Magic Plains (air at Expert) on T0's entrance: the computer's jump at Basic reads the
    // mastery and the cost after the move (`hero_spell_cost` 0x430502, `hero_spell_mastery`
    // 0x43051B): Expert's 200 points and 2 spell points, told as the cost; the human's cast takes
    // its Basic's 300 and 3 on the hero's tile (TWN-TPT-001, -003).
    for form in FORMS {
        let computer = form == FORMS[0];
        let (rules, mut game) = red(form, 1, |rules, setup| {
            let plains = ground(rules, "t:plains_ground", ENTRANCE);
            setup.map.objects.push(plains);
        });
        let (_, points, mana) = caster(&game);
        let events = run(&rules, &mut game, RED, cast(&rules, None)).unwrap();
        let (taken, cost) = if computer { (200, 2) } else { (300, 3) };
        assert_eq!(
            caster(&game),
            (ENTRANCE, points - taken, mana - cost),
            "{form:?}"
        );
        assert!(
            matches!(
                events.first(),
                Some(&GameEvent::SpellCast { mastery: 1, cost: told, .. }) if told == cost
            ),
            "{form:?}: {events:?}"
        );
        let moved = events.iter().any(|e| {
            matches!(e, GameEvent::Adventure(a) if matches!(
                a.kind,
                AdventureEventKind::MovementChanged { movement, .. } if movement == points - taken
            ))
        });
        assert!(moved, "{form:?}: {events:?}");
    }
}

// covers: TWN-TPT-004
#[test]
fn twn_tpt_004_a_computer_s_refused_jump_changes_nothing() {
    // T0 red's one town, its entrance held by blue's hero: below Advanced no other town is tried
    // (0x56B251).
    let (rules, mut game) = red(FORMS[0], 1, |_, setup| setup.heroes[1].pos = ENTRANCE);
    let was = game.clone();
    assert!(listed(&rules, &game).is_empty());
    assert_eq!(
        run(&rules, &mut game, RED, cast(&rules, None)),
        Err(GameCommandError::Cast(MapCastError::Adventure(
            CastError::Occupied
        )))
    );
    // Short of the cost on the hero's tile: refused before the town (the book's test).
    game.set_mana(RED_HERO, 2);
    assert_eq!(
        run(&rules, &mut game, RED, cast(&rules, None)),
        Err(GameCommandError::Cast(MapCastError::SpellPoints))
    );
    game.set_mana(RED_HERO, 100);
    assert_eq!(game, was);
}

// covers: TWN-TPT-004
#[test]
fn twn_tpt_004_a_computer_short_of_the_cost_lists_no_town() {
    // The book's spell-point test stays (decision 337): from Advanced, both towns red's, the
    // computer's form lists its towns with the cost held (3) and none a spell point short.
    let (rules, mut game) = red(FORMS[0], 2, |_, setup| {
        setup.map.objects[1].owner = Some(RED)
    });
    game.set_mana(RED_HERO, 3);
    assert!(!targets(&rules, &game).is_empty());
    game.set_mana(RED_HERO, 2);
    assert!(targets(&rules, &game).is_empty());
}
