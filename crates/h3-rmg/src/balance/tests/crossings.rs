//! Travels kept up to date against travels made anew, on maps drawn at random whose cells close
//! and open and whose guards change.

use alloc::vec::Vec;

use super::floods::{Numbers, pace, world};
use super::*;

/// `map` under change.
fn over<'a>(map: &'a GeneratedMap, pace: &'a Pace) -> Crossing<'a> {
    Crossing::new(&TravelFrame::new(map, pace), &map.cells, &map.objects, pace)
}

/// The changed map as its maker would have it.
fn close(map: &mut GeneratedMap, cell: usize, closed: bool) {
    let [w, h, _] = <[i32; 3]>::from(map.cells.size());
    let i = cell as i32;
    let c = map.cells.get_mut(i % w, i / w % h, i / (w * h)).unwrap();
    c.tile_data = c.tile_data & !FREE | if closed { 0 } else { FREE };
}

/// A finished map of two starts on a world drawn at random: every guard a monster, everything a hero
/// may want a mine, a town of nobody's and a guard that is no object; in every other the towns are no
/// places.
pub(crate) fn map(rng: &mut Numbers) -> GeneratedMap {
    let mut world = world(rng);
    let (side, _, levels) = world.cells.size();
    let mut at = || [side, side, levels].map(|n| rng.below(n as usize) as i32);
    let towns = [0, 1, -1].map(|owner| (world.put((98, 7), at()), owner));
    for line in [(53, 0), (53, 2), (12, 0), (62, 0)] {
        world.put(line, at());
    }
    let wanted = |o: &crate::objects::Object| [53, 12, 17, 62, 6].contains(&o.class);
    let placed = world.objects.placed().iter().enumerate();
    let mines = placed.filter(|(_, o)| wanted(o)).map(|(k, _)| k).collect();
    let guards = core::mem::take(&mut world.guards).into_iter();
    let guards = guards.map(|(object, _)| (object, rng.below(600) as i32));
    let guards = guards.chain([(usize::MAX, 9)]).collect();
    let mut map = finished(world, towns.to_vec(), mines, Vec::new(), guards);
    if rng.below(2) == 0 {
        map.placed.towns.clear();
    }
    map
}

// covers: RMG-AIM-020
/// After every change, and once it is taken back, the travels are those of the map as it is then, and
/// a balance that may be another is told.
#[test]
fn travels_kept_up_to_date_are_travels_made_anew() {
    let mut rng = Numbers(7);
    let (mut told, mut still, mut undone) = (0, 0, 0);
    for _ in 0..250 {
        let first = map(&mut rng);
        let pace = pace(&mut rng);
        let mut now = first.clone();
        let mut kept = first.clone();
        let mut crossing = over(&first, &pace);
        assert_eq!(crossing.travels(), &Travels::new(&first, &pace));
        let count = first.cells.cells().len();
        let (side, _, _) = first.cells.size();
        for _ in 0..12 {
            let before = crossing.travels().clone();
            if rng.below(3) == 0 {
                crossing.mark();
                kept.clone_from(&now);
            }
            let read = |t: &Travels| -> Vec<u32> {
                let gates = t.starts.iter().map(|s| s.cell);
                let gates = gates.flat_map(|cell| t.times.iter().map(move |t| t[cell]));
                let sites = t.sites.iter().flat_map(|s| s.times.clone());
                gates.chain(sites).collect()
            };
            // A few cells close together, none with an object on it, none of rock.
            let middle = rng.below(count);
            let mut between = false;
            for _ in 0..rng.below(7) {
                // What has changed by then stays when the rest is taken back.
                if rng.below(12) == 0 {
                    crossing.mark();
                    kept.clone_from(&now);
                    between = true;
                }
                let cell = middle + rng.below(3) + rng.below(3) * side as usize;
                let bare = now.cells.cells().get(cell).is_some_and(|c| c.land() != 9);
                if bare && now.cells.objects_of(cell).is_empty() {
                    let closed = rng.below(2) == 0;
                    crossing.close(cell, closed);
                    close(&mut now, cell, closed);
                }
            }
            let monsters = &mut now.connected.monsters;
            if !monsters.is_empty() && rng.below(3) == 0 {
                let k = rng.below(monsters.len());
                monsters[k].count = [0, rng.below(600) as i32][rng.below(2)];
                let (object, count) = (monsters[k].object, monsters[k].count);
                crossing.guard(object, pace.beaten(now.generators.worth(0, count)));
            }
            if rng.below(4) == 0 {
                crossing.undo();
                now.clone_from(&kept);
                undone += 1;
                let anew = Travels::new(&now, &pace);
                assert_eq!(crossing.travels(), &anew);
                let other = read(&before) != read(&anew);
                let told = crossing.refresh();
                // What changed before the mark stays and is told; what is taken back is not.
                assert!(if between { told || !other } else { !told });
                continue;
            }
            let tells = crossing.refresh();
            let anew = Travels::new(&now, &pace);
            assert_eq!(crossing.travels(), &anew);
            let other = read(&before) != read(&anew);
            assert!(tells == other || (tells && between), "{tells} {between}");
            told += u32::from(tells);
            still += u32::from(!tells);
        }
    }
    assert!(
        told > 100 && still > 100 && undone > 100,
        "{told} {still} {undone}"
    );
}

/// A frame with some of the guards floods the map as if the others were beaten at once.
#[test]
fn a_frame_keeps_the_guards_asked_for() {
    let mut rng = Numbers(4);
    let mut other = 0;
    for _ in 0..20 {
        let (map, pace) = (map(&mut rng), Pace::default());
        let mut now = map.clone();
        now.connected.monsters.retain(|m| m.object % 2 == 0);
        let frame = TravelFrame::new(&map, &pace).guarded_by(|object| object % 2 == 0);
        let travels = frame.flood(&map.cells, &map.objects, &pace);
        assert_eq!(travels, Travels::new(&now, &pace));
        other += u32::from(travels != Travels::new(&map, &pace));
    }
    assert!(other > 5, "{other}");
}

/// A guard no map has is nobody's.
#[test]
fn an_object_that_guards_nothing_changes_nothing() {
    let map = map(&mut Numbers(1));
    let pace = Pace::default();
    let mut crossing = over(&map, &pace);
    crossing.guard(usize::MAX, 0);
    assert!(!crossing.refresh());
    assert_eq!(crossing.travels(), &Travels::new(&map, &pace));
}

/// Cells closed or opened by a door, where the map as it was tells nothing of the times behind it: the
/// boat of a shipyard lies elsewhere, two cells off, when its cell is closed, and a cell behind a
/// monolith is reached by who comes out of it, not by who walks onto it.
#[test]
fn a_change_by_a_door_is_flooded_anew() {
    let row = |rows: &[&str]| World::new(rows);
    let mut yard = row(&[
        ".....~~", ".....~~", ".....~~", "~~~~~~~", "^^^^^^^", "^^^^^^^", "^^^^^^^",
    ]);
    yard.put((87, 0), [3, 1, 0]);
    let mut monolith = row(&["...#.", "#####", "..###", "#####", "#####"]);
    monolith.put((45, 0), [2, 0, 0]);
    monolith.put((45, 0), [0, 2, 0]);
    for (mut world, cell, closed) in [(yard, 7 + 5, true), (monolith, 3, false)] {
        let town = world.put((98, 7), [0, 0, 0]);
        let mut now = finished(world, vec![(town, 0)], Vec::new(), Vec::new(), Vec::new());
        let (first, pace) = (now.clone(), Pace::default());
        let mut crossing = over(&first, &pace);
        crossing.close(cell, closed);
        close(&mut now, cell, closed);
        let _ = crossing.refresh();
        let anew = Travels::new(&now, &pace);
        assert_eq!(crossing.travels(), &anew);
        assert_ne!(anew.times, Travels::new(&first, &pace).times);
        assert!(anew.times[0].iter().filter(|&&t| t != NEVER).count() > 4);
        crossing.undo();
        assert_eq!(crossing.travels(), &Travels::new(&first, &pace));
    }
}

/// Another prize is told and undone without a flood, the same one is no change, and an object that is
/// no site has none.
#[test]
fn a_place_gives_something_else() {
    let mut world = World::new(&["....."; 5]);
    let town = world.put((98, 7), [0, 0, 0]);
    let fire = world.put((12, 0), [3, 3, 0]);
    let content = Content::Plain(GeneratorKind::Plain);
    let map = finished(
        world,
        vec![(town, 0)],
        Vec::new(),
        vec![(fire, 0, content)],
        Vec::new(),
    );
    let pace = Pace::default();
    let first = Travels::new(&map, &pace);
    let mut crossing = over(&map, &pace);
    crossing.prize(usize::MAX, Prize::Town);
    crossing.prize(fire, first.sites[0].prize);
    assert!(!crossing.refresh());
    crossing.prize(fire, Prize::Treasure(7));
    crossing.undo();
    assert!(!crossing.refresh());
    crossing.prize(fire, Prize::Treasure(7));
    assert!(crossing.refresh());
    assert!(!crossing.refresh());
    let mut other = first.clone();
    other.sites[0].prize = Prize::Treasure(7);
    assert_eq!(crossing.travels(), &other);
    crossing.undo();
    assert_eq!(crossing.travels(), &first);
}
