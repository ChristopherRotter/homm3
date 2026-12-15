//! Tests of Town Portal through the game (E09 T78; the town epic's design note §144; TWN-TPT-001 to
//! -003): the target by the mastery on the hero's ground, the listing (below Advanced a cast
//! without a target, from Advanced its destinations), the cost in spell points and movement
//! points, the arrival as the town's visitor with the town's learning for the garrison hero alone
//! (MCL-Q219: the traveller at its next trigger) and goal 10's test, no town visit, and a refusal
//! free; the caster no obstacle to its own town (MCL-Q218). On the learning tests'
//! game (`learn.rs`): red's T0 on (1, 1) and blue's T1 on (3, 0), both with Mage Guild 1. The
//! original computer's form (TWN-TPT-004, E09 T92c): [`computer`].

use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroU16;

use h3_adventure::{
    AdventureCommand, AdventureEventKind, AdventureSpell, AdventureSpellDef, CastError,
    ObjectKindDef, ObjectTypeDef, Pos, SpellParams, Visit,
};
use h3_content::{
    ArtifactTypeId, HeroEffectDef, SecondarySkillDef, SpellCategory, SpellDef, SpellId,
};
use h3_content_battle::BattlefieldDef;
use h3_heroes::{ArtifactInstance, HeroChange};
use h3_towns::{TownCommand, TownHeroChange};

use super::command::{BLUE, RED, T0, T1, end_turn, run};
use super::learn::{
    BESIDE_T1, BLUE_HERO, ENTRANCE, GUILD_SLOT, RED_HERO, T1_ENTRANCE, allied_setup, game, level_1,
    rules_with_fields, taught, town_command,
};
use crate::tests::key;
use crate::{
    Actor, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, Goal, MapCastError, Victory,
    legal_cast_targets, legal_commands,
};

/// The core's test ring (`crate::tests::core_pack`'s fifth artifact).
const RING: ArtifactTypeId = ArtifactTypeId::from_raw(4);

/// The learning tests' rules with `t:portal` (an adventure spell of air, level 4, 3 points, 2 at
/// Expert) bound as Town Portal with the original's points, and `t:air_magic` (the air school's
/// mastery, 1 to 3).
fn rules() -> GameRuleset {
    rules_of(false)
}

/// [`rules`] with AI-QUIRK-1's flag (`quirk.computer.original_ai_slips`, `TWN-QUIRK-38`'s) on in
/// the test profile when `slips` (off: `strict-fixed`'s), and since E09 T92c two grounds:
/// `t:cursed_ground` (spells to level 1) and `t:plains_ground` (air at Expert).
fn rules_of(slips: bool) -> GameRuleset {
    rules_with_fields(
        |core| {
            if slips {
                let faithful = core
                    .profiles
                    .iter_mut()
                    .find(|p| p.key == key("t:faithful"));
                let quirk = "quirk.computer.original_ai_slips".to_string();
                faithful.unwrap().quirks.push((quirk, true));
            }
            core.spells.push(SpellDef {
                key: key("t:portal"),
                name: "Portal".into(),
                category: SpellCategory::Adventure,
                level: 4,
                schools: vec![key("t:air")],
                cost: [3, 3, 3, 2],
                power: 0,
                effect: [0; 4],
                granted_by_name_only: false,
            });
            core.skills.push(SecondarySkillDef {
                key: key("t:air_magic"),
                name: "Air".into(),
                levels: [1, 2, 3].map(|level| {
                    vec![HeroEffectDef::SchoolMastery {
                        school: key("t:air"),
                        level,
                    }]
                }),
            });
        },
        |_| {},
        |pack| {
            pack.spells = vec![AdventureSpellDef {
                spell: key("t:portal"),
                effect: AdventureSpell::TownPortal,
            }];
            pack.params.as_mut().unwrap().spells = Some(SpellParams {
                door_points: [300, 300, 300, 200],
                portal_points: [300, 300, 300, 200],
                target_range: [9, 8],
                boats_most: NonZeroU16::new(64).unwrap(),
                visions_min_radius: 3,
            });
            for (ground, field) in [
                ("t:cursed_ground", "t:cursed"),
                ("t:plains_ground", "t:plains"),
            ] {
                pack.object_types.push(ObjectTypeDef {
                    key: key(ground),
                    name: "Ground".into(),
                    visit: Visit::Enter,
                    from_above: true,
                    kind_mark: false,
                    kind: ObjectKindDef::Ground {
                        battlefield: key(field),
                        no_native: false,
                    },
                });
            }
        },
        |battle| {
            let plain = battle.battlefields[0].clone();
            battle.battlefields.push(BattlefieldDef {
                key: key("t:cursed"),
                max_spell_level: Some(1),
                ..plain.clone()
            });
            battle.battlefields.push(BattlefieldDef {
                key: key("t:plains"),
                expert_schools: vec![key("t:air")],
                ..plain
            });
        },
    )
}

fn portal(rules: &GameRuleset) -> SpellId {
    rules.core().spell_by_key("t:portal").unwrap()
}

/// [`allied_setup`] with both towns' Mage Guild 1 (blue red's ally or not), red's hero beside T1
/// knowing Town Portal at `mastery` (0 without the skill).
fn setup(rules: &GameRuleset, team: bool, mastery: u8) -> GameSetup {
    let mut setup = allied_setup(rules, (&[GUILD_SLOT], &[GUILD_SLOT]), team, false);
    let air = rules.core().skill_by_key("t:air_magic").unwrap();
    let hero = &mut setup.heroes[0].details;
    hero.spells = Some(vec![portal(rules)]);
    hero.skills = Some(if mastery == 0 {
        vec![]
    } else {
        vec![(air, mastery)]
    });
    setup
}

fn cast(rules: &GameRuleset, target: Option<Pos>) -> GameCommand {
    GameCommand::Cast {
        hero: RED_HERO,
        spell: portal(rules),
        target,
    }
}

/// Red's hero's tile, movement points and spell points.
fn caster(game: &GameState) -> (Pos, u32, u16) {
    let on = game.adventure().hero(RED_HERO).unwrap();
    (on.pos, on.movement, game.hero(RED_HERO).unwrap().mana)
}

fn listed(rules: &GameRuleset, game: &GameState) -> Vec<GameCommand> {
    legal_commands(game, rules, Actor::Player(RED))
        .into_iter()
        .filter(|c| matches!(c, GameCommand::Cast { .. }))
        .collect()
}

fn targets(rules: &GameRuleset, game: &GameState) -> Vec<Pos> {
    legal_cast_targets(game, rules, Actor::Player(RED), (RED_HERO, portal(rules)))
}

// covers: TWN-TPT-001, TWN-TPT-002, TWN-TPT-003, GAM-SPL-001
#[test]
fn below_advanced_the_portal_takes_no_target_and_brings_the_hero_to_the_nearest_town() {
    // Blue is no ally: T0 is red's one town. Basic air: no target, listed as such.
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, false, 1));
    assert_eq!(listed(&rules, &game), [cast(&rules, None)]);
    assert!(targets(&rules, &game).is_empty());
    // A target below Advanced is the game's refusal, free.
    assert_eq!(
        run(&rules, &mut game, RED, cast(&rules, Some(ENTRANCE))),
        Err(crate::GameCommandError::Cast(MapCastError::Target))
    );
    let (from, points, mana) = caster(&game);
    assert_eq!(from, BESIDE_T1);
    let [slot, _] = level_1(&game, T0);
    let events = run(&rules, &mut game, RED, cast(&rules, None)).unwrap();
    // The hero on T0's entrance, its visitor; 300 movement points and 3 spell points spent.
    assert_eq!(caster(&game), (ENTRANCE, points - 300, mana - 3));
    assert_eq!(game.adventure().town_visitor(T0), Some(RED_HERO));
    // Told in order: the cast, the arrival, the spell points, the learning of T0's guild.
    assert!(matches!(
        events.first(),
        Some(GameEvent::SpellCast {
            mastery: 1,
            cost: 3,
            ..
        })
    ));
    let arrived = events.iter().position(|e| {
        matches!(e, GameEvent::Adventure(a) if matches!(
            a.kind,
            AdventureEventKind::HeroTeleported { to: Some(ENTRANCE), .. }
        ))
    });
    let spent = events.iter().position(|e| {
        matches!(
            e,
            GameEvent::HeroChanged {
                change: HeroChange::SetSpellPoints(_),
                ..
            }
        )
    });
    assert!(arrived.is_some() && arrived < spent);
    // MCL-Q219 (a): the traveller lands lifted and learns nothing (T0 holds no garrison hero). No
    // town visit: the movement points' change last, after the command (as Dimension Door's).
    assert_eq!(taught(&events), []);
    assert!(!game.hero(RED_HERO).unwrap().spells.contains(&slot));
    let moved = |events: &[GameEvent], left: u32| {
        matches!(events.last(), Some(GameEvent::Adventure(a)) if matches!(
            a.kind,
            AdventureEventKind::MovementChanged { movement, .. } if movement == left
        ))
    };
    assert!(moved(&events, points - 300), "{events:?}");
    // MCL-Q218 (a): standing in its own town, the caster is no obstacle: the next cast lands on
    // the same entrance, 300 points and 3 spell points spent, still teaching nothing.
    assert_eq!(listed(&rules, &game), [cast(&rules, None)]);
    let events = run(&rules, &mut game, RED, cast(&rules, None)).unwrap();
    assert_eq!(caster(&game), (ENTRANCE, points - 600, mana - 6));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, GameEvent::Adventure(a) if matches!(
                a.kind,
                AdventureEventKind::HeroTeleported { from: Some(ENTRANCE), to: Some(ENTRANCE), .. }
            )))
    );
    assert_eq!(taught(&events), []);
    assert!(moved(&events, points - 600), "{events:?}");
    // Its next trigger teaches it: the town's opening.
    let open = town_command(TownCommand::Open { town: T0 });
    let events = run(&rules, &mut game, RED, open).unwrap();
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
}

// covers: TWN-TPT-002, TWN-TPT-003, TWN-GLD-005, GAM-SPL-001
#[test]
fn from_advanced_the_portal_goes_to_a_chosen_ally_s_town_past_its_garrison_hero() {
    // Blue red's ally: both towns are the team's. Advanced air: the destinations by query, in
    // town order, never a cast without a target.
    let rules = rules();
    let mut setup = setup(&rules, true, 2);
    setup.heroes[1].pos = T1_ENTRANCE;
    let mut game = game(&rules, &setup);
    assert!(listed(&rules, &game).is_empty());
    // Blue's hero stands on T1's entrance: not listed.
    assert_eq!(targets(&rules, &game), [ENTRANCE]);
    assert_eq!(
        run(&rules, &mut game, RED, cast(&rules, Some(T1_ENTRANCE))),
        Err(crate::GameCommandError::Cast(MapCastError::Adventure(
            CastError::Occupied
        )))
    );
    assert_eq!(
        run(&rules, &mut game, RED, cast(&rules, None)),
        Err(crate::GameCommandError::Cast(MapCastError::Target))
    );
    // Blue's hero enters T1's garrison in blue's turn: no obstacle.
    end_turn(&rules, &mut game, RED);
    let enter = town_command(TownCommand::Heroes {
        town: T1,
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, BLUE, enter).unwrap();
    end_turn(&rules, &mut game, BLUE);
    assert_eq!(targets(&rules, &game), [ENTRANCE, T1_ENTRANCE]);
    let [slot, _] = level_1(&game, T1);
    let blue_knew = game.hero(BLUE_HERO).unwrap().spells.contains(&slot);
    let events = run(&rules, &mut game, RED, cast(&rules, Some(T1_ENTRANCE))).unwrap();
    let adventure = game.adventure();
    assert_eq!(adventure.hero(RED_HERO).unwrap().pos, T1_ENTRANCE);
    assert_eq!(adventure.town_visitor(T1), Some(RED_HERO));
    assert_eq!(adventure.town_hero(T1).map(|on| on.id), Some(BLUE_HERO));
    // MCL-Q219 (a): the garrison hero alone learns (told to its owner), the traveller at its next
    // visit, a `Revisit`.
    let expected = if blue_knew {
        vec![]
    } else {
        vec![(BLUE, BLUE_HERO, slot)]
    };
    assert_eq!(taught(&events), expected);
    assert!(!game.hero(RED_HERO).unwrap().spells.contains(&slot));
    let revisit = GameCommand::Adventure(AdventureCommand::Revisit { hero: RED_HERO });
    let events = run(&rules, &mut game, RED, revisit).unwrap();
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
}

// covers: TWN-TPT-001, TWN-TPT-003
#[test]
fn at_expert_the_portal_costs_200_points_and_none_below_its_points() {
    let rules = rules();
    let mut game = game(&rules, &setup(&rules, false, 3));
    assert_eq!(targets(&rules, &game), [ENTRANCE]);
    let (_, points, mana) = caster(&game);
    run(&rules, &mut game, RED, cast(&rules, Some(ENTRANCE))).unwrap();
    assert_eq!(caster(&game), (ENTRANCE, points - 200, mana - 2));
    // Without the skill (none): too few points left for 300 at some point; and a hero without
    // the spell is refused before anything else.
    let mut low = self::game(&rules, &setup(&rules, false, 0));
    let hero = low.adventure().hero(RED_HERO).unwrap().movement;
    assert!(hero >= 300);
    low.set_spells(RED_HERO, vec![]);
    assert!(listed(&rules, &low).is_empty());
    assert_eq!(
        run(&rules, &mut low, RED, cast(&rules, None)),
        Err(crate::GameCommandError::Cast(MapCastError::Unknown(
            portal(&rules)
        )))
    );
}

// covers: TWN-TPT-003, GAM-VIC-014
#[test]
fn the_portal_s_arrival_meets_the_transport_goal_in_the_player_s_own_town() {
    // The original's `town_portal_transport_test` 0x41D905 (E10's note): a hero carrying the
    // artifact arriving in the goal's town of its owner.
    let rules = rules();
    let mut setup = setup(&rules, false, 1);
    setup.victory = Victory::Special {
        goal: Goal::Transport {
            artifact: RING,
            town: T0,
        },
        standard_also: true,
        computers_too: false,
    };
    let mut game = game(&rules, &setup);
    game.set_backpack(RED_HERO, vec![ArtifactInstance::from(RING)]);
    assert_eq!(game.latches(), (None, None));
    let mut won = game.clone();
    let events = run(&rules, &mut won, RED, cast(&rules, None)).unwrap();
    // The verdict after the command ends the game, told last.
    assert!(won.is_over());
    assert!(matches!(events.last(), Some(GameEvent::GameOver { .. })));
    // Without the artifact, nothing.
    let mut without = game.clone();
    without.set_backpack(RED_HERO, vec![]);
    run(&rules, &mut without, RED, cast(&rules, None)).unwrap();
    assert!(!without.is_over());
    assert_eq!(without.latches(), (None, None));
}

mod computer;
