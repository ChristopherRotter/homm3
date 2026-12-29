//! The others' turns grafted onto a server's view whose draws went on meanwhile (E24 M8 T9's
//! fixes of R4-1 and R6-2, design-m8 §8.51), as the window grafts them (`window::run`'s `Grew`
//! pass) but without a window: each change composed by the view's painter, as a frame made is.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::engine::Played;
use h3_map_view::reach::Hosted;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Action, Hotkey, NextTurn, Rules, Start};
use h3_protocol::wire::game::{GameCommand, Pos as WirePos, StepEnd};

use super::{CASTLE, MapFile, PEASANTS, online_view, played_now};
use crate::hot_seat::tests::{hero, walk};
use crate::paint::{self, Assets, Painter, Setup};
use crate::play::{Kept, Viewed};
use crate::remote::Remote;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::{Ended, Session as _, grafted};

/// A server's view as the window keeps it.
pub(super) struct View<'a> {
    pub(super) painter: Painter<'a>,
    pub(super) start: Start,
    pub(super) replay: Replay,
    /// Each of the start's heroes' map hero.
    ids: Vec<(u16, usize)>,
    /// The turns grafted on that the record no longer lists.
    vanished: usize,
    /// The change shown last.
    pub(super) t: u32,
}

impl<'a> View<'a> {
    /// `viewed`'s view from its record so far, no Move Reminder.
    pub(super) fn new(assets: &'a Assets<'a>, viewed: &Viewed<'_, Remote>) -> Self {
        let (record, live) = viewed.record().unwrap();
        let label = "Red's view".to_owned();
        let (setup, ids) = paint::for_live(assets, (record, viewed.rules(), live), label).unwrap();
        let Setup {
            painter, mut start, ..
        } = setup;
        start.live = true;
        start.move_reminder = false;
        start.host = Some(Hosted {
            others: true,
            battle_ms: viewed.battle_limit(),
            ..Hosted::default()
        });
        let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
        let replay = Replay::new(rules, &start, BTreeMap::new()).unwrap();
        Self {
            painter,
            start,
            replay,
            ids,
            vanished: 0,
            t: 0,
        }
    }

    /// Every change up to `until` drawn by the painter.
    pub(super) fn show(&mut self, until: u32) {
        while let Some(change) = self.replay.after(self.t, until - self.t).unwrap() {
            (self.painter)
                .screen(&change.drawn, change.buttons, change.cursor)
                .unwrap();
            self.t = change.t;
        }
        self.t = until;
    }

    /// What the session told since grafted on at the millisecond after the last shown.
    pub(super) fn graft(&mut self, viewed: &Viewed<'_, Remote>) -> Result<Vec<NextTurn>, String> {
        let (record, live) = viewed.record().unwrap();
        let turns = paint::live_turns(
            &mut self.painter,
            (record, viewed.rules(), live),
            (&self.ids, true),
            "Red's view".to_owned(),
        )?;
        if let Some(grown) = self.painter.grown()? {
            self.start.tell(&grown);
            self.replay.tell(&grown);
        }
        let known = self.start.turns.len();
        let added = grafted(&mut self.start, &turns, (known, &mut self.vanished))?;
        if !added.is_empty() {
            match self.replay.turns_asked() {
                Some(t) => self.replay.add_turns(t, &added),
                None => {
                    self.replay.grow_turns(self.t + 1, &added);
                    self.start.host.get_or_insert_default().grafts = self.replay.grafts().clone();
                }
            }
        }
        Ok(added)
    }

    /// Red's End Turn at the next milliseconds, played by the session: the view waits.
    pub(super) fn end_turn(&mut self, viewed: &mut Viewed<'_, Remote>) {
        self.replay.give(self.t + 1, Action::Key(Hotkey::EndTurn));
        self.replay.give(self.t + 2, Action::KeyUp(Hotkey::EndTurn));
        self.show(self.t + 3);
        assert_eq!(self.replay.turns_asked(), Some(self.t - 1));
        assert_eq!(viewed.end_turn(u64::from(self.t)).unwrap(), Ended::Waits);
    }
}

/// `viewed` waiting on until its record tells what `told` looks for.
pub(super) fn waited_for(viewed: &mut Viewed<'_, Remote>, told: impl Fn(&Played) -> bool) {
    waited(viewed, told, false);
}

/// `viewed` waiting on until its next turn came, its record's `turns`th: the turn's frame comes
/// after the events that begin it.
pub(super) fn turn_came(viewed: &mut Viewed<'_, Remote>, turns: usize) {
    waited(viewed, |p| p.turns.len() == turns, true);
}

/// `viewed` waiting on until its record tells what `told` looks for and, for `turn`, its next turn
/// came.
fn waited(viewed: &mut Viewed<'_, Remote>, told: impl Fn(&Played) -> bool, turn: bool) {
    let mut again = false;
    for _ in 0..1_000 {
        if !again {
            again = viewed.waited(1_000).unwrap() == Ended::Again;
        }
        if (again || !turn) && told(&played_now(viewed)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("not told in five seconds");
}

/// The tiles of the row `y` from `from` to `to`, `from` left out.
pub(super) fn row(from: u16, to: u16, y: u16) -> Vec<WirePos> {
    let tiles: Vec<u16> = if from < to {
        (from + 1..=to).collect()
    } else {
        (to..from).rev().collect()
    };
    (tiles.into_iter())
        .map(|x| WirePos { x, y, level: 0 })
        .collect()
}

#[test]
fn the_others_turns_graft_on_after_the_view_drew_their_pickup_and_their_return_into_sight() {
    // E24 M8 T9 (R4-1): Red waits; Blue's hero takes a pile of gold in Red's sight, told and
    // drawn (the painter's object fallen); it walks on out of sight, told; its End Turn. Each
    // graft reads the whole record again and grows the turn shown, with the pile taken in each.
    // On its next turn the hero comes back into sight (its first step's start not seen) and is
    // drawn walking west, then south; the grafts after that grow the turn too. On the
    // installation; skipped without it.
    let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, { at = [8, 5], owner = 1 }]\n\
        towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        objects = [{ def = \"AVTgold0.def\", at = [10, 5], amount = 5 }]\n\
        view = [0, 0, 0]\n";
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("online-graft-pickup", text, &[gold, CASTLE]);
        let (mut online, blue, _host) = uploaded_pair("online-graft-pickup", &file.0, None);
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept);
        assert!(viewed.tick(0).unwrap());
        let mut view = View::new(assets, &viewed);
        view.show(200);
        let blue_plays = |blue: &mut crate::remote::Online, command| {
            for _ in 0..1_000 {
                blue.listen().unwrap();
                if blue.turn() == Some(blue_p) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(blue.play(blue_p, command).unwrap(), None);
        };
        let last = |p: &Played| p.others.last().cloned();

        view.end_turn(&mut viewed);
        waited_for(&mut viewed, |p| last(p).is_some_and(|o| o.open));
        view.graft(&viewed).unwrap();
        view.show(view.t + 200);
        // The pickup, told and drawn.
        let theirs = {
            for _ in 0..1_000 {
                blue.listen().unwrap();
                if blue.turn() == Some(blue_p) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            hero(&blue, blue_p).0
        };
        blue_plays(&mut blue, walk(theirs, row(8, 10, 5)));
        waited_for(&mut viewed, |p| {
            last(p).is_some_and(|o| {
                (o.walks.iter().flat_map(|w| &w.ends)).any(|e| !e.taken.is_empty())
            })
        });
        let added = view.graft(&viewed).unwrap();
        let taken = added[0].walks[0].ends[0].taken.clone();
        assert_eq!(taken.len(), 1);
        view.show(view.t + 3_000);
        assert!(
            view.replay
                .at(view.t)
                .unwrap()
                .drawn
                .gone
                .contains(&taken[0].1)
        );
        // Out of sight, then its End Turn, each a graft of its own.
        blue_plays(&mut blue, walk(theirs, row(9, 14, 5)));
        waited_for(&mut viewed, |p| {
            last(p).is_some_and(|o| {
                (o.walks.iter().flat_map(|w| &w.steps)).any(|s| s.unseen == Some(StepEnd::To))
            })
        });
        let added = view.graft(&viewed).unwrap();
        assert_eq!(added[0].walks[0].ends[0].taken, taken);
        view.show(view.t + 3_000);
        blue_plays(&mut blue, GameCommand::EndTurn {});
        turn_came(&mut viewed, 2);
        let added = view.graft(&viewed).unwrap();
        assert!(!added[0].open && added.len() == 2);
        view.show(view.t + 1_000);
        assert!(!view.replay.at(view.t).unwrap().drawn.waiting);

        // Blue's next turn: its hero back into sight.
        view.end_turn(&mut viewed);
        waited_for(&mut viewed, |p| last(p).is_some_and(|o| o.open));
        view.graft(&viewed).unwrap();
        blue_plays(&mut blue, walk(theirs, row(14, 9, 5)));
        let walks = |p: &Played, n: usize| {
            last(p)
                .is_some_and(|o| o.open && o.walks.iter().map(|w| w.ends.len()).sum::<usize>() >= n)
        };
        waited_for(&mut viewed, |p| walks(p, 1));
        view.graft(&viewed).unwrap();
        view.show(view.t + 3_000);
        let south = vec![WirePos {
            x: 9,
            y: 6,
            level: 0,
        }];
        blue_plays(&mut blue, walk(theirs, south));
        waited_for(&mut viewed, |p| walks(p, 2));
        view.graft(&viewed).unwrap();
        view.show(view.t + 3_000);
        blue_plays(&mut blue, GameCommand::EndTurn {});
        turn_came(&mut viewed, 4);
        view.graft(&viewed).unwrap();
        view.show(view.t + 1_000);
        let shown = view.replay.at(view.t).unwrap();
        assert!(!shown.drawn.waiting && shown.drawn.gone.contains(&taken[0].1));
    });
}

#[test]
fn another_player_s_hero_beside_the_viewer_s_stands_there_as_the_viewer_chooses_his_own() {
    // The hand kit `m6b`'s find (E24 M8, design-m8 §8.24; `adventure_hero_stop` 0x481142 at a remote
    // step's end): Red waits; Blue's hero walks beside Red's in Red's sight; Red clicks his own in
    // his list, then the minimap, then his own again: each hero on its own tile, where Blue's was
    // drawn at the view's middle over Red's. Since E24 M8 T11 (MCL-Q336) no walk moves the view; both
    // show again as Red's turn comes, the view on the walker. On the installation; skipped without
    // it.
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, { at = [9, 5], owner = 1 }]\n\
        towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        view = [0, 0, 0]\n";
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("online-graft-beside", text, &[CASTLE]);
        let (mut online, blue, _host) = uploaded_pair("online-graft-beside", &file.0, None);
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept);
        assert!(viewed.tick(0).unwrap());
        let mut view = View::new(assets, &viewed);
        view.show(200);
        view.end_turn(&mut viewed);
        let mut walks = |view: &mut View<'_>, tiles: Vec<WirePos>, ends: usize| {
            for _ in 0..1_000 {
                blue.listen().unwrap();
                if blue.turn() == Some(blue_p) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            let theirs = hero(&blue, blue_p).0;
            assert_eq!(blue.play(blue_p, walk(theirs, tiles)).unwrap(), None);
            waited_for(&mut viewed, |p| {
                p.others.last().is_some_and(|o| {
                    o.open && o.walks.iter().map(|w| w.ends.len()).sum::<usize>() >= ends
                })
            });
            view.graft(&viewed).unwrap();
            view.show(view.t + 3_000);
        };
        // The map as shown: its corner, and every hero on its own tile, none at the view's middle.
        let stand = |view: &mut View<'_>| {
            let drawn = view.replay.at(view.t).unwrap().drawn;
            assert!(drawn.waiting && drawn.lifted.is_none() && !drawn.hidden);
            assert_eq!(drawn.offset, [0, 0]);
            let tiles: Vec<_> = drawn.heroes.iter().map(|h| (h.at.x, h.at.y)).collect();
            (drawn.view.x, drawn.view.y, tiles)
        };
        walks(&mut view, row(9, 6, 5), 1);
        let beside = vec![(5, 5), (6, 5)];
        assert_eq!(stand(&mut view), (5 - 9, 5 - 8, beside.clone()));
        // The first slot of the hero list; a place of the minimap.
        let clicks = |view: &mut View<'_>, given: &[Action]| {
            for &action in given {
                view.replay.give(view.t + 1, action);
                view.show(view.t + 1);
            }
            view.show(view.t + 400);
        };
        let own = [Action::Click([641, 228])];
        clicks(&mut view, &own);
        assert_eq!(stand(&mut view), (5 - 9, 5 - 8, beside.clone()));
        let minimap = [700, 100];
        clicks(
            &mut view,
            &[Action::Press(minimap), Action::Release(minimap)],
        );
        let (x, y, tiles) = stand(&mut view);
        assert_eq!(tiles, beside);
        assert!((x, y) != (5 - 9, 5 - 8) && (x, y) != (6 - 9, 5 - 8));
        // The next walk leaves the view where the minimap put it, the hero on its new tile.
        let south = vec![WirePos {
            x: 6,
            y: 6,
            level: 0,
        }];
        walks(&mut view, south, 2);
        assert_eq!(stand(&mut view), (x, y, vec![(5, 5), (6, 6)]));
        // Blue's End Turn: its walks again from where it stood, the view on it, then Red's day.
        assert_eq!(blue.play(blue_p, GameCommand::EndTurn {}).unwrap(), None);
        turn_came(&mut viewed, 2);
        view.graft(&viewed).unwrap();
        let shown = super::missed::shown_again(&mut view);
        let tiles: Vec<_> = shown.iter().map(|w| w.tile).collect();
        assert_eq!(tiles, [(8, 5), (7, 5), (6, 5), (6, 6)]);
        assert!(shown.iter().all(|w| w.crest == 1 && w.centred));
        let day = view.replay.at(view.t).unwrap().drawn;
        assert!(!day.waiting && !day.replaying);
        assert_eq!((day.view.x, day.view.y), (5 - 9, 5 - 8));
        assert_eq!((day.heroes[1].at.x, day.heroes[1].at.y), (6, 6));
    });
}

#[test]
fn a_find_the_view_never_closed_is_off_the_map_from_the_next_turn_on() {
    // E24 M8 T9 (R5-2): Red's hero takes the pile beside it on the server, its box dropped as the
    // turn's time ran out (here never shown: the view does not play the walk): the pile still
    // stands in the view at Red's End Turn, gone with the first turn told after it. On the
    // installation; skipped without it.
    let gold = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, { at = [8, 5], owner = 1 }]\n\
        objects = [{ def = \"AVTgold0.def\", at = [6, 5], amount = 5 }]\n\
        view = [0, 0, 0]\n";
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("online-graft-find", text, &[gold]);
        let (mut online, _blue, _host) = uploaded_pair("online-graft-find", &file.0, None);
        let red_p = PlayerId::new(0);
        let (ours, at) = hero(&online, red_p);
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept);
        let mut view = View::new(assets, &viewed);
        view.show(200);
        let east = vec![WirePos { x: at.x + 1, ..at }];
        assert_eq!(viewed.walk(200, ours, east).unwrap(), None);
        view.end_turn(&mut viewed);
        assert!(view.replay.at(view.t).unwrap().drawn.gone.is_empty());
        let open = |p: &Played| p.others.last().is_some_and(|o| o.open);
        waited_for(&mut viewed, open);
        let added = view.graft(&viewed).unwrap();
        assert_eq!(added[0].told.gone.len(), 1);
        view.show(view.t + 200);
        let shown = view.replay.at(view.t).unwrap();
        assert!(shown.drawn.waiting && *shown.drawn.gone == added[0].told.gone);
    });
}

#[test]
fn a_monster_another_player_beats_in_sight_leaves_the_waiting_map_with_its_battle() {
    // The kit's find (E24 M8 T8b): Red waits; Blue's hero attacks a monster in Red's sight; the
    // walk told and drawn while the battle lasts, the monster standing; the battle won, the monster
    // is off Red's map at the next graft, in Blue's turn still. On the installation; skipped
    // without it.
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, \
        { at = [8, 5], owner = 1, map_army = [[12, 2]] }]\n\
        towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        objects = [{ def = \"AVWpeas.def\", at = [10, 5], \
        monster = { count = 3, disposition = 4, never_flees = true } }]\n\
        view = [0, 0, 0]\n";
    crate::script::tests::with_assets(|assets| {
        let templates = [PEASANTS, CASTLE];
        let file = MapFile::with("online-graft-monster", text, &templates);
        let (mut online, blue, _host) = uploaded_pair("online-graft-monster", &file.0, None);
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let (mut kept, mut kept_blue) = (Kept::default(), Kept::default());
        let mut viewed = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept);
        assert!(viewed.tick(0).unwrap());
        let mut view = View::new(assets, &viewed);
        view.show(200);
        let last = |p: &Played| p.others.last().cloned();
        view.end_turn(&mut viewed);
        waited_for(&mut viewed, |p| last(p).is_some_and(|o| o.open));
        view.graft(&viewed).unwrap();
        for _ in 0..1_000 {
            blue.listen().unwrap();
            if blue.turn() == Some(blue_p) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let theirs = hero(&blue, blue_p).0;
        let mut fighter = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
        // The tile beside it, which it guards.
        assert_eq!(fighter.walk(1, theirs, row(8, 9, 5)).unwrap(), None);
        // The walk told, its battle under way.
        waited_for(&mut viewed, |p| {
            last(p).is_some_and(|o| !o.walks.is_empty())
        });
        view.graft(&viewed).unwrap();
        view.show(view.t + 3_000);
        assert!(view.replay.at(view.t).unwrap().drawn.gone.is_empty());
        let mut seat = fighter.shown_battle(1).unwrap();
        crate::hot_seat::tests::fight(
            &mut seat,
            |s| {
                fighter.serve(s).unwrap();
                std::thread::sleep(Duration::from_millis(1));
                Vec::new()
            },
            crate::hot_seat::tests::strike,
        );
        assert!(fighter.returned(2).unwrap());
        let mut gone = Vec::new();
        for _ in 0..1_000 {
            viewed.waited(1_000).unwrap();
            view.graft(&viewed).unwrap();
            view.show(view.t + 20);
            gone = view.replay.at(view.t).unwrap().drawn.gone.to_vec();
            if !gone.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(gone.len(), 1, "the monster still stands");
        assert!(view.replay.at(view.t).unwrap().drawn.waiting);
    });
}
