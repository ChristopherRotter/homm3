//! A game in setup (E24 M8 T7b1, `docs/epics/E24-design-m8.md` §8.42): its opening and joins to
//! full, each request accepted and told whole to every slot, each refusal with the state unchanged
//! and nobody else told, the resets at a new list or selection, a guest's and the host's leaving,
//! the end at the last slot's, the chat, and a game's messages answered as in no game.

use std::boxed::Box;
use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use crate::codec;
use crate::session::{ConnId, Outbound};
use crate::setup::{Begun, Bounds, Setup, is_name};
use crate::wire::game::{GameCommand, GameQuery, GameReject};
use crate::wire::setup::{
    CustomHero, MainHero, MapFormat, MapSummary, SetupBonus, SetupCause, SetupChoice, SetupHeroes,
    SetupInfo, SetupRecord, SetupSlot, SetupView, SummarySeat,
};
use crate::wire::{
    ClientMessage, Command, GoodbyeReason, Query, Refusal, RejectCode, Seat, ServerMessage,
};

/// The connections: the host's, two guests', and one without a slot.
const HOST: ConnId = ConnId(1);
const BOB: ConnId = ConnId(2);
const CY: ConnId = ConnId(3);
const NONE: ConnId = ConnId(9);

/// A map of four colours: red a human's alone with Castle or Rampart; blue a human's or the
/// computer's with Tower alone (no choice of town); tan the computer's alone, a random town; green
/// a human's or the computer's, a random town; the others nobody's.
pub(super) fn summary() -> MapSummary {
    let seat = |human, computer, factions, random_town| SummarySeat {
        human,
        computer,
        factions,
        random_town,
        generates: false,
        random_hero: true,
        main_hero: None,
    };
    let mut seats = [SummarySeat::default(); 8];
    seats[0] = seat(true, false, 0b11, false);
    seats[1] = SummarySeat {
        main_hero: Some(MainHero {
            hero_type: 32,
            portrait: Some(40),
        }),
        ..seat(true, true, 1 << 2, false)
    };
    seats[2] = seat(false, true, 0x1FF, true);
    seats[3] = seat(true, true, 0x1FF, true);
    MapSummary {
        name: "Four Winds".to_string(),
        description: "Four colours, three of them human.\nTan the computer's.".to_string(),
        size: 72,
        levels: 2,
        format: Some(MapFormat::SoD),
        difficulty: 1,
        victory: Some(10),
        standard: true,
        loss: Some(2),
        seats,
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
    }
}

/// Another map: red the computer's alone, the rest as [`summary`]'s; no special conditions.
fn other() -> MapSummary {
    let mut map = summary();
    map.name = "Red Machine".to_string();
    map.seats[0].human = false;
    map.seats[0].computer = true;
    map.format = None;
    map.victory = None;
    map.loss = None;
    map
}

/// [`summary`]'s heroes, in part: red's offers for both its towns, blue's for Tower, green's for
/// Castle (hero 0 red's too), blue's main hero's name, a customised hero.
pub(super) fn heroes() -> SetupHeroes {
    let mut heroes = SetupHeroes::default();
    heroes.offers[0][0] = vec![0, 1];
    heroes.offers[0][1] = vec![16, 17];
    heroes.offers[1][2] = vec![32, 33];
    heroes.offers[3][0] = vec![0, 2];
    heroes.main_names[1] = "Sir Blue".to_string();
    heroes.custom = vec![CustomHero {
        hero_type: 0,
        portrait: Some(5),
        name: "Lord Ann".to_string(),
    }];
    heroes
}

/// The rest of [`summary`]'s heroes: green's offer for Rampart, red's main hero's name, another
/// customised hero.
pub(super) fn more() -> SetupHeroes {
    let mut heroes = SetupHeroes::default();
    heroes.offers[3][1] = vec![18];
    heroes.main_names[0] = "Sir Red".to_string();
    heroes.custom = vec![CustomHero {
        hero_type: 33,
        portrait: None,
        name: String::new(),
    }];
    heroes
}

/// A state as the wire's tests send it: game 7, its host and a guest.
pub(super) fn view() -> SetupView {
    let mut slots: [Option<SetupSlot>; 8] = Default::default();
    slots[0] = Some(SetupSlot {
        name: "Ann".to_string(),
        colour: Some(1),
    });
    slots[3] = Some(SetupSlot {
        name: "Bob".to_string(),
        colour: None,
    });
    let mut records = [SetupRecord::default(); 8];
    records[1] = SetupRecord {
        town: Some(2),
        hero: Some(32),
        bonus: SetupBonus::Resource,
        handicap: 1,
    };
    SetupView {
        game: 7,
        name: "Duel night".to_string(),
        rules: "custom".to_string(),
        slots,
        host: 0,
        you: 3,
        records,
        difficulty: 2,
        duration: 10,
        selection: Some(0),
        heroes: heroes(),
        panel: 2,
        beginning: true,
    }
}

/// A game in setup's bounds: four entries, `turndur.txt`'s eleven durations.
const BOUNDS: Bounds = Bounds {
    list_entries: 4,
    durations: 11,
};

/// Game 7 in setup, no slot held yet.
fn fresh() -> Setup {
    Setup::new(
        (7, "Duel night".to_string(), "custom".to_string()),
        2,
        BOUNDS,
    )
}

/// The frames of `out`, decoded, with their connections and whether each closes.
fn decoded(out: Vec<Outbound>) -> Vec<(ConnId, ServerMessage, bool)> {
    out.into_iter()
        .map(|o| {
            let message = codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap();
            (o.to, message, o.close)
        })
        .collect()
}

/// `message` from `conn`: the frames, decoded, with their connections (none closes).
fn send(s: &mut Setup, conn: ConnId, message: ClientMessage) -> Vec<(ConnId, ServerMessage)> {
    let mut out = Vec::new();
    s.handle(conn, message, &mut out);
    let out = decoded(out);
    assert!(out.iter().all(|(_, _, close)| !close), "{out:?}");
    out.into_iter().map(|(to, m, _)| (to, m)).collect()
}

/// `JoinSetup` of game 7 as `player`.
fn join(player: &str) -> ClientMessage {
    ClientMessage::JoinSetup {
        game: 7,
        player: player.to_string(),
    }
}

/// The states `out` tells, each with its connection, its cause and its receiver's slot.
fn states(out: &[(ConnId, ServerMessage)]) -> Vec<(ConnId, SetupCause, u8)> {
    let state = |(to, m): &(ConnId, ServerMessage)| match m {
        ServerMessage::SetupState { cause, state } => Some((*to, *cause, state.you)),
        _ => None,
    };
    out.iter().filter_map(state).collect()
}

/// The state `out` tells `conn`.
fn state_to(out: &[(ConnId, ServerMessage)], conn: ConnId) -> SetupView {
    let state = out.iter().find_map(|(to, m)| match m {
        ServerMessage::SetupState { state, .. } if *to == conn => Some(state),
        _ => None,
    });
    *state.unwrap().clone()
}

/// `Changed` told to every connection of `conns`, each its own slot, and nothing else.
fn changed(out: &[(ConnId, ServerMessage)], conns: &[(ConnId, u8)]) -> SetupView {
    let told: Vec<_> = conns
        .iter()
        .map(|&(conn, you)| (conn, SetupCause::Changed {}, you))
        .collect();
    assert_eq!(states(out), told);
    assert_eq!(out.len(), conns.len(), "the state alone");
    state_to(out, conns[0].0)
}

/// Refused `reason`, to `conn` alone, the setup unchanged.
fn refused(s: &mut Setup, conn: ConnId, message: ClientMessage, reason: Refusal) {
    let before = s.clone();
    let out = send(s, conn, message);
    assert_eq!(out, [(conn, ServerMessage::Refused { reason })]);
    assert_eq!(*s, before);
}

/// Game 7 with its host Ann (slot 0) and the guests `guests`, in order, Bob and Cy first.
fn opened(guests: &[ConnId]) -> Setup {
    let mut s = fresh();
    send(&mut s, HOST, join("Ann"));
    for (&conn, name) in guests
        .iter()
        .zip(["Bob", "Cy", "Di", "Ed", "Flo", "Gus", "Hal"])
    {
        send(&mut s, conn, join(name));
    }
    s
}

/// Game 7 with Ann, Bob and Cy, the list [`summary`] and [`other`], the first selected with
/// [`heroes`]: Ann blue, Bob red, Cy green.
fn ready() -> Setup {
    let mut s = opened(&[BOB, CY]);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary(), other()],
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    for (slot, colour) in [(0, 1), (1, 0), (2, 3)] {
        let out = send(&mut s, HOST, colour_of(slot, Some(colour)));
        assert_eq!(states(&out).len(), 3, "{out:?}");
    }
    s
}

/// `SetupSelect` of `entry` with `heroes`.
fn select(entry: u32, heroes: SetupHeroes) -> ClientMessage {
    ClientMessage::SetupSelect {
        entry,
        heroes: Box::new(heroes),
    }
}

/// `SetupColour` of `slot`.
fn colour_of(slot: u8, colour: Option<u8>) -> ClientMessage {
    ClientMessage::SetupColour { slot, colour }
}

/// `SetupSet` of `colour`'s record.
fn set(colour: u8, choice: SetupChoice) -> ClientMessage {
    ClientMessage::SetupSet { colour, choice }
}

/// Every slot of `s`'s state as the host sees it after an empty request (the panel shown again).
fn now(s: &mut Setup) -> SetupView {
    let host = s.info();
    let out = send(s, HOST, ClientMessage::SetupPanel { panel: 0 });
    assert_eq!(s.info(), host);
    state_to(&out, HOST)
}

#[test]
fn a_setup_opens_with_its_host_and_takes_joiners_to_full() {
    let mut s = fresh();
    assert!(s.ended(), "no slot before the opening's join");
    // The opening's join: the host's slot, told `Opened` alone, no list.
    let out = send(&mut s, HOST, join("Ann"));
    assert_eq!(states(&out), [(HOST, SetupCause::Opened {}, 0)]);
    assert_eq!(out.len(), 1);
    let view = state_to(&out, HOST);
    assert_eq!(
        (view.game, view.name.as_str(), view.rules.as_str()),
        (7, "Duel night", "custom")
    );
    assert_eq!(
        (view.host, view.you, view.difficulty, view.duration),
        (0, 0, 2, 10)
    );
    assert_eq!((view.selection, view.panel), (None, 0));
    assert_eq!(
        view.slots[0],
        Some(SetupSlot {
            name: "Ann".to_string(),
            colour: None
        })
    );
    assert!(view.slots[1..].iter().all(Option::is_none));
    assert!(s.holds(HOST) && !s.holds(BOB) && !s.ended());
    assert_eq!(
        s.info(),
        SetupInfo {
            game: 7,
            name: "Duel night".to_string(),
            rules: "custom".to_string(),
            host: "Ann".to_string(),
            slots: 1,
            full: false,
        }
    );
    // Seven joins: each the first free slot, no colour; `Joined` to every slot, then the list to
    // the joiner.
    let guests = [2, 3, 4, 5, 6, 7, 8].map(ConnId);
    for (k, conn) in guests.into_iter().enumerate() {
        let slot = u8::try_from(k + 1).unwrap();
        let out = send(&mut s, conn, join("Guest"));
        let told = states(&out);
        assert_eq!(told.len(), k + 2);
        assert!(
            told.iter()
                .all(|&(_, cause, _)| cause == SetupCause::Joined { slot })
        );
        assert_eq!(state_to(&out, conn).you, slot);
        assert_eq!(state_to(&out, HOST).you, 0);
        assert_eq!(
            out.last(),
            Some(&(
                conn,
                ServerMessage::SetupList {
                    from: 0,
                    entries: vec![]
                }
            ))
        );
    }
    let info = s.info();
    assert_eq!(
        (info.slots, info.full, info.host.as_str()),
        (8, true, "Ann")
    );
    // Full: the ninth is refused, nothing changed, nobody else told.
    refused(&mut s, NONE, join("Ivy"), Refusal::SetupFull);
}

#[test]
fn a_join_is_refused_with_nothing_changed() {
    let mut s = opened(&[BOB]);
    // A connection with a slot already.
    refused(&mut s, BOB, join("Bob"), Refusal::AlreadyJoined);
    // A name that is no setup's name.
    for name in ["", "Twenty characters!!!", "Tab\there"] {
        assert!(!is_name(name));
        refused(&mut s, CY, join(name), Refusal::BadName);
    }
    assert!(is_name("Nineteen characters") && is_name("Été"));
}

#[test]
fn the_hosts_requests_are_refused_from_a_guest() {
    let mut s = ready();
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![],
    };
    let more = ClientMessage::SetupHeroes {
        heroes: Box::new(more()),
    };
    let options = ClientMessage::SetupOptions {
        difficulty: 0,
        duration: 0,
    };
    let panel = ClientMessage::SetupPanel { panel: 1 };
    for message in [
        maps,
        select(1, heroes()),
        more,
        colour_of(1, None),
        options,
        panel,
    ] {
        refused(&mut s, BOB, message.clone(), Refusal::NotSetupHost);
        refused(&mut s, NONE, message, Refusal::NotSetupHost);
    }
}

#[test]
fn the_list_comes_in_pieces_within_its_bounds() {
    let mut s = opened(&[BOB, CY]);
    // A new list: told to the others as it came, then the state to all.
    let first = vec![summary(), other()];
    let out = send(
        &mut s,
        HOST,
        ClientMessage::SetupMaps {
            from: 0,
            entries: first.clone(),
        },
    );
    let list = ServerMessage::SetupList {
        from: 0,
        entries: first,
    };
    assert_eq!(out[..2], [(BOB, list.clone()), (CY, list)]);
    changed(&out[2..], &[(HOST, 0), (BOB, 1), (CY, 2)]);
    // Appended at its length: told as it came.
    let out = send(
        &mut s,
        HOST,
        ClientMessage::SetupMaps {
            from: 2,
            entries: vec![summary()],
        },
    );
    assert_eq!(
        out[0],
        (
            BOB,
            ServerMessage::SetupList {
                from: 2,
                entries: vec![summary()]
            }
        )
    );
    assert_eq!(states(&out).len(), 3);
    // A joiner gets the whole list.
    let out = send(&mut s, ConnId(4), join("Di"));
    let whole = vec![summary(), other(), summary()];
    assert_eq!(
        out.last(),
        Some(&(
            ConnId(4),
            ServerMessage::SetupList {
                from: 0,
                entries: whole
            }
        ))
    );
    // Neither 0 nor the list's length; past the bound of four, in a new list and appended.
    let maps = |from: u32, entries: Vec<MapSummary>| ClientMessage::SetupMaps { from, entries };
    refused(&mut s, HOST, maps(1, vec![summary()]), Refusal::BadChoice);
    refused(&mut s, HOST, maps(4, vec![summary()]), Refusal::BadChoice);
    refused(&mut s, HOST, maps(u32::MAX, vec![]), Refusal::BadChoice);
    refused(
        &mut s,
        HOST,
        maps(0, vec![summary(); 5]),
        Refusal::BadChoice,
    );
    refused(
        &mut s,
        HOST,
        maps(3, vec![summary(); 2]),
        Refusal::BadChoice,
    );
    send(&mut s, HOST, maps(3, vec![summary()]));
    // Each field past its bound.
    let past: [fn(&mut MapSummary); 12] = [
        |m| m.name = "n".repeat(61),
        |m| m.description = "d".repeat(1001),
        |m| m.size = 0,
        |m| m.size = 257,
        |m| m.levels = 0,
        |m| m.levels = 3,
        |m| m.difficulty = 5,
        |m| m.victory = Some(11),
        |m| m.loss = Some(3),
        |m| m.seats[7].factions = 1 << 9,
        |m| m.teams[7] = 8,
        |m| m.name = "é".repeat(31),
    ];
    for change in past {
        let mut bad = summary();
        change(&mut bad);
        refused(
            &mut s,
            HOST,
            maps(0, vec![summary(), bad]),
            Refusal::BadChoice,
        );
    }
    // At their bounds.
    let mut edge = summary();
    edge.name = "n".repeat(60);
    edge.description = "d".repeat(1000);
    edge.size = 256;
    edge.difficulty = 4;
    edge.seats[7].factions = 0x1FF;
    send(&mut s, HOST, maps(0, vec![edge]));
}

#[test]
fn a_new_list_or_selection_resets_the_records_and_the_colours() {
    let mut s = ready();
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(1))));
    send(&mut s, HOST, set(0, SetupChoice::Handicap(2)));
    send(&mut s, CY, set(3, SetupChoice::Bonus(SetupBonus::Gold)));
    let view = now(&mut s);
    assert_eq!(view.records[0].town, Some(1));
    assert_eq!(view.records[0].handicap, 2);
    assert_eq!(view.records[3].bonus, SetupBonus::Gold);
    // Another selection: every record Random, no handicap; blue and green a human's still, red
    // not on the other map.
    let out = send(&mut s, HOST, select(1, more()));
    let view = changed(&out, &[(HOST, 0), (BOB, 1), (CY, 2)]);
    assert_eq!(view.records, [SetupRecord::default(); 8]);
    assert_eq!((view.selection, view.heroes), (Some(1), more()));
    let colours = view
        .slots
        .each_ref()
        .map(|s| s.as_ref().and_then(|s| s.colour));
    assert_eq!(colours[..3], [Some(1), None, Some(3)]);
    // A new list: no selection, its heroes gone, every colour none.
    send(&mut s, CY, set(3, SetupChoice::Bonus(SetupBonus::Gold)));
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
    };
    let out = send(&mut s, HOST, maps);
    let view = state_to(&out, HOST);
    assert_eq!(
        (view.selection, view.heroes),
        (None, SetupHeroes::default())
    );
    assert_eq!(view.records, [SetupRecord::default(); 8]);
    assert!(
        view.slots
            .iter()
            .flatten()
            .all(|slot| slot.colour.is_none())
    );
    // An appended piece changes neither.
    send(&mut s, HOST, select(0, heroes()));
    send(&mut s, HOST, colour_of(1, Some(0)));
    let maps = ClientMessage::SetupMaps {
        from: 1,
        entries: vec![other()],
    };
    let view = state_to(&send(&mut s, HOST, maps), BOB);
    assert_eq!(
        (view.selection, view.slots[1].clone().unwrap().colour),
        (Some(0), Some(0))
    );
}

#[test]
fn a_selection_is_refused_past_its_list_or_its_bounds() {
    let mut s = opened(&[BOB]);
    refused(&mut s, HOST, select(0, heroes()), Refusal::BadChoice);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
    };
    send(&mut s, HOST, maps);
    refused(&mut s, HOST, select(1, heroes()), Refusal::BadChoice);
    let past: [fn(&mut SetupHeroes); 4] = [
        |h| h.offers[7][8] = (0..17).collect(),
        |h| h.main_names[7] = "n".repeat(61),
        |h| h.custom = vec![h.custom[0].clone(); 257],
        |h| h.custom[0].name = "n".repeat(61),
    ];
    for change in past {
        let mut bad = heroes();
        change(&mut bad);
        refused(&mut s, HOST, select(0, bad), Refusal::BadChoice);
    }
    // At their bounds.
    let mut edge = heroes();
    edge.offers[7][8] = (0..16).collect();
    edge.custom = vec![edge.custom[0].clone(); 256];
    edge.main_names[7] = "n".repeat(60);
    let out = send(&mut s, HOST, select(0, edge.clone()));
    assert_eq!(state_to(&out, BOB).heroes, edge);
}

#[test]
fn more_heroes_fill_in_what_the_selection_left_out() {
    let mut s = opened(&[BOB]);
    let add = |heroes: SetupHeroes| ClientMessage::SetupHeroes {
        heroes: Box::new(heroes),
    };
    // No selection yet.
    refused(&mut s, HOST, add(more()), Refusal::BadChoice);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    send(&mut s, HOST, colour_of(1, Some(0)));
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(0))));
    send(&mut s, BOB, set(0, SetupChoice::Hero(Some(1))));
    // An offer or a name given already; customised heroes past the bound in all; one past its own.
    let past: [fn(&mut SetupHeroes); 4] = [
        |h| h.offers[0][0] = vec![3],
        |h| h.main_names[1] = "Other".to_string(),
        |h| h.custom = vec![h.custom[0].clone(); 256],
        |h| h.offers[3][1] = (0..17).collect(),
    ];
    for change in past {
        let mut bad = more();
        change(&mut bad);
        refused(&mut s, HOST, add(bad), Refusal::BadChoice);
    }
    // The rest: filled in, the customised heroes appended, the records kept.
    let out = send(&mut s, HOST, add(more()));
    let view = changed(&out, &[(HOST, 0), (BOB, 1)]);
    let mut whole = heroes();
    whole.offers[3][1] = vec![18];
    whole.main_names[0] = "Sir Red".to_string();
    whole.custom.extend(more().custom);
    assert_eq!(view.heroes, whole);
    assert_eq!(view.records[0].hero, Some(1));
    assert_eq!(view.selection, Some(0));
}

#[test]
fn the_host_gives_the_colours_a_human_may_play() {
    let mut s = opened(&[BOB, CY]);
    // No selection yet: no colour, not even none.
    refused(&mut s, HOST, colour_of(1, Some(0)), Refusal::BadChoice);
    refused(&mut s, HOST, colour_of(1, None), Refusal::BadChoice);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    // Given: told to all.
    let out = send(&mut s, HOST, colour_of(1, Some(0)));
    let view = changed(&out, &[(HOST, 0), (BOB, 1), (CY, 2)]);
    assert_eq!(view.slots[1].clone().unwrap().colour, Some(0));
    // An empty slot, a slot past eight; tan the computer's alone, yellow nobody's, a colour past
    // eight; red another slot's.
    refused(&mut s, HOST, colour_of(3, Some(1)), Refusal::BadChoice);
    refused(&mut s, HOST, colour_of(8, None), Refusal::BadChoice);
    for colour in [2, 4, 8, 255] {
        refused(&mut s, HOST, colour_of(2, Some(colour)), Refusal::BadChoice);
    }
    refused(&mut s, HOST, colour_of(2, Some(0)), Refusal::BadChoice);
    // The same colour again; the host's own slot.
    send(&mut s, HOST, colour_of(1, Some(0)));
    send(&mut s, HOST, colour_of(0, Some(1)));
    // Bob picks a hero; moved to green, red is no slot's: its hero back to Random.
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(0))));
    send(&mut s, BOB, set(0, SetupChoice::Hero(Some(1))));
    send(
        &mut s,
        BOB,
        set(0, SetupChoice::Bonus(SetupBonus::Artifact)),
    );
    let view = state_to(&send(&mut s, HOST, colour_of(1, Some(3))), HOST);
    assert_eq!(
        view.records[0],
        SetupRecord {
            town: Some(0),
            hero: None,
            bonus: SetupBonus::Artifact,
            handicap: 0
        }
    );
    // None: green freed too.
    let view = state_to(&send(&mut s, HOST, colour_of(1, None)), CY);
    assert_eq!(view.slots[1].clone().unwrap().colour, None);
}

#[test]
fn a_record_changes_by_its_colours_slot_or_the_host() {
    let mut s = ready();
    let record = |s: &mut Setup, conn: ConnId, colour: u8, choice: SetupChoice| {
        let out = send(s, conn, set(colour, choice));
        changed(&out, &[(HOST, 0), (BOB, 1), (CY, 2)]).records[usize::from(colour)]
    };
    // Bob's red: a town of its mask, the hero back to Random; a hero of the town's offer.
    assert_eq!(
        record(&mut s, BOB, 0, SetupChoice::Town(Some(0))).town,
        Some(0)
    );
    assert_eq!(
        record(&mut s, BOB, 0, SetupChoice::Hero(Some(1))).hero,
        Some(1)
    );
    let red = record(&mut s, BOB, 0, SetupChoice::Town(Some(1)));
    assert_eq!((red.town, red.hero), (Some(1), None));
    assert_eq!(
        record(&mut s, BOB, 0, SetupChoice::Hero(Some(16))).hero,
        Some(16)
    );
    assert_eq!(record(&mut s, BOB, 0, SetupChoice::Hero(None)).hero, None);
    let bonus = SetupChoice::Bonus(SetupBonus::Resource);
    assert_eq!(record(&mut s, BOB, 0, bonus).bonus, SetupBonus::Resource);
    // A town not in red's mask, or past the factions; a hero of another town's offer, of none.
    for town in [2, 8, 9, 200] {
        refused(
            &mut s,
            BOB,
            set(0, SetupChoice::Town(Some(town))),
            Refusal::BadChoice,
        );
    }
    refused(
        &mut s,
        BOB,
        set(0, SetupChoice::Hero(Some(0))),
        Refusal::BadChoice,
    );
    record(&mut s, BOB, 0, SetupChoice::Town(None));
    refused(
        &mut s,
        BOB,
        set(0, SetupChoice::Hero(Some(16))),
        Refusal::BadChoice,
    );
    // Ann's blue offers no town: its hero from Tower's offer, its town Random.
    assert_eq!(
        record(&mut s, HOST, 1, SetupChoice::Hero(Some(33))).hero,
        Some(33)
    );
    // Cy's green: hero 0 of Castle's offer, then red may not take it.
    record(&mut s, CY, 3, SetupChoice::Town(Some(0)));
    assert_eq!(
        record(&mut s, CY, 3, SetupChoice::Hero(Some(0))).hero,
        Some(0)
    );
    record(&mut s, BOB, 0, SetupChoice::Town(Some(0)));
    refused(
        &mut s,
        BOB,
        set(0, SetupChoice::Hero(Some(0))),
        Refusal::BadChoice,
    );
    // Another's record, a colour no slot holds, a handicap: not a guest's.
    refused(
        &mut s,
        BOB,
        set(3, SetupChoice::Bonus(SetupBonus::Gold)),
        Refusal::NotYourRecord,
    );
    refused(
        &mut s,
        BOB,
        set(2, SetupChoice::Town(None)),
        Refusal::NotYourRecord,
    );
    refused(
        &mut s,
        BOB,
        set(0, SetupChoice::Handicap(1)),
        Refusal::NotYourRecord,
    );
    refused(
        &mut s,
        NONE,
        set(2, SetupChoice::Town(None)),
        Refusal::NotYourRecord,
    );
    // Nor the host's on a slot's colour.
    refused(
        &mut s,
        HOST,
        set(0, SetupChoice::Town(None)),
        Refusal::NotYourRecord,
    );
    refused(
        &mut s,
        HOST,
        set(3, SetupChoice::Hero(None)),
        Refusal::NotYourRecord,
    );
    // The host: any handicap up to severe; tan's town and bonus, its hero Random alone.
    assert_eq!(
        record(&mut s, HOST, 0, SetupChoice::Handicap(2)).handicap,
        2
    );
    refused(
        &mut s,
        HOST,
        set(0, SetupChoice::Handicap(3)),
        Refusal::BadChoice,
    );
    assert_eq!(
        record(&mut s, HOST, 2, SetupChoice::Town(Some(8))).town,
        Some(8)
    );
    let gold = SetupChoice::Bonus(SetupBonus::Gold);
    assert_eq!(record(&mut s, HOST, 2, gold).bonus, SetupBonus::Gold);
    assert_eq!(record(&mut s, HOST, 2, SetupChoice::Hero(None)).hero, None);
    refused(
        &mut s,
        HOST,
        set(2, SetupChoice::Hero(Some(0))),
        Refusal::BadChoice,
    );
    // A colour nobody plays, one past eight.
    refused(
        &mut s,
        HOST,
        set(5, SetupChoice::Town(None)),
        Refusal::BadChoice,
    );
    refused(
        &mut s,
        HOST,
        set(9, SetupChoice::Handicap(0)),
        Refusal::BadChoice,
    );
    // No selection: a new list.
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
    };
    send(&mut s, HOST, maps);
    refused(
        &mut s,
        HOST,
        set(2, SetupChoice::Town(None)),
        Refusal::BadChoice,
    );
}

#[test]
fn the_host_sets_the_options_and_its_panel() {
    let mut s = opened(&[BOB]);
    let options = |difficulty, duration| ClientMessage::SetupOptions {
        difficulty,
        duration,
    };
    let view = changed(&send(&mut s, HOST, options(4, 0)), &[(HOST, 0), (BOB, 1)]);
    assert_eq!((view.difficulty, view.duration), (4, 0));
    refused(&mut s, HOST, options(5, 0), Refusal::BadChoice);
    refused(&mut s, HOST, options(0, 11), Refusal::BadChoice);
    send(&mut s, HOST, options(0, 10));
    let panel = |panel| ClientMessage::SetupPanel { panel };
    let view = changed(&send(&mut s, HOST, panel(3)), &[(HOST, 0), (BOB, 1)]);
    assert_eq!(view.panel, 3);
    refused(&mut s, HOST, panel(4), Refusal::BadChoice);
}

#[test]
fn a_guest_leaving_frees_its_slot_and_its_colour() {
    let mut s = ready();
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(0))));
    send(&mut s, BOB, set(0, SetupChoice::Hero(Some(1))));
    // Bob leaves: its goodbye, `Left` to the others; red is no slot's, its hero Random.
    let mut out = Vec::new();
    s.handle(BOB, ClientMessage::Leave {}, &mut out);
    let out = decoded(out);
    assert_eq!(
        out.last(),
        Some(&(
            BOB,
            ServerMessage::Goodbye {
                reason: GoodbyeReason::Left
            },
            true
        ))
    );
    let out: Vec<_> = out[..2].iter().map(|(to, m, _)| (*to, m.clone())).collect();
    assert_eq!(
        states(&out),
        [
            (HOST, SetupCause::Left { slot: 1 }, 0),
            (CY, SetupCause::Left { slot: 1 }, 2)
        ]
    );
    let view = state_to(&out, CY);
    assert_eq!((view.slots[1].clone(), view.records[0].hero), (None, None));
    assert_eq!(view.records[0].town, Some(0));
    assert!(!s.holds(BOB));
    assert_eq!(s.info().slots, 2);
    // A connection without a slot: nothing; its `Leave` its goodbye alone.
    let before = s.clone();
    let mut out = Vec::new();
    s.disconnected(NONE, &mut out);
    s.handle(NONE, ClientMessage::Leave {}, &mut out);
    assert_eq!(decoded(out).len(), 1);
    assert_eq!(s, before);
    // A joiner takes the first free slot: Bob's.
    let out = send(&mut s, ConnId(5), join("Di"));
    assert_eq!(state_to(&out, ConnId(5)).you, 1);
}

#[test]
fn the_host_leaving_passes_its_role_to_the_lowest_slot() {
    let mut s = opened(&[BOB, CY, ConnId(4)]);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    send(&mut s, HOST, colour_of(2, Some(3)));
    send(&mut s, HOST, ClientMessage::SetupPanel { panel: 2 });
    send(&mut s, HOST, set(0, SetupChoice::Handicap(1)));
    // Bob's slot 1 left first: Cy's slot 2 is the lowest after the host's.
    let mut out = Vec::new();
    s.disconnected(BOB, &mut out);
    let mut out = Vec::new();
    s.disconnected(HOST, &mut out);
    let out: Vec<_> = decoded(out).into_iter().map(|(to, m, _)| (to, m)).collect();
    let cause = SetupCause::HostLeft { slot: 0 };
    assert_eq!(states(&out), [(CY, cause, 2), (ConnId(4), cause, 3)]);
    let view = state_to(&out, CY);
    assert_eq!((view.host, view.selection, view.panel), (2, None, 0));
    assert_eq!(view.heroes, SetupHeroes::default());
    assert_eq!(view.records, [SetupRecord::default(); 8]);
    assert!(
        view.slots
            .iter()
            .flatten()
            .all(|slot| slot.colour.is_none())
    );
    assert_eq!(s.info().host, "Cy");
    // The list gone: the new host's own, from its own files.
    refused(&mut s, CY, select(0, heroes()), Refusal::BadChoice);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![other()],
    };
    let out = send(&mut s, CY, maps);
    assert_eq!(states(&out).len(), 2);
    refused(
        &mut s,
        ConnId(4),
        ClientMessage::SetupPanel { panel: 1 },
        Refusal::NotSetupHost,
    );
}

#[test]
fn the_last_slot_leaving_ends_the_setup() {
    let mut s = opened(&[BOB]);
    let mut out = Vec::new();
    s.disconnected(BOB, &mut out);
    s.disconnected(HOST, &mut out);
    assert_eq!(
        decoded(out).len(),
        1,
        "Bob's leaving told to the host alone"
    );
    assert!(s.ended());
    let info = s.info();
    assert_eq!((info.slots, info.full, info.host.as_str()), (0, false, ""));
}

/// `conn`'s Begin: the answer, and the frames, decoded.
fn begin(s: &mut Setup, conn: ConnId) -> (Result<(), Refusal>, Vec<(ConnId, ServerMessage)>) {
    let mut out = Vec::new();
    let answer = s.begin(conn, &mut out);
    let out = decoded(out).into_iter().map(|(to, m, _)| (to, m));
    (answer, out.collect())
}

/// [`Setup::resume`]'s frames, decoded.
fn resumed(s: &mut Setup, reason: Option<Refusal>) -> Vec<(ConnId, ServerMessage)> {
    let mut out = Vec::new();
    s.resume(reason, &mut out);
    let out = decoded(out).into_iter().map(|(to, m, _)| (to, m));
    out.collect()
}

#[test]
fn the_host_begins_on_the_originals_conditions() {
    let begins = |s: &mut Setup, conn, reason| {
        let before = s.clone();
        assert_eq!(begin(s, conn), (Err(reason), vec![]));
        assert_eq!(*s, before);
        assert!(!s.begins(HOST));
    };
    // No map (530), before the colours; then the host's slot without one (531), before the count.
    let mut s = opened(&[BOB, CY]);
    begins(&mut s, HOST, Refusal::NoSelection);
    let mut s = ready();
    for conn in [BOB, NONE] {
        begins(&mut s, conn, Refusal::NotSetupHost);
    }
    send(&mut s, HOST, colour_of(0, None));
    begins(&mut s, HOST, Refusal::NoColour);
    // One slot with a colour (83).
    send(&mut s, HOST, colour_of(0, Some(1)));
    send(&mut s, HOST, colour_of(1, None));
    send(&mut s, HOST, colour_of(2, None));
    begins(&mut s, HOST, Refusal::TooFewPlayers);
    // Two, Cy without one: it begins, each slot told.
    send(&mut s, HOST, colour_of(1, Some(0)));
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(1))));
    let (answer, out) = begin(&mut s, HOST);
    assert_eq!(answer, Ok(()));
    let beginning = SetupCause::Beginning {};
    assert_eq!(
        states(&out),
        [
            (HOST, beginning, 0),
            (BOB, beginning, 1),
            (CY, beginning, 2)
        ]
    );
    assert!(state_to(&out, BOB).beginning);
    assert!(s.begins(HOST) && !s.begins(BOB));
    let mut records = [SetupRecord::default(); 8];
    records[0].town = Some(1);
    let begun = Begun {
        rules: "custom".to_string(),
        summary: summary(),
        records,
        difficulty: 2,
        duration: 10,
        seats: vec![(HOST, Some(1)), (BOB, Some(0)), (CY, None)],
    };
    assert_eq!(s.begun(), Ok(begun));
}

#[test]
fn a_setup_that_begins_holds_still_but_for_a_line_and_a_leaving() {
    let mut s = ready();
    assert_eq!(begin(&mut s, HOST).0, Ok(()));
    let info = s.info();
    assert!(info.full && info.slots == 3, "listed closed to joiners");
    refused(&mut s, NONE, join("Di"), Refusal::SetupBeginning);
    for message in [
        ClientMessage::SetupMaps {
            from: 0,
            entries: vec![],
        },
        select(1, heroes()),
        ClientMessage::SetupHeroes {
            heroes: Box::new(more()),
        },
        colour_of(1, None),
        set(1, SetupChoice::Handicap(1)),
        ClientMessage::SetupOptions {
            difficulty: 0,
            duration: 0,
        },
        ClientMessage::SetupPanel { panel: 1 },
    ] {
        refused(&mut s, HOST, message, Refusal::SetupBeginning);
    }
    let before = s.clone();
    assert_eq!(begin(&mut s, HOST), (Err(Refusal::SetupBeginning), vec![]));
    let line = ClientMessage::Say {
        to: None,
        text: "Ready.".to_string(),
    };
    assert_eq!(send(&mut s, BOB, line).len(), 2);
    assert_eq!(s, before);
    // Refused: the host hears why, every slot that it goes on, as it was.
    let reason = Refusal::OtherMap;
    let out = resumed(&mut s, Some(reason));
    assert_eq!(out[0], (HOST, ServerMessage::Refused { reason }));
    let slots = [(HOST, 0), (BOB, 1), (CY, 2)];
    assert!(!changed(&out[1..], &slots).beginning);
    assert_eq!(s, ready());
    // Told already: the state alone.
    begin(&mut s, HOST).0.unwrap();
    changed(&resumed(&mut s, None), &slots);
    // Guests left while it began: the conditions no longer hold once the file is there.
    begin(&mut s, HOST).0.unwrap();
    let mut out = Vec::new();
    s.disconnected(BOB, &mut out);
    assert_eq!(s.begun().map(|begun| begun.seats.len()), Ok(2));
    s.disconnected(CY, &mut out);
    assert!(s.begins(HOST));
    assert_eq!(s.begun(), Err(Refusal::TooFewPlayers));
}

#[test]
fn the_host_leaving_ends_its_begin() {
    let mut s = ready();
    begin(&mut s, HOST).0.unwrap();
    let mut out = Vec::new();
    s.disconnected(HOST, &mut out);
    let out: Vec<_> = decoded(out).into_iter().map(|(to, m, _)| (to, m)).collect();
    let left = SetupCause::HostLeft { slot: 0 };
    assert_eq!(states(&out), [(BOB, left, 1), (CY, left, 2)]);
    assert!(!state_to(&out, BOB).beginning && !s.begins(BOB) && !s.begins(HOST));
    // Bob the host of a slot past a newcomer's: seated first, the whole game's host.
    send(&mut s, HOST, join("Di"));
    let entries = vec![summary()];
    send(&mut s, BOB, ClientMessage::SetupMaps { from: 0, entries });
    send(&mut s, BOB, select(0, heroes()));
    for (slot, colour) in [(0, 0), (1, 1)] {
        send(&mut s, BOB, colour_of(slot, Some(colour)));
    }
    begin(&mut s, BOB).0.unwrap();
    let seats = vec![(BOB, Some(1)), (HOST, Some(0)), (CY, None)];
    assert_eq!(s.begun().map(|begun| begun.seats), Ok(seats));
}

#[test]
fn a_line_goes_to_every_other_slot_and_a_whisper_is_refused() {
    let mut s = opened(&[BOB, CY]);
    let say = |to: Option<u8>, text: &str| ClientMessage::Say {
        to,
        text: text.to_string(),
    };
    let before = s.clone();
    let out = send(&mut s, BOB, say(None, "Well met."));
    let said = ServerMessage::Said {
        from: 1,
        whisper: false,
        text: "Well met.".to_string(),
    };
    assert_eq!(out, [(HOST, said.clone()), (CY, said)]);
    assert_eq!(s, before, "a line changes nothing");
    refused(&mut s, BOB, say(Some(0), "Ally?"), Refusal::BadLine);
    refused(&mut s, BOB, say(None, ""), Refusal::BadLine);
    // A connection without a slot: as a game's chat.
    let out = send(&mut s, NONE, say(None, "Hi"));
    let unseated = ServerMessage::GameRejected {
        n: 0,
        seq: 0,
        code: GameReject::NotSeated {},
    };
    assert_eq!(out, [(NONE, unseated)]);
}

#[test]
fn a_games_messages_are_answered_as_in_no_game() {
    let mut s = opened(&[BOB]);
    let before = s.clone();
    let no_game = ServerMessage::Refused {
        reason: Refusal::NoSuchGame,
    };
    for message in [
        ClientMessage::Join {
            game: 7,
            seat: Seat::Attacker,
            token: None,
        },
        ClientMessage::GameJoin {
            game: 7,
            player: 0,
            token: None,
        },
        ClientMessage::GameWatch { game: 7 },
        ClientMessage::OpenSetup {
            seq: 1,
            rules: "custom".to_string(),
            name: "Again".to_string(),
            player: "Bob".to_string(),
        },
    ] {
        assert_eq!(send(&mut s, BOB, message), [(BOB, no_game.clone())]);
    }
    let game = |seq| ServerMessage::GameRejected {
        n: 0,
        seq,
        code: GameReject::NotSeated {},
    };
    for message in [
        ClientMessage::GameCommand {
            seq: 3,
            command: GameCommand::EndTurn {},
        },
        ClientMessage::GameQuery {
            seq: 3,
            query: GameQuery::Rumour,
        },
        ClientMessage::Resign { seq: 3 },
        ClientMessage::FetchMap { seq: 3 },
        ClientMessage::GameAuto { seq: 3, cast: true },
        ClientMessage::GameAutoAnswer { seq: 3, ok: true },
    ] {
        assert_eq!(send(&mut s, BOB, message), [(BOB, game(3))]);
    }
    let battle = |seq| ServerMessage::Rejected {
        n: 0,
        seq,
        code: RejectCode::NotSeated,
    };
    for message in [
        ClientMessage::Command {
            seq: 4,
            command: Command::Wait {},
        },
        ClientMessage::Query {
            seq: 4,
            query: Query::CreatureCastTargets {},
        },
        ClientMessage::FetchReplay { seq: 4 },
        ClientMessage::FetchRecord { seq: 4 },
        ClientMessage::Pause { seq: 4 },
        ClientMessage::SetSpectators { seq: 4, open: true },
        ClientMessage::ProposePause { seq: 4, ms: 1000 },
        ClientMessage::AnswerPause {
            seq: 4,
            accept: true,
        },
    ] {
        assert_eq!(send(&mut s, BOB, message), [(BOB, battle(4))]);
    }
    // The connection's and the lobby's: not the setup's.
    for message in [
        ClientMessage::Ping { nonce: 1 },
        ClientMessage::ListGames { seq: 5 },
        ClientMessage::SetupBegin { seq: 5, size: 9 },
    ] {
        assert_eq!(send(&mut s, BOB, message), []);
    }
    assert_eq!(s, before);
}
