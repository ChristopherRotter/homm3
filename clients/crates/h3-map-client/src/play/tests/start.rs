//! A new game's artifact bonus's combination asked in play (E24 M6, design-m6 §6.70; MCL-Q265, the
//! user 2026-12-23): first thing in each human's own first turn, as the window sets its view up but
//! without a window. On `clients/map/start/start.toml`'s map: Red's hero and Blue's each wearing two
//! of the Elixir of Life's (131) three parts, each bonus the third.

use std::collections::BTreeMap;
use std::path::Path;

use h3_contracts::PlayerId;
use h3_game::{BonusChoice, GameRuleset};
use h3_map_view::reach::Hosted;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Action, Events, Rules, Start};
use h3_protocol::wire::game::GameCommand;
use h3_ui::message::{Key, MessageBox, YES};

use super::{CASTLE, MapFile, PEASANTS, online_view, red_view};
use crate::gain_play::Gains;
use crate::hot_seat::{self, HotSeat};
use crate::paint::{self, Assets, Seated};
use crate::play::{Kept, begin};
use crate::remote::Online;
use crate::script::tests::with_assets;
use crate::start_gain;
use crate::window::{self, Session, grafted};

const START: &str = include_str!("../../../../../map/start/start.toml");

/// A seat of a server's game as play begins with it (`online_viewed`'s): what its start asks.
pub(crate) struct Begun(Kept);

impl Begun {
    pub(crate) fn of(online: &mut Online, rules: &GameRuleset) -> Self {
        Self(Kept {
            asks: start_gain::of_seat(online, rules, false),
            ..Kept::default()
        })
    }

    /// The hero and the combination its view asks about.
    pub(crate) fn asks(&mut self, online: &mut Online, rules: &GameRuleset) -> Option<(u16, u32)> {
        let player = online.host().player();
        let viewed = online_view(online, (Path::new("asks"), rules), (player, 0), &mut self.0);
        viewed.start_asks().map(|asked| (asked.hero, asked.whole))
    }

    /// Its yes in the view, as the window plays it: the lines told.
    pub(crate) fn yes(&mut self, online: &mut Online, rules: &GameRuleset) -> Vec<String> {
        let player = online.host().player();
        let mut viewed = online_view(online, (Path::new("yes"), rules), (player, 0), &mut self.0);
        answered(&mut viewed)
    }

    /// The boxes of its view's start, on the installation (nothing without it): over the map as it
    /// opens, and before each of its turns' start's redraws.
    pub(crate) fn boxes(
        &mut self,
        online: &mut Online,
        rules: &GameRuleset,
        then: impl FnOnce(&Start),
    ) {
        with_assets(|assets| {
            let player = online.host().player();
            let map = Path::new("boxes");
            let viewed = online_view(online, (map, rules), (player, 0), &mut self.0);
            then(&set_up(assets, &viewed, None));
        });
    }

    /// Its view, opened while it waits, told `meanwhile` of its turn (Blue's), on the installation
    /// (`meanwhile` alone without it): the turn's boxes grafted on, then its question answered.
    pub(crate) fn grafts(
        &mut self,
        online: &mut Online,
        rules: &GameRuleset,
        meanwhile: impl FnOnce(&mut Online),
    ) {
        let (map, mut meanwhile) = (Path::new("grafts"), Some(meanwhile));
        let player = online.host().player();
        with_assets(|assets| {
            let viewed = online_view(online, (map, rules), (player, 0), &mut self.0);
            let (record, live) = viewed.record().unwrap();
            let label = "Blue's view".to_owned();
            let (setup, ids) = paint::for_live(assets, (record, rules, live), label).unwrap();
            let (mut painter, mut start) = (setup.painter, setup.start);
            let asked = viewed.start_asks().unwrap().whole;
            assert!(viewed.waits());
            painter.asks_start(&mut start, (asked, true)).unwrap();
            start.live = true;
            start.host = Some(Hosted {
                others: true,
                ..Hosted::default()
            });
            assert!(start.opening.is_empty());
            assert!(start.turns.iter().all(|next| next.before.is_none()));
            let looks = Rules::new(assets.tables, assets.layout, assets.bugs);
            let mut replay = Replay::new(looks, &start, BTreeMap::new()).unwrap();
            replay.at(100).unwrap();
            meanwhile.take().unwrap()(online);
            let viewed = online_view(online, (map, rules), (player, 0), &mut self.0);
            painter.start_asks(viewed.start_asks().map(|asked| asked.whole));
            let (record, live) = viewed.record().unwrap();
            let live = (record, rules, live);
            let label = "Blue's view".to_owned();
            let turns = paint::live_turns(&mut painter, live, (&ids, true), label).unwrap();
            let known = start.turns.len();
            let added = grafted(&mut start, &turns, (known, &mut 0)).unwrap();
            replay.grow_turns(101, &added);
            let before = added.last().unwrap().before.clone().unwrap();
            assert_eq!(questions(&before.events), [true]);
            // Over the window Red's turn left (E24 M7, design-m7 §7.107), as the turn's other boxes.
            assert_eq!(before.last, Some(h3_map_view::turn::window(0, true)));
            let mut t = 101;
            while replay.at(t).unwrap().drawn.message.is_none() {
                t += 1;
                assert!(t < 10_000, "no question");
            }
            replay.give(t + 1, Action::BoxKey(Key::Ok));
            replay.give(t + 2, Action::BoxKeyUp(Key::Ok));
            let shown = replay.at(t + 2).unwrap().drawn;
            assert_eq!(replay.start_answers(), [(t + 2, true)]);
            assert!(shown.message.is_none() && !shown.waiting);
        });
        if let Some(meanwhile) = meanwhile {
            meanwhile(online);
        }
    }
}

/// The start's question of `s`'s view answered yes: the lines told.
fn answered(s: &mut dyn Session) -> Vec<String> {
    let (mut gains, mut lines) = (Gains::default(), Vec::new());
    let asked = s.start_answered().unwrap();
    gains.start(asked.hero, asked.whole);
    gains.assemble(s, (0, &mut lines)).unwrap();
    assert!(s.start_asks().is_none() && s.start_answered().is_none());
    lines
}

/// `s`'s view set up as the window does (`window::reported`), a hot seat's (`seated`) covered.
fn set_up(assets: &Assets<'_>, s: &dyn Session, seated: Option<&Seated>) -> Start {
    let (record, live) = s.record().unwrap();
    let (mut setup, _) =
        paint::for_live(assets, (record, s.rules(), live), "a view".to_owned()).unwrap();
    if let Some(asked) = s.start_asks() {
        let asked = (asked.whole, s.waits());
        setup.painter.asks_start(&mut setup.start, asked).unwrap();
    }
    if let Some(seated) = seated {
        setup
            .painter
            .play_seat(&mut setup.start, (seated, true))
            .unwrap();
    }
    setup.start.live = true;
    setup.start
}

/// Whether each of `events`' boxes is a question.
pub(crate) fn questions(events: &Events) -> Vec<bool> {
    let asks = |message: &MessageBox| message.dialog.items.iter().any(|item| item.id() == YES);
    events.iter().map(|(message, _)| asks(message)).collect()
}

/// The question answered with `key` over `start`'s view, the boxes before it closed: when.
fn plays(assets: &Assets<'_>, start: &Start, covered: bool, key: Key) -> Vec<(u32, bool)> {
    let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
    let mut replay = Replay::new(rules, start, BTreeMap::new()).unwrap();
    let mut t = 100;
    if covered {
        // "<name>'s turn" and the wait for its sound, which play gives as it ends.
        let shown = replay.at(t).unwrap().drawn;
        assert!(shown.cover.is_some() && shown.message.is_some());
        replay.give(t + 1, Action::BoxKey(Key::Ok));
        replay.give(t + 2, Action::BoxKeyUp(Key::Ok));
        t += 5_000;
    }
    assert!(replay.at(t).unwrap().drawn.message.is_some());
    assert!(replay.start_answers().is_empty());
    replay.give(t + 1, Action::BoxKey(key));
    replay.give(t + 2, Action::BoxKeyUp(key));
    replay.at(t + 10).unwrap();
    replay.start_answers().to_vec()
}

#[test]
fn a_single_player_s_question_opens_over_the_map_and_its_yes_assembles() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("start-single", START, &[CASTLE, PEASANTS]);
    let mut game = begin(&file.0, None, (1, hot_seat::UNLIMITED), &rules).unwrap();
    game.setup.players[0].bonus = Some(BonusChoice::Artifact);
    game.setup.players[1].human = false;
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let red = PlayerId::new(0);
    let mut kept = Kept {
        asks: start_gain::of_play(&game, &rules, &mut hot),
        ..Kept::default()
    };
    let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
    let hero = viewed.start_asks().unwrap().hero;
    with_assets(|assets| {
        let start = set_up(assets, &viewed, None);
        assert_eq!(questions(&start.opening), [true]);
        for (key, yes) in [(Key::Ok, true), (Key::Cancel, false)] {
            assert_eq!(plays(assets, &start, false, key), [(102, yes)]);
        }
    });
    let before = window::equipped(&viewed, hero).unwrap();
    assert_eq!(answered(&mut viewed), ["the combination 131 assembled"]);
    // The Elixir's parts give the hero's skills, morale and luck nothing.
    assert_eq!(window::equipped(&viewed, hero), Some(before));
    drop(viewed);
    let view = hot.seat(red).unwrap().view.clone().unwrap();
    let details = h3_map_view::gained::details(&view, hero).unwrap();
    assert!(details.worn.iter().flatten().any(|a| a.artifact == 131));
}

#[test]
fn a_hot_seat_s_humans_are_each_asked_after_their_covers() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("start-seats", START, &[CASTLE, PEASANTS]);
    let mut game = begin(&file.0, None, (1, hot_seat::UNLIMITED), &rules).unwrap();
    for player in &mut game.setup.players {
        player.bonus = Some(BonusChoice::Artifact);
    }
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let [red, blue] = [0, 1].map(PlayerId::new);
    let mut kept = Kept {
        asks: start_gain::of_play(&game, &rules, &mut hot),
        ..Kept::default()
    };
    let seated = Seated {
        names: vec![(0, None), (1, None)],
        timed: false,
        computers: false,
        framed: None,
    };
    for player in [red, blue] {
        assert_eq!(hot.turn(), Some(player));
        let shown = hot.seat(player).unwrap().turns();
        let mut viewed = crate::play::Viewed {
            player,
            shown,
            colour: player.raw(),
            ..red_view(&mut hot, (&file.0, &rules), &mut kept)
        };
        assert_eq!(viewed.start_asks().unwrap().whole, 131);
        with_assets(|assets| {
            let start = set_up(assets, &viewed, Some(&seated));
            let cover = start.turns[0].cover.as_ref().unwrap();
            assert_eq!(questions(&cover.events), [true]);
            assert!(start.opening.is_empty());
            let told = plays(assets, &start, true, Key::Ok);
            assert_eq!(told, [(5_102, true)]);
        });
        assert_eq!(answered(&mut viewed), ["the combination 131 assembled"]);
        drop(viewed);
        assert_eq!(hot.play(player, GameCommand::EndTurn {}).unwrap(), None);
    }
    // Neither is asked again.
    let again = red_view(&mut hot, (&file.0, &rules), &mut kept);
    assert!(again.start_asks().is_none());
}
