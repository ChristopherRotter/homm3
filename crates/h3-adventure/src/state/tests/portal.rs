//! Tests of Town Portal (E09 T78; the town epic's design note §144; TWN-TPT-001 to -003; survey
//! `E09-travel-grail.md` §2): the refusals in the original's order, each free; the destination
//! below Advanced (the nearest town of the team by dx² + dy², the level ignored, the first in
//! town order on a tie, refused when another hero stands on it) and from Advanced (a chosen town
//! of the team without another hero on its entrance; the caster no obstacle, MCL-Q218); the
//! targets; the arrival with its reveal and the points. Since E09 T92c the original computer's
//! jump (TWN-TPT-004): no points minimum, the owner's own towns (below Advanced the nearest on the
//! hero's level), no town with a hero on it, the caster included.

use alloc::sync::Arc;
use core::num::{NonZeroU8, NonZeroU16};

use h3_content::{FactionId, SpellId};
use h3_contracts::TownId;
use h3_heroes::HeroDetails;

use super::*;
use crate::command::{AdventureEvent, AdventureEventKind};
use crate::ruleset::{
    AdventurePack, AdventureSpell, ObjectKindDef, ObjectTypeDef, SpellParams, Visit,
};
use crate::testing::{
    PEASANT, hero_at, hero_details, key, movement_rules_with, seats, started, world,
};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const HERO: HeroId = HeroId::new(1);
const PORTAL: SpellId = SpellId::from_raw(0);

/// The towns in town order: Tan's (an enemy) on (12, 2), Blue's (Red's ally) on (4, 6), Red's
/// underground on (10, 6), a neutral one on (2, 1), Red's on (8, 2).
const ENEMY: TownId = TownId::new(0);
const ALLY: TownId = TownId::new(1);
const BELOW: TownId = TownId::new(2);
const NEUTRAL: TownId = TownId::new(3);
const OWN: TownId = TownId::new(4);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// Faithful movement rules on maps up to 32 tiles with a town `t:town` (entered) and
/// `[params.spells]`' original points.
fn rules() -> Rules {
    movement_rules_with(
        true,
        32,
        |_| {},
        |part: &mut AdventurePack| {
            let params = part.params.as_mut().unwrap();
            params.max_players = NonZeroU8::new(3).unwrap();
            params.spells = Some(SpellParams {
                door_points: [300, 300, 300, 200],
                portal_points: [300, 300, 300, 200],
                target_range: [9, 8],
                boats_most: NonZeroU16::new(64).unwrap(),
                visions_min_radius: 3,
            });
            part.object_types.push(ObjectTypeDef {
                key: key("t:town"),
                name: "Town".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Town {
                    boat_offsets: Vec::new(),
                },
            });
        },
    )
}

/// A town on `anchor` blocking it and the tile left of it, entered on its anchor, `owner`'s.
fn town(rules: &Rules, anchor: Pos, owner: Option<u8>) -> ObjectSetup {
    ObjectSetup {
        scenery: Scenery::Ownable,
        class: 0,
        anchor,
        blocked: TileMask::from_bits(0b11),
        visitable: TileMask::from_bits(1),
        object_type: rules.1.object_type_by_key("t:town"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Town {
            formation: Formation::Loose,
        },
        owner: owner.map(PlayerId::new),
    }
}

/// Grass of 16 × 8 on two levels; three players, Red and Blue one team, Tan another; Red's hero 1
/// on (8, 4) with 1 500 points, Blue's hero 2 on (0, 7); the five towns of [`ENEMY`] to [`OWN`],
/// their owners `owners` (Tan's, Blue's, Red's, none, Red's by default).
fn portal_world(rules: &Rules, owners: [Option<u8>; 5]) -> AdventureState {
    let rows = ["gggggggggggggggg"; 16];
    let heroes = vec![
        hero_at(1, 0, p(8, 4), &[PEASANT]),
        hero_at(2, 1, p(0, 7), &[PEASANT]),
    ];
    let mut setup = world(&rows, 2, heroes);
    setup.players = 3;
    setup.seats = seats(3);
    setup.seats[1].team = 0;
    setup.seats[2].team = 1;
    let anchors = [p(12, 2), p(4, 6), Pos::new(10, 6, 1), p(2, 1), p(8, 2)];
    setup.map.objects = anchors
        .into_iter()
        .zip(owners)
        .map(|(anchor, owner)| town(rules, anchor, owner))
        .collect();
    setup.town_factions = vec![FactionId::from_raw(0); 5];
    setup.garrisons = vec![Vec::new(); 5];
    let mut state = started(rules, &setup).unwrap();
    state.heroes[0].movement = 1500;
    state
}

const OWNERS: [Option<u8>; 5] = [Some(2), Some(1), Some(0), None, Some(0)];

fn store() -> Vec<Arc<HeroDetails>> {
    (0..3).map(|_| Arc::new(hero_details(&[]))).collect()
}

const fn portal(mastery: u8, target: Option<Pos>) -> Cast {
    Cast {
        spell: PORTAL,
        effect: AdventureSpell::TownPortal,
        mastery,
        target,
    }
}

fn entrance(state: &AdventureState, town: TownId) -> Pos {
    state.map().town_entrance(town).unwrap()
}

fn check(state: &AdventureState, rules: &Rules, cast: Cast) -> Result<(), CastError> {
    state.check_cast((&rules.0, &rules.1), &store(), (RED, HERO), cast)
}

/// Red's hero 1's cast, checked, then made as the game makes it; nothing is drawn.
fn cast(
    state: &mut AdventureState,
    rules: &Rules,
    cast: Cast,
) -> Result<Vec<AdventureEvent>, CastError> {
    let store = store();
    state.check_cast((&rules.0, &rules.1), &store, (RED, HERO), cast)?;
    let mut draws = Rng::from_seed(7);
    let unused = draws.clone();
    let mut events = Vec::new();
    let made = state.apply_cast(
        (&rules.0, &rules.1, &store),
        (RED, HERO),
        cast,
        &mut draws,
        &mut events,
    );
    assert_eq!(made, Ok(()), "Town Portal never fails");
    assert_eq!(draws, unused, "Town Portal draws nothing");
    Ok(events)
}

fn targets(state: &AdventureState, rules: &Rules, cast: Cast) -> Vec<Pos> {
    let mut found = Vec::new();
    state.cast_targets((&rules.0, &rules.1), (RED, HERO), cast, |t| found.push(t));
    found
}

// covers: TWN-TPT-001
#[test]
fn the_portal_is_refused_without_points_a_team_town_or_on_land_in_order() {
    // Survey §2.1: GENRLTXT 126 (the points below 300, 200 at Expert), 125 (no town of the team),
    // 136 (a boat), each free.
    let rules = rules();
    let mut state = portal_world(&rules, OWNERS);
    state.heroes[0].movement = 299;
    let before = state.clone();
    for mastery in 0..=2 {
        assert_eq!(
            check(&state, &rules, portal(mastery, None)),
            Err(CastError::NoPoints)
        );
    }
    // Expert's 200: the nearest town is Red's underground one.
    assert_eq!(
        check(&state, &rules, portal(3, Some(entrance(&state, BELOW)))),
        Ok(())
    );
    state.heroes[0].movement = 199;
    assert_eq!(
        check(&state, &rules, portal(3, Some(entrance(&state, BELOW)))),
        Err(CastError::NoPoints)
    );
    // The points first, then the towns: only an enemy's and a neutral town.
    let mut alone = portal_world(&rules, [Some(2), Some(2), Some(2), None, None]);
    assert_eq!(
        check(&alone, &rules, portal(0, None)),
        Err(CastError::NoTown)
    );
    alone.heroes[0].movement = 0;
    assert_eq!(
        check(&alone, &rules, portal(0, None)),
        Err(CastError::NoPoints)
    );
    // The towns, then the boat.
    alone.heroes[0].movement = 1500;
    alone.heroes[0].boat = Some(0);
    assert_eq!(
        check(&alone, &rules, portal(3, None)),
        Err(CastError::NoTown)
    );
    let mut afloat = portal_world(&rules, OWNERS);
    afloat.heroes[0].boat = Some(0);
    assert_eq!(
        check(&afloat, &rules, portal(0, None)),
        Err(CastError::InBoat)
    );
    assert_eq!(
        check(&afloat, &rules, portal(2, Some(entrance(&afloat, OWN)))),
        Err(CastError::InBoat)
    );
    // An ally's town is a town of the team.
    let allied = portal_world(&rules, [Some(2), Some(1), None, None, None]);
    assert_eq!(check(&allied, &rules, portal(0, None)), Ok(()));
    assert_eq!(state.hero(HERO).unwrap().movement, 199);
    state.heroes[0].movement = 299;
    assert_eq!(state, before);
}

// covers: TWN-TPT-002
#[test]
fn below_advanced_the_nearest_town_of_the_team_ignoring_the_level() {
    // Survey §2.2, TD-40: dx² + dy² from the hero's tile, the level bits dropped, strict `<`
    // (the first in town order on a tie); only the team's towns.
    let rules = rules();
    let nearest = |at: Pos| {
        let mut state = portal_world(&rules, OWNERS);
        state.heroes[0].pos = at;
        cast(&mut state, &rules, portal(1, None)).unwrap();
        state.map().town_at(state.hero(HERO).unwrap().pos)
    };
    // From (10, 5): the underground town (10, 6) at 1, before Red's own (8, 2) at 13.
    assert_eq!(nearest(p(10, 5)), Some(BELOW));
    // From (8, 4): Red's own at 4, a later town strictly nearer than the underground one at 8.
    assert_eq!(nearest(p(8, 4)), Some(OWN));
    // From (9, 4): both at 5, the first in town order.
    assert_eq!(nearest(p(9, 4)), Some(BELOW));
    // From (12, 3): Tan's town at 1 is not the team's; the underground one at 13.
    assert_eq!(nearest(p(12, 3)), Some(BELOW));
    // From (2, 3): the neutral town at 4 is not; Blue's (4, 6) at 13, an ally's.
    assert_eq!(nearest(p(2, 3)), Some(ALLY));
}

// covers: TWN-TPT-002
#[test]
fn below_advanced_another_hero_on_the_nearest_town_refuses_the_cast() {
    // Survey §2.1 6 (GENRLTXT 124): no fallback to the next town. Free.
    let rules = rules();
    let mut state = portal_world(&rules, OWNERS);
    state.heroes[0].pos = p(10, 5);
    state.heroes[1].pos = entrance(&state, BELOW);
    let before = state.clone();
    assert_eq!(
        check(&state, &rules, portal(0, None)),
        Err(CastError::Occupied)
    );
    assert_eq!(state, before);
    // A target is not read below Advanced (the game refuses one first, GAM-SPL-001).
    assert_eq!(
        check(&state, &rules, portal(1, Some(entrance(&state, OWN)))),
        Err(CastError::Occupied)
    );
}

// covers: TWN-TPT-002, TWN-TPT-003
#[test]
fn the_caster_is_no_obstacle_to_its_own_town() {
    // MCL-Q218 (a): opening the book lifts the caster (`adventure_cast_open` 0x41C2F0), hiding it
    // clears its town's visitor (`hero_hide` 0x4D76E0 at 0x4D77A5), so the visitor test passes.
    // Below Advanced a hero on a town of its team (its own or an ally's) lands on that town, its
    // nearest at distance 0: the arrival from its own tile, the points spent.
    let rules = rules();
    for (town, mastery, left) in [(OWN, 0, 1200), (ALLY, 1, 1200), (OWN, 3, 1300)] {
        let mut state = portal_world(&rules, OWNERS);
        let at = entrance(&state, town);
        state.heroes[0].pos = at;
        assert_eq!(state.town_visitor(town), Some(HERO));
        let target = (mastery >= 2).then_some(at);
        let events = cast(&mut state, &rules, portal(mastery, target)).unwrap();
        let hero = state.hero(HERO).unwrap();
        assert_eq!((hero.pos, hero.movement), (at, left), "{town:?} {mastery}");
        assert_eq!(state.town_visitor(town), Some(HERO));
        assert!(matches!(
            events.last().map(|e| &e.kind),
            Some(AdventureEventKind::HeroTeleported { hero: HERO, from: Some(from), to: Some(to), .. })
                if *from == at && *to == at
        ));
    }
    // From Advanced its own town is listed and accepted, another's hero still refuses its town.
    let mut state = portal_world(&rules, OWNERS);
    state.heroes[0].pos = entrance(&state, OWN);
    state.heroes[1].pos = entrance(&state, ALLY);
    for mastery in [2, 3] {
        assert_eq!(
            targets(&state, &rules, portal(mastery, None)),
            [BELOW, OWN].map(|town| entrance(&state, town)),
            "{mastery}"
        );
        let own = Some(entrance(&state, OWN));
        assert_eq!(check(&state, &rules, portal(mastery, own)), Ok(()));
        let ally = Some(entrance(&state, ALLY));
        assert_eq!(
            check(&state, &rules, portal(mastery, ally)),
            Err(CastError::Occupied)
        );
    }
}

// covers: TWN-TPT-002
#[test]
fn from_advanced_a_chosen_town_of_the_team_without_a_hero_on_it() {
    // Survey §2.2: mastery 2 and 3 list every town of the team whose entrance is free, in town
    // order (the dialog's rows); the cast names one's entrance.
    let rules = rules();
    let mut state = portal_world(&rules, OWNERS);
    let at = |town| Some(entrance(&state, town));
    for mastery in [2, 3] {
        let listed = targets(&state, &rules, portal(mastery, None));
        assert_eq!(
            listed,
            [ALLY, BELOW, OWN].map(|town| entrance(&state, town)),
            "{mastery}"
        );
        for town in [ALLY, BELOW, OWN] {
            assert_eq!(check(&state, &rules, portal(mastery, at(town))), Ok(()));
        }
        for target in [at(ENEMY), at(NEUTRAL), Some(p(5, 5)), None] {
            assert_eq!(
                check(&state, &rules, portal(mastery, target)),
                Err(CastError::NotDestination),
                "{target:?}"
            );
        }
    }
    // Blue's hero on its own town's entrance: neither listed nor accepted.
    state.heroes[1].pos = entrance(&state, ALLY);
    let at = |town| Some(entrance(&state, town));
    assert_eq!(
        targets(&state, &rules, portal(2, None)),
        [BELOW, OWN].map(|town| entrance(&state, town))
    );
    assert_eq!(
        check(&state, &rules, portal(2, at(ALLY))),
        Err(CastError::Occupied)
    );
    // The hero's own refusals empty the list.
    state.heroes[0].movement = 299;
    assert!(targets(&state, &rules, portal(2, None)).is_empty());
    assert_eq!(targets(&state, &rules, portal(3, None)).len(), 2);
    // Another player's hero is not the caster's.
    let mut found = Vec::new();
    state.cast_targets((&rules.0, &rules.1), (BLUE, HERO), portal(3, None), |t| {
        found.push(t)
    });
    assert!(found.is_empty());
}

// covers: TWN-TPT-003
#[test]
fn the_arrival_makes_the_hero_the_visitor_and_spends_its_points() {
    // Survey §2.3, §2.4, TD-37: `hero_relocate` onto the entrance (no visit, the reveal), then the
    // points less 300 (200 at Expert), at least 0; the day's maximum untouched.
    let rules = rules();
    for (mastery, points, left) in [(2, 1500, 1200), (3, 1500, 1300), (0, 300, 0), (3, 250, 50)] {
        let mut state = portal_world(&rules, OWNERS);
        // Below Advanced the nearest town too.
        state.heroes[0].pos = p(10, 5);
        state.heroes[0].movement = points;
        let max = state.hero(HERO).unwrap().max_movement;
        let to = entrance(&state, BELOW);
        // The start explored the team's towns' surroundings: the arrival's reveal shows again.
        let far = Pos::new(13, 6, 1);
        let layer = state.map.layer(RED);
        state.explored[layer].set_run(Pos::new(0, 6, 1), 16, false);
        assert!(!state.explored(RED).unwrap().get(far));
        assert_eq!(state.town_visitor(BELOW), None);
        let target = (mastery >= 2).then_some(to);
        let events = cast(&mut state, &rules, portal(mastery, target)).unwrap();
        let hero = state.hero(HERO).unwrap();
        assert_eq!(
            (hero.pos, hero.movement, hero.max_movement),
            (to, left, max)
        );
        assert_eq!(state.town_visitor(BELOW), Some(HERO));
        assert!(state.explored(RED).unwrap().get(far));
        assert!(matches!(
            events.last().map(|e| &e.kind),
            Some(AdventureEventKind::HeroTeleported { hero: HERO, from: Some(from), to: Some(at), .. })
                if *from == p(10, 5) && *at == to
        ));
        assert_eq!(state.day_spells(HERO), DaySpells::NONE);
    }
}

/// Red's hero 1's jump in the original computer's form at `mastery` to `target`, checked
/// (TWN-TPT-004).
fn computer(
    state: &AdventureState,
    mastery: u8,
    target: Option<Pos>,
) -> Result<(TownId, Pos), CastError> {
    state.check_computer_portal((RED, HERO), (mastery, target))
}

/// The original computer's destinations from Advanced for Red's hero 1 (TWN-TPT-004).
fn computer_targets(state: &AdventureState) -> Vec<Pos> {
    let mut found = Vec::new();
    state.computer_portal_targets((RED, HERO), |t| found.push(t));
    found
}

// covers: TWN-TPT-004
#[test]
fn the_computer_s_jump_tests_no_points_and_goes_to_its_own_towns_on_the_level() {
    // E09 T92c: `ai_hero_walk` 0x4304DD (`hero_relocate`, no points minimum) after
    // `pathfinder_town_portal` 0x56B050 (the owner's towns; below Advanced the nearest on the
    // hero's level, 0x56B18F..0x56B23E).
    let rules = rules();
    let mut state = portal_world(&rules, OWNERS);
    state.heroes[0].movement = 0;
    let at = |state: &AdventureState, town| (town, entrance(state, town));
    // From (8, 4) with no points: Red's own (8, 2), the human's too.
    assert_eq!(computer(&state, 0, None), Ok(at(&state, OWN)));
    // From (10, 5): the underground town at 1 is on the other level, Red's own at 13 (the
    // human's: the underground one); from (2, 3) Blue's at 13 is an ally's (the human's).
    for from in [p(10, 5), p(2, 3)] {
        state.heroes[0].pos = from;
        assert_eq!(computer(&state, 1, None), Ok(at(&state, OWN)), "{from:?}");
    }
    // From Advanced Red's own towns on either level, never an ally's, an enemy's or a neutral.
    assert_eq!(
        computer_targets(&state),
        [BELOW, OWN].map(|town| entrance(&state, town))
    );
    for mastery in [2, 3] {
        assert_eq!(
            computer(&state, mastery, Some(entrance(&state, BELOW))),
            Ok(at(&state, BELOW))
        );
        for town in [ALLY, ENEMY, NEUTRAL] {
            assert_eq!(
                computer(&state, mastery, Some(entrance(&state, town))),
                Err(CastError::NotDestination),
                "{town:?}"
            );
        }
    }
    // Red's one town underground: none below Advanced on the hero's level, that one from it.
    let below = portal_world(&rules, [Some(2), Some(1), Some(0), None, None]);
    assert_eq!(computer(&below, 0, None), Err(CastError::NoTown));
    let under = Some(entrance(&below, BELOW));
    assert_eq!(computer(&below, 2, under), Ok(at(&below, BELOW)));
    // An ally's town alone is none of Red's: no town, no destination.
    let allied = portal_world(&rules, [Some(2), Some(1), None, None, None]);
    assert_eq!(computer(&allied, 0, None), Err(CastError::NoTown));
    assert!(computer_targets(&allied).is_empty());
    // The hero's tests in order: the player's hero, a town, no boat.
    state.heroes[0].boat = Some(0);
    assert_eq!(computer(&state, 0, None), Err(CastError::InBoat));
    assert!(computer_targets(&state).is_empty());
    assert_eq!(
        state.check_computer_portal((BLUE, HERO), (0, None)),
        Err(CastError::NotYourHero(HERO))
    );
}

// covers: TWN-TPT-004
#[test]
fn the_computer_s_jump_is_refused_where_a_hero_stands_the_caster_included() {
    // The plan's town without a visitor (0x56B0EA, 0x56B251): below Advanced the nearest own town
    // on the level or nothing (no other town tried); the caster on its own town is its visitor.
    let rules = rules();
    let mut state = portal_world(&rules, OWNERS);
    state.heroes[1].pos = entrance(&state, OWN);
    let before = state.clone();
    assert_eq!(computer(&state, 0, None), Err(CastError::Occupied));
    assert_eq!(
        computer(&state, 2, Some(entrance(&state, OWN))),
        Err(CastError::Occupied)
    );
    assert_eq!(computer_targets(&state), [entrance(&state, BELOW)]);
    assert_eq!(state, before);
    let mut home = portal_world(&rules, OWNERS);
    home.heroes[0].pos = entrance(&home, OWN);
    assert_eq!(computer(&home, 1, None), Err(CastError::Occupied));
    assert_eq!(computer_targets(&home), [entrance(&home, BELOW)]);
}

// covers: TWN-TPT-004
#[test]
fn the_computer_s_jump_arrives_and_takes_its_points_at_least_0() {
    // `hero_relocate` 0x41D930 (the visitor, the reveal; no visit), then the game's points off,
    // at least 0 (0x430520..0x430539); the day's maximum untouched.
    let rules = rules();
    let store = store();
    let parts = (&rules.0, &rules.1, &store[..]);
    for (points, taken, left) in [(1500, 300, 1200), (250, 300, 0), (250, 200, 50)] {
        let mut state = portal_world(&rules, OWNERS);
        state.heroes[0].pos = p(10, 5);
        state.heroes[0].movement = points;
        let max = state.hero(HERO).unwrap().max_movement;
        let to = entrance(&state, OWN);
        let mut events = Vec::new();
        state.computer_portal(parts, (HERO, to, taken), &mut events);
        let hero = state.hero(HERO).unwrap();
        assert_eq!(
            (hero.pos, hero.movement, hero.max_movement),
            (to, left, max)
        );
        assert_eq!(state.town_visitor(OWN), Some(HERO));
        assert!(matches!(
            events.last().map(|e| &e.kind),
            Some(AdventureEventKind::HeroTeleported { hero: HERO, from: Some(from), to: Some(at), .. })
                if *from == p(10, 5) && *at == to
        ));
    }
    // A hero the map lacks changes nothing.
    let mut state = portal_world(&rules, OWNERS);
    let before = state.clone();
    let mut events = Vec::new();
    let to = entrance(&state, OWN);
    state.computer_portal(parts, (HeroId::new(9), to, 300), &mut events);
    assert_eq!((state, events), (before, Vec::new()));
}

// covers: TWN-TPT-001, TWN-TPT-002
#[test]
fn the_portal_s_errors_explain_themselves() {
    let cases = [
        (CastError::NoTown, "the hero's team has no town"),
        (CastError::Occupied, "a hero stands on the town's entrance"),
        (
            CastError::NotDestination,
            "the target is not the entrance of a town of the hero's team",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}
