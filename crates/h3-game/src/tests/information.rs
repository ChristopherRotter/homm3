//! Tests of what the game applies of E12's information objects (E12 T25; E12's increment 3 design
//! note §39, §40): a Cover of Darkness's hide held after its guard's battle (the held visit,
//! ADV-MON-006) and told to the losing team alone, and what the server's reveal names to the
//! visitor's ally after a Hut of the Magi's visit. On a 24 × 4 grass map (the test pack's
//! `t:magi_hut` and `t:darkness`, both radius 2): red's hero on (0, 0), blue's on (2, 2), the
//! visited object on [`AT`].

use h3_adventure::{AdventureEvent, AdventureEventKind, Holds, ObjectSetup, Viewers};

use super::decisions::{BLUE, RED, move_hero, play};
use super::rewards::{AT, HERO, guard, reward_at, starts_battle, visit, win};
use super::*;
use crate::{Viewer, reveal};

/// The map's side along x.
const WIDTH: u16 = 24;

/// The test pack's radius of `t:magi_hut` and `t:darkness`.
const RADIUS: u8 = 2;

/// [`rules`] with maps up to [`WIDTH`] tiles a side.
pub(super) fn wide_rules() -> GameRuleset {
    let core = Arc::new(core(false));
    let mut pack = adventure_pack(vec![88, 25], 2);
    pack.params.as_mut().unwrap().max_map_size = NonZeroU16::new(WIDTH).unwrap();
    let part = AdventureRuleset::compile(&core, &[pack]).unwrap();
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// [`setup`] on a [`WIDTH`] × 4 grass map with `objects`.
pub(super) fn wide(objects: Vec<ObjectSetup>) -> GameSetup {
    let mut setup = setup();
    let tile = setup.map.tiles[0];
    setup.map.width = WIDTH;
    setup.map.tiles = vec![tile; usize::from(WIDTH) * 4];
    setup.map.objects = objects;
    setup
}

/// The tiles of the map, in tile order.
fn tiles() -> impl Iterator<Item = Pos> {
    (0..4).flat_map(|y| (0..WIDTH).map(move |x| Pos::new(x, y, 0)))
}

/// Whether `pos` is within the disk of [`RADIUS`] around `center` (ADV-FOG-002's, r² + r).
fn in_disc(pos: Pos, center: Pos) -> bool {
    let r = u32::from(RADIUS);
    let (dx, dy) = (
        u32::from(pos.x.abs_diff(center.x)),
        u32::from(pos.y.abs_diff(center.y)),
    );
    dx * dx + dy * dy <= r * r + r
}

/// The tiles `player`'s team has explored, in tile order.
fn explored(state: &GameState, player: PlayerId) -> Vec<bool> {
    tiles()
        .map(|pos| state.adventure().is_explored(player, pos))
        .collect()
}

/// Ends `player`'s turn.
fn end_turn(state: &mut GameState, rules: &GameRuleset, player: PlayerId) {
    play(state, rules, player, GameCommand::EndTurn).unwrap();
}

/// The position in `events` of the adventure event of kind `kind`'s shape, if any.
fn position(events: &[GameEvent], kind: impl Fn(&AdventureEventKind) -> bool) -> Option<usize> {
    events
        .iter()
        .position(|e| matches!(e, GameEvent::Adventure(e) if kind(&e.kind)))
}

// covers: ADV-INF-003, ADV-MON-006, GAM-DEC-007
#[test]
fn a_guarded_cover_hides_after_its_guard_s_battle_from_the_other_team_alone() {
    let rules = wide_rules();
    let cover = reward_at(&rules, "t:darkness", Holds::Nothing);
    let mut state = GameState::new(&rules, &wide(vec![cover, guard(&rules)]), 7).unwrap();
    // Day 1: blue's hero walks from (2, 2) to (10, 2), in two legs (no reach into tiles it has
    // not explored): its start explored the Cover's disk, its walk's end sees it no more.
    end_turn(&mut state, &rules, RED);
    for leg in [3..=7, 8..=10] {
        let path: Vec<Pos> = leg.map(|x| Pos::new(x, 2, 0)).collect();
        play(&mut state, &rules, BLUE, move_hero(1, &path)).unwrap();
    }
    end_turn(&mut state, &rules, BLUE);
    let blue = explored(&state, BLUE);
    let red = explored(&state, RED);
    assert!(tiles().zip(&blue).all(|(pos, &e)| e || !in_disc(pos, AT)));
    // Red's step: the guard's battle at once, the Cover's visit held, nothing hidden yet.
    let events = visit(&mut state, &rules);
    assert!(starts_battle(&events), "{events:?}");
    assert_eq!(state.held_rests(), 1);
    assert_eq!(explored(&state, BLUE), blue);
    // The battle won: the held visit reads the message to red, then blue loses the disk (its hero
    // re-reveals none of it), told to blue alone after the battle's end; red loses nothing.
    let events = win(&mut state, &rules);
    assert_eq!(state.held_rests(), 0);
    let mut lost = 0;
    for ((pos, &was), now) in tiles().zip(&blue).zip(explored(&state, BLUE)) {
        assert_eq!(now, was && !in_disc(pos, AT), "{pos:?}");
        lost += u32::from(was && !now);
    }
    assert!(lost > 0);
    assert!(
        tiles()
            .zip(&red)
            .all(|(pos, &was)| !was || state.adventure().is_explored(RED, pos))
    );
    let hides: Vec<&GameEvent> = (events.iter())
        .filter(|e| matches!(e, GameEvent::Adventure(e) if matches!(e.kind, AdventureEventKind::TilesHidden { .. })))
        .collect();
    let told = GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::TilesHidden { count: lost },
        seen_by: Viewers::NONE.with(BLUE),
    });
    assert_eq!(hides, [&told]);
    let read = AdventureEventKind::MessageRead {
        hero: HERO,
        object_type: rules.adventure().object_type_by_key("t:darkness").unwrap(),
        anchor: AT,
    };
    let ended = events
        .iter()
        .position(|e| matches!(e, GameEvent::BattleEnded { .. }));
    let message = position(&events, |k| *k == read);
    let hidden = position(&events, |k| {
        matches!(k, AdventureEventKind::TilesHidden { .. })
    });
    assert!(ended < message && message < hidden, "{events:?}");
}

// covers: ADV-INF-002, GAM-TEM-002
#[test]
fn the_server_s_reveal_names_a_hut_s_tiles_and_objects_to_the_visitor_s_ally() {
    let rules = wide_rules();
    // A Hut on (1, 0), an Eye on (20, 1) and a Cover in its disk on (21, 2); blue red's ally.
    let (eye, cover) = (Pos::new(20, 1, 0), Pos::new(21, 2, 0));
    let at = |k: &str, anchor: Pos| ObjectSetup {
        anchor,
        ..reward_at(&rules, k, Holds::Nothing)
    };
    let objects = vec![
        reward_at(&rules, "t:magi_hut", Holds::Nothing),
        at("t:magi_eye", eye),
        at("t:darkness", cover),
    ];
    let mut setup = wide(objects);
    setup.players[1].team = 0;
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    let since = state.adventure().explored(BLUE).unwrap().clone();
    assert!(!since.get(eye) && !since.get(cover));
    visit(&mut state, &rules);
    // The ally sees the Eye's disk now with the two objects in it, in the map's order; it lost
    // nothing.
    let seen = reveal(&state, &rules, Viewer::Player(BLUE), &since);
    let anchors: Vec<Pos> = seen.adventure.objects.iter().map(|o| o.anchor).collect();
    assert_eq!(anchors, [eye, cover]);
    let changed: Vec<Pos> = seen.adventure.tiles.iter().map(|t| t.pos).collect();
    for pos in tiles().filter(|&pos| in_disc(pos, eye)) {
        assert!(changed.contains(&pos), "{pos:?}");
    }
    assert!(seen.adventure.lost.is_empty() && seen.lost_garrisons.is_empty());
}
