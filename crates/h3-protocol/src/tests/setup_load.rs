//! A game in setup in its load mode (E24 M8, the second look, v168;
//! `docs/epics/E24-design-m8.md` §8.63): the host's list of saves, the selection its server finds
//! and tells everybody, the colours as the original gives them over a save, nothing else to choose,
//! and Load.

use std::boxed::Box;
use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use proptest::prelude::*;

use super::setup::{
    BOB, BOUNDS, CY, HOST, NONE, changed, colours, colours_of, fresh, heroes, join, more, refused,
    select, send, set, state_to, states, summary, told_heroes,
};
use super::wire::saved;
use crate::codec;
use crate::session::{ConnId, Outbound};
use crate::setup::Setup;
use crate::wire::save::SavedGame;
use crate::wire::setup::{MapSummary, SetupBonus, SetupCause, SetupChoice, SetupRecord};
use crate::wire::{ClientMessage, Refusal, ServerMessage};

/// `SetupMaps` of the whole list `entries`.
fn list(entries: Vec<MapSummary>) -> ClientMessage {
    let (from, last) = (0, true);
    ClientMessage::SetupMaps {
        from,
        entries,
        last,
    }
}

/// `SetupSelectSave` of the entry `entry`.
fn pick(entry: u32) -> ClientMessage {
    ClientMessage::SetupSelectSave {
        entry,
        save: "17-0".to_string(),
        key: "ab".to_string(),
    }
}

/// [`saved`] with `change` made to its game: the map's red a human's, blue and green anyone's, tan
/// the computer's; Ann's red, Bob's blue in the save.
fn with(change: impl FnOnce(&mut SavedGame)) -> MapSummary {
    let mut entry = saved();
    change(entry.save.as_mut().unwrap());
    entry
}

/// Game 7 in the load mode with its host Ann, the guests `guests` and a list of two saves.
fn opened(guests: &[(ConnId, &str)]) -> Setup {
    let mut s = fresh().loading();
    send(&mut s, HOST, join("Ann"));
    for (conn, name) in guests {
        send(&mut s, *conn, join(name));
    }
    let out = send(&mut s, HOST, list(vec![saved(), saved()]));
    assert!(state_to(&out, HOST).load);
    s
}

#[test]
fn the_lists_saves_are_told_by_their_games_and_their_moments() {
    let game = |entry: &MapSummary| {
        let save = entry.save.as_ref().unwrap();
        (save.game, save.made_ms.0)
    };
    let later = with(|save| save.made_ms.0 += 1);
    let mut s = opened(&[]);
    assert_eq!(s.saves(), [game(&saved())].into());
    send(&mut s, HOST, list(vec![saved(), later.clone()]));
    assert_eq!(s.saves(), [game(&saved()), game(&later)].into());
    // A new game's list holds maps.
    let mut s = fresh();
    send(&mut s, HOST, join("Ann"));
    send(&mut s, HOST, list(vec![summary()]));
    assert!(s.saves().is_empty());
}

/// The server found `entry`'s save, the entry `at`: what is told.
fn finds(s: &mut Setup, at: u32, entry: MapSummary) -> Vec<(ConnId, ServerMessage)> {
    assert_eq!(s.may_select_save(HOST, at), Ok(()));
    let mut out = Vec::new();
    s.select_save(at, (entry, heroes()), &mut out);
    decoded(out)
}

/// The connection `conn` is gone: what the others are told.
fn leaves(s: &mut Setup, conn: ConnId) -> Vec<(ConnId, ServerMessage)> {
    let mut out = Vec::new();
    s.disconnected(conn, &mut out);
    decoded(out)
}

/// The frames `out`, decoded, with their connections.
fn decoded(out: Vec<Outbound>) -> Vec<(ConnId, ServerMessage)> {
    let decode = |o: Outbound| {
        let message = codec::decode_server(o.frame.as_bytes(), usize::MAX);
        (o.to, message.unwrap())
    };
    out.into_iter().map(decode).collect()
}

#[test]
fn a_selected_save_is_told_everybody_as_the_server_has_it() {
    let mut s = opened(&[(BOB, "Bob"), (CY, "Cy")]);
    // The host's word of it was another.
    let own = with(|save| {
        save.name = "Friday night".to_string();
        save.seats[3].record.bonus = SetupBonus::Artifact;
    });
    let out = finds(&mut s, 1, own.clone());
    let entry = ServerMessage::SetupEntry {
        entry: 1,
        summary: Box::new(own.clone()),
    };
    let all = [HOST, BOB, CY];
    let told: Vec<_> = out
        .iter()
        .filter(|(_, m)| *m == entry)
        .map(|t| t.0)
        .collect();
    assert_eq!(told, all);
    assert_eq!(told_heroes(&out), all.map(|conn| (conn, true, heroes())));
    assert_eq!(states(&out).len(), 3);
    assert_eq!(out.len(), 9);
    // The save's difficulty, duration and records; its humans' colours by arrival, then green's.
    let view = state_to(&out, BOB);
    assert_eq!(
        (view.selection, view.difficulty, view.duration),
        (Some(1), 2, 7)
    );
    assert_eq!(colours_of(&view)[..3], [Some(0), Some(1), Some(3)]);
    let records = own
        .save
        .as_ref()
        .unwrap()
        .seats
        .each_ref()
        .map(|s| s.record);
    assert_eq!(view.computers, records);
    let held = |slot: usize| view.slots[slot].as_ref().unwrap().record;
    assert_eq!([0, 1, 2].map(held), [records[0], records[1], records[3]]);
    // A joiner hears it as the others, the entry in its list; no colour is left for it.
    let out = send(&mut s, NONE, join("Di"));
    let entries = out.iter().find_map(|(_, m)| match m {
        ServerMessage::SetupList { entries, .. } => Some(entries.clone()),
        _ => None,
    });
    assert_eq!(entries, Some(vec![saved(), own]));
    let view = state_to(&out, NONE);
    assert_eq!(view.slots[3].as_ref().unwrap().colour, None);
    assert_eq!(
        view.slots[3].as_ref().unwrap().record,
        SetupRecord::default()
    );
}

#[test]
fn a_saves_colours_go_by_arrival_its_humans_first() {
    // Bob's blue and green the save's humans; red was a computer's then, a human may play it.
    let entry = || {
        with(|save| {
            save.seats[0].human = false;
            save.seats[3].human = true;
        })
    };
    let mut s = opened(&[(BOB, "Bob"), (CY, "Cy")]);
    let view = state_to(&finds(&mut s, 0, entry()), HOST);
    assert_eq!(colours_of(&view)[..3], [Some(1), Some(3), Some(0)]);
    // Who had lost is nobody's: green left.
    let mut s = opened(&[(BOB, "Bob"), (CY, "Cy")]);
    let lost = with(|save| save.seats[1].lost = true);
    let view = state_to(&finds(&mut s, 0, lost), HOST);
    assert_eq!(colours_of(&view)[..3], [Some(0), Some(3), None]);
    refused(&mut s, HOST, colours(&[None, Some(1)]), Refusal::BadChoice);
    // A newcomer alone takes one (MCL-Q130 (b)): while the options are shown the first free one in
    // colour order, the save's or not.
    let mut s = opened(&[(BOB, "Bob")]);
    finds(&mut s, 0, entry());
    let out = send(&mut s, HOST, colours(&[Some(3), Some(0)]));
    let view = state_to(&out, HOST);
    let records = entry().save.unwrap().seats.map(|seat| seat.record);
    // Each row its colour's record.
    assert_eq!(view.slots[0].as_ref().unwrap().record, records[3]);
    send(&mut s, HOST, ClientMessage::SetupPanel { panel: 2 });
    let view = state_to(&send(&mut s, CY, join("Cy")), HOST);
    assert_eq!(colours_of(&view)[..3], [Some(3), Some(0), Some(1)]);
    assert_eq!(view.slots[2].as_ref().unwrap().record, records[1]);
    // Hidden, the first free one of the order by arrival: the save's human's green before red.
    send(&mut s, HOST, ClientMessage::SetupPanel { panel: 0 });
    let view = state_to(&send(&mut s, NONE, join("Di")), HOST);
    assert_eq!(colours_of(&view)[..4], [Some(3), Some(0), Some(1), None]);
    // One who leaves gives its colour back: a row for the computer.
    leaves(&mut s, NONE);
    let view = state_to(&leaves(&mut s, BOB), HOST);
    assert_eq!(colours_of(&view)[..4], [Some(3), None, Some(1), None]);
    send(&mut s, HOST, colours(&[Some(1)]));
    leaves(&mut s, CY);
    let view = state_to(&send(&mut s, CY, join("Cy")), HOST);
    assert_eq!(colours_of(&view)[..3], [Some(1), Some(3), None]);
    assert_eq!(view.slots[1].as_ref().unwrap().record, records[3]);
    let view = state_to(&send(&mut s, BOB, join("Bob")), HOST);
    assert_eq!(colours_of(&view)[..3], [Some(1), Some(3), Some(0)]);
}

#[test]
fn nothing_but_the_colours_is_chosen_in_the_load_mode() {
    let mut s = opened(&[(BOB, "Bob")]);
    // A list of maps, an entry past a bound.
    let bad = |change: fn(&mut SavedGame)| list(vec![with(change)]);
    for message in [
        list(vec![saved(), summary()]),
        bad(|save| save.name = "x".repeat(61)),
        bad(|save| save.name = String::new()),
        bad(|save| save.began = 9),
        bad(|save| save.difficulty = 5),
        bad(|save| save.duration = 11),
        bad(|save| save.seats[7].name = "x".repeat(21)),
        bad(|save| save.seats[7].name = "a\nb".to_string()),
        bad(|save| save.seats[7].record.town = Some(9)),
        bad(|save| save.seats[7].record.handicap = 3),
        pick(2),
        select(0, heroes()),
    ] {
        refused(&mut s, HOST, message, Refusal::BadChoice);
    }
    // The save is its server's to find: asked of the setup itself there is none.
    refused(&mut s, HOST, pick(0), Refusal::NoSuchSave);
    refused(&mut s, BOB, pick(0), Refusal::NotSetupHost);
    refused(
        &mut s,
        HOST,
        ClientMessage::SetupLoad {},
        Refusal::NoSelection,
    );
    finds(&mut s, 0, saved());
    for message in [
        ClientMessage::SetupHeroes {
            heroes: Box::new(more()),
        },
        ClientMessage::SetupOptions {
            difficulty: 1,
            duration: 1,
        },
        set(1, SetupChoice::Bonus(SetupBonus::Random)),
        set(1, SetupChoice::Handicap(0)),
    ] {
        refused(&mut s, HOST, message, Refusal::BadChoice);
    }
    // Nor a map's Begin.
    let mut out = Vec::new();
    assert_eq!(s.begin(HOST, Ok(()), &mut out), Err(Refusal::BadChoice));
    assert!(out.is_empty());
    // No entry at all, as in a new game's; a new list too.
    let none = || ClientMessage::SetupSelect {
        entry: None,
        heroes: Box::default(),
    };
    let view = changed(&send(&mut s, HOST, none()), &[(HOST, 0), (BOB, 1)]);
    assert_eq!((view.selection, colours_of(&view)), (None, [None; 8]));
    finds(&mut s, 0, saved());
    let view = state_to(&send(&mut s, HOST, list(vec![saved()])), HOST);
    assert_eq!((view.selection, colours_of(&view)), (None, [None; 8]));
    // A save the list lost meanwhile changes nothing.
    let before = s.clone();
    let mut out = Vec::new();
    s.select_save(1, (saved(), heroes()), &mut out);
    assert_eq!((out.len(), &s), (0, &before));
    // A new game's setup lists no save, selects and loads none.
    let mut s = fresh();
    send(&mut s, HOST, join("Ann"));
    refused(&mut s, HOST, list(vec![saved()]), Refusal::BadChoice);
    send(&mut s, HOST, list(vec![summary()]));
    refused(&mut s, HOST, pick(0), Refusal::BadChoice);
    refused(
        &mut s,
        HOST,
        ClientMessage::SetupLoad {},
        Refusal::BadChoice,
    );
}

#[test]
fn the_host_loads_with_two_coloured_slots_whatever_its_own() {
    let mut s = opened(&[(BOB, "Bob")]);
    finds(&mut s, 0, saved());
    let load = |s: &mut Setup, conn| {
        let mut out = Vec::new();
        let answer = s.load(conn, &mut out);
        (answer, out.len())
    };
    assert_eq!(load(&mut s, BOB), (Err(Refusal::NotSetupHost), 0));
    send(&mut s, HOST, colours(&[None, Some(1)]));
    assert_eq!(load(&mut s, HOST), (Err(Refusal::TooFewPlayers), 0));
    send(&mut s, CY, join("Cy"));
    // The save's red nobody's: the computer's, without a word; the host watches from no colour.
    send(&mut s, HOST, colours(&[None, Some(1), Some(3)]));
    assert_eq!(load(&mut s, HOST), (Ok(()), 3));
    let begun = s.begun().unwrap();
    assert_eq!(begun.seats, [(HOST, None), (BOB, Some(1)), (CY, Some(3))]);
    let names = ["", "Bob", "", "Cy", "", "", "", ""].map(str::to_string);
    assert_eq!(begun.names, names);
    // It holds still meanwhile.
    assert_eq!(load(&mut s, HOST), (Err(Refusal::SetupBeginning), 0));
    assert_eq!(s.may_select_save(HOST, 0), Err(Refusal::SetupBeginning));
    refused(&mut s, HOST, pick(0), Refusal::SetupBeginning);
    refused(&mut s, NONE, join("Di"), Refusal::SetupBeginning);
    // It did not come to be: told, and on it goes.
    let mut out = Vec::new();
    s.resume(Some(Refusal::SaveUnreadable), &mut out);
    assert_eq!(out.len(), 4);
    assert!(!s.begins(HOST));
    // Asked of the setup itself, no server makes the game.
    let out = send(&mut s, HOST, ClientMessage::SetupLoad {});
    let causes: Vec<_> = states(&out)
        .into_iter()
        .map(|(_, cause, _)| cause)
        .collect();
    assert_eq!(causes[..3], [SetupCause::Beginning {}; 3]);
    assert_eq!(causes[3..], [SetupCause::Changed {}; 3]);
    let reason = Refusal::SaveUnreadable;
    assert!(out.contains(&(HOST, ServerMessage::Refused { reason })));
    // The host gone, its saves with it: the next host's list is its own.
    let view = state_to(&leaves(&mut s, HOST), BOB);
    assert_eq!((view.host, view.selection, view.load), (1, None, true));
}

proptest! {
    /// Whatever the save, the slots and the host's flags: each colour one slot's at most, a human's
    /// to play that has not lost, each row its colour's record; and what nobody holds is the
    /// computer's.
    #[test]
    fn the_colours_over_a_save_are_always_ones_a_human_may_play(
        humans in any::<[bool; 8]>(),
        lost in any::<[bool; 8]>(),
        seats in any::<[bool; 8]>(),
        guests in 0usize..8,
        flags in proptest::collection::vec(
            (0usize..8, proptest::option::of(0u8..9)), 0..6),
    ) {
        let mut entry = with(|save| {
            for (c, seat) in save.seats.iter_mut().enumerate() {
                (seat.human, seat.lost) = (humans[c], lost[c]);
                seat.record.town = u8::try_from(c).ok();
            }
        });
        for (c, seat) in entry.seats.iter_mut().enumerate() {
            seat.human = seats[c];
        }
        let conns: Vec<ConnId> = (10..).map(ConnId).take(guests).collect();
        let named: Vec<_> = conns.iter().map(|&conn| (conn, "Guest")).collect();
        let mut s = opened(&named[..guests.min(7)]);
        let view = state_to(&finds(&mut s, 0, entry), HOST);
        let may = |c: u8| seats[usize::from(c)] && !lost[usize::from(c)];
        let check = |view: &crate::wire::setup::SetupView| {
            let held: Vec<u8> = colours_of(view).into_iter().flatten().collect();
            for (at, colour) in held.iter().enumerate() {
                prop_assert!(may(*colour) && !held[..at].contains(colour));
            }
            for slot in view.slots.iter().flatten() {
                prop_assert_eq!(slot.record.town, slot.colour);
            }
            Ok(())
        };
        check(&view)?;
        // The save's humans first: a colour of another only once none of theirs is left.
        let held: Vec<u8> = colours_of(&view).into_iter().flatten().collect();
        let theirs = |c: &u8| humans[usize::from(*c)];
        let left = (0..8).filter(|c| may(*c) && theirs(c) && !held.contains(c)).count();
        prop_assert!(left == 0 || held.iter().all(theirs));
        for (slot, colour) in flags {
            let mut given = colours_of(&state_to(
                &send(&mut s, HOST, ClientMessage::SetupPanel { panel: 0 }),
                HOST,
            ));
            given[slot] = colour;
            send(&mut s, HOST, ClientMessage::SetupColours { colours: given });
            let view = state_to(&send(&mut s, HOST, ClientMessage::SetupPanel { panel: 0 }), HOST);
            check(&view)?;
        }
        prop_assert!(BOUNDS.list_entries >= 2);
    }
}
