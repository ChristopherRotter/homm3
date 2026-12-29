//! The loop's own dialogs at the turn's end the host told (E24 M6 T8, design-m6 §6.50): a cast's
//! target dialog, Town Portal's town list and a Shipyard's boat dialog close cancelled and free,
//! the expiry's box over the map; none of them without the host's expiry, nor in a loop that times
//! its turn itself.

use super::*;

use h3_ui::message::Style;

use super::casts::casting;
use super::seats::seated;
use super::shipyards::sailing;
use super::turns::laid;

/// `seat-clock`'s clock running from 0, its expiry's box laid out, the host's if `hosted`.
pub(super) fn clock(hosted: bool) -> TurnClock {
    let (start, ..) = seated("seat-clock");
    TurnClock {
        running: true,
        hosted,
        expired: vec![(0, laid("202", Style::Ok))],
        ..start.clock.unwrap()
    }
}

/// `start` run with `actions` up to `t` (not in it), then the host's expiry told at `t` and run.
pub(super) fn expired_at(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, t: u32) -> [Loop; 2] {
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    let run = |l: &mut Loop, t: u32| {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    };
    for t in 1..t {
        run(&mut l, t);
    }
    let before = l.clone();
    l.expire(t);
    run(&mut l, t);
    [before, l]
}

/// Whether the expiry's box shows over `l`'s map with no dialog of the loop's own left.
fn ended(l: &Loop) -> bool {
    l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired)
        && !l.box_keys()
        && l.shipyarding.is_none()
        && l.drawn().gate.is_none()
        && l.drawn().shipyard.is_none()
}

#[test]
fn the_host_s_expiry_closes_the_casts_dialogs() {
    // The door's dialog and the scuttle's (the mouse over a tile one takes) and the town list,
    // open at 450: closed free (no spell point spent), the expiry's box; its close ends the turn.
    for id in ["cast-door-lands", "cast-scuttle", "cast-portal-list"] {
        let (mut start, actions, _, _) = casting(id);
        start.clock = Some(clock(true));
        // Play's cast before its target: no fact yet.
        let cast = &mut start.casts[0];
        (cast.played, cast.spent, cast.to, cast.told) = (true, None, None, None);
        let mana = |l: &Loop| match l.drawn().kingdom.selected {
            Selected::Hero(i) => l.drawn().kingdom.heroes[i].mana,
            other => panic!("{other:?}"),
        };
        let [before, l] = expired_at(&start, &actions, 450);
        assert!(before.box_keys(), "{id}");
        assert!(ended(&l), "{id}");
        assert_eq!(mana(&l), mana(&before), "{id}");
    }
}

#[test]
fn the_host_s_expiry_closes_the_boat_dialog() {
    // `shipyard-right`'s dialog open at 700: gone with nothing built, paid or asked.
    let (mut start, actions, _, _) = sailing("shipyard-right");
    start.clock = Some(clock(true));
    let [before, l] = expired_at(&start, &actions, 700);
    assert!(before.drawn().shipyard.is_some());
    assert!(ended(&l));
    assert_eq!(l.answer_asked(), None);
    assert_eq!(
        l.drawn().kingdom.resources,
        before.drawn().kingdom.resources
    );
    // A loop that times its turn itself (a recording's) has no host's expiry: the dialog stays.
    start.clock = Some(clock(false));
    let [_, l] = expired_at(&start, &actions, 700);
    assert!(l.drawn().shipyard.is_some());
}

#[test]
fn a_box_or_the_bare_map_at_the_expiry_is_as_before() {
    // No dialog of the loop's own open: the expiry's box over the map alone.
    let (mut start, actions, _, _) = sailing("shipyard-right");
    start.clock = Some(clock(true));
    let [before, l] = expired_at(&start, &actions, 50);
    assert!(before.drawn().shipyard.is_none());
    assert!(ended(&l));
}
