//! Tests of the cast on the adventure map through the game (E08 T142a; increment 15's design note
//! §14, E08 decision 414; GAM-SPL-001, ADV-SPL-001): the game's checks in the original's order,
//! each refusal changing nothing, the cost at the mastery on the hero's ground spent after the
//! adventure's effect, and the events. Batch E15's rows as sources: E15-4 (Cursed Ground and the
//! anti-magic garrison refuse free), E15-5 (Magic Plains casts at Expert), E15-11 (a re-cast).
//! Since E08 T143a Summon Boat and Scuttle Boat (ADV-SPL-003, ADV-SPL-004): their chance drawn
//! from the caster's player's stream, a failure told as `CastFailed` (charged, but no boat to
//! bring: MCL-Q216), a refusal drawing nothing. Since E08 T143b Dimension Door (ADV-SPL-007 to
//! ADV-SPL-009): the hero relocated for its movement and spell points, a wrong target refused free
//! or, under `ADV-QUIRK-55`, charged.

use h3_adventure::{
    AdventureEvent, AdventureEventKind, AdventureSpell, AdventureSpellDef, BoatSetup, CastError,
    CastFailure, DaySpells, Holds, ObjectSetup, Scenery, SpellParams, TileMask, Viewers,
};
use h3_content::SpellId;
use h3_content_battle::{SpellEffect, SpellTarget, TargetSide};
use h3_contracts::TownId;
use h3_heroes::HeroChange;
use h3_towns::{TownCommand, TownHeroChange};

use super::decisions::{move_hero, play};
use super::rewards::answered;
use super::*;
use crate::MapCastError;
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(0);

/// The core of [`core_pack`] with a level-5 air spell of the adventure category, `t:door`, and
/// since E08 T143a two of level 1 and 2 with the original's chance by mastery, `t:summon` and
/// `t:scuttle`, under `profile`: the pack's, or since E08 T143b `t:charged` (`ADV-QUIRK-55` on),
/// since E24 M6 T5f2 `t:own_tile` (`ADV-QUIRK-86` on).
fn cast_core(profile: &str) -> Ruleset {
    cast_core_with(profile, |_| {})
}

/// [`cast_core`] with its pack changed by `edit` before the compile (E12 T33: the creatures'
/// values and factions, a profile of its own).
pub(super) fn cast_core_with(profile: &str, edit: impl FnOnce(&mut ContentPack)) -> Ruleset {
    let mut pack = core_pack(false);
    pack.profiles.push(ProfileDef {
        key: key("t:charged"),
        quirks: vec![("quirk.adventure.door_failure_charged".to_string(), true)],
    });
    // E24 M6 T5f2: `ADV-QUIRK-86` on.
    pack.profiles.push(ProfileDef {
        key: key("t:own_tile"),
        quirks: vec![("quirk.adventure.door_onto_own_tile".to_string(), true)],
    });
    for (k, level) in [("t:summon", 1), ("t:scuttle", 2)] {
        pack.spells.push(SpellDef {
            key: key(k),
            name: "Boat".into(),
            category: SpellCategory::Adventure,
            level,
            schools: vec![key("t:air")],
            cost: [8, 7, 7, 7],
            power: 0,
            effect: [50, 50, 75, 100],
            granted_by_name_only: false,
        });
    }
    pack.spells.push(SpellDef {
        key: key("t:door"),
        name: "Door".into(),
        category: SpellCategory::Adventure,
        level: 5,
        schools: vec![key("t:air")],
        cost: [25, 25, 25, 20],
        power: 0,
        effect: [1, 2, 3, 4],
        granted_by_name_only: false,
    });
    edit(&mut pack);
    Ruleset::compile(&[pack], profile).unwrap()
}

/// The test rules with the casts' content: `t:gate` (an adventure spell of air, level 3, 5 or 4
/// points) acts as Fly, `t:door` as Dimension Door, `t:summon` as Summon Boat and `t:scuttle` as
/// Scuttle Boat; two grounds, `t:cursed_ground` (no spell above level 1) and `t:plains_ground`
/// (air at Expert).
fn cast_rules() -> GameRuleset {
    cast_rules_under("t:faithful")
}

/// [`cast_rules`] under the core's `profile` ([`cast_core`]).
fn cast_rules_under(profile: &str) -> GameRuleset {
    cast_rules_with(profile, |_| {})
}

/// [`cast_rules_under`] with its four bindings (Fly's, Dimension Door's, Summon Boat's and
/// Scuttle Boat's, in that order) changed by `bind`.
pub(super) fn cast_rules_with(
    profile: &str,
    bind: impl FnOnce(&mut [AdventureSpellDef]),
) -> GameRuleset {
    cast_rules_on(Arc::new(cast_core(profile)), bind)
}

/// [`cast_rules_with`] over `core` (E12 T33: [`cast_core_with`]'s).
pub(super) fn cast_rules_on(
    core: Arc<Ruleset>,
    bind: impl FnOnce(&mut [AdventureSpellDef]),
) -> GameRuleset {
    cast_rules_edited(core, |pack| bind(&mut pack.spells))
}

/// [`cast_rules_on`] with its adventure pack changed by `edit` before the compile (E12 T35: the
/// bindings, seven army slots and the original's count words).
pub(super) fn cast_rules_edited(
    core: Arc<Ruleset>,
    edit: impl FnOnce(&mut AdventurePack),
) -> GameRuleset {
    let mut pack = adventure_pack(vec![88, 25], 2);
    pack.spells = vec![
        AdventureSpellDef {
            spell: key("t:gate"),
            effect: AdventureSpell::Fly,
        },
        AdventureSpellDef {
            spell: key("t:door"),
            effect: AdventureSpell::DimensionDoor,
        },
        AdventureSpellDef {
            spell: key("t:summon"),
            effect: AdventureSpell::SummonBoat,
        },
        AdventureSpellDef {
            spell: key("t:scuttle"),
            effect: AdventureSpell::ScuttleBoat,
        },
    ];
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
    edit(&mut pack);
    let part = AdventureRuleset::compile(&core, &[pack]).unwrap();
    let battle = battle_part_with(&core, 7, |pack| {
        // The gust a damage spell at one enemy stack (E24 M6 T5c1: the book's damage).
        pack.spells[0].magic.target = SpellTarget::Stack;
        pack.spells[0].magic.side = TargetSide::Enemy;
        pack.spells[0].magic.effects = vec![SpellEffect::Damage];
        let plain = pack.battlefields[0].clone();
        pack.battlefields.push(BattlefieldDef {
            key: key("t:cursed"),
            max_spell_level: Some(1),
            ..plain.clone()
        });
        pack.battlefields.push(BattlefieldDef {
            key: key("t:plains"),
            expert_schools: vec![key("t:air")],
            ..plain
        });
    });
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(TownRuleset::empty(&core)),
    )
    .unwrap()
}

fn spell(rules: &GameRuleset, k: &str) -> SpellId {
    rules.core().spell_by_key(k).unwrap()
}

/// A ground of type `k` lying on `tile`.
pub(super) fn ground(rules: &GameRuleset, k: &str, tile: Pos) -> ObjectSetup {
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

/// [`setup`]'s game with `objects`, red's hero 0 at (0, 0) knowing `spells` with `mana` spell
/// points.
pub(super) fn game(
    rules: &GameRuleset,
    spells: &[&str],
    mana: u16,
    objects: Vec<ObjectSetup>,
) -> GameState {
    let mut setup = setup();
    setup.heroes[0].details.spells = Some(spells.iter().map(|k| spell(rules, k)).collect());
    setup.map.objects = objects;
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    let points = HeroChange::SetSpellPoints(mana);
    state.change_hero(rules.core(), HERO, None, points, &mut NoopSink);
    state
}

pub(super) fn cast(rules: &GameRuleset, k: &str, target: Option<Pos>) -> GameCommand {
    GameCommand::Cast {
        hero: HERO,
        spell: spell(rules, k),
        target,
    }
}

fn mana(state: &GameState) -> u16 {
    state.heroes()[0].mana
}

/// [`game`]'s map with the sea (terrain 2) on (1, 0), (1, 1), (0, 1) and (3, 0), a nobody's boat
/// on (3, 0); red's hero 0 on (0, 0) knows the two boat spells (at None: a chance of 50) with 200
/// points, in a game of `seed`. Both players explore the whole 4 × 4 map.
fn sea_game(rules: &GameRuleset, seed: u64) -> GameState {
    sea_game_with(rules, seed, vec![])
}

/// [`sea_game`] with `objects` on the map.
fn sea_game_with(rules: &GameRuleset, seed: u64, objects: Vec<ObjectSetup>) -> GameState {
    let boat = BoatSetup {
        tile: Pos::new(3, 0, 0),
        kind: 0,
    };
    sea_game_of(rules, seed, objects, vec![boat])
}

/// [`sea_game`]'s map with `objects` and `boats`.
fn sea_game_of(
    rules: &GameRuleset,
    seed: u64,
    objects: Vec<ObjectSetup>,
    boats: Vec<BoatSetup>,
) -> GameState {
    let mut setup = setup();
    setup.map.objects = objects;
    for (x, y) in [(1, 0), (1, 1), (0, 1), (3, 0)] {
        setup.map.tiles[y * 4 + x].terrain = TerrainId::from_raw(2);
    }
    setup.map.boats = boats;
    let spells = ["t:summon", "t:scuttle"].map(|k| spell(rules, k));
    setup.heroes[0].details.spells = Some(spells.to_vec());
    let mut state = GameState::new(rules, &setup, seed).unwrap();
    let points = HeroChange::SetSpellPoints(200);
    state.change_hero(rules.core(), HERO, None, points, &mut NoopSink);
    state
}

/// Red casts Summon Boat until one cast's draw fails and one's passes: each cast takes one draw of
/// 1 to 100 from red's stream against the chance of 50, tells `SpellCast` for 8 points, then
/// `effect`'s events for a pass (given the state before) or `CastFailed` for a failure, then the
/// points; `pass` checks the state after a pass. Every cast spends its points.
fn summon_until_both(
    state: &mut GameState,
    rules: &GameRuleset,
    effect: impl Fn(&GameState) -> Vec<GameEvent>,
    pass: impl Fn(&GameState),
) {
    let spell = spell(rules, "t:summon");
    let (mut passed, mut failed) = (false, false);
    while !(passed && failed) {
        let mut probe = state.stream(RED);
        let fails = probe.range_inclusive(1, 100) > 50;
        let points = mana(state);
        let mut expected = vec![GameEvent::SpellCast {
            player: RED,
            hero: HERO,
            spell,
            mastery: 0,
            cost: 8,
        }];
        if fails {
            expected.push(GameEvent::CastFailed {
                player: RED,
                hero: HERO,
                spell,
                reason: CastFailure::Chance,
            });
        } else {
            expected.extend(effect(state));
        }
        expected.push(GameEvent::HeroChanged {
            player: RED,
            hero: HERO,
            change: HeroChange::SetSpellPoints(points - 8),
        });
        let events = play(state, rules, RED, cast(rules, "t:summon", None)).unwrap();
        assert_eq!(events, expected);
        assert_eq!(
            state.stream(RED),
            probe,
            "one draw from the caster's stream"
        );
        if !fails {
            pass(state);
        }
        (passed, failed) = (passed || !fails, failed || fails);
    }
}

// covers: GAM-SPL-001, ADV-SPL-003, ADV-SPL-010
#[test]
fn summon_boat_draws_its_chance_from_the_caster_s_stream_and_a_failure_is_charged() {
    // The nobody's boat comes beside the hero, onto the first free water from up, clockwise:
    // (1, 0), then (1, 1) while it lies on (1, 0); a failed draw is charged (GENRLTXT 337).
    let rules = cast_rules();
    let mut state = sea_game(&rules, 7);
    let both = Viewers::NONE.with(RED).with(BLUE);
    let to = |state: &GameState| {
        if state.adventure().boat(0).unwrap().tile == Pos::new(1, 0, 0) {
            Pos::new(1, 1, 0)
        } else {
            Pos::new(1, 0, 0)
        }
    };
    let effect = |state: &GameState| {
        vec![GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::BoatSummoned {
                boat: 0,
                from: Some(state.adventure().boat(0).unwrap().tile),
                to: Some(to(state)),
                facing: 2,
                seen_from: both,
                seen_to: both,
            },
            seen_by: both,
        })]
    };
    let pass = |state: &GameState| {
        let at = state.adventure().boat(0).unwrap().tile;
        assert!(at == Pos::new(1, 0, 0) || at == Pos::new(1, 1, 0));
        assert!(state.adventure().is_empty_boat(at));
    };
    summon_until_both(&mut state, &rules, effect, pass);
    // Seen by both players as told: a projection keeps the ends each sees.
    let blue = Viewers::NONE.with(BLUE);
    let summoned = effect(&state).remove(0);
    let at = state.adventure().boat(0).unwrap().tile;
    assert_eq!(
        project(&summoned, Viewer::Player(BLUE)),
        Some(GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::BoatSummoned {
                boat: 0,
                from: Some(at),
                to: Some(to(&state)),
                facing: 2,
                seen_from: blue,
                seen_to: blue,
            },
            seen_by: blue,
        }))
    );
}

/// Summon Boat with no boat to bring (MCL-Q216): its draw first, from the caster's stream; a
/// failed draw charged (GENRLTXT 337), a passed one with no boat at None free (GENRLTXT 336: the
/// original's `summon_boat_cast` returns at 0x41CD24 with no `hero_spend_mana`), no `HeroChanged`
/// after its `CastFailed`, the points kept.
// covers: GAM-SPL-001, ADV-SPL-003
#[test]
fn summon_boat_with_no_boat_to_bring_is_free_after_its_draw() {
    let rules = cast_rules();
    let mut state = sea_game_of(&rules, 7, vec![], vec![]);
    let spell = spell(&rules, "t:summon");
    let (mut passed, mut failed) = (false, false);
    while !(passed && failed) {
        let mut probe = state.stream(RED);
        let fails = probe.range_inclusive(1, 100) > 50;
        let points = mana(&state);
        let reason = if fails {
            CastFailure::Chance
        } else {
            CastFailure::NoBoat
        };
        let mut expected = vec![
            GameEvent::SpellCast {
                player: RED,
                hero: HERO,
                spell,
                mastery: 0,
                cost: 8,
            },
            GameEvent::CastFailed {
                player: RED,
                hero: HERO,
                spell,
                reason,
            },
        ];
        if fails {
            expected.push(GameEvent::HeroChanged {
                player: RED,
                hero: HERO,
                change: HeroChange::SetSpellPoints(points - 8),
            });
        }
        let events = play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
        assert_eq!(events, expected);
        assert_eq!(state.stream(RED), probe, "the draw made first");
        assert_eq!(mana(&state), if fails { points - 8 } else { points });
        assert!(state.adventure().boat(0).is_none(), "no boat made at None");
        (passed, failed) = (passed || !fails, failed || fails);
    }
}

/// Summon Boat at Expert (a chance of 100, no failure possible) still draws one value from the
/// caster's player's stream (ADV-SPL-003).
// covers: GAM-SPL-001, ADV-SPL-003
#[test]
fn summon_boat_at_expert_still_draws_its_chance_once() {
    // Magic Plains raise air to Expert: the last column's 7 points and a chance of 100.
    let rules = cast_rules();
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    let mut state = sea_game_with(&rules, 7, vec![plains]);
    let mut probe = state.stream(RED);
    probe.range_inclusive(1, 100);
    let events = play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    assert!(
        matches!(
            events[0],
            GameEvent::SpellCast {
                mastery: 3,
                cost: 7,
                ..
            }
        ),
        "{events:?}"
    );
    assert!(
        matches!(
            &events[1],
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::BoatSummoned { .. },
                ..
            })
        ),
        "{events:?}"
    );
    assert_eq!(state.stream(RED), probe, "one draw at a chance of 100");
}

// covers: GAM-SPL-001, ADV-SPL-004, ADV-SPL-010
#[test]
fn scuttle_boat_draws_its_chance_and_a_refusal_draws_nothing() {
    // A target without an empty boat is refused, free, drawing nothing; the boat's tile takes
    // the draw: failed, charged (GENRLTXT 338), the boat kept; passed, the boat sunk, told to
    // both. The game's seed is the first whose red stream fails, then passes, a chance of 50.
    let rules = cast_rules();
    let tile = Pos::new(3, 0, 0);
    let seed = (0..)
        .find(|&seed| {
            let mut draws = sea_game(&rules, seed).stream(RED);
            draws.range_inclusive(1, 100) > 50 && draws.range_inclusive(1, 100) <= 50
        })
        .unwrap();
    let mut state = sea_game(&rules, seed);
    let before = (state.state_hash(), state.stream(RED));
    assert_eq!(
        play(
            &mut state,
            &rules,
            RED,
            cast(&rules, "t:scuttle", Some(Pos::new(1, 0, 0)))
        ),
        Err(GameCommandError::Cast(MapCastError::Adventure(
            CastError::NoBoat
        )))
    );
    assert_eq!((state.state_hash(), state.stream(RED)), before);
    let scuttle = spell(&rules, "t:scuttle");
    let cast_on = |state: &mut GameState| {
        play(state, &rules, RED, cast(&rules, "t:scuttle", Some(tile))).unwrap()
    };
    let told = |middle: GameEvent, left: u16| {
        vec![
            GameEvent::SpellCast {
                player: RED,
                hero: HERO,
                spell: scuttle,
                mastery: 0,
                cost: 8,
            },
            middle,
            GameEvent::HeroChanged {
                player: RED,
                hero: HERO,
                change: HeroChange::SetSpellPoints(left),
            },
        ]
    };
    let failed = GameEvent::CastFailed {
        player: RED,
        hero: HERO,
        spell: scuttle,
        reason: CastFailure::Chance,
    };
    assert_eq!(cast_on(&mut state), told(failed, 192));
    assert!(state.adventure().is_empty_boat(tile));
    // The caster's owner alone is told the failure.
    assert_eq!(project(&failed, Viewer::Player(RED)), Some(failed));
    assert_eq!(project(&failed, Viewer::Player(BLUE)), None);
    let sunk = GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::BoatScuttled { tile, boat: 0 },
        seen_by: Viewers::NONE.with(RED).with(BLUE),
    });
    assert_eq!(cast_on(&mut state), told(sunk, 184));
    assert!(state.adventure().boat(0).unwrap().gone);
    assert!(!state.adventure().is_empty_boat(tile));
    // Blue sees the boat go; a sunk boat is no target.
    let seen = Some(GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::BoatScuttled { tile, boat: 0 },
        seen_by: Viewers::NONE.with(BLUE),
    }));
    assert_eq!(project(&sunk, Viewer::Player(BLUE)), seen);
    assert_eq!(
        play(
            &mut state,
            &rules,
            RED,
            cast(&rules, "t:scuttle", Some(tile))
        ),
        Err(GameCommandError::Cast(MapCastError::Adventure(
            CastError::NoBoat
        )))
    );
}

/// [`game`]'s map with the sea (terrain 2) on (1, 0): red's hero 0 on (0, 0) knows Dimension
/// Door with 60 spell points; both players explore the whole map.
fn door_game(rules: &GameRuleset) -> GameState {
    let mut state = {
        let mut setup = setup();
        setup.map.tiles[1].terrain = TerrainId::from_raw(2);
        setup.heroes[0].details.spells = Some(vec![spell(rules, "t:door")]);
        GameState::new(rules, &setup, 7).unwrap()
    };
    let points = HeroChange::SetSpellPoints(60);
    state.change_hero(rules.core(), HERO, None, points, &mut NoopSink);
    state
}

/// Red's hero 0's tile, movement points, spell points and casts of the day.
fn door_caster(state: &GameState) -> (Pos, u32, u16, u8) {
    let hero = state.adventure().hero(HERO).unwrap();
    (
        hero.pos,
        hero.movement,
        mana(state),
        state.adventure().day_spells(HERO).doors,
    )
}

// covers: GAM-SPL-001, ADV-SPL-007, ADV-SPL-009
#[test]
fn dimension_door_moves_the_hero_for_its_movement_and_spell_points() {
    // At None (no Air Magic): 25 spell points and 300 movement points, the hero on the target,
    // told as a teleporter's arrival before the points; the day's one cast, then refused (339).
    let rules = cast_rules();
    let mut state = door_game(&rules);
    let (_, points, ..) = door_caster(&state);
    let door = spell(&rules, "t:door");
    let target = Pos::new(3, 1, 0);
    let events = play(
        &mut state,
        &rules,
        RED,
        cast(&rules, "t:door", Some(target)),
    )
    .unwrap();
    assert_eq!(
        events[0],
        GameEvent::SpellCast {
            player: RED,
            hero: HERO,
            spell: door,
            mastery: 0,
            cost: 25,
        }
    );
    assert!(matches!(
        events[1],
        GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroTeleported {
                hero: HERO,
                from: Some(Pos { x: 0, y: 0, .. }),
                to: Some(Pos { x: 3, y: 1, .. }),
                ..
            },
            ..
        })
    ));
    assert_eq!(
        events[2],
        GameEvent::HeroChanged {
            player: RED,
            hero: HERO,
            change: HeroChange::SetSpellPoints(35),
        }
    );
    assert_eq!(door_caster(&state), (target, points - 300, 35, 1));
    assert_eq!(
        play(
            &mut state,
            &rules,
            RED,
            cast(&rules, "t:door", Some(Pos::new(0, 0, 0)))
        ),
        Err(GameCommandError::Cast(MapCastError::Adventure(
            CastError::NoCastsLeft
        )))
    );
}

// covers: GAM-SPL-001, ADV-SPL-008, ADV-SPL-009
#[test]
fn dimension_door_s_wrong_target_is_refused_free_or_charged_under_adv_quirk_55() {
    // Off (the pack's profile): water from land is not offered, nothing spent. On: the cast is
    // accepted and fails (GENRLTXT 71), told as `CastFailed` after `SpellCast`, the spell
    // points, the movement points and the cast spent, the hero where it was.
    let water = Some(Pos::new(1, 0, 0));
    let rules = cast_rules();
    let mut state = door_game(&rules);
    let before = state.state_hash();
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:door", water)),
        Err(GameCommandError::Cast(MapCastError::Adventure(
            CastError::WrongKind
        )))
    );
    assert_eq!(state.state_hash(), before);

    let rules = cast_rules_under("t:charged");
    let mut state = door_game(&rules);
    let (start, points, ..) = door_caster(&state);
    let events = play(&mut state, &rules, RED, cast(&rules, "t:door", water)).unwrap();
    let failed = GameEvent::CastFailed {
        player: RED,
        hero: HERO,
        spell: spell(&rules, "t:door"),
        reason: CastFailure::Target,
    };
    assert_eq!(events[1], failed);
    assert_eq!(door_caster(&state), (start, points - 300, 35, 1));
}

// covers: GAM-SPL-001, ADV-SPL-008, ADV-SPL-009
#[test]
fn dimension_door_onto_the_caster_s_own_tile_lands_in_place_under_adv_quirk_86() {
    // MCL-Q220 (a), the user, 2026-12-15 (E24 M6 T5f2, `cast-door-own`). Off (the pack's
    // profile): the caster's tile is not free, refused, nothing spent, not listed. On
    // (`t:own_tile`): listed, and the cast lands the hero where it stands, told as an arrival
    // from its tile to it after `SpellCast`; the spell points, 300 movement points and the
    // day's cast spent, as any landing.
    let own = Pos::new(0, 0, 0);
    let rules = cast_rules();
    let mut state = door_game(&rules);
    let door = (HERO, spell(&rules, "t:door"));
    assert!(!legal_cast_targets(&state, &rules, Actor::Player(RED), door).contains(&own));
    let before = state.state_hash();
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:door", Some(own))),
        Err(GameCommandError::Cast(MapCastError::Adventure(
            CastError::NotFree
        )))
    );
    assert_eq!(state.state_hash(), before);

    let rules = cast_rules_under("t:own_tile");
    let mut state = door_game(&rules);
    assert!(legal_cast_targets(&state, &rules, Actor::Player(RED), door).contains(&own));
    let (start, points, ..) = door_caster(&state);
    let events = play(&mut state, &rules, RED, cast(&rules, "t:door", Some(own))).unwrap();
    assert!(matches!(
        events[0],
        GameEvent::SpellCast {
            hero: HERO,
            cost: 25,
            ..
        }
    ));
    assert!(
        matches!(
            events[1],
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTeleported {
                    hero: HERO,
                    from: Some(from),
                    to: Some(to),
                    ..
                },
                ..
            }) if from == own && to == own
        ),
        "{events:?}"
    );
    assert_eq!(door_caster(&state), (start, points - 300, 35, 1));
}

// covers: GAM-SPL-001
#[test]
fn a_cast_with_a_target_is_refused_before_its_target_as_the_cast_would_be() {
    // E24 M6 T5f2 (the map client's `GameQuery::CastTargets`): none while the cast's tests but
    // the target's pass (its targets listed); else the first, in the cast's order: another's hero,
    // a spell unknown, one that names no target (Fly), the cost, Cursed Ground, the door's casts
    // of the day; none outside the actor's turn and for the system.
    let rules = cast_rules();
    let red = Actor::Player(RED);
    let mut state = door_game(&rules);
    let door = (HERO, spell(&rules, "t:door"));
    assert_eq!(cast_target_refusal(&state, &rules, red, door), None);
    assert!(!legal_cast_targets(&state, &rules, red, door).is_empty());
    for (actor, asked) in [(Actor::Player(BLUE), door), (Actor::System, door)] {
        assert_eq!(cast_target_refusal(&state, &rules, actor, asked), None);
    }
    let blue_s = (HeroId::new(1), door.1);
    assert_eq!(
        cast_target_refusal(&state, &rules, red, blue_s),
        Some(MapCastError::NotYourHero(HeroId::new(1)))
    );
    let gate = spell(&rules, "t:gate");
    assert_eq!(
        cast_target_refusal(&state, &rules, red, (HERO, gate)),
        Some(MapCastError::Unknown(gate))
    );
    let fly = game(&rules, &["t:gate"], 30, vec![]);
    assert_eq!(
        cast_target_refusal(&fly, &rules, red, (HERO, gate)),
        Some(MapCastError::Target)
    );
    let poor = game(&rules, &["t:door"], 10, vec![]);
    assert_eq!(
        cast_target_refusal(&poor, &rules, red, door),
        Some(MapCastError::SpellPoints)
    );
    let cursed = ground(&rules, "t:cursed_ground", Pos::new(0, 0, 0));
    let cursed = game(&rules, &["t:door"], 30, vec![cursed]);
    assert_eq!(
        cast_target_refusal(&cursed, &rules, red, door),
        Some(MapCastError::Ground)
    );
    play(
        &mut state,
        &rules,
        RED,
        cast(&rules, "t:door", Some(Pos::new(3, 1, 0))),
    )
    .unwrap();
    assert_eq!(
        cast_target_refusal(&state, &rules, red, door),
        Some(MapCastError::Adventure(CastError::NoCastsLeft))
    );
    assert!(legal_cast_targets(&state, &rules, red, door).is_empty());
}

// covers: GAM-SPL-001, ADV-SPL-001, ADV-SPL-002, ADV-SPL-005, ADV-SPL-010
#[test]
fn a_cast_of_fly_spends_its_cost_after_its_effect_and_tells_its_owner() {
    let rules = cast_rules();
    let mut state = game(&rules, &["t:gate"], 12, vec![]);
    let gate = spell(&rules, "t:gate");
    let events = play(&mut state, &rules, RED, cast(&rules, "t:gate", None)).unwrap();
    // Without Air Magic at None (0): the first column's 5 points.
    let fly = DaySpells {
        fly: Some(0),
        ..DaySpells::NONE
    };
    assert_eq!(
        events,
        vec![
            GameEvent::SpellCast {
                player: RED,
                hero: HERO,
                spell: gate,
                mastery: 0,
                cost: 5,
            },
            GameEvent::HeroChanged {
                player: RED,
                hero: HERO,
                change: HeroChange::SetSpellPoints(7),
            },
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::DaySpellsChanged {
                    hero: HERO,
                    spells: fly,
                },
                seen_by: Viewers::NONE.with(RED),
            }),
        ]
    );
    assert_eq!(state.adventure().day_spells(HERO), fly);
    assert_eq!(mana(&state), 7);
    // Seen by its owner alone.
    let blue = Viewer::Player(BLUE);
    assert!(events.iter().all(|e| project(e, blue).is_none()));
    // The owner's turn's end keeps it (ADV-SPL-002: it lasts the day); the next day clears it,
    // told to the owner.
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(state.adventure().day_spells(HERO), fly);
    let events = play(&mut state, &rules, BLUE, GameCommand::EndTurn).unwrap();
    assert!(events.contains(&GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::DaySpellsChanged {
            hero: HERO,
            spells: DaySpells::NONE,
        },
        seen_by: Viewers::NONE.with(RED),
    })));
    assert_eq!(state.adventure().day_spells(HERO), DaySpells::NONE);
}

// covers: GAM-SPL-001, HER-SPL-003, HER-SPL-008
#[test]
fn a_raising_ground_casts_at_expert_for_its_cost() {
    // E15-5: Magic Plains raise air to Expert: Fly at 3 for the last column's 4 points.
    let rules = cast_rules();
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    let mut state = game(&rules, &["t:gate"], 4, vec![plains]);
    let events = play(&mut state, &rules, RED, cast(&rules, "t:gate", None)).unwrap();
    assert!(matches!(
        events[0],
        GameEvent::SpellCast {
            mastery: 3,
            cost: 4,
            ..
        }
    ));
    assert_eq!(state.adventure().day_spells(HERO).fly, Some(3));
    assert_eq!(mana(&state), 0);
}

// covers: GAM-SPL-001, ADV-SPL-001
#[test]
fn a_cast_is_refused_in_the_original_s_order_and_changes_nothing() {
    let rules = cast_rules();
    let refused = |error| Err(GameCommandError::Cast(error));
    let gate = spell(&rules, "t:gate");
    let known = ["t:gate", "t:gust", "t:door"];
    let mut state = game(&rules, &known, 30, vec![]);
    // Another player's hero, a hero off the map.
    for hero in [HeroId::new(1), HeroId::new(9)] {
        let command = GameCommand::Cast {
            hero,
            spell: gate,
            target: None,
        };
        assert_eq!(
            play(&mut state, &rules, RED, command),
            refused(MapCastError::NotYourHero(hero))
        );
    }
    // Out of turn.
    assert_eq!(
        play(&mut state, &rules, BLUE, cast(&rules, "t:gate", None)),
        Err(GameCommandError::NotYourTurn(BLUE))
    );
    // A spell the hero lacks, a battle spell, a target where none belongs or none where one
    // does.
    let mut unknown = game(&rules, &["t:gust"], 30, vec![]);
    assert_eq!(
        play(&mut unknown, &rules, RED, cast(&rules, "t:gate", None)),
        refused(MapCastError::Unknown(gate))
    );
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:gust", None)),
        refused(MapCastError::NotOnMap(spell(&rules, "t:gust")))
    );
    let tile = Some(Pos::new(1, 1, 0));
    for command in [cast(&rules, "t:gate", tile), cast(&rules, "t:door", None)] {
        assert_eq!(
            play(&mut state, &rules, RED, command),
            refused(MapCastError::Target)
        );
    }
    // The points below the cost; the spell's own test last (Dimension Door onto the caster's own
    // tile).
    let mut poor = game(&rules, &["t:gate"], 4, vec![]);
    assert_eq!(
        play(&mut poor, &rules, RED, cast(&rules, "t:gate", None)),
        refused(MapCastError::SpellPoints)
    );
    let own = Some(Pos::new(0, 0, 0));
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:door", own)),
        refused(MapCastError::Adventure(CastError::NotFree))
    );
    // A re-cast at the same mastery (`ADV-QUIRK-54` off in the test profile).
    play(&mut state, &rules, RED, cast(&rules, "t:gate", None)).unwrap();
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:gate", None)),
        refused(MapCastError::Adventure(CastError::NotHigher))
    );
}

// covers: GAM-SPL-001, ADV-SPL-001
#[test]
fn cursed_ground_and_an_anti_magic_garrison_refuse_free_after_the_cost() {
    // E15-4: on Cursed Ground a spell above level 1 is refused, nothing spent; in an anti-magic
    // garrison every spell. The cost comes first (decision 414): without the points the cast is
    // refused for them, as the original's book refuses it.
    let rules = cast_rules();
    let cursed = ground(&rules, "t:cursed_ground", Pos::new(0, 0, 0));
    let mut state = game(&rules, &["t:gate"], 30, vec![cursed.clone()]);
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:gate", None)),
        Err(GameCommandError::Cast(MapCastError::Ground))
    );
    let mut poor = game(&rules, &["t:gate"], 2, vec![cursed]);
    assert_eq!(
        play(&mut poor, &rules, RED, cast(&rules, "t:gate", None)),
        Err(GameCommandError::Cast(MapCastError::SpellPoints))
    );
    // Red's own anti-magic garrison at (1, 0): stepped into, its exchange closed.
    let entrance = Pos::new(1, 0, 0);
    let garrison = ObjectSetup {
        scenery: Scenery::default(),
        class: 0,
        anchor: entrance,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:anti_garrison"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Garrison {
            army: vec![],
            removable: true,
        },
        owner: Some(RED),
    };
    let mut state = game(&rules, &["t:gate"], 30, vec![garrison]);
    play(&mut state, &rules, RED, move_hero(0, &[entrance])).unwrap();
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, entrance);
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:gate", None)),
        Err(GameCommandError::DecisionOpen)
    );
    play(&mut state, &rules, RED, answered(Answer::Close)).unwrap();
    assert_eq!(
        play(&mut state, &rules, RED, cast(&rules, "t:gate", None)),
        Err(GameCommandError::Cast(MapCastError::AntiMagic))
    );
}

// covers: GAM-SPL-001, ADV-SPL-007, ADV-GAR-005
#[test]
fn the_original_computer_s_door_leaves_an_anti_magic_garrison_and_spends_no_movement() {
    // E12 T38 (`ADV-QUIRK-92`; `ai_walk_dimension_door` 0x430AB0), four ways: in its own
    // anti-magic garrison a computer's hero, under AI-QUIRK-1's flag, casts Dimension Door for its
    // spell points and the day's cast alone, listed and asked for so whoever plays the seat; a
    // human's, or the flag off, is refused there as before, nothing changed. The cost and Cursed
    // Ground stay for both.
    let red = Actor::Player(RED);
    let entrance = Pos::new(1, 0, 0);
    let target = Pos::new(3, 1, 0);
    let refused = |error| Err(GameCommandError::Cast(error));
    for (slips, human) in [(true, false), (true, true), (false, false), (false, true)] {
        let core = cast_core_with("t:slips", |pack| {
            pack.profiles.push(ProfileDef {
                key: key("t:slips"),
                quirks: vec![("quirk.computer.original_ai_slips".to_string(), slips)],
            });
        });
        let rules = cast_rules_on(Arc::new(core), |_| {});
        let door = (HERO, spell(&rules, "t:door"));
        let game = |mana: u16, objects: Vec<ObjectSetup>, at: Pos| {
            let mut setup = setup();
            setup.players[0].human = human;
            setup.heroes[0].pos = at;
            setup.heroes[0].details.spells = Some(vec![door.1]);
            setup.map.objects = objects;
            let mut state = GameState::new(&rules, &setup, 7).unwrap();
            let points = HeroChange::SetSpellPoints(mana);
            state.change_hero(rules.core(), HERO, None, points, &mut NoopSink);
            state
        };
        let garrison = ObjectSetup {
            blocked: TileMask::from_bits(1),
            visitable: TileMask::from_bits(1),
            drawn: TileMask::default(),
            holds: Holds::Garrison {
                army: vec![],
                removable: true,
            },
            owner: Some(RED),
            ..ground(&rules, "t:anti_garrison", entrance)
        };
        let mut state = game(60, vec![garrison], entrance);
        let (before, points) = (state.state_hash(), door_caster(&state).1);
        let targets = legal_cast_targets(&state, &rules, red, door);
        let asked = cast_target_refusal(&state, &rules, red, door);
        let made = play(
            &mut state,
            &rules,
            RED,
            cast(&rules, "t:door", Some(target)),
        );
        if slips && !human {
            assert!(targets.contains(&target));
            assert_eq!(asked, None);
            assert!(made.is_ok());
            assert_eq!(door_caster(&state), (target, points, 35, 1));
        } else {
            assert_eq!((targets, asked), (vec![], Some(MapCastError::AntiMagic)));
            assert_eq!(made.map(|_| ()), refused(MapCastError::AntiMagic));
            assert_eq!(state.state_hash(), before);
        }
        let mut poor = game(24, vec![], entrance);
        let made = play(&mut poor, &rules, RED, cast(&rules, "t:door", Some(target)));
        assert_eq!(made.map(|_| ()), refused(MapCastError::SpellPoints));
        let cursed = ground(&rules, "t:cursed_ground", entrance);
        let mut cursed = game(60, vec![cursed], entrance);
        let made = play(
            &mut cursed,
            &rules,
            RED,
            cast(&rules, "t:door", Some(target)),
        );
        assert_eq!(made.map(|_| ()), refused(MapCastError::Ground));
    }
}

#[test]
fn the_cast_s_errors_explain_themselves() {
    let cases = [
        (
            MapCastError::NotYourHero(HeroId::new(3)),
            "hero 3 is not the player's on the map",
        ),
        (
            MapCastError::Unknown(SpellId::from_raw(2)),
            "the hero cannot cast spell 2",
        ),
        (
            MapCastError::NotOnMap(SpellId::from_raw(1)),
            "spell 1 is not cast on the map",
        ),
        (
            MapCastError::Target,
            "the cast's target does not fit its spell",
        ),
        (
            MapCastError::SpellPoints,
            "the hero's spell points are below the cost",
        ),
        (
            MapCastError::Ground,
            "the ground allows no spell of that level",
        ),
        (
            MapCastError::AntiMagic,
            "no spell is cast in an anti-magic garrison",
        ),
        (
            MapCastError::Adventure(CastError::InBoat),
            "the spell is not cast in a boat",
        ),
        (
            MapCastError::Adventure(CastError::NotYourHero(HeroId::new(4))),
            "hero 4 is not the player's on the map",
        ),
        (
            MapCastError::Adventure(CastError::AlreadyOn),
            "the spell's level is on already",
        ),
        (
            MapCastError::Adventure(CastError::NotHigher),
            "the cast would not raise the hero's level",
        ),
        (
            MapCastError::Adventure(CastError::NotFree),
            "the target is blocked or an entrance",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
        assert_eq!(GameCommandError::Cast(error).to_string(), text);
    }
}

/// Every cast of red's hero 0 an exhaustive listing would try: for each spell the adventure part
/// binds, in its order, none and then every tile of the one-level map in row order.
fn candidates(state: &GameState, rules: &GameRuleset) -> Vec<GameCommand> {
    let map = state.adventure().map();
    let tiles: Vec<Pos> = (0..map.height())
        .flat_map(|y| (0..map.width()).map(move |x| Pos::new(x, y, 0)))
        .collect();
    rules
        .adventure()
        .spells()
        .iter()
        .flat_map(|&(spell, _)| {
            core::iter::once(None)
                .chain(tiles.iter().copied().map(Some))
                .map(move |target| GameCommand::Cast {
                    hero: HERO,
                    spell,
                    target,
                })
        })
        .collect()
}

/// Red's casts by `legal_commands` and `legal_cast_targets` (GAM-SPL-001; E08 T144a1, decision
/// 422): the listed casts last among its legal commands, exactly the casts without a target
/// `apply` accepts of [`candidates`]; each targeted spell's queried targets exactly those `apply`
/// accepts, in row order (the test map lies inside the window: its rows are the window's); blue,
/// out of its turn, lists and queries none. All of them in [`candidates`]' order.
fn listed_casts(state: &GameState, rules: &GameRuleset) -> Vec<GameCommand> {
    let listed = legal_commands(state, rules, Actor::Player(RED));
    let is_cast = |command: &GameCommand| matches!(command, GameCommand::Cast { .. });
    let first = listed.iter().position(is_cast).unwrap_or(listed.len());
    assert!(listed[first..].iter().all(is_cast), "{listed:?}");
    let accepted: Vec<GameCommand> = candidates(state, rules)
        .into_iter()
        .filter(|command| {
            let mut probe = state.clone();
            let actor = Actor::Player(RED);
            apply(&mut probe, rules, actor, command.clone(), &mut NoopSink).is_ok()
        })
        .collect();
    let untargeted = |c: &&GameCommand| matches!(c, GameCommand::Cast { target: None, .. });
    let without: Vec<GameCommand> = accepted.iter().filter(untargeted).cloned().collect();
    assert_eq!(listed[first..], without[..]);
    let mut queried = Vec::new();
    for &(spell, effect) in rules.adventure().spells() {
        let targets = legal_cast_targets(state, rules, Actor::Player(RED), (HERO, spell));
        assert!(legal_cast_targets(state, rules, Actor::Player(BLUE), (HERO, spell)).is_empty());
        if effect.targets() {
            queried.extend(targets.into_iter().map(|target| GameCommand::Cast {
                hero: HERO,
                spell,
                target: Some(target),
            }));
        } else {
            assert!(targets.is_empty());
            let of =
                |c: &&GameCommand| matches!(c, GameCommand::Cast { spell: s, .. } if *s == spell);
            queried.extend(without.iter().filter(of).cloned());
        }
    }
    assert_eq!(queried, accepted);
    assert!(legal_commands(state, rules, Actor::Player(BLUE)).is_empty());
    let door = (HERO, spell(rules, "t:door"));
    assert!(legal_cast_targets(state, rules, Actor::System, door).is_empty());
    accepted
}

// covers: GAM-SPL-001, ADV-SPL-001, ADV-INF-004, ADV-INF-010, ADV-INF-011
#[test]
fn the_four_information_spells_are_cast_and_listed() {
    // E12 T28a, T28b (increment 3's design note §42): bound to `t:summon` and `t:scuttle`,
    // Visions and Disguise are listed and cast without a target (refused with one, changing
    // nothing), each setting its level at the mastery for its cost, told to its owner alone
    // after the cost as Fly's. Since E12 T34b (§48, decision 76) View Earth and View Air bound
    // there instead likewise, setting no level: each tells `WorldViewed` to its caster's owner
    // alone between its `SpellCast` and its cost's `HeroChanged`, again at every cast.
    let rules = cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::Visions;
        spells[3].effect = AdventureSpell::Disguise;
    });
    let known = ["t:gate", "t:summon", "t:scuttle"];
    let mut state = game(&rules, &known, 30, vec![]);
    let listed = listed_casts(&state, &rules);
    assert_eq!(listed.len(), 3);
    for k in known {
        assert!(listed.contains(&cast(&rules, k, None)), "{k}");
    }
    let before = state.clone();
    for k in ["t:summon", "t:scuttle"] {
        let aimed = cast(&rules, k, Some(Pos::new(1, 1, 0)));
        assert_eq!(
            play(&mut state, &rules, RED, aimed),
            Err(GameCommandError::Cast(MapCastError::Target))
        );
    }
    assert_eq!(state, before);
    let visions = DaySpells {
        visions: Some(0),
        ..DaySpells::NONE
    };
    let both = DaySpells {
        disguise: Some(0),
        ..visions
    };
    for (k, spells) in [("t:summon", visions), ("t:scuttle", both)] {
        let mana_before = mana(&state);
        let events = play(&mut state, &rules, RED, cast(&rules, k, None)).unwrap();
        assert!(matches!(events[0], GameEvent::SpellCast { mastery: 0, .. }));
        assert!(mana(&state) < mana_before);
        assert_eq!(
            events.last(),
            Some(&GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::DaySpellsChanged { hero: HERO, spells },
                seen_by: Viewers::NONE.with(RED),
            }))
        );
        assert_eq!(state.adventure().day_spells(HERO), spells);
    }
    // The views: listed, cast, told.
    let rules = cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::ViewEarth;
        spells[3].effect = AdventureSpell::ViewAir;
    });
    let mut state = game(&rules, &known, 30, vec![]);
    let listed = listed_casts(&state, &rules);
    assert_eq!(listed.len(), 3);
    for k in known {
        assert!(listed.contains(&cast(&rules, k, None)), "{k}");
    }
    let before = state.clone();
    for k in ["t:summon", "t:scuttle"] {
        let aimed = cast(&rules, k, Some(Pos::new(1, 1, 0)));
        assert_eq!(
            play(&mut state, &rules, RED, aimed),
            Err(GameCommandError::Cast(MapCastError::Target))
        );
    }
    assert_eq!(state, before);
    let views = [
        ("t:summon", AdventureSpell::ViewEarth),
        ("t:scuttle", AdventureSpell::ViewAir),
        ("t:summon", AdventureSpell::ViewEarth),
    ];
    for (k, effect) in views {
        let mana_before = mana(&state);
        let events = play(&mut state, &rules, RED, cast(&rules, k, None)).unwrap();
        let viewed = GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::WorldViewed {
                hero: HERO,
                effect,
                mastery: 0,
            },
            seen_by: Viewers::NONE.with(RED),
        });
        assert!(matches!(events[0], GameEvent::SpellCast { mastery: 0, .. }));
        assert_eq!(events[1], viewed);
        assert!(matches!(events[2], GameEvent::HeroChanged { .. }));
        assert!(mana(&state) < mana_before);
        assert_eq!(project(&viewed, Viewer::Player(RED)), Some(viewed));
        assert_eq!(project(&viewed, Viewer::Player(BLUE)), None);
        assert_eq!(state.adventure().day_spells(HERO), DaySpells::NONE);
    }
}

// covers: GAM-SPL-001
#[test]
fn the_casts_are_listed_last_or_queried_by_their_targets() {
    let rules = cast_rules();
    // Summon Boat once, beside the sea; Scuttle Boat at the explored empty boat alone.
    let sea = sea_game(&rules, 1);
    assert_eq!(
        listed_casts(&sea, &rules),
        [
            cast(&rules, "t:summon", None),
            cast(&rules, "t:scuttle", Some(Pos::new(3, 0, 0)))
        ]
    );
    // Dimension Door at every free tile of the hero's kind: not its own, not blue's hero's, not
    // the sea's (1, 0), which `ADV-QUIRK-55` lists too (a wrong target, charged).
    let doors = listed_casts(&door_game(&rules), &rules);
    let at = |x, y| cast(&rules, "t:door", Some(Pos::new(x, y, 0)));
    assert!(doors.contains(&at(0, 1)));
    for (x, y) in [(0, 0), (2, 2), (1, 0)] {
        assert!(!doors.contains(&at(x, y)), "{x}, {y}");
    }
    let charged = cast_rules_under("t:charged");
    let charged_doors = listed_casts(&door_game(&charged), &charged);
    assert!(charged_doors.contains(&at(1, 0)));
    assert_eq!(charged_doors.len(), doors.len() + 1);
    // Fly once, none once cast at the same mastery, none below its cost.
    let mut fly = game(&rules, &["t:gate"], 30, vec![]);
    assert_eq!(listed_casts(&fly, &rules), [cast(&rules, "t:gate", None)]);
    play(&mut fly, &rules, RED, cast(&rules, "t:gate", None)).unwrap();
    assert!(listed_casts(&fly, &rules).is_empty());
    let poor = game(&rules, &["t:gate"], 4, vec![]);
    assert!(listed_casts(&poor, &rules).is_empty());
    // Another player's hero is no caster; the door below its cost has no target.
    let mut short = door_game(&rules);
    let blue_s = (HeroId::new(1), spell(&rules, "t:door"));
    assert!(legal_cast_targets(&short, &rules, Actor::Player(RED), blue_s).is_empty());
    let points = HeroChange::SetSpellPoints(10);
    short.change_hero(rules.core(), HERO, None, points, &mut NoopSink);
    assert!(listed_casts(&short, &rules).is_empty());
    // E08 T144a2: on a raising ground the door's targets at the raised mastery's cost (Expert,
    // 20 points: E15-5's Magic Plains), none for those points off it (25).
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    let raised = game(&rules, &["t:door"], 20, vec![plains]);
    assert!(listed_casts(&raised, &rules).contains(&at(0, 1)));
    assert!(listed_casts(&game(&rules, &["t:door"], 20, vec![]), &rules).is_empty());
    // Two of red's heroes knowing Fly: each one's cast, in the heroes' list's order (E12 T3).
    let mut two = setup();
    let gate = spell(&rules, "t:gate");
    let mut second = two.heroes[0].clone();
    second.pos = Pos::new(0, 3, 0);
    two.heroes.push(second);
    for at in [0, 2] {
        two.heroes[at].details.spells = Some(vec![gate]);
    }
    let mut both = GameState::new(&rules, &two, 7).unwrap();
    let fliers = [HERO, HeroId::new(2)];
    for hero in fliers {
        let points = HeroChange::SetSpellPoints(30);
        both.change_hero(rules.core(), hero, None, points, &mut NoopSink);
    }
    let casts: Vec<GameCommand> = legal_commands(&both, &rules, Actor::Player(RED))
        .into_iter()
        .filter(|command| matches!(command, GameCommand::Cast { .. }))
        .collect();
    let fly = |hero| GameCommand::Cast {
        hero,
        spell: gate,
        target: None,
    };
    assert_eq!(casts, fliers.map(fly));
}

// covers: GAM-SPL-002
#[test]
fn the_book_names_a_damage_spell_s_damage_at_the_mastery_and_the_hero_s_power() {
    // E24 M6 T5c1: a damage spell's damage is the hero's power held to 1-99 × the power factor
    // (the gust's 10) + the effect at its mastery on the ground (10, 10, 20, 30), after the
    // hero's Sorcery and Orbs (none here: `h3_battle::caster_damage`'s own test); another
    // spell names none.
    let rules = cast_rules();
    let known = ["t:gust", "t:gate"];
    let damage = |power: u8, objects: Vec<ObjectSetup>| {
        let mut setup = setup();
        setup.heroes[0].details.spells = Some(known.iter().map(|k| spell(&rules, k)).collect());
        setup.heroes[0].details.primary = Some([0, 0, power, 1]);
        setup.map.objects = objects;
        let state = GameState::new(&rules, &setup, 7).unwrap();
        let book = state.book_spells(&rules, RED, HERO).unwrap();
        book.iter().map(|s| s.damage).collect::<Vec<_>>()
    };
    assert_eq!(damage(4, Vec::new()), [Some(50), None]);
    // Power 0 counts as 1; 99, the most the book reads, as itself.
    assert_eq!(damage(0, Vec::new())[0], Some(20));
    assert_eq!(damage(99, Vec::new())[0], Some(1000));
    // Magic Plains: air at Expert, its effect 30.
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    assert_eq!(damage(4, vec![plains])[0], Some(70));
}

/// `state`'s book of red's hero 0 ([`GameState::book_spells`]): each spell with its mastery and
/// cost.
fn book_of(state: &GameState, rules: &GameRuleset) -> Vec<(SpellId, u8, u16)> {
    let spells = state.book_spells(rules, RED, HERO).unwrap();
    spells
        .iter()
        .map(|s| (s.spell, s.mastery, s.cost))
        .collect()
}

// covers: GAM-SPL-002, HER-SPL-002, HER-SPL-003, HER-SPL-008
#[test]
fn the_book_gives_each_spell_at_its_mastery_and_cost_on_the_hero_s_ground() {
    // E24 M6 T5b: the hero's available spells, combat and adventure alike, in spell order, each
    // at its mastery on the ground under it and its map cost there, as a cast takes them; none
    // for a hero not the asking player's.
    let rules = cast_rules();
    let known = ["t:door", "t:gate", "t:gust"];
    let [gust, gate, door] = ["t:gust", "t:gate", "t:door"].map(|k| spell(&rules, k));
    let plain = game(&rules, &known, 10, Vec::new());
    assert_eq!(
        book_of(&plain, &rules),
        [(gust, 0, 5), (gate, 0, 5), (door, 0, 25)]
    );
    // E15-5's Magic Plains: air at Expert, each spell's last column.
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    let raised = game(&rules, &known, 10, vec![plains]);
    assert_eq!(
        book_of(&raised, &rules),
        [(gust, 3, 4), (gate, 3, 4), (door, 3, 20)]
    );
    // Another player's hero, and a hero not in the game: none.
    assert_eq!(plain.book_spells(&rules, BLUE, HERO), None);
    assert_eq!(plain.book_spells(&rules, RED, HeroId::new(9)), None);
}

// covers: GAM-SPL-002
#[test]
fn a_garrison_hero_s_book_is_its_owner_s_too() {
    // E24 M6 T5b: a hero in a garrison of its owner's town (whose hero screen the town screen
    // opens) has its book as on the map; none for another player.
    let rules = rules_with_adventure(towns_core_pack(false), &town_pack(false), |_| ());
    let gate = spell(&rules, "t:gate");
    let mut setup = towns_setup(&rules);
    setup.heroes[0].pos = Pos::new(1, 1, 0);
    setup.heroes[0].details.spells = Some(vec![gate]);
    let mut state = GameState::new(&rules, &setup, 3).unwrap();
    let enter = TownCommand::Heroes {
        town: TownId::new(0),
        change: TownHeroChange::Enter,
    };
    play(&mut state, &rules, RED, GameCommand::Town(enter)).unwrap();
    assert!(state.adventure().hero(HERO).is_none());
    assert_eq!(book_of(&state, &rules), [(gate, 0, 5)]);
    assert_eq!(state.book_spells(&rules, BLUE, HERO), None);
}
