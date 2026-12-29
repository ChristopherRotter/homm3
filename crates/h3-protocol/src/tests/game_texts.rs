//! The map's own texts through the whole game's session (E24 M8 T3b; MCL-Q62 (a), MCL-Q84 (a)):
//! golden replays played through a session given their map's pictures and texts, every text a
//! player is told the map's own for what names it (an offer's object, a sign's, an event's tile, a
//! timed event, a town's event), a guarded object's question naming its guards only without a
//! text; the session's refusal of texts that are not its map's. The reading's lookups and bounds:
//! `session::game::texts`' own tests.

use std::collections::BTreeMap;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;
use std::{format, vec};

use h3_contracts::PlayerId;
use h3_game::Actor;

use super::game_fold::one;
use super::game_pictures::{map_pictures, raw};
use super::game_session::{MAP, options};
use crate::codec;
use crate::map::game::{command, manifest};
use crate::session::game::{
    GameOutbound, GameSession, MapPictures, MapTexts, ObjectText, PicturesError, TextKind,
};
use crate::wire::ServerMessage;
use crate::wire::game::{
    AdventureEvent, Decision, GameAnswer, GameEvent, GameQuery, OfferKind, Pos, Rumour,
};

/// What the plays told, by kind.
#[derive(Debug, Default)]
struct Met {
    /// Texts told, by kind: Pandora's, a guarded object's, a sign's, an event's, a timed event's,
    /// a town's event's.
    told: BTreeMap<&'static str, usize>,
}

/// The text of kind `kind` the map gives the static object at `anchor` (the last such).
fn object_text(m: &MapPictures, anchors: &[Pos], kind: TextKind, anchor: Pos) -> Option<String> {
    (m.texts.objects.iter())
        .rfind(|o| o.kind == kind && anchors[o.index as usize] == anchor)
        .map(|o| o.text.clone())
}

/// Each static object's anchor on the wire, by index.
fn anchors(raw: &h3_map::RawMap) -> Vec<Pos> {
    (h3_map::pictures(raw).unwrap().objects.iter())
        .map(|o| Pos {
            x: u16::from(o.anchor.x),
            y: u16::from(o.anchor.y),
            level: o.anchor.z,
        })
        .collect()
}

/// An empty text is told as none.
fn some(text: Option<&String>) -> Option<String> {
    text.filter(|t| !t.is_empty()).cloned()
}

/// Checks a decision's texts against the map's.
fn check_decision(d: Option<&Decision>, m: &MapPictures, anchors: &[Pos], met: &mut Met, at: &str) {
    let Some(Decision::Offer { offer }) = d else {
        return;
    };
    match &offer.kind {
        OfferKind::OpenBox { text } => {
            let map = object_text(m, anchors, TextKind::Pandora, offer.anchor);
            assert_eq!(text, &map, "{at}: Pandora's Box's");
            *met.told.entry("pandora").or_default() += usize::from(text.is_some());
        }
        OfferKind::Fight { text, guards } => {
            let map = object_text(m, anchors, TextKind::Guards, offer.anchor);
            assert_eq!(text, &map, "{at}: a guarded object's");
            assert!(
                text.is_none() || guards.is_none(),
                "{at}: a text and guards"
            );
            *met.told.entry("guards").or_default() += usize::from(text.is_some());
        }
        _ => {}
    }
}

/// `pictures` with a text of its own for every Pandora's Box and event of the map `raw` without
/// one and for every town's event: for the kinds the golden replays' maps give no texts to.
fn injected(raw: &h3_map::RawMap, pictures: &MapPictures) -> MapPictures {
    let layer = h3_map::pictures(raw).unwrap();
    let mut texts = pictures.texts.clone();
    for (i, o) in layer.objects.iter().enumerate() {
        let index = u32::try_from(i).unwrap();
        let kind = match layer.templates[o.template as usize].class {
            6 => TextKind::Pandora,
            26 => TextKind::Event,
            _ => continue,
        };
        if texts.objects.iter().all(|t| t.index != index) {
            let text = format!("{kind:?} {index}");
            texts.objects.push(ObjectText { index, kind, text });
        }
    }
    texts.objects.sort_by_key(|o| o.index);
    for (t, town) in texts.towns.iter_mut().enumerate() {
        for (e, event) in town.iter_mut().enumerate() {
            *event = format!("Town {t}'s event {e}");
        }
    }
    MapPictures {
        texts,
        ..pictures.clone()
    }
}

/// Plays the golden replay `name` through a session given its map's pictures and texts (with
/// `inject`, [`injected`]'s) and checks every text each player is told.
fn play(name: &str, inject: bool, met: &mut Met) {
    let (rules, setup, replay) = one(name);
    let raw = raw(&replay.map.path);
    let mut pictures = map_pictures(&raw);
    if inject {
        pictures = Arc::new(injected(&raw, &pictures));
    }
    let anchors = anchors(&raw);
    let session = GameSession::prepare(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options(replay.checkpoint_every),
        replay.endless,
    )
    .unwrap();
    let mut out = Vec::new();
    let mut session = (session.pictured(Arc::clone(&pictures)).unwrap()).launch(&mut out);
    let m = &*pictures;
    let check = |out: &[GameOutbound], at: &str, met: &mut Met| {
        for GameOutbound { frame, .. } in out {
            match codec::decode_server(frame.as_bytes(), usize::MAX).unwrap() {
                ServerMessage::GameSnapshot { observation, .. } => {
                    check_decision(observation.decision.as_ref(), m, &anchors, met, at);
                }
                ServerMessage::GameDecision { decision, .. } => {
                    check_decision(decision.as_ref(), m, &anchors, met, at);
                }
                ServerMessage::GameEvents { events, .. } => {
                    for event in &events {
                        let (kind, told, map) = match event {
                            GameEvent::TimedEventFired { event, text, .. } => {
                                let map = some(m.texts.timed.get(usize::from(*event)));
                                ("timed", text, map)
                            }
                            GameEvent::TownEventFired {
                                town, event, text, ..
                            } => {
                                let town = m.texts.towns.get(usize::from(*town));
                                let map = some(town.and_then(|t| t.get(usize::from(*event))));
                                ("town", text, map)
                            }
                            GameEvent::Adventure {
                                event: AdventureEvent::MessageRead { anchor, text, .. },
                            } => {
                                let map = object_text(m, &anchors, TextKind::Sign, *anchor);
                                ("sign", text, map)
                            }
                            GameEvent::Adventure {
                                event: AdventureEvent::EventFired { tile, text, .. },
                            } => {
                                let map = object_text(m, &anchors, TextKind::Event, *tile);
                                ("event", text, map)
                            }
                            _ => continue,
                        };
                        assert_eq!(told, &map, "{at}: {kind}");
                        *met.told.entry(kind).or_default() += usize::from(told.is_some());
                    }
                }
                _ => {}
            }
        }
    };
    check(&out, &format!("{name} start"), met);
    for (seq, (actor, engine)) in replay.commands.iter().enumerate() {
        let seq = u32::try_from(seq).unwrap();
        out.clear();
        match *actor {
            Actor::Player(player) => session.play(player, seq, command(engine), &mut out),
            Actor::System => session.system(command(engine), &mut out),
        }
        .unwrap();
        check(&out, &format!("{name} command {seq}"), met);
    }
}

// covers: GAM-RUM-002, GAM-RUM-005
#[test]
fn a_map_s_own_rumour_is_told_with_its_text_to_who_may_ask_it() {
    // E24 M6 T9: a map given three rumours, one of no text, under many seeds: where the game's
    // first rumour is the map's, the player in turn with a Tavern hears its text, the other nothing.
    let (rules, mut setup, replay) = one("taverns-weeks-s1");
    setup.rumours = 3;
    let raw = raw(&replay.map.path);
    let mut pictures = (*map_pictures(&raw)).clone();
    let own = ["Gold", "", "A ghost"];
    pictures.texts.rumours = own.map(String::from).to_vec();
    let pictures = Arc::new(pictures);
    let mut told = [0; 3];
    for seed in 0..200 {
        let manifest = manifest(&rules, MAP);
        let session = GameSession::prepare(&rules, &setup, seed, manifest, options(0), false)
            .unwrap()
            .pictured(Arc::clone(&pictures))
            .unwrap()
            .launch(&mut Vec::new());
        for player in [0, 1].map(PlayerId::new) {
            // The map's header its host gave, with the scenario information (E24 L8b).
            let answer = session.query(player, GameQuery::Scenario).unwrap();
            let GameAnswer::Scenario { scenario } = answer else {
                panic!("{answer:?}");
            };
            assert_eq!(scenario.unwrap().map, pictures.summary);
            let answer = session.query(player, GameQuery::Rumour).unwrap();
            let GameAnswer::Rumour { rumour } = answer else {
                panic!("{answer:?}");
            };
            let engine = h3_game::rumour(session.state(), &rules, player);
            assert_eq!(rumour.is_some(), engine.is_some());
            if let Some(Rumour::Map { index, text }) = rumour {
                let own = own[usize::from(index)];
                assert_eq!(text.as_deref(), (!own.is_empty()).then_some(own));
                told[usize::from(index)] += 1;
            }
        }
        if told.iter().all(|&n| n > 0) {
            return;
        }
    }
    panic!("{told:?}");
}

#[test]
fn every_text_told_is_the_map_s_for_what_names_it() {
    let mut met = Met::default();
    // The maps' own texts: a guarded pile's and its question with none, a sign's, timed events'.
    for name in [
        "duel-s645-d28",
        "economy-guards-s1",
        "sanctuaries-visit-s1",
        "dwellings-guards-s1",
    ] {
        play(name, false, &mut met);
    }
    // Texts given for Pandora's Boxes, events and towns' events, which these maps leave empty.
    for name in ["rewards-s162-d28", "sea-event-s1", "builds-events-s1"] {
        play(name, true, &mut met);
    }
    // Measured: 1 guarded pile's, 1 sign's, 4 timed, 1 Pandora's, 3 events', 14 towns' events'
    // (2026-12-08, E24 M8 T3b). No golden replay asks a guarded artifact's question: its guards'
    // first stack is `h3_game`'s test's and the session's (`session::game::texts`).
    for kind in ["pandora", "guards", "sign", "event", "timed", "town"] {
        assert!(
            met.told.get(kind).is_some_and(|&n| n > 0),
            "{kind}: {met:?}"
        );
    }
}

/// Texts of `objects`, none timed, none of towns.
fn texts(objects: Vec<ObjectText>) -> MapTexts {
    MapTexts {
        objects,
        ..MapTexts::default()
    }
}

#[test]
fn a_session_takes_only_texts_of_its_map_s_static_objects() {
    let (rules, setup, replay) = one("towns-s173-d21");
    let good = map_pictures(&raw(&replay.map.path));
    let objects = good.objects.len();
    let prepared = || {
        GameSession::prepare(
            &rules,
            &setup,
            replay.seed,
            manifest(&rules, MAP),
            options(replay.checkpoint_every),
            replay.endless,
        )
        .unwrap()
    };
    let text = |index| ObjectText {
        index: u32::try_from(index).unwrap(),
        kind: TextKind::Sign,
        text: "A sign".into(),
    };
    for (bad, at) in [
        (vec![text(objects)], 0),
        (vec![text(1), text(1)], 1),
        (vec![text(2), text(1)], 1),
    ] {
        let pictures = MapPictures {
            texts: texts(bad),
            ..(*good).clone()
        };
        let refused = prepared().pictured(Arc::new(pictures)).unwrap_err();
        assert_eq!(refused, PicturesError::Text(at));
        assert_eq!(
            format!("{refused}"),
            format!("text {at} names no static object, or one named before")
        );
    }
    let fine = MapPictures {
        texts: texts(vec![text(0), text(objects - 1)]),
        ..(*good).clone()
    };
    assert!(prepared().pictured(Arc::new(fine)).is_ok());
}
