//! A decision the game holds open for a seat that comes back (E24 M8 T10, MCL-Q172 (b), design-m8
//! §8.57): its box at the new view's start, answered by its player, as the window does it but without
//! a window. On the installation; skipped without it.

use std::collections::BTreeMap;
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_map_view::engine::OPENED;
use h3_map_view::reach::Hosted;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Action, Rules, Start};
use h3_protocol::wire::game::{Answer, Decision, Pos as WirePos, SkillOffer};
use h3_ui::message::Key;

use super::{MapFile, PEASANTS, fought_online, online_view, peasants};
use crate::hot_seat::tests::{hero, walk};
use crate::paint::{self, Assets, Painter, Setup};
use crate::play::{Kept, Viewed, view_begins, view_due};
use crate::remote::Remote;
use crate::remote::tests::faults::retaken;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::before::close_open;
use crate::window::{Ended, Session as _, opened, wire_answer};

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
    fn new(assets: &'a Assets<'a>, viewed: &Viewed<'_, Remote>, asks: u16) -> Self {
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
            others: true,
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

    /// The level-up open at `t`, its second offer taken and answered as the window answers it: its
    /// level, and whether the view opened another question's box after it.
    fn levels(&mut self, viewed: &mut Viewed<'_, Remote>, t: u32) -> (u8, bool) {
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
        let (record, live) = viewed.record().unwrap();
        let (_, finds) = paint::live_walks(
            &mut self.painter,
            (record, viewed.rules(), live),
            (self.start.hover.as_deref(), &self.opened),
            "Red's view".to_owned(),
        )
        .unwrap();
        let laid = finds.into_iter().find(|f| f.walk == Some(OPENED)).unwrap();
        let after = laid.levels.into_iter().filter(|l| l.level > asked.level);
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
        let (record, live) = viewed.record().unwrap();
        let hover = view.start.hover.as_deref();
        let (_, finds) = paint::live_walks(
            &mut view.painter,
            (record, viewed.rules(), live),
            (hover, &view.opened),
            "Red's view".to_owned(),
        )
        .unwrap();
        let found = finds.into_iter().find(|f| f.walk == Some(OPENED)).unwrap();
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
