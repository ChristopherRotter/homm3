//! A decision the game holds open for a seat that comes back (E24 M8 T10, MCL-Q172 (b), design-m8
//! §8.57): its box at the new view's start, answered by its player, as the window does it but without
//! a window. On the installation; skipped without it.

use std::collections::BTreeMap;
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_map_view::engine::OPENED;
use h3_map_view::notice;
use h3_map_view::reach::Hosted;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Action, Found, Rules, Start};
use h3_protocol::wire::game::{Answer, Consent, Decision, Pos as WirePos, SkillOffer};
use h3_ui::message::Key;

use super::hosted::{BEGAN, EAST, UP, WINDOWS, walked};
use super::town::with_drawn;
use super::{MapFile, PEASANTS, fought_online, online_view, peasants, red_view};
use crate::hot_seat::tests::{hero, walk};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::paint::{self, Assets, Painter, Setup};
use crate::play::{Kept, begin, view_begins, view_due};
use crate::remote::tests::faults::retaken;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::before::close_open;
use crate::window::{Ended, Session, opened, wire_answer};

const RED: PlayerId = PlayerId::new(0);

/// A view opened on a decision, as the window opens it.
struct View<'a> {
    painter: Painter<'a>,
    start: Start,
    replay: Replay,
    ids: Vec<(u16, usize)>,
    opened: Vec<(usize, Decision)>,
}

impl<'a> View<'a> {
    /// `viewed`'s view with the box of the decision its game holds for the hero `asks`.
    fn new(assets: &'a Assets<'a>, viewed: &dyn Session, asks: u16) -> Self {
        let (record, live) = viewed.record().unwrap();
        let label = "Red's view".to_owned();
        let (setup, ids) = paint::for_live(assets, (record, viewed.rules(), live), label).unwrap();
        let Setup {
            mut painter,
            mut start,
            ..
        } = setup;
        start.live = true;
        start.host = Some(Hosted {
            others: viewed.online(),
            notices: painter.notices().unwrap(),
            ..Hosted::default()
        });
        let mut opened = Vec::new();
        let view = (&mut start, &ids[..]);
        let hero = opened::lay(viewed, &mut painter, view, &mut opened).unwrap();
        assert_eq!(hero, Some(asks));
        assert_eq!(opened.len(), 1);
        let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
        let replay = Replay::new(rules, &start, BTreeMap::new()).unwrap();
        Self {
            painter,
            start,
            replay,
            ids,
            opened,
        }
    }

    /// The box at `t` drawn whole; whether one shows.
    fn shows(&mut self, t: u32) -> bool {
        let change = self.replay.at(t).unwrap();
        (self.painter)
            .screen(&change.drawn, change.buttons, change.cursor)
            .unwrap();
        change.drawn.message.is_some()
    }

    /// The open box's choice `takes` and its OK pressed from `t` on.
    fn chooses(&mut self, t: u32, takes: Action) {
        self.replay.at(t).unwrap();
        self.replay.give(t + 10, takes);
        self.replay.give(t + 20, Action::BoxKey(Key::Ok));
        self.replay.give(t + 30, Action::BoxKeyUp(Key::Ok));
        self.replay.at(t + 40).unwrap();
    }

    /// The decision's find as the record of `viewed` lays it out now.
    fn laid(&mut self, viewed: &dyn Session) -> Found {
        let (record, live) = viewed.record().unwrap();
        let (_, finds) = paint::live_walks(
            &mut self.painter,
            (record, viewed.rules(), live),
            (self.start.hover.as_deref(), &self.opened),
            "Red's view".to_owned(),
        )
        .unwrap();
        finds.into_iter().find(|f| f.walk == Some(OPENED)).unwrap()
    }

    /// The level-up open at `t`, its second offer taken and answered as the window answers it: its
    /// level, and whether the view opened another question's box after it.
    fn levels(&mut self, viewed: &mut dyn Session, t: u32) -> (u8, bool) {
        assert!(self.shows(t));
        let open = self.replay.level_open().unwrap();
        self.chooses(t, Action::Offer(1));
        let asked = self.replay.level_asked().unwrap();
        assert_eq!((asked.hero, asked.level, asked.offer), (open.0, open.1, 1));
        let second = Answer::LevelUp {
            offer: SkillOffer::Second,
        };
        assert_eq!(viewed.answer(1_000, second).unwrap(), None);
        // The levels after it, as the record lays them out now.
        let after = self
            .laid(viewed)
            .levels
            .into_iter()
            .filter(|l| l.level > asked.level);
        let next: Vec<_> = after.collect();
        let host = self.start.host.get_or_insert_default();
        host.levels.push(((asked.hero, asked.level), next.clone()));
        self.replay.add_level(&asked, &next, None);
        let view = (&mut self.start, &mut self.replay);
        let level = (t + 40, asked.hero, asked.level);
        let more =
            opened::after_level(viewed, &mut self.painter, view, &mut self.opened, level).unwrap();
        (asked.level, more)
    }
}

#[test]
fn a_school_s_choice_open_as_the_view_opens_shows_its_box_and_the_player_chooses() {
    let war = "AVSwar20.def 100111110000111110011111111111111111111111111111 \
        010000000000000000000000000000000000000000000000 111111111 011111111 107 0 0 0";
    let map = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [12, 12], class = 2 }, { at = [5, 5], class = 2 }, \
         { at = [32, 32], owner = 1 }]\n\
         view = [0, 0, 0]\nobjects = [{ def = \"AVSwar20.def\", at = [6, 4] }]\n";
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("opened-school", map, &[war]);
        let (mut online, _blue, _host) = uploaded_pair("opened-school", &file.0, None);
        // The hero south of the School, not the kingdom's first.
        let view = online.seat(RED).unwrap().view.clone().unwrap();
        let school = WirePos {
            x: 5,
            y: 5,
            level: 0,
        };
        let mut heroes = view.adventure.heroes.iter();
        let ours = heroes.find(|h| h.pos == school).unwrap().id;
        let north = WirePos { y: 4, ..school };
        assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
        let mut online = retaken(online);
        let rules = host_rules();
        let path = PathBuf::from("game 1");
        let mut kept = Kept::default();
        // Where the seat stands, as a client that kept only its token opens it.
        let from = online.leave(RED, Vec::new());
        let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
        viewed.from = from;
        // The view asks it: nothing closed before it.
        let mut lines = Vec::new();
        assert!(!close_open(&mut viewed, (1_000, false), &mut lines).unwrap());
        assert!(lines.is_empty() && viewed.decision().is_some());
        let gold = viewed.view().unwrap().treasury[6];
        let mut view = View::new(assets, &viewed, ours);
        // Its hero selected, the view on it, the School's box over the map at once.
        assert!(!view.shows(0));
        assert!(view.shows(1));
        let index = view.ids.iter().find(|(id, _)| *id == ours).unwrap().1;
        assert_eq!(view.start.index, Some(index));
        // Its second skill's picture: the School's answer, its price paid, the box gone.
        let second = view.replay.map().choice_at(1).unwrap();
        view.chooses(1, Action::Click(second));
        let asked = view.replay.answer_asked().unwrap();
        let answer = wire_answer(&view.opened[0].1, asked.asked.pick, false).unwrap();
        assert_eq!(viewed.answer(1_000, answer).unwrap(), None);
        assert_eq!(viewed.decision(), None);
        let found = view.laid(&viewed);
        let shown = found.ask.unwrap().second.unwrap();
        view.replay.add_answer(asked, &shown, &found.levels);
        assert!(!view.shows(200));
        let paid = u32::try_from(view.replay.at(200).unwrap().drawn.kingdom.resources[6]).unwrap();
        assert_eq!(viewed.view().unwrap().treasury[6], gold - 1_000);
        assert_eq!(paid, gold - 1_000);
        assert_eq!(viewed.end_turn(1_100).unwrap(), Ended::Waits);
    });
}

#[test]
fn a_level_up_open_as_the_view_opens_shows_its_dialog() {
    // Red's hero beats its Peasants and levels up twice; a client that kept nothing: the first
    // dialog at its view's start, the second at its close, their second offers taken; the headless
    // loop of the view's start with the host's facts shows the same (the window's check).
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("opened-level", &peasants("[[13, 20]]", 2_100), &[PEASANTS]);
        let (mut online, _blue, _host) = uploaded_pair("opened-level", &file.0, None);
        let (ours, at) = hero(&online, RED);
        let north = WirePos { y: at.y - 1, ..at };
        assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
        let rules = host_rules();
        let path = PathBuf::from("game 1");
        {
            let mut kept = Kept::default();
            let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
            let (battle, _) = viewed.open_battle().unwrap();
            let mut seat = viewed.battle(1_000, battle).unwrap();
            fought_online(&mut viewed, &mut seat, 1_000);
            assert!(viewed.returned(2_000).unwrap());
        }
        let Some(Decision::LevelUp { level_up }) = online.decision(RED) else {
            panic!("a level-up open: {:?}", online.decision(RED));
        };
        let mut online = retaken(online);
        assert!(view_due(&mut online, RED).unwrap().is_none());
        let from = online.leave(RED, Vec::new());
        view_begins(&mut online, RED);
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
        viewed.from = from;
        let mut lines = Vec::new();
        assert!(!close_open(&mut viewed, (1_000, false), &mut lines).unwrap());
        let mut view = View::new(assets, &viewed, ours);
        let first = level_up.level;
        assert_eq!(view.levels(&mut viewed, 1), (first, false));
        assert_eq!(view.levels(&mut viewed, 101), (first + 1, false));
        assert_eq!(viewed.decision(), None);
        assert!(!view.shows(400));
        let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
        let actions = view.replay.actions().clone();
        let mut again = Replay::new(rules, &view.start, actions).unwrap();
        let shown = view.replay.at(400).unwrap();
        assert_eq!(again.at(400).unwrap().drawn, shown.drawn);
        assert_eq!(viewed.end_turn(1_100).unwrap(), Ended::Waits);
    });
}

/// An own mine's Leave Guards dialog and a joined group's, which [`WINDOWS`] does not list; a
/// Shipyard's boat, a dialog of the map's own.
const GUARDS: &str = include_str!("../../../../../map/army/army-guards.toml");
const JOINED: &str = include_str!("../../../../../map/army/army-room.toml");
const SHIPYARD: &str = include_str!("../../../../../map/situations/seq-shipyard.toml");

/// `test` on the situation `text`'s view (its map written as `name`) of a hot seat's Red whose first
/// hero stepped by `step` onto its object, its first question accepted if `accepts`: opened with the
/// decision open, where the game stands; nothing without the installation.
fn reopened(
    (name, text, step): (&str, &str, Option<[i32; 2]>),
    accepts: bool,
    test: impl FnOnce(&mut View<'_>, &mut dyn Session),
) {
    crate::script::tests::with_assets(|assets| {
        with_drawn(text, &format!("reopened-{name}"), |drawn, file| {
            let game = begin(&file.0, None, (4, UNLIMITED), drawn.rules).unwrap();
            let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
            let map = (file.0.as_path(), drawn.rules);
            let mut kept = Kept::default();
            let mut first = red_view(&mut hot, map, &mut kept);
            let hero = walked(&mut first, step);
            if accepts && matches!(first.decision(), Some(Decision::Offer { .. })) {
                let consent = Consent::Accept;
                assert_eq!(first.answer(BEGAN, Answer::Offer { consent }), Ok(None));
            }
            let from = hot.leave(RED, Vec::new());
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, map, &mut kept);
            viewed.from = from;
            // The view asks it: nothing closed before it.
            let mut lines = Vec::new();
            assert_eq!(
                close_open(&mut viewed, (BEGAN, false), &mut lines),
                Ok(false)
            );
            assert!(viewed.decision().is_some() && lines.is_empty(), "{name}");
            let mut view = View::new(assets, &viewed, hero);
            test(&mut view, &mut viewed);
        });
    });
}

#[test]
fn every_window_s_decision_open_as_the_view_opens_asks_the_window_again() {
    // Every window a hero's visit opens (E24 M6's): the garrison's, a dwelling's hire, the meeting,
    // the University, the Tavern, the markets, the Hill Fort, the Altar, a mine's guards and a
    // joined group. No box: the host's window asked at the view's first millisecond, by the same
    // question as after a walk; closed, the map goes on.
    let hosted = WINDOWS.iter().filter(|h| h.step.is_some());
    let hosted = hosted.map(|h| (h.name, h.text, h.step));
    for case in hosted.chain([("mine", GUARDS, UP), ("joined", JOINED, EAST)]) {
        let name = case.0;
        reopened(case, true, |view, s| {
            let decision = s.decision().unwrap();
            assert!(!view.shows(1), "{name}");
            let asked = view.replay.answer_asked().unwrap();
            let key = asked.asked;
            assert_eq!(view.start.finds[key.find].walk, Some(OPENED), "{name}");
            assert_eq!(
                view.opened[usize::from(key.nth)],
                (OPENED, decision),
                "{name}"
            );
            // Its window closed with the engine's own closing answer.
            let closing = notice::closing(&view.opened[0].1).unwrap();
            assert_eq!(s.answer(BEGAN, closing), Ok(None), "{name}");
            assert_eq!(s.decision(), None, "{name}");
            let found = view.laid(s);
            let shown = found.ask.and_then(|q| q.yes).unwrap_or_default();
            view.replay.add_answer(asked, &shown, &found.levels);
            assert!(!view.shows(100), "{name}");
            assert_eq!(view.replay.answer_asked(), None, "{name}");
            let ended = s.end_turn(BEGAN).unwrap();
            assert!(!matches!(ended, Ended::Refused(_)), "{name}: {ended:?}");
        });
    }
}

#[test]
fn a_shipyard_s_offer_open_as_the_view_opens_shows_its_boat_dialog() {
    reopened(("shipyard", SHIPYARD, UP), false, |view, _| {
        assert!(!view.shows(1));
        let change = view.replay.at(1).unwrap();
        assert!(change.drawn.shipyard.is_some());
        assert_eq!(view.replay.answer_asked(), None);
    });
}
