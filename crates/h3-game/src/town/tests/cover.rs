//! Tests of the Cover of Darkness's new day (E09 T69b, design note `E09-design.md` §129;
//! TWN-COV-001): from day 2 on, a standing Cover hides the tiles within its radius around its
//! town from every other team, every player's owned objects re-reveal around themselves, a town by
//! its sight radius (never a Grail's whole map), and each team that lost tiles is told how many,
//! before the income; nothing on day 1. On the town tests' game on a 48 × 48 map: red's town 0 on
//! (20, 20) with the fixture's Grail building (its reveal every tile), blue's town 1 on (3, 0)
//! with the fixture's silo given the role `cover` ([`COVER_RADIUS`]). Since E12 T25 a Cover of
//! Darkness object's visit hides in the same body (ADV-INF-003, E12 decision 59): every town sees
//! again by its sight there too.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{
    AdventureCommand, AdventureEventKind, Holds, ObjectKindDef, ObjectSetup, Pos, Scenery,
    TileMask, Viewers,
};
use h3_content::CreatureTypeId;
use h3_contracts::{ArmyStack, PlayerId, TownId};
use h3_towns::{BuildingsSetup, SlotSet};

use super::command::end_turn;
use super::{
    GRAIL_SLOT, LOOKOUT_SLOT, SILO_SLOT, faction, key, rules_edited, rules_of, town_pack,
    towns_core, towns_setup,
};
use crate::town::FactionChoice;
use crate::{GameEvent, GameRuleset, GameSetup, GameState, Viewer, apply, reveal};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const T1: TownId = TownId::new(1);
const SIDE: u16 = 48;
/// [`super::town_pack`]'s silo, given the role `cover` with this radius.
const SILO: usize = 10;
const COVER_RADIUS: u8 = 12;

/// The town tests' rules on a 48 × 48 map with the silo a Cover of [`COVER_RADIUS`].
fn covered_rules() -> GameRuleset {
    let mut pack = town_pack(false);
    pack.towns[0].buildings[SILO].roles.cover = Some(COVER_RADIUS);
    rules_of(towns_core(false), &pack, false, SIDE)
}

/// [`towns_setup`] on a 48 × 48 map, red's town on (20, 20) built with `red`, blue's town (a
/// `t:town`) built with `blue`.
fn setup(rules: &GameRuleset, red: SlotSet, blue: SlotSet) -> GameSetup {
    let mut setup = towns_setup(rules);
    let tile = setup.map.tiles[0];
    (setup.map.width, setup.map.height) = (SIDE, SIDE);
    setup.map.tiles = [tile; (SIDE as usize) * (SIDE as usize)].to_vec();
    setup.map.objects[0].anchor = Pos::new(20, 20, 0);
    setup.players[1].start.choice = Some(FactionChoice::Fixed(faction(rules, "t:town")));
    for (town, built) in setup.towns.iter_mut().zip([red, blue]) {
        town.buildings = BuildingsSetup::Custom {
            built,
            forbidden: SlotSet::EMPTY,
        };
    }
    setup
}

/// A neutral map garrison of the test part's `t:garrison` on [`GARRISON`], holding one imp.
const GARRISON: Pos = Pos::new(8, 6, 0);

fn map_garrison(rules: &GameRuleset) -> ObjectSetup {
    ObjectSetup {
        scenery: Scenery::default(),
        class: 0,
        anchor: GARRISON,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:garrison"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Garrison {
            army: vec![ArmyStack {
                slot: 0,
                creature: CreatureTypeId::from_raw(0),
                count: 1,
            }],
            removable: true,
        },
        owner: None,
    }
}

/// The tiles of the map, in tile order.
fn tiles() -> impl Iterator<Item = Pos> {
    (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| Pos::new(x, y, 0)))
}

/// The tiles `player`'s team has explored, in tile order.
fn explored(game: &GameState, player: PlayerId) -> Vec<bool> {
    tiles()
        .map(|pos| game.adventure().is_explored(player, pos))
        .collect()
}

/// Whether `pos` is within the disc of `radius` around `center` (ADV-FOG-002's, r² + r).
fn in_disc(pos: Pos, center: Pos, radius: u8) -> bool {
    let r = u32::from(radius);
    let (dx, dy) = (
        u32::from(pos.x.abs_diff(center.x)),
        u32::from(pos.y.abs_diff(center.y)),
    );
    dx * dx + dy * dy <= r * r + r
}

/// Whether `event` tells tiles hidden.
fn hidden(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::Adventure(e) if matches!(e.kind, AdventureEventKind::TilesHidden { .. })
    )
}

// covers: TWN-COV-001
#[test]
fn a_standing_cover_hides_from_day_2_and_the_owned_objects_reveal_again() {
    let rules = covered_rules();
    let grail = SlotSet::EMPTY.with(GRAIL_SLOT);
    let cover = SlotSet::EMPTY.with(SILO_SLOT);
    let mut covered = setup(&rules, grail, cover);
    covered.map.objects.push(map_garrison(&rules));
    let mut game = GameState::new(&rules, &covered, 7).unwrap();
    let red_day_1 = game.adventure().explored(RED).unwrap().clone();
    // Day 1: the Grail's every tile for red, the Cover standing hides nothing yet (the original
    // has no new day for day 1).
    assert!(explored(&game, RED).iter().all(|&e| e));
    let blue_before = explored(&game, BLUE);
    // Red's start's reveals without the Grail's whole map: what comes back after a hide.
    let plain = GameState::new(&rules, &setup(&rules, SlotSet::EMPTY, cover), 7).unwrap();
    let gate = game.adventure().map().town_entrance(T1).unwrap();
    end_turn(&rules, &mut game, RED);
    let mut events = Vec::new();
    apply(
        &mut game,
        &rules,
        crate::Actor::Player(BLUE),
        crate::GameCommand::EndTurn,
        &mut events,
    )
    .unwrap();
    assert_eq!(game.day(), 2);
    // Red loses the disc around blue's town but what its own objects reveal again (its town by
    // its radius, not the Grail's whole map); blue, the Cover's owner, loses nothing.
    let mut lost = 0_u32;
    for (pos, &now) in tiles().zip(&explored(&game, RED)) {
        let expected = !in_disc(pos, gate, COVER_RADIUS) || plain.adventure().is_explored(RED, pos);
        assert_eq!(now, expected, "{pos:?}");
        lost += u32::from(!expected);
    }
    assert!(lost > 0);
    assert_eq!(explored(&game, BLUE), blue_before);
    // Told to red alone, with the count, after the day's start and before the income.
    let told: Vec<_> = events.iter().filter(|e| hidden(e)).collect();
    assert_eq!(told.len(), 1, "{events:?}");
    let GameEvent::Adventure(told) = told[0] else {
        panic!("{told:?}")
    };
    assert_eq!(told.kind, AdventureEventKind::TilesHidden { count: lost });
    assert_eq!(told.seen_by, Viewers::NONE.with(RED));
    // What red saw on day 1 and no longer sees, as the server's reveal names it: the map garrison
    // in the disc (its object and its view); blue's town and hero stay seen, red's hero on (0, 0)
    // revealing around itself again.
    let lost = reveal(&game, &rules, Viewer::Player(RED), &red_day_1);
    let garrison_type = rules.adventure().object_type_by_key("t:garrison").unwrap();
    assert_eq!(lost.lost_garrisons, [(garrison_type, GARRISON)]);
    assert_eq!(lost.adventure.lost.objects, [(garrison_type, GARRISON)]);
    assert!(lost.adventure.lost.towns.is_empty() && lost.adventure.lost.heroes.is_empty());
    // Through the grid now, nothing lost.
    let now = game.adventure().explored(RED).unwrap().clone();
    let none = reveal(&game, &rules, Viewer::Player(RED), &now);
    assert!(none.adventure.lost.is_empty() && none.lost_garrisons.is_empty());
    let at = |f: fn(&GameEvent) -> bool| events.iter().position(f);
    let day = at(|e| matches!(e, GameEvent::DayStarted { .. })).unwrap();
    let hide = at(hidden).unwrap();
    let income = at(|e| matches!(e, GameEvent::ResourceGained { .. })).unwrap();
    assert!(day < hide && hide < income, "{events:?}");
    // The next day the same: the same tiles hidden, nothing more lost, nothing told.
    let before = explored(&game, RED);
    end_turn(&rules, &mut game, RED);
    let mut events = Vec::new();
    apply(
        &mut game,
        &rules,
        crate::Actor::Player(BLUE),
        crate::GameCommand::EndTurn,
        &mut events,
    )
    .unwrap();
    assert_eq!(game.day(), 3);
    assert_eq!(explored(&game, RED), before);
    assert!(!events.iter().any(hidden), "{events:?}");
}

// covers: TWN-COV-001
#[test]
fn without_a_standing_cover_the_new_day_hides_nothing() {
    let rules = covered_rules();
    let grail = SlotSet::EMPTY.with(GRAIL_SLOT);
    let mut game = GameState::new(&rules, &setup(&rules, grail, SlotSet::EMPTY), 7).unwrap();
    let before = (explored(&game, RED), explored(&game, BLUE));
    end_turn(&rules, &mut game, RED);
    end_turn(&rules, &mut game, BLUE);
    assert_eq!(game.day(), 2);
    assert_eq!((explored(&game, RED), explored(&game, BLUE)), before);
}

/// The test pack's `t:darkness` (a Cover of Darkness) given this radius (E12 T25).
const VISIT_RADIUS: u8 = 6;
/// The Cover of Darkness object's tile, which blue's hero visits.
const VISITED: Pos = Pos::new(1, 8, 0);
/// A neutral map garrison in the visited Cover's disk, past every sight of red's.
const FAR_GARRISON: Pos = Pos::new(0, 12, 0);

/// The town tests' rules on a 48 × 48 map with the test pack's `t:darkness` of [`VISIT_RADIUS`].
fn visit_rules() -> GameRuleset {
    rules_edited(
        towns_core(false),
        &town_pack(false),
        false,
        SIDE,
        |adventure| {
            let cover = (adventure.object_types.iter_mut())
                .find(|ty| ty.key == key("t:darkness"))
                .unwrap();
            cover.kind = ObjectKindDef::CoverOfDarkness {
                radius: VISIT_RADIUS,
            };
        },
    )
}

// covers: ADV-INF-003, TWN-COV-001
#[test]
fn a_visited_cover_hides_as_the_day_s_and_every_town_sees_again_by_its_sight() {
    let rules = visit_rules();
    // Red's town on (20, 20) with the Grail (every tile on day 1) and the lookout (its sight 20);
    // no Cover building stands. The Cover object on [`VISITED`], a map garrison on
    // [`FAR_GARRISON`].
    let with = |red: SlotSet| {
        let mut setup = setup(&rules, red, SlotSet::EMPTY);
        let cover_type = rules.adventure().object_type_by_key("t:darkness");
        setup.map.objects.push(ObjectSetup {
            anchor: VISITED,
            object_type: cover_type,
            holds: Holds::Nothing,
            ..map_garrison(&rules)
        });
        setup.map.objects.push(ObjectSetup {
            anchor: FAR_GARRISON,
            ..map_garrison(&rules)
        });
        setup
    };
    let lookout = SlotSet::EMPTY.with(LOOKOUT_SLOT);
    let mut game = GameState::new(&rules, &with(lookout.with(GRAIL_SLOT)), 7).unwrap();
    // Red's start's reveals without the Grail's whole map: what comes back after a hide.
    let plain = GameState::new(&rules, &with(lookout), 7).unwrap();
    let red_day_1 = game.adventure().explored(RED).unwrap().clone();
    assert!(explored(&game, RED).iter().all(|&e| e));
    end_turn(&rules, &mut game, RED);
    // Blue's hero walks from (2, 2) onto the Cover, in two legs (no reach into tiles it has not
    // explored); the second's last step, from beside (the Cover is not visited from above), is the
    // visit.
    let hero = (game.adventure().heroes().iter())
        .find(|h| h.pos == Pos::new(2, 2, 0))
        .unwrap()
        .id;
    let walk = |game: &mut GameState, path: Vec<Pos>| {
        let mut events = Vec::new();
        let command = crate::GameCommand::Adventure(AdventureCommand::MoveHero { hero, path });
        apply(
            game,
            &rules,
            crate::Actor::Player(BLUE),
            command,
            &mut events,
        )
        .unwrap();
        events
    };
    walk(&mut game, (3..=7).map(|y| Pos::new(2, y, 0)).collect());
    let blue_before = explored(&game, BLUE);
    let events = walk(&mut game, vec![Pos::new(2, 8, 0), VISITED]);
    assert_eq!(game.adventure().hero(hero).unwrap().pos, VISITED);
    // Red loses the disk but what its objects see again: its heroes by their radius, its town by
    // the lookout's 20 (not the Grail's whole map); blue, the visitor, loses nothing.
    let mut lost = 0_u32;
    for (pos, &now) in tiles().zip(&explored(&game, RED)) {
        let expected =
            !in_disc(pos, VISITED, VISIT_RADIUS) || plain.adventure().is_explored(RED, pos);
        assert_eq!(now, expected, "{pos:?}");
        lost += u32::from(!expected);
    }
    assert!(lost > 0);
    let seen_again = Pos::new(7, 10, 0);
    assert!(
        in_disc(seen_again, VISITED, VISIT_RADIUS) && !in_disc(seen_again, Pos::new(20, 20, 0), 5)
    );
    assert!(game.adventure().is_explored(RED, seen_again));
    let blue_now = explored(&game, BLUE);
    assert!(
        blue_before
            .iter()
            .zip(&blue_now)
            .all(|(&was, &now)| !was || now)
    );
    // Told to red alone, once, with the count.
    let told: Vec<_> = events.iter().filter(|e| hidden(e)).collect();
    assert_eq!(told.len(), 1, "{events:?}");
    let GameEvent::Adventure(told) = told[0] else {
        panic!("{told:?}")
    };
    assert_eq!(told.kind, AdventureEventKind::TilesHidden { count: lost });
    assert_eq!(told.seen_by, Viewers::NONE.with(RED));
    // What red saw on day 1 and no longer sees, as the server's reveal names it: blue's hero on
    // the Cover, the Cover and the map garrison (its object and its view); no town.
    let seen = reveal(&game, &rules, Viewer::Player(RED), &red_day_1);
    let cover_type = rules.adventure().object_type_by_key("t:darkness").unwrap();
    let garrison_type = rules.adventure().object_type_by_key("t:garrison").unwrap();
    assert_eq!(seen.adventure.lost.heroes, [hero]);
    assert_eq!(
        seen.adventure.lost.objects,
        [(cover_type, VISITED), (garrison_type, FAR_GARRISON)]
    );
    assert_eq!(seen.lost_garrisons, [(garrison_type, FAR_GARRISON)]);
    assert!(seen.adventure.lost.towns.is_empty());
}
