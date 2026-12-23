//! The eliminations and the game's end in each view over the wire, and in a hot seat (E24 M8 T8b,
//! design-m8 §8.50 steps b2 to b4): what each view is told, by its session's calls as the window
//! makes them ([`crate::leaving`]), when it ends, and how play then ends.

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::{Linked, Said};
use h3_map_view::ending::Fact;
use h3_protocol::wire::game::{
    Answer, DefeatReason, EndReason, GameCommand, GameReject, GameResult, MarketAnswer,
    Pos as WirePos,
};

use super::{CASTLE, MapFile, links, online_view};
use crate::dialogs::Closed;
use crate::hot_seat::HotSeat;
use crate::hot_seat::tests::{hero, strike};
use crate::leaving::Leaving;
use crate::play::{self, End, Kept, Over, Viewed};
use crate::remote::tests::{rules as host_rules, uploaded_pair, uploaded_three};
use crate::remote::{Gone, Online};
use crate::window::{Ended, KeptMessage, Session as _};

/// Red's two Angels three tiles west of Blue's five Pikemen, Red with a town and Blue with none:
/// Blue is out of the game with its hero. `purple`: a third player far off, with a town.
fn end_map(purple: bool) -> String {
    let (hero, town) = if purple {
        (
            ", { at = [30, 30], owner = 2, map_army = [[0, 5]] }",
            ", { at = [31, 12], faction = 0, owner = 2, buildings = \"fort\" }",
        )
    } else {
        ("", "")
    };
    format!(
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{{ at = [5, 5], class = 2, map_army = [[12, 2]] }}, \
         {{ at = [8, 5], owner = 1, map_army = [[0, 5]] }}{hero}]\n\
         towns = [{{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }}{town}]\n\
         view = [0, 0, 0]\n"
    )
}

/// `seat`'s frames read until `until` holds (a few seconds at most).
fn listened(seat: &mut Online, until: impl Fn(&Online) -> bool) {
    for _ in 0..500 {
        seat.listen().unwrap();
        if until(seat) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the seat was not told");
}

/// `seat`'s first observation come.
pub(super) fn seen(seat: &mut Online) {
    let me = seat.host().player();
    listened(seat, |s| s.seat(me).is_some_and(|s| s.view.is_some()));
}

/// The kept of a view that begins now: what its seat was told before is its past.
pub(super) fn kept(seat: &Online) -> Kept {
    let me = seat.host().player();
    let own = seat.seat(me).unwrap();
    let mut kept = Kept::default();
    kept.standing.begin(me.raw(), own.told(), own.view.as_ref());
    kept
}

/// A pass of `viewed`'s side of its battle `seat`, its turn struck: whether the seat saw the end.
fn side_pass(viewed: &mut Viewed<'_, crate::remote::Remote>, seat: &mut GameSeat) -> bool {
    assert!(viewed.serve(seat).unwrap().is_empty());
    seat.poll(0).unwrap();
    if let Some((legal, _)) = seat.turn() {
        let command = strike(legal);
        seat.send(command).unwrap();
    }
    seat.over()
}

/// Both sides' passes of their battle until both saw its end.
fn fought(mut red: impl FnMut() -> bool, mut blue: impl FnMut() -> bool) {
    for _ in 0..4_000 {
        if [red(), blue()] == [true, true] {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the battle did not end");
}

/// `viewed` waiting at `now` until `until` holds, what is told grafted on meanwhile.
fn waited(
    viewed: &mut Viewed<'_, crate::remote::Remote>,
    now: u64,
    until: impl Fn(&Viewed<'_, crate::remote::Remote>) -> bool,
) {
    for _ in 0..1_000 {
        if until(viewed) {
            return;
        }
        assert_ne!(viewed.waited(now).unwrap(), Ended::Left);
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the waiting view was not told");
}

const OUT: DefeatReason = DefeatReason::NoHeroNoTown;

#[test]
fn a_conquest_in_the_winner_s_own_turn_ends_both_views_after_what_they_were_told() {
    // Red (a minute's turn) beats Blue's last hero, Blue holding no town: Blue is out, the game
    // over. Red's view lives on after its battle for Blue's box and the end's, no expiry shown
    // though its turn passed; Blue's waiting view the same.
    let file = MapFile::with("online-end", &end_map(false), &[CASTLE]);
    let (mut online, blue, host) = uploaded_pair("online-end", &file.0, Some(60_000));
    host.elapse(1, 0);
    let mut blue = blue.seated();
    seen(&mut blue);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
    let (ours, at) = hero(&online, red_p);
    let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
    let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
    let mut loser = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
    assert!(red.tick(1_000).unwrap() && loser.tick(1_000).unwrap());
    assert_eq!((red.told(false), red.leaving()), (vec![], None));
    let path = (1..=3).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(red.walk(2_000, ours, path).unwrap(), None);
    let mut red_seat = red.shown_battle(2_000).unwrap();
    waited(&mut loser, 2_000, |v| v.hot.fighting() == Some(blue_p));
    let mut blue_seat = loser.shown_battle(2_000).unwrap();
    fought(
        || side_pass(&mut red, &mut red_seat),
        || side_pass(&mut loser, &mut blue_seat),
    );
    // Red's return: the view goes on, its commands refused, no expiry.
    assert!(red.returned(3_000).unwrap());
    assert!(red.tick(3_000).unwrap());
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    let out = Fact::Defeated {
        player: 1,
        why: OUT,
    };
    assert_eq!(red.told(false), std::slice::from_ref(&out));
    assert_eq!(red.told(false), []);
    assert_eq!(red.leaving(), Some(Leaving::Over(result)));
    let refused = red.walk(3_000, ours, vec![at]).unwrap();
    assert_eq!(refused.as_deref(), Some("the game is over"));
    assert_eq!(red.end_turn(3_000).unwrap(), Ended::Over);
    host.elapse(1, 90_000);
    assert!(red.tick(90_000).unwrap());
    // Blue's: told once what came was given to its view; a box or a screen of its own closed.
    assert!(loser.returned(3_000).unwrap());
    waited(&mut loser, 3_000, |v| v.leaving().is_some());
    assert_eq!(loser.kept(3_000).unwrap(), Some(KeptMessage::End));
    assert_eq!(loser.told(false), [out]);
    assert_eq!(loser.leaving(), Some(Leaving::Over(result)));
    assert_eq!(loser.waited(3_000).unwrap(), Ended::Waits);
    drop((red, loser));
    // How play ends for each: won with its score, lost without one.
    let ends = [(&online, red_p, true), (&blue, blue_p, false)];
    for (seat, player, won) in ends {
        let (_, end) = play::without_turn(seat, Some(player));
        let End::Over(over) = end else {
            panic!("{end:?}");
        };
        let expected = Over {
            result,
            won,
            day: 1,
            score: over.score,
        };
        assert_eq!((over, over.score.is_some()), (expected, won));
    }
    // An ended game takes no resignation; both records are the server's.
    let over = Some(GameReject::GameOver {});
    assert_eq!(online.host().resign().unwrap(), over);
    for seat in [&mut online, &mut blue] {
        crate::connect::checked(seat, &mut Vec::new()).unwrap();
    }
}

#[test]
fn a_seat_out_of_a_game_that_goes_on_leaves_it_and_the_others_play_on() {
    // Three humans: Red beats Blue's last hero; the game goes on with Purple. Blue's view ends,
    // Red's turn runs on; Purple is told both Blue's defeat and, after it, Red's leaving.
    let file = MapFile::with("online-three", &end_map(true), &[CASTLE]);
    let (mut online, [blue, purple], _host) = uploaded_three("online-three", &file.0);
    let (mut blue, mut purple) = (blue.seated(), purple.seated());
    seen(&mut blue);
    seen(&mut purple);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let [red_p, blue_p, purple_p] = [0, 1, 2].map(PlayerId::new);
    let (ours, at) = hero(&online, red_p);
    let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
    let mut kept_purple = kept(&purple);
    let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
    let mut loser = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
    let mut third = online_view(&mut purple, (&map, &rules), (purple_p, 2), &mut kept_purple);
    assert_eq!(third.heard(), []);
    let path = (1..=3).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(red.walk(1_000, ours, path).unwrap(), None);
    let mut red_seat = red.shown_battle(1_000).unwrap();
    waited(&mut loser, 1_000, |v| v.hot.fighting() == Some(blue_p));
    let mut blue_seat = loser.shown_battle(1_000).unwrap();
    fought(
        || side_pass(&mut red, &mut red_seat),
        || side_pass(&mut loser, &mut blue_seat),
    );
    assert!(red.returned(2_000).unwrap());
    let out = Fact::Defeated {
        player: 1,
        why: OUT,
    };
    assert_eq!((red.told(false), red.leaving()), (vec![out.clone()], None));
    assert!(loser.returned(2_000).unwrap());
    waited(&mut loser, 2_000, |v| v.leaving().is_some());
    assert_eq!(loser.told(false), std::slice::from_ref(&out));
    assert_eq!(loser.leaving(), Some(Leaving::Eliminated));
    assert_eq!(loser.end_turn(2_000).unwrap(), Ended::Over);
    waited(&mut third, 2_000, |v| {
        v.told == v.told_now() && v.players()[1].defeated.is_some()
    });
    assert_eq!((third.told(false), third.leaving()), (vec![out], None));
    // Red resigns by the host's dialog's way: Purple reads who left; a battle's log would too.
    drop((red, loser));
    assert_eq!(online.host().resign().unwrap(), None);
    // The host's role is Purple's then (Blue is out): told after the leaving.
    let mut heard = Vec::new();
    for _ in 0..1_000 {
        assert_ne!(third.waited(3_000).unwrap(), Ended::Left);
        heard.extend(third.heard());
        if heard.contains(&Said::Link(Linked::Hosts)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let told = [Linked::Left(0), Linked::Hosts].map(Said::Link);
    assert_eq!(heard, told);
    assert_eq!(links(&mut third), []);
}

#[test]
fn a_server_s_seat_asks_to_stop_is_given_up_by_the_dialogs_and_its_host_stops_the_game() {
    // Step b5: Blue, waiting in Red's turn, asks to stop for another day (MCL-Q148), told in Red's
    // chat; its Main Menu gives the seat up (MCL-Q149), told too; Red, the host, stops the game.
    let file = MapFile::with("online-stop", &end_map(true), &[CASTLE]);
    let (mut online, [blue, purple], _host) = uploaded_three("online-stop", &file.0);
    let (mut blue, mut purple) = (blue.seated(), purple.seated());
    seen(&mut blue);
    seen(&mut purple);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let [red_p, blue_p] = [0, 1].map(PlayerId::new);
    let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
    let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
    let mut other = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
    assert_eq!((red.heard(), other.heard()), (vec![], vec![]));
    assert_eq!(other.stop().unwrap(), "asked its host");
    assert_eq!(other.stop().unwrap(), "refused: AlreadyAsked");
    let link = |k| Said::Link(k);
    let mut said = Vec::new();
    let mut until = |red: &mut Viewed<'_, crate::remote::Remote>, line: Said| {
        for _ in 0..500 {
            assert!(red.tick(1_000).unwrap());
            said.extend(red.heard());
            if said.contains(&line) {
                return said.clone();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("Red was not told {line:?}: {said:?}");
    };
    until(&mut red, link(Linked::Asked(1)));
    // Return leaves nothing; Main Menu the seat, its view's end then its session's.
    assert_eq!(other.dialog_closed(Closed::Return).unwrap(), None);
    let left = other.dialog_closed(Closed::MainMenu).unwrap();
    assert_eq!(left, Some(End::MainMenu));
    assert_eq!(other.dialog_closed(Closed::Quit).unwrap(), Some(End::Quit));
    drop(other);
    assert_eq!(blue.gone(), Some(&Gone::HandedOver));
    let told = until(&mut red, link(Linked::Left(1)));
    assert_eq!(told, [link(Linked::Asked(1)), link(Linked::Left(1))]);
    assert_eq!(red.leaving(), None);
    assert_eq!(red.stop().unwrap(), "the game paused");
    drop(red);
    assert_eq!(online.gone(), Some(&Gone::Paused));
    assert!(online.listen().is_err());
}

/// A hot seat's view of Red on `file`, its hero walked `path` east onto Blue's at the host's 1 ms and
/// their battle fought by both sides, returned; what `then` finds.
fn seat_fought(
    file: &MapFile,
    then: impl FnOnce(&mut Viewed<'_, crate::host::Local<'_>>, u16),
) -> HotSeatEnd {
    let rules = host_rules();
    let game = play::begin(&file.0, None, (1, 10), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let red_p = PlayerId::new(0);
    let (ours, at) = hero(&hot, red_p);
    let mut kept = Kept::default();
    for seat in hot.seats() {
        let own = (seat.player.raw(), seat.told(), seat.view.as_ref());
        kept.standing.begin(own.0, own.1, own.2);
    }
    let mut viewed = super::viewed(&mut hot, (&game, &rules), red_p, None, &mut kept);
    assert!(viewed.tick(0).unwrap());
    let path = (1..=3).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(viewed.walk(1, ours, path).unwrap(), None);
    let mut seat = viewed.shown_battle(1).unwrap();
    crate::hot_seat::tests::fight(
        &mut seat,
        |s| {
            viewed.serve(s).unwrap();
            Vec::new()
        },
        strike,
    );
    assert!(viewed.returned(2).unwrap() && viewed.tick(3).unwrap());
    then(&mut viewed, ours);
    let left = kept.facts.clone();
    HotSeatEnd {
        end: play::without_turn(&hot, Some(red_p)).1,
        turn: hot.turn(),
        left,
    }
}

/// What a hot seat's view left behind.
struct HotSeatEnd {
    end: End,
    turn: Option<PlayerId>,
    left: Vec<Fact>,
}

#[test]
fn a_hot_seat_s_conquest_is_told_over_the_winner_s_map() {
    let file = MapFile::with("seat-end", &end_map(false), &[CASTLE]);
    let left = seat_fought(&file, |viewed, _| {
        let out = Fact::Defeated {
            player: 1,
            why: OUT,
        };
        assert_eq!(viewed.told(false), [out]);
        assert!(matches!(viewed.leaving(), Some(Leaving::Over(_))));
        let refused = viewed.manage(3, GameCommand::EndTurn {}).unwrap();
        assert_eq!(refused.as_deref(), Some("the game is over"));
        assert_eq!(viewed.end_turn(4).unwrap(), Ended::Over);
    });
    assert_eq!((left.turn, left.left), (None, vec![]));
    let End::Over(over) = left.end else {
        panic!("{:?}", left.end);
    };
    assert!(over.won && over.score.is_some());
}

#[test]
fn a_hot_seat_s_human_out_in_its_own_turn_leaves_its_map_by_its_end_turn() {
    // `ADV-QUIRK-62`: Red, with no town, loses its last hero to Blue in its own turn; the engine
    // passes the turn on at once, Red's map stays until its End Turn. Purple plays on too.
    let map = end_map(true)
        .replace("map_army = [[12, 2]]", "map_army = [[0, 1]]")
        .replace("map_army = [[0, 5]] }, {", "map_army = [[12, 20]] }, {")
        .replace("faction = 0, owner = 0", "faction = 0, owner = 1");
    let file = MapFile::with("seat-out", &map, &[CASTLE]);
    let left = seat_fought(&file, |viewed, ours| {
        let out = Fact::Defeated {
            player: 0,
            why: OUT,
        };
        assert_eq!(viewed.told(false), [out]);
        assert_eq!(viewed.leaving(), Some(Leaving::Out));
        let refused = viewed.revisit(3, ours).unwrap();
        assert_eq!(refused.as_deref(), Some("the player is out of the game"));
        assert_eq!(viewed.end_turn(4).unwrap(), Ended::Left);
        assert_eq!(viewed.told(true), []);
    });
    assert_eq!(left.turn, Some(PlayerId::new(1)));
    assert_eq!((left.end, left.left), (End::MainMenu, vec![]));
}

#[test]
fn a_last_town_s_loss_is_told_at_the_viewer_s_own_end_turn() {
    // Red starts without a town: warned as its first turn ends (GENRLTXT 7 before the turn's
    // change), its seven days told at its next turn's start by that turn (ArrayTxt 128). Purple,
    // without one too, is found so in Red's turn: no warning (`ADV-QUIRK-59`), its days alone,
    // seven until its own turn ends.
    let map = end_map(true)
        .replace("faction = 0, owner = 0", "faction = 0, owner = 1")
        .replace("faction = 0, owner = 2", "faction = 0, owner = 1");
    let file = MapFile::with("seat-days", &map, &[CASTLE]);
    let rules = host_rules();
    let game = play::begin(&file.0, None, (1, 10), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut kept = Kept::default();
    for seat in hot.seats() {
        let own = (seat.player.raw(), seat.told(), seat.view.as_ref());
        kept.standing.begin(own.0, own.1, own.2);
    }
    let mut facts = Vec::new();
    let mut days = Vec::new();
    for turn in [0, 1, 2, 0] {
        let player = PlayerId::new(turn);
        assert_eq!(hot.turn(), Some(player));
        let mut viewed = super::viewed(&mut hot, (&game, &rules), player, None, &mut kept);
        assert!(viewed.tick(0).unwrap());
        let (record, live) = viewed.record().unwrap();
        let loaded = h3_map_view::engine::live(record, &rules, live).unwrap();
        let first = loaded.first().unwrap();
        let told = h3_map_view::art::told::ToldArt::of(&first.adventure).unwrap();
        let art = h3_map_view::engine::Art::Told(&told);
        let played = h3_map_view::engine::played(&loaded, art, &rules, &[]).unwrap();
        days.push(played.left.iter().map(|&(_, d)| d).collect::<Vec<_>>());
        let before = viewed.told(false);
        assert_eq!(viewed.end_turn(1).unwrap(), Ended::Left);
        facts.push((before, viewed.told(true)));
    }
    let warned = vec![Fact::TownLost { ended: true }];
    let none = || (vec![], vec![]);
    assert_eq!(facts, [(vec![], warned), none(), none(), none()]);
    assert_eq!(days, [vec![], vec![], vec![7], vec![6]]);
}

/// Red's hero beside a Trading Post, Blue's and Red's towns and heroes far off.
pub(super) const POST_MAP: &str = "size = 36\nterrain = \"grass\"\n\
     heroes = [{ at = [11, 10], class = 2 }, { at = [30, 30], owner = 1 }]\n\
     towns = [{ at = [25, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
     { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
     objects = [{ def = \"AVXpost0.def\", at = [11, 9] }]\nview = [0, 0, 0]\n";

/// Red's gifts to Blue at the post: 500 gold, then two wood.
pub(super) fn sent(red: &mut dyn crate::window::Session, ours: u16, at: WirePos) {
    let path = vec![WirePos { y: at.y - 1, ..at }];
    assert_eq!(red.walk(1, ours, path).unwrap(), None);
    for (resource, amount) in [(6, 500), (0, 2)] {
        let answer = MarketAnswer::Transfer {
            resource,
            amount,
            to: 1,
        };
        assert_eq!(red.answer(1, Answer::Market { answer }).unwrap(), None);
    }
}

// E24 M6 T9 (design-m6 §6.60): `market_transfer_proc` 0x5ED610's message 1074.
#[test]
fn resources_sent_are_told_the_receiver_as_it_waits_over_a_server() {
    let post = format!(
        "AVXpost0.def 0{} 1{} 111111111 000000001 221 0 4 0",
        "1".repeat(47),
        "0".repeat(47)
    );
    let file = MapFile::with("gift", POST_MAP, &[&post, CASTLE]);
    let gift = |resource, amount| Fact::Sent {
        from: 0,
        gifts: vec![(resource, amount)],
    };
    let map = PathBuf::from("game 1");
    let rules = host_rules();
    let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
    let (mut online, blue, _host) = uploaded_pair("gift", &file.0, None);
    let mut blue = blue.seated();
    seen(&mut blue);
    let (ours, at) = hero(&online, red_p);
    let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
    let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
    let mut other = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
    assert!(red.tick(0).unwrap() && other.tick(0).unwrap());
    sent(&mut red, ours, at);
    assert_eq!(red.told(false), []);
    let mut told = Vec::new();
    for _ in 0..1_000 {
        other.waited(2).unwrap();
        told.extend(other.told(false));
        if told.len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(told, [gift(6, 500), gift(0, 2)]);
}
