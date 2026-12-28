//! A specialist's Upgrade away from a town in play (E24 M6, design-m6 §6.71; GAM-MAN-004): the
//! creature dialog's button, its question and the engine's command through each window that offers it,
//! in a hot seat and over a server; on the installation, nothing without it.

use std::collections::BTreeMap;

use h3_contracts::PlayerId;
use h3_map_view::finds::Gain;
use h3_protocol::wire::game::{Answer, Consent, Decision, Pos};
use h3_sdl::Key;

use super::hosted::{BEGAN, UP, army, drawn, hero, meeting, pass};
use super::town::{Drawn, click, key, told, with_game};
use super::{Kept, online_view};
use crate::dialogs::{Attended, Closed};
use crate::hot_seat::UNLIMITED;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::Session;

const GELU: &str = include_str!("../../../../../map/hero/hero-gelu.toml");
const MET: &str = include_str!("../../../../../map/meeting/meeting-specialists.toml");
const ROOM: &str = include_str!("../../../../../map/army/army-gelu.toml");
const GARRISON: &str = include_str!("../../../../../map/army/garrison-gelu.toml");

const RED: PlayerId = PlayerId::new(0);
/// The creature dialog's Upgrade, over every window at (119, 20), and its question's No.
const UPGRADE: (i32, i32) = (217, 273);
const NO: (i32, i32) = (440, 445);

/// A window, its situation, the step to it, and the slot of its specialist's stack of twelve
/// Archers.
type Case = (
    &'static str,
    &'static str,
    Option<[i32; 2]>,
    (i32, i32),
    for<'s> fn(&'s Drawn<'s>, &'s mut dyn Session, u16) -> Result<Box<dyn Attended + 's>, String>,
);

const EAST: Option<[i32; 2]> = Some([1, 0]);
const CASES: [Case; 4] = [
    ("gelu-hero", GELU, None, (108, 524), hero),
    ("gelu-met", MET, EAST, (85, 147), meeting),
    ("gelu-room", ROOM, EAST, (246, 356), army),
    ("gelu-garrison", GARRISON, UP, (246, 356), army),
];

/// The viewer's gold and each of its hero `of`'s stacks (its slot, its creature's key, its count).
fn held(s: &dyn Session, of: u16) -> (u32, BTreeMap<u8, (String, u32)>) {
    let view = s.view().unwrap();
    let on = view.adventure.heroes.iter().find(|h| h.id == of).unwrap();
    let keys = s.record().unwrap().0.header.manifest.keys.creatures;
    let stacks = (on.own.as_ref().unwrap().army.iter()).map(|stack| {
        (
            stack.slot,
            (keys[usize::from(stack.creature)].clone(), stack.count),
        )
    });
    (view.treasury[6], stacks.collect())
}

/// Gelu's hero in the viewer's view.
fn gelu(s: &dyn Session) -> u16 {
    let view = s.view().unwrap();
    view.heroes.iter().find(|h| h.hero_type == 148).unwrap().id
}

/// Gelu walked by `step` onto what opens the window (none: a screen of the viewer's own opening), a
/// question before it accepted: his hero.
fn stepped(s: &mut dyn Session, step: Option<[i32; 2]>) -> u16 {
    assert_eq!(s.tick(BEGAN), Ok(true));
    let gelu = gelu(s);
    let view = s.view().unwrap();
    let on = view.adventure.heroes.iter().find(|h| h.id == gelu);
    let at = on.unwrap().pos;
    if let Some([dx, dy]) = step {
        let to = |v: u16, d: i32| u16::try_from(i32::from(v) + d).unwrap();
        let to = Pos {
            x: to(at.x, dx),
            y: to(at.y, dy),
            ..at
        };
        assert_eq!(s.walk(BEGAN, gelu, vec![to]), Ok(None));
    }
    if matches!(s.decision(), Some(Decision::Offer { .. })) {
        let consent = Consent::Accept;
        assert_eq!(s.answer(BEGAN, Answer::Offer { consent }), Ok(None));
    }
    gelu
}

/// `case`'s Archers upgraded in its window over `s`: the question's No first, then its Yes; the
/// price on the map's resource bar at once, the slot and the treasury the engine's.
fn upgraded(case: &Case, drawn_with: &Drawn<'_>, s: &mut dyn Session) {
    let (name, _, step, slot, opens) = case;
    let gelu = stepped(s, *step);
    let (gold, before) = held(s, gelu);
    assert_eq!(before[&0], ("base:archer".to_owned(), 12), "{name}");
    let mut window = opens(drawn_with, s, gelu).unwrap();
    for _ in 0..2 {
        click(&mut *window, BEGAN + 100, *slot);
    }
    drawn(&mut *window);
    click(&mut *window, BEGAN + 200, UPGRADE);
    assert!(window.boxed(), "{name}: {:?}", window.report());
    drawn(&mut *window);
    click(&mut *window, BEGAN + 300, NO);
    assert!(!window.boxed(), "{name}");
    click(&mut *window, BEGAN + 400, UPGRADE);
    assert_eq!(window.enlisted(), None, "{name}");
    key(&mut *window, BEGAN + 500, Key::Return);
    let paid = Gain {
        resources: [0, 0, 0, 0, 0, 0, -3_600],
        ..Gain::default()
    };
    let lines = window.report();
    assert_eq!(window.enlisted(), Some(paid), "{name}: {lines:?}");
    assert_eq!(window.enlisted(), None, "{name}");
    assert!(
        told(&lines, "Upgrade") && told(&lines, "taken"),
        "{name}: {lines:?}"
    );
    drawn(&mut *window);
    drop(window);
    let (left, after) = held(s, gelu);
    assert_eq!(left, gold - 3_600, "{name}");
    let mut wanted = before;
    wanted.insert(0, ("ab:sharpshooter".to_owned(), 12));
    assert_eq!(after, wanted, "{name}");
}

#[test]
fn a_specialist_s_archers_are_upgraded_in_every_window_that_shows_them() {
    for case in &CASES {
        with_game(case.1, case.0, UNLIMITED, |drawn_with, s| {
            upgraded(case, drawn_with, s);
        });
    }
}

#[test]
fn over_a_server_a_specialist_s_upgrade_is_its_answer_s() {
    let case = &CASES[0];
    with_game(case.1, "gelu-served", UNLIMITED, |drawn_with, s| {
        let map = s.map().to_path_buf();
        let (mut online, _blue, _host) = uploaded_pair("gelu-served", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let drawn_with = Drawn {
            manifest: &manifest,
            ..*drawn_with
        };
        upgraded(case, &drawn_with, &mut viewed);
    });
}

#[test]
fn the_turn_s_end_takes_the_question_away_with_nothing_upgraded() {
    let (_, text, _, slot, opens) = &CASES[0];
    with_game(text, "gelu-late", 0, |drawn_with, s| {
        let gelu = stepped(s, None);
        let before = held(s, gelu).1;
        let mut window = opens(drawn_with, s, gelu).unwrap();
        for _ in 0..2 {
            click(&mut *window, BEGAN + 100, *slot);
        }
        click(&mut *window, BEGAN + 200, UPGRADE);
        assert!(window.boxed());
        pass(&mut *window, 61_500);
        assert_eq!(window.closed(), Some(Closed::Return));
        assert_eq!(window.enlisted(), None);
        drop(window);
        assert_eq!(held(s, gelu).1, before);
    });
}
