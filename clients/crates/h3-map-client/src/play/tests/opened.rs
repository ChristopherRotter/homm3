//! A decision the game holds open for a seat that comes back (E24 M8 T10, MCL-Q172 (b), design-m8
//! §8.57): its box at the new view's start, answered by its player, as the window does it but without
//! a window. On the installation; skipped without it.

use std::collections::BTreeMap;
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_map_view::engine::errands::Errand;
use h3_map_view::engine::{Creatures, OPENED};
use h3_map_view::notice;
use h3_map_view::reach::Hosted;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Action, Found, Rules, Start};
use h3_protocol::wire::game::{
    Answer, ChestChoice, ChoiceKind, Consent, Decision, Pos as WirePos, SkillOffer,
};
use h3_render::Bugs;
use h3_sdl::Key as SdlKey;
use h3_ui::message::Key;

use super::hosted::{BEGAN, EAST, UP, WINDOWS, walked};
use super::town::{Late, Plan, click, key, open_at, told, with_drawn};
use super::{MapFile, PEASANTS, fought_online, online_view, peasants, red_view};
use crate::dialogs::Dialog as _;
use crate::hot_seat::tests::{fight, hero, strike, walk};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::paint::{self, Assets, Painter, Setup};
use crate::play::{Kept, begin, view_begins, view_due};
use crate::remote::Online;
use crate::remote::tests::faults::retaken;
use crate::remote::tests::{rules as host_rules, uploaded_asking, uploaded_pair};
use crate::town_play;
use crate::window::before::close_open;
use crate::window::unseen::{Step, Unseen};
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
        let view = Self::begun(assets, viewed, Some(asks));
        assert_eq!(view.opened.len(), 1);
        view
    }

    /// `viewed`'s view as the window opens it, the box of the hero `asks` at its start where the
    /// game holds a decision then.
    fn begun(assets: &'a Assets<'a>, viewed: &dyn Session, asks: Option<u16>) -> Self {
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
        assert_eq!(hero, asks);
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

    /// What the game of `viewed` holds open that no box asked, asked at `t` as the window asks it
    /// (E24 M7's review, item 3): the report's line, if there was one.
    fn over(&mut self, viewed: &dyn Session, t: u32) -> Result<Option<String>, String> {
        let waits = viewed.waits();
        if !opened::holds(viewed, waits) || !self.replay.settled(t).unwrap() {
            return Ok(None);
        }
        let view = (&mut self.start, &mut self.replay, &self.ids[..]);
        let over = opened::over(
            viewed,
            &mut self.painter,
            view,
            &mut self.opened,
            (t, waits),
        )?;
        Ok(over.map(|(line, _)| line))
    }

    /// The level-up open at `t` answered by its player with its second offer, its next levels as
    /// the window lays them out after it: its hero's key and its level.
    fn second(&mut self, viewed: &mut dyn Session, t: u32) -> (usize, u8) {
        assert!(self.shows(t));
        let open = self.replay.level_open().unwrap();
        assert!(opened::levels(&self.start, open));
        // Its OK is disabled until an offer is chosen: nothing asked, nothing answered.
        self.replay.give(t + 2, Action::BoxKey(Key::Ok));
        self.replay.give(t + 4, Action::BoxKeyUp(Key::Ok));
        self.replay.at(t + 5).unwrap();
        assert_eq!(self.replay.level_asked(), None);
        self.chooses(t, Action::Offer(1));
        let asked = self.replay.level_asked().unwrap();
        assert_eq!((asked.hero, asked.level, asked.offer), (open.0, open.1, 1));
        let held = viewed.held_level().is_some();
        let second = Answer::LevelUp {
            offer: SkillOffer::Second,
        };
        assert_eq!(viewed.answer(1_000, second).unwrap(), None);
        let next = match viewed.held_level() {
            Some((leveled, colour)) => {
                vec![self.painter.defender_level(&leveled, colour).unwrap()]
            }
            None if held => Vec::new(),
            None => {
                let of = opened::leveler(&self.start, &self.ids, &self.opened, asked.hero);
                assert!(of.is_some());
                opened::levels_after(viewed, &mut self.painter, (of, asked.level)).unwrap()
            }
        };
        let host = self.start.host.get_or_insert_default();
        host.levels.push(((asked.hero, asked.level), next.clone()));
        self.replay.add_level(&asked, &next, None);
        open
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
        let more = self.over(viewed, t + 40).unwrap().is_some();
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
        let from = online.leave(RED);
        let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
        viewed.from = from;
        // The view asks it: nothing closed before it.
        let mut lines = Vec::new();
        assert!(!close_open(&mut viewed, 1_000, &mut lines).unwrap());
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
    // loop of the view's start with the host's facts shows the same (the window's check). The same
    // where the game was saved with it open (Blue's save, E24 M8's: a save may be made at any moment)
    // and loaded, whose records hold the round before the save (E24 L8b): its seat's view begins
    // where the game stands as well.
    crate::script::tests::with_assets(|assets| {
        for loaded in [false, true] {
            let name = if loaded {
                "opened-loaded"
            } else {
                "opened-level"
            };
            level_up_open(assets, name, loaded);
        }
    });
}

/// [`a_level_up_open_as_the_view_opens_shows_its_dialog`] of the game `name`, its seat taken again or
/// the game saved and `loaded`.
fn level_up_open(assets: &Assets<'_>, name: &str, loaded: bool) {
    let file = MapFile::with(name, &peasants("[[13, 20]]", 2_100), &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair(name, &file.0, None);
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
    let (mut online, _again) = if loaded {
        drop(online);
        let (online, blue) = host.loaded(name);
        (online, Some(blue))
    } else {
        (retaken(online), None)
    };
    assert!(view_due(&mut online, RED).unwrap().is_none());
    // Neither is in its game's opening: Red walked and fought in the turn that runs (`online_viewed`).
    assert!(!online.opening(RED));
    let from = Some(online.leave(RED).unwrap());
    view_begins(&mut online, RED);
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
    viewed.from = from;
    let mut lines = Vec::new();
    assert!(!close_open(&mut viewed, 1_000, &mut lines).unwrap());
    let open = Decision::LevelUp { level_up };
    assert_eq!(viewed.decision().as_ref(), Some(&open));
    let mut view = View::new(assets, &viewed, ours);
    let first = level_up.level;
    assert_eq!(view.levels(&mut viewed, 1), (first, false));
    assert!(holds(&viewed, ours, level_up.offers[1]));
    assert_eq!(view.levels(&mut viewed, 101), (first + 1, false));
    assert_eq!(viewed.decision(), None);
    assert!(!view.shows(400));
    let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
    let actions = view.replay.actions().clone();
    let mut again = Replay::new(rules, &view.start, actions).unwrap();
    let shown = view.replay.at(400).unwrap();
    assert_eq!(again.at(400).unwrap().drawn, shown.drawn);
    assert_eq!(viewed.end_turn(1_100).unwrap(), Ended::Waits);
}

#[test]
fn a_hidden_battle_s_question_open_as_the_view_opens_is_the_player_s() {
    // E24 M7's review, item 3 (`MCL-STUB-222` lifted): Quick Combat's battle waits for Red's word
    // when a client that kept nothing takes its seat: the question over the map as the game stands,
    // nothing answered before its button; its Cancel fights on to the lone Pikeman's loss, its OK
    // asks the offer, declined: the retreat. The result window over the map, then the view opens
    // again from there. The same in a game saved in the battle and loaded.
    crate::script::tests::with_assets(|assets| {
        let install = crate::files::default_install();
        let tables = h3_battle_client::assets::load(
            &h3_battle_client::assets::clients_dir().join("assets"),
            h3_battle_client::assets::ALL,
        )
        .unwrap();
        let layout = crate::hidden::layout().unwrap();
        let texts = crate::hidden::catalogue(&tables, &install).unwrap();
        let videos = h3_battle_client::videos::Videos::open(&install);
        let sources = (&tables, &layout, &texts, &videos);
        for (name, answers, loaded) in [
            ("unseen-fights", &[false][..], false),
            ("unseen-retreats", &[true, false], false),
            ("unseen-loaded", &[false], true),
        ] {
            let file = MapFile::with(name, &peasants("[[0, 1]]", 50), &[PEASANTS]);
            let (mut online, _blue, host) = uploaded_asking(name, &file.0);
            assert_eq!(online.quick_combat(true), Ok((1, None)));
            let (ours, at) = hero(&online, RED);
            let north = WirePos { y: at.y - 1, ..at };
            assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
            let rules = host_rules();
            let path = PathBuf::from("game 1");
            let mut kept = Kept::default();
            waited(&mut online, (&path, &rules), &mut kept);
            let (mut online, _again) = if loaded {
                drop(online);
                let (online, blue) = host.loaded(name);
                (online, Some(blue))
            } else {
                (retaken(online), None)
            };
            let mut kept = Kept::default();
            waited(&mut online, (&path, &rules), &mut kept);
            let from = online.leave(RED);
            view_begins(&mut online, RED);
            let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
            viewed.from = from;
            assert!(!viewed.waits());
            let mut open = Unseen::of(&viewed).unwrap();
            let mut view = View::begun(assets, &viewed, None);
            let (mut t, mut lines) = (100, Vec::new());
            for &ok in answers {
                let mut asks = || {
                    let shown = (&mut view.painter, &mut view.replay, &mut view.start);
                    open.pass(&mut viewed, sources, shown, (t, 1_000), &mut lines)
                };
                assert_eq!(asks(), Ok(Step::Said), "{name}");
                assert_eq!(asks(), Ok(Step::On), "{name}");
                assert!(viewed.hidden_question().is_some(), "{name}");
                assert!(view.shows(t));
                let said = &view.start.host.as_ref().unwrap().boxes;
                let dialog = &said.last().unwrap().dialog;
                // (Its words are the battle's, found in the record though its start is not.)
                let words = dialog.shown.texts.values();
                assert!(words.into_iter().any(|text| !text.is_empty()), "{name}");
                let key = if ok { Key::Ok } else { Key::Cancel };
                view.replay.give(t + 10, Action::BoxKey(key));
                view.replay.give(t + 20, Action::BoxKeyUp(key));
                t += 100;
                view.replay.at(t).unwrap();
            }
            let mut step = Step::On;
            for _ in 0..600 {
                assert!(viewed.tick(1_000).unwrap());
                let shown = (&mut view.painter, &mut view.replay, &mut view.start);
                step = (open.pass(&mut viewed, sources, shown, (t, 1_000), &mut lines)).unwrap();
                if step != Step::On {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert_eq!(step, Step::Said, "{name}: {lines:?}");
            assert!(view.shows(t), "{name}: the result window");
            view.replay.give(t + 10, Action::BoxKey(Key::Ok));
            view.replay.give(t + 20, Action::BoxKeyUp(Key::Ok));
            t += 100;
            assert!(!view.shows(t), "{name}");
            let shown = (&mut view.painter, &mut view.replay, &mut view.start);
            let left = open.pass(&mut viewed, sources, shown, (t, 1_000), &mut lines);
            assert_eq!(left, Ok(Step::Left), "{name}");
            assert!(viewed.open_battle().is_none() && viewed.hidden_question().is_none());
            let given = |ok: &bool| {
                if *ok {
                    "answered OK"
                } else {
                    "answered Cancel"
                }
            };
            let told: Vec<_> = lines.iter().filter(|l| l.contains("answered")).collect();
            assert!(
                told.iter()
                    .zip(answers)
                    .all(|(l, ok)| l.ends_with(given(ok)))
                    && told.len() == answers.len(),
                "{lines:?}"
            );
            // The next view stands where the game does: Red's hero gone, nothing open.
            viewed.leave();
            let from = viewed.left.take();
            view_begins(&mut online, RED);
            let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
            viewed.from = from;
            assert!(Unseen::of(&viewed).is_none());
            assert!(
                !viewed
                    .view()
                    .unwrap()
                    .adventure
                    .heroes
                    .iter()
                    .any(|h| h.id == ours)
            );
            let _ = View::begun(assets, &viewed, None);
        }
    });
}

/// `online`'s frames read until Red's hidden battle asks its question.
fn waited(online: &mut Online, map: (&std::path::Path, &h3_game::GameRuleset), kept: &mut Kept) {
    let mut viewed = online_view(online, map, (RED, 0), kept);
    for _ in 0..600 {
        assert!(viewed.tick(500).unwrap());
        if viewed.hidden_question().is_some() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("no question");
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
            let from = hot.leave(RED);
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, map, &mut kept);
            viewed.from = from;
            // The view asks it: nothing closed before it.
            let mut lines = Vec::new();
            assert_eq!(close_open(&mut viewed, BEGAN, &mut lines), Ok(false));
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

/// The second skill each level of hero `hero` offered in `viewed`'s record's last events, and
/// whether the hero holds it now.
fn holds(viewed: &dyn Session, hero: u16, skill: u16) -> bool {
    let view = viewed.view().unwrap();
    let heroes = view.heroes.iter().filter(|h| h.id == hero);
    let mut details = heroes.filter_map(|h| h.details.as_ref());
    details.any(|d| d.skills.iter().any(|s| s.skill == skill))
}

/// The hero's step north begun a battle, fought by its player to its win, its map returned to.
fn won(viewed: &mut dyn Session, fight: impl FnOnce(&mut dyn Session)) {
    fight(&mut *viewed);
    assert!(viewed.returned(4_000).unwrap());
}

/// A level-up after a battle the view tells nowhere: asked over the idle map, answered by its player
/// alone, each level's second skill the hero's.
fn no_find_s_level_ups(assets: &Assets<'_>, viewed: &mut dyn Session, ours: u16) {
    let mut view = View::begun(assets, viewed, None);
    assert_eq!(view.over(viewed, 100), Ok(None));
    walk_north(viewed, ours);
    // The map's own state knows of no battle (a plain cut's return).
    let Some(Decision::LevelUp { level_up }) = viewed.decision() else {
        panic!("a level-up open: {:?}", viewed.decision());
    };
    assert!(matches!(viewed.end_turn(4_100), Ok(Ended::Refused(_))));
    let line = view.over(viewed, 200).unwrap().unwrap();
    let level = level_up.level;
    let told = format!("200 ms: the level-up to level {level} the game holds open: its box");
    assert!(line.starts_with(&told), "{line}");
    // Asked once, and still the player's.
    assert_eq!(view.over(viewed, 210), Ok(None));
    assert!(viewed.decision().is_some());
    let index = view.ids.iter().find(|(id, _)| *id == ours).unwrap().1;
    let mut offered = level_up.offers[1];
    let mut t = 220;
    let mut answered = Vec::new();
    loop {
        answered.push(view.second(viewed, t));
        assert!(holds(viewed, ours, offered), "{offered}");
        t += 100;
        let Some(Decision::LevelUp { level_up }) = viewed.decision() else {
            break;
        };
        offered = level_up.offers[1];
    }
    let levels: Vec<_> = (level..).take(answered.len()).map(|l| (index, l)).collect();
    assert_eq!(answered, levels);
    assert!(answered.len() > 1, "{answered:?}");
    assert!(!view.shows(t));
    assert_eq!(view.over(viewed, t), Ok(None));
    // The headless loop of the view's start with the host's facts shows the same.
    let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
    let mut again = Replay::new(rules, &view.start, view.replay.actions().clone()).unwrap();
    let shown = view.replay.at(t).unwrap();
    assert_eq!(again.at(t).unwrap().drawn, shown.drawn);
    assert!(!matches!(viewed.end_turn(5_000), Ok(Ended::Refused(_))));
}

/// The hero `ours` stepped north into its battle, won.
fn walk_north(viewed: &mut dyn Session, ours: u16) {
    let view = viewed.view().unwrap();
    let at = view
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == ours)
        .unwrap()
        .pos;
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(viewed.walk(2_000, ours, vec![north]), Ok(None));
    let (battle, _) = viewed.open_battle().unwrap();
    let mut seat = viewed.battle(3_000, battle).unwrap();
    won(viewed, |s| {
        fight(
            &mut seat,
            |seat| {
                assert!(s.tick(3_500).unwrap());
                let refused = s.serve(seat).unwrap();
                assert!(refused.is_empty(), "{refused:?}");
                if s.online() {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Vec::new()
            },
            strike,
        );
    });
}

#[test]
fn a_level_up_no_find_of_a_battle_asks_is_its_player_s() {
    // E24 M7's review, item 3 (the user, 2026-12-23: a player's choice is always his): Red's hero
    // beats its Peasants and levels up twice, the view told of no find of the battle (`MCL-STUB-22`'s
    // guarded pile, a broken picture): each level's box over the map, no default given.
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("over-level", &peasants("[[13, 20]]", 2_100), &[PEASANTS]);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, _) = hero(&hot, RED);
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        no_find_s_level_ups(assets, &mut viewed, ours);
    });
}

#[test]
fn a_level_up_no_find_of_a_battle_asks_is_its_player_s_over_a_server() {
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("over-online", &peasants("[[13, 20]]", 2_100), &[PEASANTS]);
        let (mut online, _blue, _host) = uploaded_pair("over-online", &file.0, None);
        let (ours, _) = hero(&online, RED);
        let rules = host_rules();
        let path = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&path, &rules), (RED, 0), &mut kept);
        no_find_s_level_ups(assets, &mut viewed, ours);
    });
}

#[test]
fn a_level_up_of_a_hero_off_the_map_and_one_that_cannot_be_laid_out() {
    // A town's garrison hero stands nowhere on the view's map: its level-up over the map all the
    // same, none of the panels' (its key none of the map's heroes'). A box that does not lay out
    // ends play with it told; the decision stays the player's.
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("over-off", &peasants("[[13, 20]]", 1_000), &[PEASANTS]);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, _) = hero(&hot, RED);
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let mut view = View::begun(assets, &viewed, None);
        walk_north(&mut viewed, ours);
        view.ids.clear();
        let before = view.replay.at(100).unwrap().drawn.kingdom.clone();
        assert!(view.over(&viewed, 100).unwrap().is_some());
        // Another hero's level is none of the next of this one's (a town's two at one level).
        let mut next = |of| {
            let after = opened::levels_after(&viewed, &mut view.painter, (of, u8::MAX));
            after.unwrap().len()
        };
        assert_eq!(
            (next(Some(ours)), next(None), next(Some(ours + 1))),
            (1, 1, 0)
        );
        let whose = opened::leveler(&view.start, &view.ids, &view.opened, 0);
        assert_eq!(whose, None);
        let (hero, _) = view.second(&mut viewed, 110);
        assert!(hero > view.replay.heroes().len());
        assert!(!view.shows(300));
        assert_eq!(view.replay.at(300).unwrap().drawn.kingdom, before);
        assert_eq!(viewed.decision(), None);
    });
}

#[test]
fn another_human_s_level_up_no_find_asks_is_its_own_player_s() {
    // Red's hero loses to Blue's, whose hero levels up in Red's turn (`MCL-STUB-19`'s, the battle
    // told by no find): Blue's box in Blue's colours over Red's idle map, answered through Blue's
    // seat, Red's panels as they were.
    crate::script::tests::with_assets(|assets| {
        let rules = h3_battle_client::maps::rules().unwrap();
        let file = MapFile::new("over-held", super::AMBUSH);
        let game = begin(&file.0, None, (4, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, at) = hero(&hot, RED);
        let (theirs, _) = hero(&hot, PlayerId::new(1));
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let mut view = View::begun(assets, &viewed, None);
        let east = WirePos { x: at.x + 1, ..at };
        assert_eq!(viewed.walk(2_000, ours, vec![east]).unwrap(), None);
        let (battle, _) = viewed.open_battle().unwrap();
        let mut seat = viewed.battle(3_000, battle).unwrap();
        won(&mut viewed, |s| {
            fight(
                &mut seat,
                |seat| {
                    assert!(s.serve(seat).unwrap().is_empty());
                    Vec::new()
                },
                strike,
            );
        });
        let (leveled, colour) = viewed.held_level().unwrap();
        assert_eq!((viewed.decision(), colour), (None, 1));
        let before = view.replay.at(100).unwrap().drawn.kingdom.clone();
        let line = view.over(&viewed, 100).unwrap().unwrap();
        assert!(
            line.starts_with("100 ms: colour 1's level-up to level "),
            "{line}"
        );
        let second = u16::from(leveled.up.offers[1].skill);
        let mut t = 110;
        while viewed.held_level().is_some() {
            view.second(&mut viewed, t);
            t += 100;
        }
        let blue = viewed
            .hot
            .seat(PlayerId::new(1))
            .unwrap()
            .view
            .clone()
            .unwrap();
        let mut skills = blue.heroes.iter().filter(|h| h.id == theirs);
        let details = skills.find_map(|h| h.details.as_ref()).unwrap();
        assert!(details.skills.iter().any(|s| s.skill == second));
        assert!(!view.shows(t));
        assert_eq!(view.replay.at(t).unwrap().drawn.kingdom, before);
    });
}

#[test]
fn what_a_won_battle_opens_past_its_find_is_asked() {
    // An event's guards beaten with the hero's army full: its creatures' army dialog; Blue's
    // garrison won: its exchange, after the winner's level-up. Each asked over the idle map as its
    // window, still open until its player closes it.
    let army = "[[13, 9], [0, 1], [2, 1], [4, 1], [6, 1], [8, 1], [10, 1]]";
    let map = |object: &str| {
        format!(
            "size = 36\nterrain = \"grass\"\n\
             heroes = [{{ at = [5, 5], class = 2, experience = 990, map_army = {army} }}, \
             {{ at = [30, 5], class = 5 }}, {{ at = [32, 32], owner = 1 }}]\n\
             view = [0, 0, 0]\nobjects = [{object}]\n"
        )
    };
    let event = map(
        "{ def = \"AVZevnt0.def\", at = [5, 4], guards = { army = [[139, 15]] }, \
         rewards = { creatures = [[12, 2]] } }",
    );
    let garrison = map(
        "{ def = \"AVCgar10.def\", class = 33, at = [6, 4], owner = 1, \
         guards = { army = [[139, 15]] } }",
    );
    for (name, text) in [("over-event", event), ("over-garrison", garrison)] {
        crate::script::tests::with_assets(|assets| {
            with_drawn(&text, name, |drawn, file| {
                let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), drawn.rules).unwrap();
                let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
                let (ours, _) = hero(&hot, RED);
                let mut kept = Kept::default();
                let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
                let mut view = View::begun(assets, &viewed, None);
                walk_north(&mut viewed, ours);
                let mut t = 100;
                assert!(view.over(&viewed, t).unwrap().is_some(), "{name}");
                while matches!(viewed.decision(), Some(Decision::LevelUp { .. })) {
                    view.second(&mut viewed, t + 10);
                    t += 100;
                }
                let decision = viewed.decision().unwrap();
                let window = match name {
                    "over-event" => matches!(decision, Decision::ArmyDialog { mine: None, .. }),
                    _ => matches!(decision, Decision::Exchange { .. }),
                };
                assert!(window, "{name}: {decision:?}");
                // Nowhere to ask it: an error told, nothing answered for the player.
                let hover = view.start.hover.take();
                let why = view.over(&viewed, t).unwrap_err();
                assert!(
                    why.contains("a visit's question the game holds open: no box"),
                    "{why}"
                );
                assert_eq!(viewed.decision().as_ref(), Some(&decision), "{name}");
                view.start.hover = hover;
                let line = view.over(&viewed, t).unwrap().unwrap();
                assert!(
                    line.contains("a visit's question the game holds open"),
                    "{line}"
                );
                assert!(!view.shows(t + 1), "{name}");
                let asked = view.replay.answer_asked().unwrap();
                let walk = view.start.finds[asked.asked.find].walk;
                let mut questions = view.opened.iter().filter(|(w, _)| Some(*w) == walk);
                let nth = usize::from(asked.asked.nth);
                assert_eq!(questions.nth(nth), Some(&(OPENED, decision)), "{name}");
                // Its player's until he closes it.
                assert!(viewed.decision().is_some());
                let closing = notice::closing(&view.opened.last().unwrap().1).unwrap();
                assert_eq!(viewed.answer(BEGAN, closing), Ok(None), "{name}");
                view.replay.add_answer(asked, &Default::default(), &[]);
                assert_eq!(view.over(&viewed, t + 100), Ok(None), "{name}");
                let ended = viewed.end_turn(BEGAN).unwrap();
                assert!(!matches!(ended, Ended::Refused(_)), "{name}: {ended:?}");
            });
        });
    }
}

/// The words of the box on the screen of `view` at `t`.
fn words(view: &mut View<'_>, t: u32) -> String {
    let shown = view.replay.at(t).unwrap();
    let message = shown.drawn.message.as_ref().expect("a box");
    message.shown.texts[&h3_ui::message::TEXT].clone()
}

#[test]
fn a_quest_s_question_over_the_map_has_its_words_and_is_asked_again_when_refused() {
    // R-l9b-1: a savage monster beside a Seer's Hut whose quest Red meets, beaten; the seer's question
    // asked with no find of its visit, its answer refused, asked again: his own words each time, since
    // its yes gives away what he asks.
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2, map_army = [[3, 50], [3, 50], [3, 50]] }, \
        { at = [30, 5], class = 5 }, { at = [32, 32], owner = 1 }]\nview = [0, 0, 0]\n\
        objects = [{ def = \"AVXseer0.def\", at = [6, 4], quest = { player = 0 }, \
        reward = { luck = 1 } }, { def = \"AVWpikx0.def\", at = [4, 5], \
        monster = { count = 10, disposition = 4, never_flees = true } }]\n";
    crate::script::tests::with_assets(|assets| {
        with_drawn(map, "over-quest", |drawn, file| {
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), drawn.rules).unwrap();
            let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
            let (ours, _) = hero(&hot, RED);
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
            let mut view = View::begun(assets, &viewed, None);
            walk_north(&mut viewed, ours);
            let mut t = 100;
            while matches!(viewed.decision(), Some(Decision::LevelUp { .. })) {
                assert!(view.over(&viewed, t).unwrap().is_some());
                view.second(&mut viewed, t + 10);
                t += 100;
            }
            let decision = viewed.decision().unwrap();
            let creatures = Creatures::new(drawn.rules);
            let asking = Errand::asking(&decision, &viewed.view().unwrap(), &creatures);
            let said = asking.and_then(|errand| errand.question(&assets.tables.texts));
            let said = said.expect("the seer's question").text;
            assert!(!said.is_empty());
            for t in [t, t + 100] {
                let line = view.over(&viewed, t).unwrap().unwrap();
                assert!(line.contains("a visit's question"), "{line}");
                assert_eq!(words(&mut view, t + 1), said);
                view.replay.give(t + 10, Action::BoxKey(Key::Ok));
                view.replay.give(t + 20, Action::BoxKeyUp(Key::Ok));
                view.replay.at(t + 30).unwrap();
                // Refused, as the window takes it: the box closed, the decision as it stands.
                let asked = view.replay.answer_asked().unwrap();
                view.replay.add_answer(asked, &Default::default(), &[]);
                assert_eq!(viewed.decision().as_ref(), Some(&decision));
            }
            let accept = Answer::Offer {
                consent: Consent::Accept,
            };
            assert_eq!(viewed.answer(BEGAN, accept), Ok(None));
            assert_eq!(viewed.decision(), None);
            assert_eq!(view.over(&viewed, t + 200), Ok(None));
        });
    });
}

const CHEST: &str = include_str!("../../../../../map/situations/seq-choose-chest.toml");

#[test]
fn a_chest_s_choice_open_as_the_view_opens_is_the_player_s() {
    // E24 M7's review, item 3: the engine takes the chest off the map before its choice, so a new
    // view knows no chest under the hero; its box all the same, its second picture (the experience)
    // the player's, where the gold was given for him.
    reopened(("chest", CHEST, UP), false, |view, s| {
        let Some(Decision::Choice { choice }) = s.decision() else {
            panic!("the chest's choice: {:?}", s.decision());
        };
        let gold = s.view().unwrap().treasury[6];
        assert!(view.shows(1));
        let second = view.replay.map().choice_at(1).unwrap();
        view.chooses(1, Action::Click(second));
        let asked = view.replay.answer_asked().unwrap();
        let answer = wire_answer(&view.opened[0].1, asked.asked.pick, false).unwrap();
        let experience = ChestChoice::Experience;
        assert_eq!(answer, Answer::Chest { choice: experience });
        assert_eq!(s.answer(BEGAN, answer), Ok(None));
        let after = s.view().unwrap();
        assert_eq!(after.treasury[6], gold);
        assert!(matches!(choice.kind, ChoiceKind::Chest { .. }));
    });
}

const LEVELS: &str = include_str!("../../../../../map/town/situations/levels-play.toml");

#[test]
fn a_level_up_the_town_screen_left_open_is_asked_on_the_map() {
    // E24 M7's review, item 3: Fenhollow's visitor's level-up over the town screen, its answer
    // refused (a level that does not lay out leaves it so too): the town screen goes on, closes,
    // the level-up still the player's; the map asks it.
    crate::script::tests::with_assets(|assets| {
        with_drawn(LEVELS, "over-town", |drawn, file| {
            let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), drawn.rules).unwrap();
            let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
            let map = (file.0.as_path(), drawn.rules);
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, map, &mut kept);
            let mut view = View::begun(assets, &viewed, None);
            open_at(drawn, &mut viewed, 1);
            let events = viewed.last_events();
            let Some(Decision::LevelUp { level_up }) = viewed.decision() else {
                panic!("the visitor's level-up: {:?}", viewed.decision());
            };
            let plan = Plan::default();
            plan.answers_refused.set(true);
            let mut late = Late {
                inner: &mut viewed,
                plan: &plan,
            };
            let (chain, kit, halls) = drawn.opened_at(&late, 1, &[]);
            let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
            let at = (0, [233, 470]);
            let mut town =
                town_play::Hosted::open(&chain, kit, given, at, (true, Bugs::Original), &events)
                    .unwrap();
            town.tick(400);
            for now in [500, 600] {
                key(&mut town, now, SdlKey::Return);
                town.tick(now + 50);
            }
            click(&mut town, 700, (351, 413));
            key(&mut town, 750, SdlKey::Return);
            let lines = town.report();
            assert!(
                told(&lines, "shown") && told(&lines, "offer refused"),
                "{lines:?}"
            );
            town.tick(800);
            key(&mut town, 900, SdlKey::Escape);
            let mut now = 900;
            while town.closed().is_none() {
                now += 50;
                assert!(now < 3_000, "{:?}", town.report());
                town.tick(now);
            }
            drop(town);
            let still = matches!(viewed.decision(), Some(Decision::LevelUp { level_up: l })
                if l == level_up);
            assert!(still, "{:?}", viewed.decision());
            assert!(view.over(&viewed, 100).unwrap().is_some());
            view.second(&mut viewed, 110);
            assert!(holds(&viewed, level_up.hero, level_up.offers[1]));
            assert_eq!(view.over(&viewed, 300), Ok(None));
        });
    });
}
