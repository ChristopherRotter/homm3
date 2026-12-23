//! The casts with a target (E24 M6 T5e part A, design-m6 §6.27): Dimension Door's and Scuttle
//! Boat's target dialogs over the map, their cursors over the view's cells, the cast, its box or
//! its cancel. Luna at (12, 14), the view's corner (3, 6); Blue's hero at (8, 11), the lake from
//! (17, 11) to (21, 18), Scuttle Boat's empty boat at (18, 13).

use super::*;

use super::casts::{Refusal, VIEW_RECT, cast_refused, casting, effects, run_to, run_with, tile};
use crate::live::Summoned;

/// The cursor's type, frame and point.
fn cursor(l: &Loop) -> (u32, u32, [i32; 2]) {
    (l.cursor.kind, l.cursor.frame, l.cursor.at)
}

#[test]
fn the_doors_dialog_opens_at_the_click_and_steps_the_objects_strictly_past_the_deadline() {
    // The book's close at 300 opens the dialog in that millisecond: its first turn steps the
    // objects (the deadline 180 passed while the book showed), the next one at 361, strictly
    // past the deadline 360 (the map's idle step takes the deadline itself).
    let l = run_to("cast-door-lands", 300);
    assert!(l.targeting.is_some() && !l.book && l.boxed.is_none());
    // Its Escape the dialog's, not the window's quit (E24 M6 T6b's side check).
    assert!(l.box_keys() && !run_to("cast-door-lands", 200).box_keys());
    assert_eq!(l.state(300).objects, 1);
    assert_eq!(run_to("cast-door-lands", 360).state(360).objects, 1);
    assert_eq!(run_to("cast-door-lands", 361).state(361).objects, 2);
    // Parked off the view in the click's millisecond: the adventure arrow, nothing taken.
    assert_eq!(cursor(&l), (CURSOR_TYPE, l.rules.arrow, [700, 300]));
    assert!(!l.targeting.as_ref().unwrap().accept);
}

#[test]
fn the_doors_cursor_over_a_free_tile_a_hero_and_the_lifted_caster() {
    // The frame set at the move, drawn at the old point until the mouse poll (429, 528, 627):
    // the lake's free water takes the door (41), Blue's hero not (the arrow), the lifted caster's
    // own tile does (MCL-Q220).
    let door = rules(Bugs::Original).cast.door_cursor;
    let cases = [
        (400, (CURSOR_TYPE, door, [700, 300]), true),
        (429, (CURSOR_TYPE, door, [500, 276]), true),
        (500, (CURSOR_TYPE, 0, [500, 276]), false),
        (528, (CURSOR_TYPE, 0, [180, 180]), false),
        (600, (CURSOR_TYPE, door, [180, 180]), true),
        (627, (CURSOR_TYPE, door, [308, 276]), true),
    ];
    for (t, want, accept) in cases {
        let l = run_to("cast-door-lands", t);
        assert_eq!(cursor(&l), want, "{t}");
        assert_eq!(l.targeting.as_ref().map(|g| g.accept), Some(accept), "{t}");
    }
}

#[test]
fn the_door_lands_on_the_tile_clicked_as_town_portal_lands() {
    // The click at 700 on (13, 10): `hero_relocate` as Town Portal's (design-m6 §6.25), the view
    // centred there (4, 2), its rectangle dissolved in eight steps, the door's sound; at the
    // dissolve's end (964) the points less 300 (1460) and the cost (25 of 30) spent.
    let l = run_to("cast-door-lands", 700);
    let s = l.state(700);
    assert!(l.targeting.is_none());
    assert_eq!(s.view, ViewAt { x: 4, y: 2, z: 0 });
    assert_eq!(s.hero.map(|h| h.at), Some(tile(13, 10)));
    let dissolve = s.drawn.dissolve.as_ref().map(|d| d.rect);
    assert_eq!(dissolve, Some(VIEW_RECT));
    let l = run_to("cast-door-lands", 964);
    let s = l.state(964);
    assert!(l.dissolving.is_none());
    assert_eq!((s.points, s.objects), (Some(1460), 5));
    let i = l.selected_hero().unwrap();
    assert_eq!(l.kingdom.heroes[i].mana, 5);
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        effects("cast-door-lands", 1000),
        [press(100), "700 effect telptout.wav".to_string()]
    );
}

#[test]
fn the_door_onto_the_lake_from_land_shows_71_and_is_charged_at_its_close() {
    // The click at 400 on the lake: GENRLTXT 71 over the map at once, the default cursor; at its
    // close (660) the dialog's door cursor back, the minimap, the points less 300 and the cost.
    let l = run_to("cast-door-water", 400);
    assert!(l.targeting.is_none() && l.boxed.is_some());
    assert_eq!(cursor(&l), (DEFAULT_CURSOR, 0, [500, 276]));
    let i = l.selected_hero().unwrap();
    assert_eq!(l.kingdom.heroes[i].mana, 30);
    let l = run_to("cast-door-water", 660);
    let s = l.state(660);
    assert!(l.boxed.is_none());
    let door = l.rules.cast.door_cursor;
    assert_eq!(cursor(&l), (CURSOR_TYPE, door, [500, 276]));
    assert_eq!((s.points, s.objects), (Some(1460), 3));
    assert_eq!(l.kingdom.heroes[i].mana, 5);
}

#[test]
fn the_dialogs_cancelled_show_732_free() {
    // Dimension Door's by the right button's press (500), Scuttle Boat's by Escape (500): the
    // box at once, nothing spent at its close (760).
    for id in ["cast-door-cancel", "cast-scuttle-cancel"] {
        let l = run_to(id, 500);
        assert!(l.targeting.is_none() && l.boxed.is_some(), "{id}");
        assert_eq!(l.casts[0].told, Some(732), "{id}");
        let l = run_to(id, 760);
        assert!(l.boxed.is_none(), "{id}");
        let i = l.selected_hero().unwrap();
        assert_eq!(l.kingdom.heroes[i].mana, 30, "{id}");
    }
}

#[test]
fn the_doors_refusals_before_its_dialog_show_their_box_free() {
    // No movement points left (126, Town Portal's record) and the day's door cast (339, with the
    // name): the box at the click, no dialog, nothing spent.
    for (id, record) in [("cast-door-tired", 126), ("cast-door-used", 339)] {
        let l = run_to(id, 300);
        assert!(l.targeting.is_none() && l.boxed.is_some(), "{id}");
        assert_eq!(l.casts[0].told, Some(record), "{id}");
        let l = run_to(id, 560);
        assert!(l.boxed.is_none(), "{id}");
        let i = l.selected_hero().unwrap();
        assert_eq!(l.kingdom.heroes[i].mana, 30, "{id}");
    }
}

#[test]
fn the_scuttles_cursor_over_the_lake_and_the_empty_boat() {
    let scuttle = rules(Bugs::Original).cast.scuttle_cursor;
    let cases = [
        (400, (CURSOR_TYPE, 0, [700, 300]), false),
        (429, (CURSOR_TYPE, 0, [532, 308]), false),
        (500, (CURSOR_TYPE, scuttle, [532, 308]), true),
        (528, (CURSOR_TYPE, scuttle, [500, 244]), true),
    ];
    for (t, want, accept) in cases {
        let l = run_to("cast-scuttle", t);
        assert_eq!(cursor(&l), want, "{t}");
        assert_eq!(l.targeting.as_ref().map(|g| g.accept), Some(accept), "{t}");
    }
}

#[test]
fn the_scuttled_boats_box_dissolves_and_the_cost_follows_with_the_cursor_kept() {
    // The click at 600 on the boat (18, 13), the draw passed: the boat off its tile, its box
    // (Summon Boat's: (448, 192) to (577, 289)) dissolved from the view as it was; at the end
    // (864) the cost spent (8 of 30), the scuttle cursor still shown (no cursor set).
    let l = run_to("cast-scuttle", 600);
    assert!(l.targeting.is_none() && l.boats.empty.is_empty());
    let rect = l.drawn().dissolve.as_ref().map(|d| (d.rect, d.step));
    assert_eq!(rect, Some(([448, 192, 577, 289], 0)));
    let l = run_to("cast-scuttle", 864);
    let s = l.state(864);
    assert!(l.dissolving.is_none());
    let i = l.selected_hero().unwrap();
    assert_eq!((l.kingdom.heroes[i].mana, s.objects), (22, 4));
    let scuttle = l.rules.cast.scuttle_cursor;
    assert_eq!((s.cursor.kind, s.cursor.frame), (CURSOR_TYPE, scuttle));
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        effects("cast-scuttle", 1000),
        [press(100), "600 effect scutboat.wav".to_string()]
    );
}

#[test]
fn the_adventure_cursor_is_back_in_play_once_the_boat_is_sunk() {
    // MCL-Q290 (b): `cast-scuttle`'s dissolve ends at 864; the dialog's cursor until then in both
    // profiles, after it the adventure cursor in play, the dialog's in the recordings', until the
    // mouse reaches another tile. With the sound still playing the same from the dissolve's end on.
    let scuttle = rules(Bugs::Original).cast.scuttle_cursor;
    for (bugs, after) in [(Bugs::Original, scuttle), (Bugs::Fixed, 0)] {
        for sample in [None, Some(1418)] {
            let cursor = |until| {
                let l = run_with("cast-scuttle", until, bugs, |s| s.casts[0].sample = sample);
                (l.cursor.kind, l.cursor.frame)
            };
            assert_eq!(cursor(863), (CURSOR_TYPE, scuttle), "{bugs:?}");
            assert_eq!(cursor(864), (CURSOR_TYPE, after), "{bugs:?}");
            assert_eq!(cursor(1000), (CURSOR_TYPE, after), "{bugs:?}");
        }
    }
}

#[test]
fn the_scuttles_failed_draw_shows_338_charged_at_its_close() {
    let l = run_to("cast-scuttle-failed", 400);
    assert!(l.targeting.is_none() && l.boxed.is_some());
    assert_eq!(l.boats.empty.len(), 1);
    let l = run_to("cast-scuttle-failed", 660);
    let i = l.selected_hero().unwrap();
    assert_eq!(l.kingdom.heroes[i].mana, 22);
    let scuttle = l.rules.cast.scuttle_cursor;
    assert_eq!((l.cursor.kind, l.cursor.frame), (CURSOR_TYPE, scuttle));
}

#[test]
fn a_target_cast_refused_without_its_facts() {
    let made = |s: &mut Start| {
        s.casts[0].boats = vec![Summoned {
            from: None,
            to: LiveBoat {
                at: tile(9, 11),
                kind: 0,
                facing: Facing::Right,
            },
        }];
    };
    let cases: [Refusal; 7] = [
        // The landing on another tile than the facts', or none.
        (
            "cast-door-lands",
            700,
            |s| s.casts[0].to = Some(tile(14, 10)),
            Unplayable::Cast(700),
        ),
        (
            "cast-door-lands",
            700,
            |s| s.casts[0].to = None,
            Unplayable::Cast(700),
        ),
        // A box after the dialog that is not the spell's (Summon Boat's 336).
        (
            "cast-door-water",
            400,
            |s| s.casts[0].told = Some(336),
            Unplayable::Spell(8),
        ),
        // A cancel the facts do not tell (no 732).
        (
            "cast-door-cancel",
            500,
            |s| s.casts[0].told = None,
            Unplayable::Cast(500),
        ),
        // A boat scuttled the facts do not name, or a boat moved.
        (
            "cast-scuttle",
            600,
            |s| s.casts[0].scuttled.clear(),
            Unplayable::Spell(1),
        ),
        ("cast-scuttle", 600, made, Unplayable::Cast(600)),
        // The cost at another millisecond than the dissolve's end.
        (
            "cast-scuttle",
            864,
            |s| s.casts[0].spent = Some(900),
            Unplayable::Cast(864),
        ),
    ];
    for (id, at, change, error) in cases {
        assert_eq!(cast_refused(id, at, change), Err(error), "{id} at {at}");
    }
    // A press off a tile taken leaves the dialog open (Blue's hero at 500).
    let l = run_with("cast-door-lands", 500, Bugs::Original, |s| {
        s.casts[0].to = Some(tile(8, 11));
    });
    assert!(l.targeting.is_some());
}

#[test]
fn the_left_buttons_press_closes_the_dialog_as_a_click_and_its_release_only_moves() {
    // Given apart (a sequence's `press` and `release`): the release moves the mouse alone (the
    // lake taken), the press on a free tile closes the dialog with it (the landing).
    let (start, actions, _, _) = casting("cast-door-lands");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..700 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l.run(700, &[Action::Release([500, 276])]).unwrap();
    let door = l.rules.cast.door_cursor;
    assert_eq!((l.cursor.frame, l.targeting.is_some()), (door, true));
    l.run(701, &[Action::Press([340, 148])]).unwrap();
    assert!(l.targeting.is_none());
    assert_eq!(l.state(701).hero.map(|h| h.at), Some(tile(13, 10)));
}
