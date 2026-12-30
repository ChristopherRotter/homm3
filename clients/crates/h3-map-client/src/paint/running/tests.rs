//! Each scripted game's and loopback game's seats' running maps against their views (the
//! review's R3-9): after every turn, on the installation's archives (skipped without them).

use std::sync::Arc;

use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_map_view::live::Drawn;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{AdventureEvent, GameEvent, StepEnd};

use super::{unlike, unlike_grown};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::paint::{self, Assets};
use crate::play::begin;
use crate::play::tests::MapFile;
use crate::script::tests::with_assets;
use crate::script::{Run, parse};

/// The hero types `messages` last tell out of the viewer's sight, and those they tell off the map,
/// each by the type its view gave it.
fn out_of_sight(messages: &[ServerMessage]) -> Vec<u8> {
    let mut types: Vec<(u16, u16)> = Vec::new();
    let mut out: Vec<u16> = Vec::new();
    for message in messages {
        match message {
            ServerMessage::GameSnapshot { observation, .. } => {
                types.extend(observation.heroes.iter().map(|h| (h.id, h.hero_type)));
            }
            ServerMessage::GameReveal { reveal, .. } => {
                types.extend(reveal.heroes.iter().map(|h| (h.id, h.hero_type)));
                out.retain(|o| !reveal.heroes.iter().any(|h| h.id == *o));
                out.extend(reveal.lost.heroes.iter().copied());
            }
            ServerMessage::GameEvents { events, .. } => {
                for event in events {
                    match event {
                        GameEvent::HeroHired {
                            hero, hero_type, ..
                        }
                        | GameEvent::PrisonerFreed {
                            hero, hero_type, ..
                        } => types.push((*hero, *hero_type)),
                        GameEvent::Adventure { event } => match event {
                            AdventureEvent::HeroSighted {
                                hero, hero_type, ..
                            } => {
                                types.extend(hero_type.map(|t| (*hero, t)));
                                out.retain(|o| o != hero);
                            }
                            AdventureEvent::HeroStepped {
                                hero,
                                unseen: Some(StepEnd::To),
                                ..
                            }
                            | AdventureEvent::HeroTeleported { hero, to: None, .. } => {
                                out.push(*hero);
                            }
                            AdventureEvent::HeroRemoved { hero, .. } => {
                                out.retain(|o| o != hero);
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    types
        .iter()
        .filter(|(id, _)| out.contains(id))
        .filter_map(|(_, t)| u8::try_from(*t).ok())
        .collect()
}

/// Where `player`'s running map in `hot`'s game differs from its view now, each line under
/// `when`; the heroes last seen in the fog (MCL-Q44 (b)) left out.
fn compared(
    assets: &Assets<'_>,
    hot: &HotSeat<'_>,
    rules: &GameRuleset,
    (player, when): (PlayerId, &str),
) -> Vec<String> {
    let seat = hot.seat(player).unwrap();
    let view = seat.view.as_ref().unwrap();
    let (record, live) = hot.since(player, None).unwrap();
    let who = format!("{when}, colour {}", seat.colour);
    let outcome = unlike(assets, (&record, &live), rules, view);
    told_apart(outcome, (&record.messages, player.raw()), &who)
}

/// The hero types `viewer` hired itself in `messages`: the record player shows no command of a
/// screen's (play's window gives the map a town screen's hire at its close).
fn hired(messages: &[ServerMessage], viewer: u8) -> Vec<String> {
    let events = messages.iter().flat_map(|m| match m {
        ServerMessage::GameEvents { events, .. } => &events[..],
        _ => &[],
    });
    events
        .filter_map(|e| match e {
            GameEvent::HeroHired {
                player, hero_type, ..
            } if *player == viewer => Some(format!("hero {hero_type}: not shown")),
            _ => None,
        })
        .collect()
}

/// The differences' lines under `who`, the heroes last seen in the fog (MCL-Q44 (b)) left out.
fn told_apart(
    outcome: Result<(Vec<String>, Vec<u8>), String>,
    (messages, viewer): (&[ServerMessage], u8),
    who: &str,
) -> Vec<String> {
    match outcome {
        Ok((lines, last_seen)) => {
            let out = out_of_sight(messages);
            let shown = (last_seen.iter().filter(|t| !out.contains(t)))
                .map(|t| format!("hero {t}: shown, not in the view"));
            let own = hired(messages, viewer);
            let lines = lines.into_iter().chain(shown);
            let lines = lines.filter(|line| !own.iter().any(|o| line.starts_with(o)));
            lines.map(|line| format!("{who}: {line}")).collect()
        }
        Err(why) => vec![format!("{who}: {why}")],
    }
}

/// `player`'s record in `hot`'s game from its last End Turn on told message by message to a view
/// waiting there, as a server's window grafts it on ([`unlike_grown`]): the differences. Nothing
/// where its turn did not end or its last own turn runs on in the record.
fn grafted(
    assets: &Assets<'_>,
    hot: &HotSeat<'_>,
    rules: &GameRuleset,
    (player, when): (PlayerId, &str),
) -> Vec<String> {
    let seat = hot.seat(player).unwrap();
    let view = seat.view.as_ref().unwrap();
    let (record, live) = hot.since(player, None).unwrap();
    let id = player.raw();
    let ended = |m: &ServerMessage| match m {
        ServerMessage::GameEvents { events, .. } => events
            .iter()
            .any(|e| matches!(e, GameEvent::TurnEnded { player } if *player == id)),
        _ => false,
    };
    let last = record.messages.iter().rposition(ended);
    let own = |m: &ServerMessage| matches!(m, ServerMessage::GameAccepted { .. });
    let Some(from) = last.filter(|&n| !record.messages[n..].iter().any(own)) else {
        return Vec::new();
    };
    // As one machine shows the others' turns, and as a server's window waits through them (E24 M8 T11).
    let shown = |(others, how): (bool, &str)| {
        let who = format!("{when}, colour {} grafted{how}", seat.colour);
        let rules = (rules, others);
        let outcome = unlike_grown(assets, (&record, &live, from + 1), rules, view);
        told_apart(outcome, (&record.messages, id), &who)
    };
    let hows = [(false, ""), (true, ", waiting")];
    hows.into_iter().flat_map(shown).collect()
}

/// `script` played on `file`'s map by the humans `seats`, each compared after each End Turn: the
/// differences and the script's report.
fn played(
    assets: &Assets<'_>,
    (file, script): (&MapFile, &str),
    (seats, seed): (&[u8], u64),
) -> (Vec<String>, Vec<String>) {
    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&file.0, Some(seats), (seed, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut run = Run::start(&hot);
    let mut found = Vec::new();
    for line in &parse(script).unwrap() {
        let before = hot.turn();
        run.step(&mut hot, line).unwrap();
        if hot.fighting().is_none() && hot.turn() != before {
            let when = format!("line {}", line.number);
            for &seat in seats {
                let of = (PlayerId::new(seat), when.as_str());
                found.extend(compared(assets, &hot, &rules, of));
                found.extend(grafted(assets, &hot, &rules, of));
            }
        }
    }
    let report = run.played().lines.clone();
    (found, report)
}

/// [`played`] on the map of `text`, each seat of `seats` told apart from nothing: no difference.
fn shown_as_told(name: &str, (text, script): (&str, &str), seats: &[u8]) {
    with_assets(|assets| {
        let file = MapFile::of(name, text, assets.templates);
        let (found, report) = played(assets, (&file, script), (seats, 0));
        assert!(found.is_empty(), "{found:#?}\n{report:#?}");
    });
}

#[test]
fn an_ally_s_walk_opens_the_viewer_s_map() {
    // R3-1 (a): Red and Blue one team (GAM-TEM-002: one explored layer), Tan another. Blue's walk
    // opens Red's map, Red's own hero then walks there, and Blue's hero walks on.
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [10, 16] }, { at = [16, 16], owner = 1 }, \
        { at = [32, 32], owner = 2, class = 9 }]\n\
        teams = [0, 0, 1, 2, 3, 4, 5, 6]\nteams_in_map = true\nview = [0, 0, 0]\n";
    let script = "0 end-turn\n1 to 1 20,15,0\n1 end-turn\n0 to 0 15,16,0\n0 end-turn\n\
        1 to 1 24,12,0\n1 end-turn\n";
    shown_as_told("running-ally", (map, script), &[0, 1]);
}

/// Red's hero in sight of a neutral town, Blue's town with a Tavern and Tan's dwelling; Blue's
/// strong hero beside Tan's only one, Tan without a town.
const OTHERS: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [11, 14] }, { at = [15, 17], owner = 1, map_army = [[13, 50]] }, \
    { at = [18, 18], owner = 2, class = 9, map_army = [[139, 1]] }]\n\
    towns = [{ at = [12, 9], faction = 0, buildings = \"village\", garrison = [[-1, 0]] }, \
    { at = [18, 14], faction = 0, owner = 1, buildings = \"fort\" }, \
    { at = [6, 30], faction = 0, owner = 0, buildings = \"fort\" }]\n\
    objects = [{ def = \"AVGpike0.def\", at = [9, 17], owner = 2 }]\n\
    view = [0, 0, 0]\n";

#[test]
fn another_s_capture_hire_and_a_defeat_show_on_the_viewer_s_map() {
    // R3-2, R3-3: Blue takes the neutral town in Red's sight, hires in its own, beats Tan's last
    // hero (Tan's dwelling free again), then its hired hero walks.
    let script = "0 end-turn\n1 town hire 1 0\n1 move 1 16,17,0 17,17,0 18,18,0\n1 auto\n\
        1 end-turn\n0 end-turn\n1 to 1 12,12,0\n1 end-turn\n0 end-turn\n1 to 1 10,9,0\n\
        1 end-turn\n0 end-turn\n";
    shown_as_told("running-others", (OTHERS, script), &[0, 1]);
}

#[test]
fn a_hero_that_boards_out_of_sight_comes_back_in_its_boat() {
    // R3-6: Blue's hero seen on land, its boat boarded and sailed in the fog, then in Red's sight
    // on the water; landed out of sight again and seen on land.
    let map = "size = 36\nterrain = \"grass\"\n\
        patches = [{ terrain = \"water\", from = [14, 10], to = [30, 13] }]\n\
        heroes = [{ at = [11, 14] }, { at = [15, 15], owner = 1 }]\n\
        towns = [{ at = [6, 32], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [32, 32], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        boats = [{ at = [22, 13], kind = 0 }]\nview = [0, 0, 0]\n";
    let script = "0 end-turn\n1 to 1 20,14,0\n1 end-turn\n0 end-turn\n1 to 1 22,13,0\n\
        1 end-turn\n0 end-turn\n1 to 1 15,12,0\n1 end-turn\n0 end-turn\n1 to 1 21,12,0\n\
        1 end-turn\n0 end-turn\n1 to 1 21,14,0\n1 end-turn\n0 end-turn\n1 to 1 15,15,0\n\
        1 end-turn\n0 end-turn\n";
    shown_as_told("running-boat", (map, script), &[0, 1]);
}

#[test]
fn a_hero_sighted_where_another_was_last_seen_is_its_own() {
    // R3-5: Blue's first hero leaves Red's sight at the fog's edge, its second comes into sight
    // there, then the first comes back.
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [10, 12] }, { at = [14, 12], owner = 1 }, \
        { at = [14, 19], owner = 1, class = 5 }]\n\
        towns = [{ at = [6, 32], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [32, 32], faction = 0, owner = 1, buildings = \"fort\" }]\nview = [0, 0, 0]\n";
    let script = "0 end-turn\n1 move 1 15,12,0 16,12,0 17,12,0 18,12,0\n1 end-turn\n0 end-turn\n\
        1 to 2 18,15,0\n1 end-turn\n0 end-turn\n1 to 2 15,12,0\n1 to 1 18,9,0\n1 end-turn\n\
        0 end-turn\n1 to 1 14,10,0\n1 end-turn\n0 end-turn\n";
    shown_as_told("running-tile", (map, script), &[0, 1]);
}

#[test]
fn a_hero_found_in_the_fog_he_went_into_is_the_one_who_walks_on() {
    // R-l6-2: Blue's hero, in Red's sight from the start, goes one tile into the fog, is found there on
    // Red's turn and walks on in its sight; then into the fog again, gone from there when Red looks, and
    // back into sight.
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [10, 12] }, { at = [14, 12], owner = 1 }]\n\
        towns = [{ at = [6, 32], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [32, 32], faction = 0, owner = 1, buildings = \"fort\" }]\nview = [0, 0, 0]\n";
    let script = "0 end-turn\n1 move 1 15,12,0 16,12,0\n1 end-turn\n0 to 0 13,12,0\n0 end-turn\n\
        1 to 1 16,9,0\n1 end-turn\n0 end-turn\n1 to 1 19,9,0\n1 end-turn\n0 to 0 16,10,0\n0 end-turn\n\
        1 to 1 24,9,0\n1 end-turn\n0 to 0 17,10,0\n0 end-turn\n1 to 1 21,9,0\n1 end-turn\n0 end-turn\n";
    shown_as_told("running-found", (map, script), &[0, 1]);
}

#[test]
fn a_week_s_growth_and_a_creature_month_s_monsters_show() {
    // R3-7, R3-8: a group's word after its growth, and the monsters a creature month adds in
    // sight, on the running map and in a view set up after it. The month's kind is the seed's.
    with_assets(|assets| {
        let map = "size = 36\nterrain = \"grass\"\n\
            heroes = [{ at = [10, 12] }, { at = [30, 30], owner = 1 }]\n\
            towns = [{ at = [6, 32], faction = 0, owner = 0, buildings = \"fort\" }, \
            { at = [32, 24], faction = 0, owner = 1, buildings = \"fort\" }]\n\
            objects = [{ def = \"AVWpeas.def\", at = [12, 10], \
            monster = { count = 9, disposition = 4, never_flees = true } }]\n\
            view = [0, 0, 0]\n";
        let file = MapFile::of("running-month", map, assets.templates);
        let rules = h3_battle_client::maps::rules().unwrap();
        let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
        let mut added = 0;
        for seed in 0..12 {
            let game = begin(&file.0, Some(&[0, 1]), (seed, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            // The hero seen far off so that the map is, Red's hero once round.
            while hot.seat(red).unwrap().view.as_ref().unwrap().day < 29 {
                hot.end_turn().unwrap();
            }
            let (record, _) = hot.since(red, None).unwrap();
            let monsters = record.messages.iter().filter(|m| match m {
                ServerMessage::GameEvents { events, .. } => events.iter().any(|e| {
                    let GameEvent::Adventure { event } = e else {
                        return false;
                    };
                    matches!(event, AdventureEvent::MonsterAdded { .. })
                }),
                _ => false,
            });
            let monsters = monsters.count();
            if monsters == 0 && !(seed == 0 && added == 0) {
                continue;
            }
            added += monsters;
            let when = format!("seed {seed}, day 29");
            let mut found = compared(assets, &hot, &rules, (red, &when));
            // Its next turn set up from where the last was left, the monsters in its start.
            let left = hot.leave(red);
            assert_eq!(hot.end_turn().unwrap(), Some(blue));
            assert_eq!(hot.end_turn().unwrap(), Some(red));
            let (record, live) = hot.since(red, left.as_ref()).unwrap();
            let view = hot.seat(red).unwrap().view.as_ref().unwrap();
            let outcome = unlike(assets, (&record, &live), &rules, view);
            found.extend(told_apart(outcome, (&record.messages, 0), "day 30's view"));
            assert!(found.is_empty(), "{found:#?}");
            if added > 0 {
                return;
            }
        }
        panic!("no seed's month added a monster in Red's sight");
    });
}

#[test]
fn a_combined_artifact_a_relic_became_is_drawn_where_it_is_uncovered_later() {
    // E24's soak: its picture of its own (`Drawn::own`, MCL-Q3's fix draws it) had no shape loaded where
    // the view's start did not show it: play ended with the error.
    with_assets(|assets| {
        let map = "size = 36\nterrain = \"grass\"\n\
            heroes = [{ at = [5, 5] }, { at = [30, 30], owner = 1 }]\n\
            objects = [{ def = \"AVTgold0.def\", at = [30, 8] }]\n\
            view = [0, 0, 0]\n";
        let file = MapFile::of("running-relic", map, assets.templates);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0, 1]), (1, UNLIMITED), &rules).unwrap();
        let hot = HotSeat::start(&game, &rules).unwrap();
        let (record, live) = hot.since(PlayerId::new(0), None).unwrap();
        let setup = paint::for_live(assets, (record, &rules, live), "the relic".to_owned());
        let mut painter = setup.unwrap().0.painter;
        let own = "AVA0136.def";
        assert!(painter.shapes.get(own).is_none());
        let relic = Drawn {
            def: "AVA0001.def".to_owned(),
            own: Some(own.to_owned()),
            class: 5,
            subclass: 135,
        };
        painter.became(&Arc::new(vec![(0, relic)])).unwrap();
        assert!(painter.shapes.get(own).is_some() && painter.shapes.get("AVA0001.def").is_some());
    });
}

#[test]
fn judgement_day_s_views_show_what_their_seats_are_told() {
    // R3-9: the shipped map's whole two-human game (`judgement-day.txt`), each seat's running map
    // its view's after every turn.
    with_assets(|assets| {
        let map = crate::files::default_install().join("Maps/Judgement Day.h3m");
        if !map.exists() {
            return;
        }
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&map, None, (0, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let mut run = Run::start(&hot);
        let script = crate::files::default_map().join("games/judgement-day.txt");
        let mut found = Vec::new();
        for line in &parse(&std::fs::read_to_string(script).unwrap()).unwrap() {
            let before = hot.turn();
            run.step(&mut hot, line).unwrap();
            if hot.fighting().is_none() && hot.turn() != before {
                let when = format!("line {}", line.number);
                for player in [PlayerId::new(0), PlayerId::new(1)] {
                    found.extend(compared(assets, &hot, &rules, (player, &when)));
                    found.extend(grafted(assets, &hot, &rules, (player, &when)));
                }
            }
        }
        assert!(found.is_empty(), "{} differ: {found:#?}", found.len());
    });
}

#[test]
fn a_server_s_waiting_seat_s_map_shows_what_it_is_told() {
    // R3-9: a loopback server's game, Blue its computer: Red's running map its view's after each
    // of the computer's turns.
    use crate::remote::tests::{rules as host_rules, uploaded_alone};
    with_assets(|assets| {
        let map = "size = 36\nterrain = \"grass\"\n\
            heroes = [{ at = [12, 14] }, { at = [18, 12], owner = 1, map_army = [[13, 20]] }]\n\
            towns = [{ at = [6, 32], faction = 0, owner = 0, buildings = \"fort\" }, \
            { at = [19, 9], faction = 0, owner = 1, buildings = \"fort\" }, \
            { at = [12, 7], faction = 0, buildings = \"village\", garrison = [[-1, 0]] }]\n\
            objects = [{ def = \"AVGpike0.def\", at = [15, 17] }]\nview = [0, 0, 0]\n";
        let file = MapFile::of("running-online", map, assets.templates);
        let (mut online, _host) = uploaded_alone("running-online", &file.0);
        let rules = host_rules();
        let red = PlayerId::new(0);
        let mut found = Vec::new();
        for day in 2..7 {
            let end = h3_protocol::wire::game::GameCommand::EndTurn {};
            assert_eq!(online.play(red, end).unwrap(), None);
            for _ in 0..2_000 {
                online.listen().unwrap();
                let view = online.seat(red).unwrap().view.as_ref().unwrap();
                if online.turn() == Some(red) && view.day >= day {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let view = online.seat(red).unwrap().view.as_ref().unwrap();
            if view.day < day {
                break;
            }
            let (record, live) = online.since(red, None).unwrap();
            let outcome = unlike(assets, (&record, &live), &rules, view);
            let who = format!("day {day}");
            found.extend(told_apart(outcome, (&record.messages, 0), &who));
        }
        assert!(found.is_empty(), "{found:#?}");
    });
}

#[test]
fn a_sign_a_bottle_and_an_event_say_their_texts_in_play() {
    // The review list's item 5 (design-m8 §8.12): the texts the server tells at a Sign, an Ocean
    // Bottle and an event, each its box's as a hot seat's map file's, laid out live as the
    // window's walks are ([`paint::live_walks`]) and in the record; the event's in the first of
    // its rewards' boxes; the bottle taken off the map, which the view shows as told.
    let map = "size = 36\nterrain = \"grass\"\n\
        patches = [{ terrain = \"water\", from = [6, 16], to = [30, 22] }]\n\
        heroes = [{ at = [10, 12] }, { at = [32, 32], owner = 1 }]\n\
        boats = [{ at = [14, 16], kind = 0 }]\n\
        objects = [\
        { def = \"AVXsnds0.def\", class = 91, at = [12, 12], message = \"No way through.\" }, \
        { def = \"AVXsnds0.def\", class = 91, at = [12, 9], message = \"\" }, \
        { def = \"AVZevnt0.def\", class = 26, at = [14, 13], message = \"Gold lies here.\", \
        rewards = { resources = [0, 0, 0, 0, 0, 0, 700] } }, \
        { def = \"AVZevnt0.def\", class = 26, at = [14, 14], message = \"Wind.\", rewards = {} }, \
        { def = \"AVXbttl0.def\", class = 59, at = [18, 18], message = \"Help us.\" }]\n\
        view = [0, 0, 0]\n";
    with_assets(|assets| {
        let file = MapFile::of("running-texts", map, assets.templates);
        let rules = h3_battle_client::maps::rules().unwrap();
        let game = begin(&file.0, Some(&[0, 1]), (0, UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let red = PlayerId::new(0);
        let (record, live) = hot.since(red, None).unwrap();
        let label = || "the texts".to_owned();
        let (setup, _) = paint::for_live(assets, (record, &rules, live), label()).unwrap();
        let (mut painter, mut start) = (setup.painter, setup.start);
        let mut run = Run::start(&hot);
        let script = "0 move 0 11,12,0 12,12,0\n0 to 0 12,9,0\n\
            0 end-turn\n1 end-turn\n0 to 0 14,12,0\n0 move 0 14,13,0\n0 move 0 14,14,0\n\
            0 end-turn\n1 end-turn\n0 to 0 14,16,0\n0 end-turn\n1 end-turn\n0 to 0 18,18,0\n";
        let mut finds = Vec::new();
        for line in &parse(script).unwrap() {
            run.step(&mut hot, line).unwrap();
            // Each reply laid out over what the view was told before it, then grafted on.
            let (record, live) = hot.since(red, None).unwrap();
            let over = (start.hover.as_deref(), &[][..]);
            let walks = (record, &rules, live);
            finds = paint::live_walks(&mut painter, walks, over, label())
                .unwrap()
                .1;
            if let Some(grown) = painter.grown().unwrap() {
                start.tell(&grown);
            }
        }
        assert_eq!(run.played().refused, 0, "{:#?}", run.played().lines);
        let (record, live) = hot.since(red, None).unwrap();
        let (setup, _) =
            paint::for_live(assets, (record.clone(), &rules, live.clone()), label()).unwrap();
        for finds in [&finds, &setup.start.finds] {
            let said: Vec<Vec<&String>> = (finds.iter())
                .map(|f| {
                    f.first
                        .iter()
                        .flat_map(|(b, _)| b.shown.texts.values())
                        .collect()
                })
                .collect();
            let boxes: Vec<usize> = finds.iter().map(|f| f.first.len()).collect();
            assert_eq!(boxes, [1; 5], "{said:#?}");
            for (texts, given) in said.iter().zip([
                Some("No way through."),
                None,
                Some("Gold lies here."),
                Some("Wind."),
                Some("Help us."),
            ]) {
                let said = texts
                    .iter()
                    .any(|t| given.is_none_or(|g| *t == g) && !t.is_empty());
                assert!(said, "{given:?}: {texts:?}");
            }
            assert_eq!(
                finds.iter().map(|f| f.event).collect::<Vec<_>>(),
                [false, false, true, true, false]
            );
        }
        let view = hot.seat(red).unwrap().view.as_ref().unwrap();
        let outcome = unlike(assets, (&record, &live), &rules, view);
        let found = told_apart(outcome, (&record.messages, 0), "the texts");
        assert!(found.is_empty(), "{found:#?}");
    });
}
