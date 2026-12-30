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
use crate::setup::{Begun, Bounds, Setup, is_name, is_player_name};
use crate::wire::game::{GameCommand, GameQuery, GameReject};
use crate::wire::setup::{
    CustomHero, MainHero, MapFormat, MapSummary, SetupBonus, SetupCause, SetupChoice, SetupHeroes,
    SetupInfo, SetupLook, SetupRecord, SetupSlot, SetupView, SummarySeat,
};
use crate::wire::{
    ClientMessage, Command, GoodbyeReason, Query, Refusal, RejectCode, Seat, ServerMessage,
};

/// The connections: the host's, two guests', and one without a slot.
pub(super) const HOST: ConnId = ConnId(1);
pub(super) const BOB: ConnId = ConnId(2);
pub(super) const CY: ConnId = ConnId(3);
pub(super) const NONE: ConnId = ConnId(9);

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
        save: None,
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
        record: SetupRecord {
            town: Some(2),
            hero: Some(32),
            bonus: SetupBonus::Resource,
            handicap: 1,
        },
    });
    slots[3] = Some(SetupSlot {
        name: "Bob".to_string(),
        colour: None,
        record: SetupRecord::default(),
    });
    let mut computers = [SetupRecord::default(); 8];
    computers[2].town = Some(8);
    SetupView {
        game: 7,
        name: "Duel night".to_string(),
        rules: "custom".to_string(),
        slots,
        host: 0,
        you: 3,
        computers,
        difficulty: 2,
        duration: 10,
        selection: Some(0),
        look: SetupLook {
            key: 1,
            descending: true,
            size: 72,
            top: 3,
        },
        panel: 2,
        beginning: true,
        load: false,
    }
}

/// A game in setup's bounds: four entries, `turndur.txt`'s eleven durations.
pub(super) const BOUNDS: Bounds = Bounds {
    list_entries: 4,
    durations: 11,
};

/// Game 7 in setup, no slot held yet.
pub(super) fn fresh() -> Setup {
    lasting(10)
}

/// [`fresh`], its rules' turns of the duration `duration`.
fn lasting(duration: u8) -> Setup {
    let named = (7, "Duel night".to_string(), "custom".to_string());
    Setup::new(named, (2, duration), BOUNDS)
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
pub(super) fn send(
    s: &mut Setup,
    conn: ConnId,
    message: ClientMessage,
) -> Vec<(ConnId, ServerMessage)> {
    let mut out = Vec::new();
    s.handle(conn, message, &mut out);
    let out = decoded(out);
    assert!(out.iter().all(|(_, _, close)| !close), "{out:?}");
    out.into_iter().map(|(to, m, _)| (to, m)).collect()
}

/// `JoinSetup` of game 7 as `player`.
pub(super) fn join(player: &str) -> ClientMessage {
    ClientMessage::JoinSetup {
        game: 7,
        player: player.to_string(),
    }
}

/// The states `out` tells, each with its connection, its cause and its receiver's slot.
pub(super) fn states(out: &[(ConnId, ServerMessage)]) -> Vec<(ConnId, SetupCause, u8)> {
    let state = |(to, m): &(ConnId, ServerMessage)| match m {
        ServerMessage::SetupState { cause, state } => Some((*to, *cause, state.you)),
        _ => None,
    };
    out.iter().filter_map(state).collect()
}

/// The state `out` tells `conn`.
pub(super) fn state_to(out: &[(ConnId, ServerMessage)], conn: ConnId) -> SetupView {
    let state = out.iter().find_map(|(to, m)| match m {
        ServerMessage::SetupState { state, .. } if *to == conn => Some(state),
        _ => None,
    });
    *state.unwrap().clone()
}

/// The selected map's heroes `out` tells: each time its connection, whether they begin the
/// selection's, and they.
pub(super) fn told_heroes(out: &[(ConnId, ServerMessage)]) -> Vec<(ConnId, bool, SetupHeroes)> {
    let heroes = |(to, m): &(ConnId, ServerMessage)| match m {
        ServerMessage::SetupHeroes { first, heroes } => Some((*to, *first, (**heroes).clone())),
        _ => None,
    };
    out.iter().filter_map(heroes).collect()
}

/// Each held slot's colour in `view`, by slot.
pub(super) fn colours_of(view: &SetupView) -> [Option<u8>; 8] {
    (view.slots.each_ref()).map(|slot| slot.as_ref().and_then(|slot| slot.colour))
}

/// `Changed` told to every connection of `conns`, each its own slot, and nothing else.
pub(super) fn changed(out: &[(ConnId, ServerMessage)], conns: &[(ConnId, u8)]) -> SetupView {
    let told: Vec<_> = conns
        .iter()
        .map(|&(conn, you)| (conn, SetupCause::Changed {}, you))
        .collect();
    assert_eq!(states(out), told);
    assert_eq!(out.len(), conns.len(), "the state alone");
    state_to(out, conns[0].0)
}

/// Refused `reason`, to `conn` alone, the setup unchanged.
pub(super) fn refused(s: &mut Setup, conn: ConnId, message: ClientMessage, reason: Refusal) {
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
        last: true,
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    let out = send(&mut s, HOST, colours(&[Some(1), Some(0), Some(3)]));
    assert_eq!(states(&out).len(), 3, "{out:?}");
    s
}

/// `SetupSelect` of `entry` with `heroes`.
pub(super) fn select(entry: u32, heroes: SetupHeroes) -> ClientMessage {
    ClientMessage::SetupSelect {
        entry: Some(entry),
        heroes: Box::new(heroes),
    }
}

/// `SetupColours` of the first slots, the others none.
pub(super) fn colours(slots: &[Option<u8>]) -> ClientMessage {
    let mut colours = [None; 8];
    colours[..slots.len()].copy_from_slice(slots);
    ClientMessage::SetupColours { colours }
}

/// `SetupSet` of `colour`'s record.
pub(super) fn set(colour: u8, choice: SetupChoice) -> ClientMessage {
    ClientMessage::SetupSet { colour, choice }
}

/// `s`'s state as the host sees it, by a request that changes nothing (the panel shown again,
/// none): told to the host alone.
fn now(s: &mut Setup) -> SetupView {
    let before = s.clone();
    let out = send(s, HOST, ClientMessage::SetupPanel { panel: 0 });
    assert_eq!((out.len(), &*s), (1, &before));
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
            colour: None,
            record: SetupRecord::default(),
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
                    entries: vec![],
                    last: false,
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
    for name in ["", "Twenty-one characters", "Tab\there"] {
        assert!(!is_name(name) && !is_player_name(name));
        refused(&mut s, CY, join(name), Refusal::BadName);
    }
    assert!(is_name("Nineteen characters") && is_name("Été"));
    // Nor one that reads as the system's lines' mark (v172); a game may be named so.
    for name in ["System", "<SYSTEM>", " sys-tem: "] {
        assert!(is_name(name) && !is_player_name(name));
        refused(&mut s, CY, join(name), Refusal::BadName);
    }
    assert!(is_player_name("Systema") && is_player_name("The System") && is_player_name("???"));
    // A player's name holds one more than a game's (E24 M8 T10): the name edit's room.
    let twenty = "Twenty characters!!!";
    assert!(!is_name(twenty) && is_player_name(twenty));
    let joined = state_to(&send(&mut s, CY, join(twenty)), CY);
    assert_eq!(
        joined
            .slots
            .iter()
            .flatten()
            .filter(|s| s.name == twenty)
            .count(),
        1
    );
}

#[test]
fn the_hosts_requests_are_refused_from_a_guest() {
    let mut s = ready();
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![],
        last: true,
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
        colours(&[]),
        ClientMessage::SetupLook {
            look: SetupLook::default(),
        },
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
    // A new list: told to the others as it came, then the state, which it does not change (no
    // selection before), to the host.
    let first = vec![summary(), other()];
    let out = send(
        &mut s,
        HOST,
        ClientMessage::SetupMaps {
            from: 0,
            entries: first.clone(),
            last: true,
        },
    );
    let list = ServerMessage::SetupList {
        from: 0,
        entries: first,
        last: true,
    };
    assert_eq!(out[..2], [(BOB, list.clone()), (CY, list)]);
    changed(&out[2..], &[(HOST, 0)]);
    // Appended at its length: told as it came, the state the same, so to the host alone.
    let out = send(
        &mut s,
        HOST,
        ClientMessage::SetupMaps {
            from: 2,
            entries: vec![summary()],
            last: true,
        },
    );
    assert_eq!(
        out[0],
        (
            BOB,
            ServerMessage::SetupList {
                from: 2,
                entries: vec![summary()],
                last: true
            }
        )
    );
    assert_eq!(states(&out), [(HOST, SetupCause::Changed {}, 0)]);
    assert_eq!(out.len(), 3);
    // A joiner gets the whole list; no heroes without a selection.
    let out = send(&mut s, ConnId(4), join("Di"));
    let whole = vec![summary(), other(), summary()];
    assert_eq!(
        out.last(),
        Some(&(
            ConnId(4),
            ServerMessage::SetupList {
                from: 0,
                entries: whole,
                last: true
            }
        ))
    );
    // Neither 0 nor the list's length; past the bound of four, in a new list and appended.
    let maps = |from: u32, entries: Vec<MapSummary>| ClientMessage::SetupMaps {
        from,
        entries,
        last: true,
    };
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
fn the_list_is_whole_at_the_hosts_word() {
    let mut s = opened(&[BOB]);
    let maps = |from, last| ClientMessage::SetupMaps {
        from,
        entries: vec![summary()],
        last,
    };
    let lists = |out: &[(ConnId, ServerMessage)]| -> Vec<(ConnId, u32, usize, bool)> {
        let list = |(to, m): &(ConnId, ServerMessage)| match m {
            ServerMessage::SetupList {
                from,
                entries,
                last,
            } => Some((*to, *from, entries.len(), *last)),
            _ => None,
        };
        out.iter().filter_map(list).collect()
    };
    // Its first piece, and a joiner meanwhile: not whole yet; its last piece: whole.
    let out = send(&mut s, HOST, maps(0, false));
    assert_eq!(lists(&out), [(BOB, 0, 1, false)]);
    let out = send(&mut s, CY, join("Cy"));
    assert_eq!(lists(&out), [(CY, 0, 1, false)]);
    let out = send(&mut s, HOST, maps(1, true));
    assert_eq!(lists(&out), [(BOB, 1, 1, true), (CY, 1, 1, true)]);
    let out = send(&mut s, ConnId(4), join("Di"));
    assert_eq!(lists(&out), [(ConnId(4), 0, 2, true)]);
    // The host gone, its list with it: the next host's is not there yet.
    s.disconnected(HOST, &mut Vec::new());
    let out = send(&mut s, HOST, join("Ann"));
    assert_eq!(lists(&out), [(HOST, 0, 0, false)]);
}

#[test]
fn a_new_list_or_selection_resets_the_picks_and_gives_the_colours_anew() {
    let mut s = ready();
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(1))));
    send(&mut s, HOST, set(0, SetupChoice::Handicap(2)));
    send(&mut s, CY, set(3, SetupChoice::Bonus(SetupBonus::Gold)));
    send(&mut s, HOST, set(2, SetupChoice::Town(Some(8))));
    send(&mut s, HOST, set(2, SetupChoice::Handicap(1)));
    let view = now(&mut s);
    assert_eq!((view.record(0).town, view.record(0).handicap), (Some(1), 2));
    assert_eq!(view.record(3).bonus, SetupBonus::Gold);
    assert_eq!(view.record(2), view.computers[2]);
    assert_eq!(view.computers[2].town, Some(8));
    // Another selection: every town and hero Random, a slot's and a computer's; the bonuses and
    // handicaps kept (the original's 0x585774); blue and green, the other map's humans' colours,
    // to the first two slots, none left for Cy's. Its heroes to the others first.
    let out = send(&mut s, HOST, select(1, more()));
    assert_eq!(told_heroes(&out), [(BOB, true, more()), (CY, true, more())]);
    let view = changed(&out[2..], &[(HOST, 0), (BOB, 1), (CY, 2)]);
    assert_eq!(view.selection, Some(1));
    assert_eq!(colours_of(&view)[..3], [Some(1), Some(3), None]);
    let severe = SetupRecord {
        handicap: 2,
        ..SetupRecord::default()
    };
    let gold = SetupRecord {
        bonus: SetupBonus::Gold,
        ..SetupRecord::default()
    };
    let record = |view: &SetupView, slot: usize| view.slots[slot].as_ref().unwrap().record;
    assert_eq!((record(&view, 1), record(&view, 2)), (severe, gold));
    assert_eq!(
        (view.computers[2].town, view.computers[2].handicap),
        (None, 1)
    );
    // The same map again: as anew.
    let out = send(&mut s, HOST, select(1, more()));
    assert_eq!(states(&out), [(HOST, SetupCause::Changed {}, 0)]);
    assert_eq!(told_heroes(&out).len(), 2);
    // None (a filter no map fits): no colour, no heroes to tell; with heroes refused.
    let none = |heroes: SetupHeroes| ClientMessage::SetupSelect {
        entry: None,
        heroes: Box::new(heroes),
    };
    refused(&mut s, HOST, none(more()), Refusal::BadChoice);
    let out = send(&mut s, HOST, none(SetupHeroes::default()));
    let view = changed(&out, &[(HOST, 0), (BOB, 1), (CY, 2)]);
    assert_eq!((view.selection, colours_of(&view)), (None, [None; 8]));
    // A new list: no selection, every colour none, its first row the top.
    send(&mut s, HOST, select(0, heroes()));
    let look = SetupLook {
        key: 4,
        descending: true,
        size: 0,
        top: 1,
    };
    send(&mut s, HOST, ClientMessage::SetupLook { look });
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
        last: true,
    };
    let out = send(&mut s, HOST, maps);
    let view = state_to(&out, HOST);
    assert_eq!((view.selection, colours_of(&view)), (None, [None; 8]));
    assert_eq!(view.look, SetupLook { top: 0, ..look });
    // An appended piece changes neither.
    send(&mut s, HOST, select(0, heroes()));
    let maps = ClientMessage::SetupMaps {
        from: 1,
        entries: vec![other()],
        last: true,
    };
    let view = state_to(&send(&mut s, HOST, maps), HOST);
    assert_eq!(view.selection, Some(0));
    assert_eq!(colours_of(&view)[..3], [Some(0), Some(1), Some(3)]);
}

#[test]
fn a_joiner_alone_takes_a_colour_whatever_the_host_shows() {
    // MCL-Q130 (b): each panel of the host's, the advanced options shown (2) or not. Ann blue, Bob
    // red, Cy green as the host gave them; nobody's colour, town, hero, bonus or handicap changes.
    for panel in 0..=3 {
        let mut s = ready();
        send(&mut s, HOST, ClientMessage::SetupPanel { panel });
        s.disconnected(BOB, &mut Vec::new());
        send(&mut s, CY, set(3, SetupChoice::Town(Some(0))));
        send(&mut s, CY, set(3, SetupChoice::Bonus(SetupBonus::Gold)));
        let before = state_to(&send(&mut s, HOST, set(3, SetupChoice::Handicap(1))), HOST);
        let out = send(&mut s, ConnId(4), join("Di"));
        let view = state_to(&out, ConnId(4));
        assert_eq!(colours_of(&view)[..3], [Some(1), Some(0), Some(3)]);
        for slot in [0, 2] {
            assert_eq!(view.slots[slot], before.slots[slot], "panel {panel}");
        }
        assert_eq!(view.record(3).town, Some(0));
        // None left for the next one.
        let view = state_to(&send(&mut s, ConnId(5), join("Ed")), HOST);
        assert_eq!(
            colours_of(&view)[..4],
            [Some(1), Some(0), Some(3), None],
            "panel {panel}"
        );
    }
    let mut s = ready();
    let out = send(&mut s, ConnId(4), join("Di"));
    // The joiner hears the selected map's heroes, whole, after the list.
    assert_eq!(told_heroes(&out), [(ConnId(4), true, heroes())]);
    assert_eq!(out.len(), 6);
    // One whose colour the host took keeps none.
    s.disconnected(ConnId(4), &mut Vec::new());
    send(&mut s, HOST, colours(&[Some(3), None, Some(0)]));
    let view = state_to(&send(&mut s, ConnId(4), join("Di")), HOST);
    assert_eq!(colours_of(&view)[..4], [Some(3), None, Some(0), Some(1)]);
}

#[test]
fn the_host_shows_its_list_within_its_bounds() {
    let mut s = opened(&[BOB]);
    let look = |look| ClientMessage::SetupLook { look };
    let shown = SetupLook {
        key: 5,
        descending: true,
        size: 144,
        top: 3,
    };
    let view = changed(&send(&mut s, HOST, look(shown)), &[(HOST, 0), (BOB, 1)]);
    assert_eq!(view.look, shown);
    // The same again: to the host alone.
    let out = send(&mut s, HOST, look(shown));
    assert_eq!(changed(&out, &[(HOST, 0)]).look, shown);
    for past in [
        SetupLook { key: 6, ..shown },
        SetupLook { size: 73, ..shown },
        SetupLook { top: 4, ..shown },
        SetupLook {
            top: u32::MAX,
            ..shown
        },
    ] {
        refused(&mut s, HOST, look(past), Refusal::BadChoice);
    }
}

#[test]
fn a_request_after_the_selection_sends_its_heroes_no_more() {
    // R7-7: the heroes at their bounds, their names of control characters, six bytes each in
    // JSON; the slots' names at theirs.
    let mut s = fresh();
    for conn in [1, 2, 3, 4, 5, 6, 7, 8].map(ConnId) {
        send(&mut s, conn, join(&"\u{1D518}".repeat(19)));
    }
    let mut most = SetupHeroes::default();
    most.offers
        .iter_mut()
        .flatten()
        .for_each(|offer| *offer = (100..116).collect());
    most.main_names
        .iter_mut()
        .for_each(|name| *name = "\u{1}".repeat(60));
    most.custom = vec![
        CustomHero {
            hero_type: 100,
            portrait: Some(100),
            name: "\u{1}".repeat(60),
        };
        256
    ];
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
        last: true,
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, most));
    let bytes = |s: &mut Setup, conn, message| {
        let mut out = Vec::new();
        s.handle(conn, message, &mut out);
        out.iter().map(|o| o.frame.len()).sum::<usize>()
    };
    let again = ClientMessage::SetupPanel { panel: 0 };
    assert!(bytes(&mut s, HOST, again) < 3_000, "to the host alone");
    let shown = ClientMessage::SetupPanel { panel: 1 };
    assert!(bytes(&mut s, HOST, shown) < 8 * 3_000, "to all eight");
}

#[test]
fn a_selection_is_refused_past_its_list_or_its_bounds() {
    let mut s = opened(&[BOB]);
    refused(&mut s, HOST, select(0, heroes()), Refusal::BadChoice);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
        last: true,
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
    assert_eq!(told_heroes(&out), [(BOB, true, edge)]);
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
        last: true,
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    send(&mut s, HOST, colours(&[None, Some(0)]));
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
    // The rest: told as it came, the state the same, so to the host alone; a joiner hears them
    // filled in, the customised heroes appended.
    let out = send(&mut s, HOST, add(more()));
    assert_eq!(told_heroes(&out), [(BOB, false, more())]);
    let view = changed(&out[1..], &[(HOST, 0)]);
    let mut whole = heroes();
    whole.offers[3][1] = vec![18];
    whole.main_names[0] = "Sir Red".to_string();
    whole.custom.extend(more().custom);
    assert_eq!((view.record(0).hero, view.selection), (Some(1), Some(0)));
    let out = send(&mut s, CY, join("Cy"));
    assert_eq!(told_heroes(&out), [(CY, true, whole)]);
}

#[test]
fn the_host_gives_the_colours_a_human_may_play() {
    let mut s = opened(&[BOB, CY]);
    // No selection yet: no colour; none changes nothing.
    refused(&mut s, HOST, colours(&[Some(0)]), Refusal::BadChoice);
    changed(&send(&mut s, HOST, colours(&[])), &[(HOST, 0)]);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary()],
        last: true,
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
    // Two exchanged in one request, a third given up: told once, to all.
    let all = [(HOST, 0), (BOB, 1), (CY, 2)];
    let given = [Some(1), Some(0)];
    let view = changed(&send(&mut s, HOST, colours(&given)), &all);
    assert_eq!(colours_of(&view)[..3], [Some(1), Some(0), None]);
    // An empty slot's; tan the computer's alone, yellow nobody's, a colour past eight; one twice:
    // the whole refused.
    let empty = [Some(1), Some(0), None, Some(3)];
    refused(&mut s, HOST, colours(&empty), Refusal::BadChoice);
    for colour in [2, 4, 8, 255, 0, 1] {
        let given = [Some(1), Some(0), Some(colour)];
        refused(&mut s, HOST, colours(&given), Refusal::BadChoice);
    }
    // The same again: to the host alone.
    changed(&send(&mut s, HOST, colours(&given)), &[(HOST, 0)]);
}

#[test]
fn a_players_record_goes_with_it_when_its_colour_changes_hands() {
    // R7-3: the computer's red a town, a bonus, by the host; then Bob's: its own, Random.
    let mut s = ready();
    let own = |town, hero, bonus, handicap| SetupRecord {
        town,
        hero,
        bonus,
        handicap,
    };
    send(&mut s, HOST, colours(&[Some(1), None, Some(3)]));
    send(&mut s, HOST, set(0, SetupChoice::Town(Some(1))));
    send(&mut s, HOST, set(0, SetupChoice::Bonus(SetupBonus::Gold)));
    let computer = own(Some(1), None, SetupBonus::Gold, 0);
    assert_eq!(now(&mut s).record(0), computer);
    let given = colours(&[Some(1), Some(0), Some(3)]);
    let view = state_to(&send(&mut s, HOST, given), BOB);
    assert_eq!(view.record(0), SetupRecord::default());
    // Bob picks; moved to green, exchanged with Cy: his bonus and handicap with him, his town and
    // hero Random, Cy's too.
    send(&mut s, BOB, set(0, SetupChoice::Town(Some(0))));
    send(&mut s, BOB, set(0, SetupChoice::Hero(Some(1))));
    send(
        &mut s,
        BOB,
        set(0, SetupChoice::Bonus(SetupBonus::Artifact)),
    );
    send(&mut s, HOST, set(0, SetupChoice::Handicap(2)));
    send(&mut s, CY, set(3, SetupChoice::Town(Some(8))));
    let bob = own(Some(0), Some(1), SetupBonus::Artifact, 2);
    assert_eq!(now(&mut s).record(0), bob);
    let exchanged = colours(&[Some(1), Some(3), Some(0)]);
    let view = state_to(&send(&mut s, HOST, exchanged), BOB);
    assert_eq!(view.record(3), own(None, None, SetupBonus::Artifact, 2));
    assert_eq!(view.record(0), SetupRecord::default());
    // Given up: red is the computer's again, as the host left it; Bob keeps his own.
    let view = state_to(&send(&mut s, HOST, colours(&[Some(1)])), BOB);
    assert_eq!(view.record(0), computer);
    let kept = view.slots[1].as_ref().unwrap().record;
    assert_eq!(kept, own(None, None, SetupBonus::Artifact, 2));
    // A colour past eight has none.
    assert_eq!(view.record(9), SetupRecord::default());
    // Begun with what each row shows.
    send(&mut s, HOST, colours(&[Some(1), Some(3)]));
    begin(&mut s, HOST).0.unwrap();
    let begun = s.begun().unwrap();
    assert_eq!((begun.records[0], begun.records[3]), (computer, kept));
}

#[test]
fn a_record_changes_by_its_colours_slot_or_the_host() {
    let mut s = ready();
    let record = |s: &mut Setup, conn: ConnId, colour: u8, choice: SetupChoice| {
        let out = send(s, conn, set(colour, choice));
        let view = state_to(&out, conn);
        // Told to all, or to its sender alone where nothing changed.
        assert!([1, 3].contains(&out.len()) && states(&out).len() == out.len());
        view.record(colour)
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
        last: true,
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
    // The rules' first, the last at most (R7-10).
    for (rules, first) in [(3, 3), (11, 10)] {
        let out = send(&mut lasting(rules), HOST, join("Ann"));
        assert_eq!(state_to(&out, HOST).duration, first);
    }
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
    assert_eq!(view.slots[1], None);
    assert_eq!(view.record(0), SetupRecord::default(), "the computer's own");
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
        last: true,
    };
    send(&mut s, HOST, maps);
    send(&mut s, HOST, select(0, heroes()));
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
    assert_eq!(colours_of(&view), [None; 8]);
    assert_eq!(s.info().host, "Cy");
    // The list gone: the new host's own, from its own files.
    refused(&mut s, CY, select(0, heroes()), Refusal::BadChoice);
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![other()],
        last: true,
    };
    let out = send(&mut s, CY, maps);
    assert_eq!(out.len(), 2, "the list to Di, the state to Cy");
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
    let answer = s.begin(conn, Ok(()), &mut out);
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
    send(&mut s, HOST, colours(&[None, Some(0), Some(3)]));
    begins(&mut s, HOST, Refusal::NoColour);
    // One slot with a colour (83).
    send(&mut s, HOST, colours(&[Some(1)]));
    begins(&mut s, HOST, Refusal::TooFewPlayers);
    // The upload's own refusal after them all (R7-4), nothing changed.
    let late = Err(Refusal::MapUnreadable);
    let before = s.clone();
    assert_eq!(
        s.begin(HOST, late, &mut vec![]),
        Err(Refusal::TooFewPlayers)
    );
    send(&mut s, HOST, colours(&[Some(1), Some(0)]));
    assert_eq!(s.begin(HOST, late, &mut vec![]), late);
    send(&mut s, HOST, colours(&[Some(1)]));
    assert_eq!(s, before);
    // Two, Cy without one: it begins, each slot told.
    send(&mut s, HOST, colours(&[Some(1), Some(0)]));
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
        // Bob on red, Ann on blue.
        names: ["Bob", "Ann", "", "", "", "", "", ""].map(str::to_string),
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
            last: true,
        },
        select(1, heroes()),
        ClientMessage::SetupHeroes {
            heroes: Box::new(more()),
        },
        colours(&[]),
        ClientMessage::SetupLook {
            look: SetupLook::default(),
        },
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
    send(
        &mut s,
        BOB,
        ClientMessage::SetupMaps {
            from: 0,
            entries,
            last: true,
        },
    );
    send(&mut s, BOB, select(0, heroes()));
    send(&mut s, BOB, colours(&[Some(0), Some(1)]));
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
            load: true,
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
        ClientMessage::SaveGame {
            seq: 3,
            name: "Friday".to_string(),
        },
    ] {
        assert_eq!(send(&mut s, BOB, message), [(BOB, game(3))]);
    }
    let held = ClientMessage::TradeHeld { place: None };
    assert_eq!(send(&mut s, BOB, held), [(BOB, game(0))]);
    let word = ClientMessage::TurnBegun { day: 1 };
    assert_eq!(send(&mut s, BOB, word), [(BOB, game(0))]);
    let screen = crate::wire::game::BegunScreen::LevelUp { hero: 0, level: 2 };
    let word = ClientMessage::ScreenBegun { screen };
    assert_eq!(send(&mut s, BOB, word), [(BOB, game(0))]);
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
        ClientMessage::DropSave {
            seq: 5,
            save: "7-0".to_string(),
            key: "00".to_string(),
        },
    ] {
        assert_eq!(send(&mut s, BOB, message), []);
    }
    assert_eq!(s, before);
}
