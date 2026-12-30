//! The others' turns a server's view waits through, shown again as the viewer's own turn comes (E24
//! M8 T11, MCL-Q336, design-m8 §8.64), over the loopback and drawn by the view's painter.

use std::path::Path;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::engine::Played;
use h3_map_view::live::Status;
use h3_map_view::timeline::{Action, Draw, Loop, Rules};
use h3_protocol::wire::game::GameCommand;

use super::graft::{View, row, turn_came, waited_for};
use super::{CASTLE, MapFile, online_view};
use crate::hot_seat::tests::{hero, walk};
use crate::play::Kept;
use crate::remote::Online;
use crate::remote::tests::{rules as host_rules, uploaded_three};

/// A step shown: the walker's new tile, its player's crest in the status window, the view's corner and
/// whether it has the walker in its middle.
pub(super) struct Walked {
    pub(super) tile: (u8, u8),
    pub(super) crest: u32,
    pub(super) view: (i32, i32),
    pub(super) centred: bool,
}

/// The steps `view` shows again from the millisecond after the last shown to the viewer's own turn,
/// each change drawn.
pub(super) fn shown_again(view: &mut View<'_>) -> Vec<Walked> {
    steps_shown(view, |d| d.replaying)
}

/// The steps `view` shows as they happen from the millisecond after the last shown until none does,
/// each change drawn: the walker's tile and crest, the view standing.
pub(super) fn aside(view: &mut View<'_>) -> Vec<(u32, (u8, u8))> {
    let stood = view.replay.at(view.t).unwrap().drawn.view;
    let shown = steps_shown(view, |d| d.aside);
    assert!(shown.iter().all(|w| w.view == (stood.x, stood.y)));
    shown.iter().map(|w| (w.crest, w.tile)).collect()
}

/// The steps `view` shows while `shows` holds of its draws, from the next on that it does.
fn steps_shown(view: &mut View<'_>, shows: fn(&Draw) -> bool) -> Vec<Walked> {
    let mut out: Vec<Walked> = Vec::new();
    let mut begun = false;
    let until = view.t + 60_000;
    while let Some(change) = view.replay.after(view.t, until - view.t).unwrap() {
        (view.painter)
            .screen(&change.drawn, change.buttons, change.cursor)
            .unwrap();
        view.t = change.t;
        let drawn = &change.drawn;
        if begun && !shows(drawn) {
            return out;
        }
        begun |= shows(drawn);
        // A step's frames alone: a hero chosen stands lifted with the view not slid.
        let steps = drawn.aside || drawn.offset != [0, 0];
        if let (Some(at), true) = (drawn.hero.map(|h| h.at), steps) {
            let tile = (at.x, at.y);
            let Some(Status::Turn(status)) = &drawn.kingdom.status else {
                panic!("no other's window at {} ms", change.t);
            };
            let walked = Walked {
                tile,
                crest: status.crest,
                view: (drawn.view.x, drawn.view.y),
                centred: (drawn.view.x, drawn.view.y) == (i32::from(at.x) - 9, i32::from(at.y) - 8),
            };
            if out.last().is_none_or(|w| w.tile != tile) {
                out.push(walked);
            }
        }
    }
    panic!("the viewer's turn never began");
}

/// `seat`'s player `player` plays `command` once its turn runs.
fn plays(seat: &mut Online, player: PlayerId, command: GameCommand) {
    for _ in 0..1_000 {
        seat.listen().unwrap();
        if seat.turn() == Some(player) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(seat.play(player, command).unwrap(), None);
}

#[test]
fn a_third_seat_s_view_shows_the_two_before_it_again_in_their_order() {
    // Purple's view opens in Red's turn: Red's hero walks in its sight, takes a pile of gold, ends its
    // turn; Blue's walks and ends. Meanwhile Purple's view stands still, each step shown in it as it
    // happens, the pile fading out as it is taken. Then both walks again, Red's first, the pile back until Red's hero takes
    // it; a key ends them at the same map. The view run afresh from its start the same. On the
    // installation; skipped without it.
    let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, { at = [5, 9], owner = 1 }, \
        { at = [8, 7], owner = 2 }]\n\
        towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }, \
        { at = [31, 24], faction = 0, owner = 2, buildings = \"fort\" }]\n\
        objects = [{ def = \"AVTgold0.def\", at = [8, 5], amount = 5 }]\n\
        view = [0, 0, 0]\n";
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("online-missed-three", text, &[gold, CASTLE]);
        let (mut red, [blue, purple], _host) = uploaded_three("online-missed-three", &file.0);
        let (mut blue, mut purple) = (blue.seated(), purple.seated());
        let [red_p, blue_p, purple_p] = [0, 1, 2].map(PlayerId::new);
        for (seat, player) in [(&mut blue, blue_p), (&mut purple, purple_p)] {
            for _ in 0..500 {
                seat.listen().unwrap();
                if seat.seat(player).is_some_and(|s| s.view.is_some()) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let mut kept = Kept::default();
        let mut waiting = online_view(&mut purple, (map, &rules), (purple_p, 2), &mut kept);
        let mut view = View::new(assets, &waiting);
        view.show(200);
        let corner = |view: &mut View<'_>| {
            let drawn = view.replay.at(view.t).unwrap().drawn;
            (drawn.waiting, drawn.view, drawn.gone.len())
        };
        let (_, stands, _) = corner(&mut view);
        let walked = |p: &Played, n: usize| {
            (p.others.iter().flat_map(|o| &o.walks))
                .map(|w| w.steps.len())
                .sum::<usize>()
                >= n
        };
        let ours = hero(&red, red_p).0;
        plays(&mut red, red_p, walk(ours, row(5, 8, 5)));
        waited_for(&mut waiting, |p| walked(p, 2));
        view.graft(&waiting).unwrap();
        assert_eq!(aside(&mut view), [(0, (6, 5)), (0, (7, 5))]);
        let fades = |view: &mut View<'_>| view.replay.at(view.t).unwrap().drawn.fading.is_some();
        assert!(fades(&mut view));
        view.show(view.t + 520);
        assert!(!fades(&mut view));
        assert_eq!(corner(&mut view), (true, stands, 1));
        plays(&mut red, red_p, GameCommand::EndTurn {});
        let theirs = hero(&blue, blue_p).0;
        plays(&mut blue, blue_p, walk(theirs, row(5, 7, 9)));
        waited_for(&mut waiting, |p| walked(p, 4));
        view.graft(&waiting).unwrap();
        assert_eq!(aside(&mut view), [(1, (6, 9)), (1, (7, 9))]);
        assert_eq!(corner(&mut view), (true, stands, 1));
        plays(&mut blue, blue_p, GameCommand::EndTurn {});
        turn_came(&mut waiting, 3);
        view.graft(&waiting).unwrap();
        let begins = view.t;
        let mut ended = view.replay.clone();
        // The pile back until its taker's last step.
        assert_eq!(view.replay.at(begins + 60).unwrap().drawn.gone.len(), 0);
        let shown = shown_again(&mut view);
        let steps: Vec<_> = shown.iter().map(|w| (w.crest, w.tile)).collect();
        assert_eq!(steps, [(0, (6, 5)), (0, (7, 5)), (1, (6, 9)), (1, (7, 9))]);
        assert!(shown.iter().all(|w| w.centred));
        let day = view.replay.at(view.t).unwrap();
        assert!(!day.drawn.waiting && day.drawn.gone.len() == 1);
        let mut fresh = Loop::start(
            Rules::new(assets.tables, assets.layout, assets.bugs),
            &view.start,
        )
        .unwrap();
        for t in 1..=view.t {
            fresh.run(t, &[]).unwrap();
        }
        assert_eq!(*fresh.drawn(), day.drawn);
        // A key in the middle of the first walk: the turn at once, the same map.
        ended.give(begins + 120, Action::Down);
        let at_once = ended.at(begins + 120).unwrap().drawn;
        assert!(!at_once.waiting && !at_once.replaying);
        let map = |d: &Draw| (d.view, d.heroes.clone(), d.gone.clone(), d.left.clone());
        assert_eq!(map(&at_once), map(&day.drawn));
    });
}
