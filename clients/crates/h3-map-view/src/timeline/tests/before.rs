//! The walks a waiting viewer missed, shown before the battle an attack on it opens (E24 M8,
//! MCL-Q193, design-m8 §8.64), and nothing of them after it.

use super::*;

use h3_ui::message::Style;

use super::battles::as_headless;
use super::defends::{attacked_to, network, played_live};
use super::missed::{WALKER, ok, on, seat, steps, to, walk_drawn};
use super::turns::laid;
use crate::replay::Change;
use crate::sound::Cue;
use crate::sound::tests::{sound, tiles};
use crate::timeline::parts::between;

/// `ai-walk`'s computer's hero attacking the waiting viewer's (told at End Turn, 160) after the first
/// of its walk's two moves, five steps of 100 ms each and ten; the sounds of a map of one terrain; and
/// the end of its battle, nothing lost or won.
fn attacked() -> (Start, BTreeMap<u32, Vec<Action>>, Defend) {
    let (mut start, actions, end) = network(Some(1));
    start.live = true;
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
    let viewer = start.heroes[start.index.unwrap()].at;
    let walk = &mut start.turns[0].walks[0];
    walk.ends = vec![moved(5), moved(15)];
    walk.defends[0].at = Some(Attacked {
        at: viewer,
        hero: true,
    });
    let lost = Vec::new();
    (start, actions, Defend { lost, ..end })
}

/// A move's end after `after` steps.
fn moved(after: usize) -> End {
    End {
        after,
        ..End::default()
    }
}

/// The spans the others' walks show again in `shown`, a change a millisecond: each its first and
/// last millisecond and where the walking hero stood on the map as it began and as it ended.
fn spans(shown: &[Change]) -> Vec<([u32; 2], [Pos; 2])> {
    let mut spans: Vec<([u32; 2], [Pos; 2])> = Vec::new();
    for (t, c) in (0_u32..).zip(shown).filter(|(_, c)| c.drawn.replaying) {
        let at = c.drawn.heroes[WALKER].at;
        match spans.last_mut().filter(|(ms, _)| ms[1] + 1 == t) {
            Some((ms, to)) => (ms[1], to[1]) = (t, at),
            None => spans.push(([t, t], [at, at])),
        }
    }
    spans
}

/// The tile `ai-walk`'s computer's hero stands on after `n` steps, before any its first one's.
fn after(start: &Start, n: usize) -> Pos {
    n.checked_sub(1)
        .map_or(start.turns[0].heroes[0].1.at, |i| steps(start)[i].at)
}

#[test]
fn the_walks_missed_show_before_the_battle_and_only_the_later_ones_after_it() {
    // The viewer's hero beaten, or the attacker, whose walk ends there.
    for beaten in [0, WALKER] {
        let (mut start, actions, mut end) = attacked();
        let fought = after(&start, 5);
        end.lost = vec![start.heroes[0].at];
        if beaten == WALKER {
            let walk = &mut start.turns[0].walks[0];
            walk.steps.truncate(5);
            walk.ends.truncate(1);
            end.lost = vec![fought];
        }
        // (Its own machine shows it live, from where it stood.)
        let mut alone = start.clone();
        alone.host = Some(Hosted::default());
        let mut theirs = to(&alone, &actions, 159);
        let (shown, given, given_actions) =
            played_live(start.clone(), actions.clone(), (&[end], &[]), 6000);
        assert!(as_headless(&shown, &given, &given_actions));
        // At 160 the window called, the walk from there; the battle's switch after its five steps, the
        // map as it stands, the viewer's hero selected and in the middle, the walker's turn's crest.
        let mut l = to(&given, &given_actions, 159);
        for t in 160..660 {
            on(&mut theirs, &actions, t, t);
            on(&mut l, &given_actions, t, t);
            assert_eq!(walk_drawn(&l), walk_drawn(&theirs), "{t} ms");
            assert!(l.drawn().replaying && l.drawn().waiting && l.cursor().shown);
            assert!(l.switching.is_none() && !l.idle());
        }
        assert_eq!(l.called(), Some((160, 9)));
        assert_eq!(l.state(660).other.map(|o| o[0]), Some(1));
        assert_eq!(l.turned(), Some((160, false)));
        on(&mut l, &given_actions, 660, 660);
        assert!(l.switching.is_some() && !l.drawn().replaying && l.drawn().waiting);
        assert_eq!(l.kingdom.selected, Selected::Hero(0));
        assert_eq!(l.view, l.centred(l.heroes[0].at));
        assert_eq!((l.player, l.heroes[WALKER].at), (1, fought));
        assert_eq!(l.state(661).other.map(|o| o[0]), Some(1));
        // The map's track under the walk as before the viewer's own turn, no tone.
        let cues = l.take_cues();
        let since: Vec<&Cue> = (cues.iter())
            .filter(|(t, _)| *t >= 160)
            .map(|(_, c)| c)
            .collect();
        assert!(!since.contains(&&Cue::effect("sysmsg.wav")));
        let track = |c: &&&Cue| matches!(c, Cue::Music(m) if !m.starts_with("AITheme"));
        assert_eq!(since.iter().filter(track).count(), 1);
        // At its own turn the walk goes on from there, on the map as the battle left it; nothing for
        // the beaten attacker's, whose walk is over.
        let spans = spans(&shown);
        assert_eq!(spans[0].0, [160, 659]);
        let last = attacked_to(&given, &given_actions, 6000);
        assert_eq!((last.battles().len(), last.next_turn), (1, 2));
        assert_eq!(last.left, [beaten]);
        if beaten == WALKER {
            assert_eq!(spans.len(), 1);
            continue;
        }
        let [_, ([from, till], [at, _])] = spans[..] else {
            panic!("{spans:?}");
        };
        assert_eq!((till - from, at), (999, fought));
        let first = &shown[usize::try_from(from).unwrap()];
        assert_eq!(first.drawn.left, [0]);
        assert_eq!(last.heroes[WALKER].at, after(&start, 15));
    }
}

#[test]
fn a_key_or_a_button_down_ends_the_walks_at_the_battle() {
    let (start, actions, _) = attacked();
    let point = [300, 300];
    for given in [
        Action::Press(point),
        Action::Click(point),
        Action::RightPress,
        Action::Key(Hotkey::EndTurn),
        Action::BoxKey(Key::Cancel),
        Action::Tab,
        Action::Down,
    ] {
        let mut l = to(&start, &actions, 300);
        l.run(301, &[Action::Pointer(point), Action::Up]).unwrap();
        assert!(l.drawn().replaying && l.pointer == point);
        l.run(302, &[given, Action::Key(Hotkey::Sleep)]).unwrap();
        assert!(l.switching.is_some() && !l.drawn().replaying, "{given:?}");
        assert_eq!(l.kingdom.selected, Selected::Hero(0));
        assert_eq!(l.heroes[WALKER].at, after(&start, 5));
        assert!(!l.boxed() && l.edit.is_none() && l.turns_asked().is_none());
        on(&mut l, &actions, 303, 552);
        assert_eq!(l.battles(), [(552, 9)]);
    }
}

#[test]
fn a_battle_with_no_walk_to_show_before_it_opens_at_once() {
    // Out of the viewer's sight; under Blackout Computer ("don't show").
    let (seen, actions, _) = attacked();
    let mut unseen = seen.clone();
    unseen.turns[0].walks[0].unseen = (0..15).collect();
    let mut dark = seen;
    dark.computer.blackout = true;
    for start in [unseen, dark] {
        let l = to(&start, &actions, 160);
        assert!(l.switching.is_some() && !l.drawn().replaying);
        assert_eq!(l.called(), Some((160, 9)));
        assert_eq!(l.kingdom.selected, Selected::Hero(0));
    }
}

#[test]
fn every_step_missed_shows_before_the_battle_however_many() {
    // The 5 steps to the battle at Computer Walk Speed 4, one draw of 20 ms each.
    let (mut start, actions, _) = attacked();
    start.computer.speed = 4;
    let l = to(&start, &actions, 160);
    assert!(l.drawn().replaying && l.lifted && l.drawn().minimap.hero.is_none());
    let l = to(&start, &actions, 259);
    assert!(l.drawn().replaying);
    let l = to(&start, &actions, 260);
    assert!(l.switching.is_some());
    // Two hundred walks before the attacker's, two steps each: 40 s of them, longer than any wait of
    // the server's.
    let (mut start, actions, _) = attacked();
    let walk = start.turns[0].walks[0].clone();
    let first = Steps {
        steps: walk.steps[..2].to_vec(),
        ends: Vec::new(),
        defends: Vec::new(),
        ..walk
    };
    let many = vec![first; 200];
    start.turns[0].walks.splice(0..0, many);
    let l = to(&start, &actions, 40_659);
    assert!(l.drawn().replaying);
    let l = to(&start, &actions, 40_660);
    assert!(l.switching.is_some());
}

#[test]
fn each_battle_splits_the_walks() {
    // The attacker attacks again at its walk's end, and a second player's hero after it in its own turn;
    // told in one or grafted on, the last while the walks before the second battle show: what each
    // was told before it goes before it, the last player's walk home after it at the viewer's turn.
    let (mut start, actions, end) = attacked();
    let again = |battle, moves| Defend {
        battle,
        moves: Some(moves),
        ..start.turns[0].walks[0].defends[0].clone()
    };
    let (second, third) = (again(10, 2), again(11, 1));
    let mut other = start.turns[0].clone();
    other.turn.player = 2;
    other.heroes.clear();
    other.walks[0] = Steps {
        steps: other.walks[0].steps[..4].to_vec(),
        ends: vec![moved(1), moved(4)],
        defends: vec![third],
        ..other.walks[0].clone()
    };
    start.turns[0].walks[0].defends.push(second);
    start.turns.insert(1, other);
    let whole = start.turns.clone();
    let ends = [9, 10, 11].map(|battle| Defend {
        battle,
        ..end.clone()
    });
    let mut open = start.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    let walk = &mut open.turns[0].walks[0];
    walk.steps.truncate(5);
    walk.ends.truncate(1);
    walk.defends.truncate(1);
    for (start, grafts, first) in [
        (start.clone(), Vec::new(), true),
        (open, vec![(400, whole.clone())], false),
    ] {
        let (shown, given, actions) = played_live(start, actions.clone(), (&ends, &grafts), 9000);
        assert!(as_headless(&shown, &given, &actions), "{first}");
        let l = attacked_to(&given, &actions, 9000);
        let fought: Vec<u32> = l.battles().iter().map(|&(_, n)| n).collect();
        assert_eq!(fought, [9, 10, 11]);
        assert!(l.next_turn == 3 && l.missed.is_none());
        let spans = spans(&shown);
        let steps: Vec<u32> = spans.iter().map(|([from, to], _)| to + 1 - from).collect();
        assert_eq!(steps, [500, 1000, 100, 300]);
        let at: Vec<Pos> = spans[..2].iter().map(|(_, [at, _])| *at).collect();
        assert_eq!(at[1], after(&given, 5));
    }
}

#[test]
fn what_a_battle_changed_stands_before_the_later_walks() {
    // A town lost: its flag from the first draw of the walks after the battle.
    let (start, actions, end) = attacked();
    let end = Defend {
        flags: vec![(3, 1)],
        ..end
    };
    let (shown, ..) = played_live(start, actions, (&[end], &[]), 6000);
    let taken = |c: &&Change| c.drawn.owners.contains(&(3, Some(1)));
    let spans = spans(&shown);
    let at = |t: u32| &shown[usize::try_from(t).unwrap()];
    assert_eq!(spans.len(), 2);
    assert!(!taken(&at(spans[0].0[1])) && taken(&at(spans[1].0[0])));
}

#[test]
fn a_line_being_typed_and_a_box_told_wait_for_the_battle() {
    let (start, actions, _) = attacked();
    let turns = start.turns.clone();
    let mut open = start;
    open.turns.truncate(1);
    open.turns[0].open = true;
    open.turns[0].walks.clear();
    let mut l = to(&open, &actions, 400);
    l.run(401, &[Action::Tab, Action::Text('g')]).unwrap();
    let mut told = turns.clone();
    told.truncate(1);
    l.grow_turns(500, &told);
    // A box told once the walks show, of what came before them.
    l.say_box(HostBox {
        at: 600,
        after: 0,
        dialog: laid("Told.", Style::Ok),
        ms: None,
        adds: [0; 7],
    });
    on(&mut l, &actions, 402, 700);
    l.run(701, &[Action::Text('g')]).unwrap();
    assert!(l.drawn().replaying && l.chatting() && !l.boxed());
    on(&mut l, &actions, 702, 1_000);
    assert!(l.switching.is_some() && l.chatting() && !l.boxed());
}

#[test]
fn a_hot_seat_s_walks_show_after_the_attack_s_box_s_ok() {
    // Red's view set up again from its last turn (its box's OK at 102), `ai-walk`'s computer attacking
    // Red's hero: its box, its OK at 202, the walk while the cover's sound (3 s) plays, the map as it
    // stands until the sound's end, the battle; without a sound the battle right after the walk.
    let mut start = seat();
    let marker = network(Some(1)).0.turns[0].walks[0].defends[0].clone();
    let walk = &mut start.turns[1].walks[0];
    walk.ends = vec![moved(5), moved(15)];
    walk.defends = vec![Defend {
        told: Some(laid("Red's Hero is under attack!", Style::Ok)),
        ..marker
    }];
    let mut actions = ok();
    actions.insert(201, vec![Action::BoxKey(Key::Ok)]);
    actions.insert(202, vec![Action::BoxKeyUp(Key::Ok)]);
    let l = to(&start, &actions, 201);
    assert!(l.boxed() && l.drawn().cover.is_some() && l.missed.is_some());
    let mut l = to(&start, &actions, 202);
    assert!(l.drawn().replaying && l.drawn().cover.is_none() && !l.boxed());
    on(&mut l, &actions, 203, 701);
    assert!(l.drawn().replaying);
    on(&mut l, &actions, 702, 702);
    assert!(!l.drawn().replaying && l.defending.is_some() && l.switching.is_none());
    let sound_s_end = 102 + 3_000;
    on(&mut l, &actions, 703, sound_s_end - 1);
    assert!(l.switching.is_none());
    on(&mut l, &actions, sound_s_end, sound_s_end);
    assert!(l.switching.is_some());
    start.seat.as_mut().unwrap().sample = None;
    let l = to(&start, &actions, 702);
    assert!(l.switching.is_some() && l.drawn().cover.is_none());
}

#[test]
fn the_parts_of_a_turn_s_walks() {
    let (start, ..) = attacked();
    let boat = LiveBoat {
        at: Pos { x: 1, y: 1, z: 0 },
        kind: 1,
        facing: Facing::ALL[0],
    };
    let mut walk = start.turns[0].walks[0].clone();
    walk.seen = Some(false);
    walk.unseen = vec![0, 4, 6];
    // Steps into the fog and a level of the hourglass's (E24 L6).
    (walk.out, walk.glass) = (vec![3, 8], vec![(0, 1)]);
    walk.sea = vec![(1, Sea::Board(1)), (6, Sea::Land(boat))];
    // A hero come into sight since the view's start.
    walk.came = Some(SeenHero {
        hero: LiveHero {
            at: walk.steps[0].at,
            class: 3,
            owner: 1,
            facing: Facing::Right,
            boat: None,
        },
        id: 7,
        own_name: false,
    });
    let none = Steps {
        steps: Vec::new(),
        ..walk.clone()
    };
    let walks = [walk.clone(), none, walk.clone()];
    let mark = |walks, steps, ends| {
        Some(Mark {
            walks,
            steps,
            ends,
            defended: 1,
        })
    };
    let cut = |from, to| between(&walks, from, to, &|_| true);
    // Whole, but for the battles.
    let whole = cut(None, None);
    assert_eq!(whole.len(), 3);
    assert!(whole.iter().all(|w| w.defends.is_empty()));
    assert_eq!((&whole[0].steps, &whole[0].out), (&walk.steps, &walk.out));
    assert!(whole.iter().all(|w| w.glass.is_empty()), "none steps again");
    assert_eq!((whole[0].seen, whole[1].bare()), (Some(false), true));
    assert_eq!(whole[1].ends, walk.ends);
    assert_eq!((whole[0].came, whole[1].came), (walk.came, None));
    // From the fifth step on, of the third walk to its seventh: places from there, the hero in sight
    // where he stands.
    let parts = cut(mark(1, 5, 1), mark(3, 7, 1));
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0].steps, walk.steps[5..]);
    assert_eq!(parts[0].came, walk.came);
    assert_eq!(
        (&parts[0].unseen[..], parts[0].seen),
        (&[1][..], Some(true))
    );
    assert_eq!(parts[0].out, [3]);
    assert_eq!(parts[0].sea, [(1, Sea::Land(boat))]);
    assert_eq!(parts[0].ends, [moved(10)]);
    assert_eq!(parts[2].steps, walk.steps[..7]);
    assert_eq!(parts[2].ends, [moved(5)]);
    // Inside one walk; at its end nothing of a hero's.
    let [inside] = &cut(mark(1, 5, 1), mark(1, 7, 1))[..] else {
        panic!();
    };
    assert_eq!((inside.steps.len(), inside.ends.len()), (2, 0));
    let [over] = &cut(mark(3, 15, 2), None)[..] else {
        panic!();
    };
    assert!(over.bare() && over.ends.is_empty());
}

/// `attacked`'s walk with no attack in it, still open: an ally's hero that came to the viewer's own
/// after five steps, then goes on.
fn met() -> (Start, BTreeMap<u32, Vec<Action>>, Attacked) {
    let (mut start, actions, _) = attacked();
    let walk = &mut start.turns[0].walks[0];
    let on = walk.defends[0].at.unwrap();
    walk.defends.clear();
    (start, actions, on)
}

/// `start` with its first turn open, its walk told to its fifth step.
fn half(start: &Start) -> Start {
    let mut open = start.clone();
    open.turns.truncate(1);
    open.turns[0].open = true;
    let walk = &mut open.turns[0].walks[0];
    walk.steps.truncate(5);
    walk.ends.truncate(1);
    open
}

/// What a host tells a live view at its milliseconds: turns grafted on, its words to show the walks.
type Told<'a> = (&'a [(u32, Vec<NextTurn>)], &'a [(u32, Option<Attacked>)]);

/// `start`'s view live from 0 to `until`: `turns` grafted on and the host's words to show the walks at
/// their milliseconds; each millisecond's change and the start with the host's facts.
fn live(
    start: &Start,
    actions: &BTreeMap<u32, Vec<Action>>,
    (grafts, words): Told<'_>,
    until: u32,
) -> (Vec<Change>, Start, crate::replay::Replay) {
    let mut given = start.clone();
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Original), start, actions.clone()).unwrap();
    let mut shown = Vec::new();
    for t in 0..=until {
        for (at, turns) in grafts.iter().filter(|(at, _)| *at == t) {
            let known = given.turns.len() - 1;
            replay.grow_turns(*at, &turns[known..]);
            given.turns.truncate(known);
            given.turns.extend_from_slice(&turns[known..]);
            given.host.as_mut().unwrap().grafts = replay.grafts().clone();
        }
        for &(at, on) in words.iter().filter(|(at, _)| *at == t) {
            let walks = replay.show_walks(at, on);
            given.host.as_mut().unwrap().walks.push(walks);
        }
        shown.push(replay.at(t).unwrap());
    }
    (shown, given, replay)
}

#[test]
fn the_walks_missed_show_before_an_ally_s_exchange_and_only_the_later_ones_after_it() {
    // The ally's hero's five steps told at End Turn (160), its meeting at 400; the rest of its turn told
    // while the walk shows, or once the exchange is over: the map settled once they are shown, the
    // viewer's hero selected and in the middle, on the map as the meeting found it.
    let (start, actions, on) = met();
    for told in [600, 1200] {
        let grafts = [(told, start.turns.clone())];
        let (shown, given, mut replay) =
            live(&half(&start), &actions, (&grafts, &[(400, Some(on))]), 5000);
        assert!(as_headless(&shown, &given, &actions), "{told}");
        let spans = spans(&shown);
        // (The later ones at the viewer's own turn, told whole: right after the map stood.)
        let from = told.max(901);
        let ms: Vec<[u32; 2]> = spans.iter().map(|(ms, _)| *ms).collect();
        assert_eq!(ms, [[400, 899], [from, from + 999]]);
        let at = [spans[0].1[0], spans[1].1[0]];
        let stood = to(&start, &actions, 159).heroes[WALKER].at;
        assert_eq!(at, [stood, after(&start, 5)]);
        assert_eq!(replay.settled(899), Ok(false));
        let met = &shown[900].drawn;
        assert!(met.waiting && !met.replaying);
        assert_eq!(met.kingdom.selected, Selected::Hero(0));
        if told == 1200 {
            let mut l = to(&given, &actions, 900);
            assert_eq!(l.view, l.centred(l.heroes[0].at));
            assert_eq!((l.player, l.heroes[WALKER].at), (1, after(&start, 5)));
            assert_eq!(l.state(900).other.map(|o| o[0]), Some(1));
            // The map's track under the walk, no tone; no window called.
            let cues = l.take_cues();
            let tone = Cue::effect("sysmsg.wav");
            assert!(cues.iter().all(|(_, c)| *c != tone));
            assert!(l.called().is_none());
        }
        let last = to(&given, &actions, 5000);
        assert!(last.next_turn == 2 && last.missed.is_none() && !last.drawn().waiting);
        assert_eq!(last.heroes[WALKER].at, after(&start, 15));
    }
}

#[test]
fn a_key_ends_the_walks_at_the_exchange_and_none_to_show_opens_it_at_once() {
    let (start, actions, on) = met();
    let mut open = half(&start);
    let word = |start: &Start| {
        let mut l = to(start, &actions, 399);
        l.show_walks(HostWalks {
            at: 400,
            after: 2,
            on: Some(on),
        });
        assert!(!l.settled(400));
        l
    };
    let mut l = word(&open);
    on_to(&mut l, &actions, 500);
    assert!(l.drawn().replaying && !l.settled(500));
    l.run(501, &[Action::Down, Action::Key(Hotkey::EndTurn)])
        .unwrap();
    assert!(!l.drawn().replaying && l.settled(501) && l.turns_asked().is_none());
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    // Told once more (the exchange opened again): nothing left to show.
    l.show_walks(HostWalks {
        at: 510,
        after: 2,
        on: Some(on),
    });
    on_to(&mut l, &actions, 510);
    assert!(!l.drawn().replaying && l.settled(510));
    // Under Blackout Computer at once, the hero selected all the same.
    open.computer.blackout = true;
    let mut l = word(&open);
    on_to(&mut l, &actions, 400);
    assert!(!l.drawn().replaying && l.settled(400));
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
}

/// `l` run on from the millisecond after its last to `until`.
fn on_to(l: &mut Loop, actions: &BTreeMap<u32, Vec<Action>>, until: u32) {
    on(l, actions, l.now + 1, until);
}

#[test]
fn a_battle_told_while_the_walks_before_an_exchange_show_comes_after_them_and_its_own() {
    // The exchange over before its walks are, the other's turn goes on to an attack on the viewer: its
    // walk from the meeting on, then the battle.
    let (start, actions, on) = met();
    let mut attack = start.clone();
    let walk = &mut attack.turns[0].walks[0];
    walk.defends = vec![Defend {
        moves: Some(2),
        ..attacked().0.turns[0].walks[0].defends[0].clone()
    }];
    let grafts = [(600, attack.turns.clone())];
    let (shown, given, replay) = live(&half(&start), &actions, (&grafts, &[(400, Some(on))]), 2200);
    assert!(as_headless(&shown, &given, &actions));
    let at: Vec<[u32; 2]> = spans(&shown).iter().map(|(ms, _)| *ms).collect();
    assert_eq!(at, [[400, 899], [901, 1900]]);
    assert_eq!(replay.called(), Some((901, 9)));
}

#[test]
fn the_walks_missed_show_before_a_box_told_with_them() {
    // The viewer's end by another's move: the walk, the map as it stands where it led, the box.
    let (start, actions, _) = met();
    let open = half(&start);
    let mut l = to(&open, &actions, 399);
    l.show_walks(HostWalks {
        at: 400,
        after: 2,
        on: None,
    });
    l.say_box(HostBox {
        at: 400,
        after: 2,
        dialog: laid("You are out.", Style::Ok),
        ms: None,
        adds: [0; 7],
    });
    on_to(&mut l, &actions, 899);
    assert!(l.drawn().replaying && !l.boxed());
    let view = l.view;
    on_to(&mut l, &actions, 901);
    assert!(l.boxed() && !l.drawn().replaying && !l.settled(901));
    assert_eq!((l.view, l.heroes[WALKER].at), (view, after(&start, 5)));
    assert_eq!(l.drawn().minimap.view, l.view);
}

#[test]
fn the_map_stands_still_under_the_exchange_screen() {
    // The host's own dialog, which no input asked: the objects and the other's turn wait for its
    // close, live as in the window's check; told before the dialog, nothing is held.
    let (start, actions, on) = met();
    let open = half(&start);
    let mut given = open.clone();
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Original), &open, actions.clone()).unwrap();
    let mut shown: Vec<Change> = (0..400).map(|t| replay.at(t).unwrap()).collect();
    let walks = replay.show_walks(400, Some(on));
    given.host.as_mut().unwrap().walks.push(walks);
    shown.extend((400..1000).map(|t| replay.at(t).unwrap()));
    assert_eq!(replay.settled(999), Ok(true));
    replay.open_dialog(1000);
    assert_eq!(
        (replay.settled(999), replay.settled(1000)),
        (Ok(true), Ok(false))
    );
    assert_eq!(replay.dialog_asked(), Some(1000));
    shown.extend((1000..2000).map(|t| replay.at(t).unwrap()));
    let frames = |c: &Change| c.drawn.frames;
    assert_eq!(frames(&shown[1001]), frames(&shown[1999]));
    let closing = Closing {
        at: 2000,
        point: [400, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    let host = given.host.as_mut().unwrap();
    host.closed.push(1000);
    host.closes.push((1000, closing.clone()));
    replay.close_dialog(1000, Some(closing));
    shown.extend((2000..2500).map(|t| replay.at(t).unwrap()));
    assert!(frames(&shown[2499]) > frames(&shown[1999]));
    assert!(replay.dialog_asked().is_none() && replay.settled(2499) == Ok(true));
    assert!(as_headless(&shown, &given, &actions));
}

#[test]
fn a_walk_that_comes_into_sight_shows_from_there() {
    // The hero is chosen out of the viewer's sight, his first two steps not seen: nothing of him until
    // the third, before which the view and the minimap come to where he stands.
    let (mut start, actions, on) = met();
    let walk = &mut start.turns[0].walks[0];
    walk.seen = Some(false);
    walk.unseen = vec![0, 1];
    let mut l = to(&half(&start), &actions, 399);
    l.show_walks(HostWalks {
        at: 400,
        after: 2,
        on: Some(on),
    });
    on_to(&mut l, &actions, 400);
    let [second, third] = [2, 3].map(|n| l.centred(after(&start, n)));
    assert!(l.drawn().replaying && l.lifted && l.drawn().minimap.hero.is_none());
    assert_eq!((l.view, l.drawn().minimap.view), (third, second));
    on_to(&mut l, &actions, 699);
    assert!(l.drawn().replaying);
    on_to(&mut l, &actions, 700);
    assert!(!l.drawn().replaying && l.settled(700));
}
