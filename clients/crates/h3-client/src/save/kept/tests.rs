//! The servers' games' saves in the saves' folder (E24 M8, design-m8 §8.63).

use h3_map_client::setup::{MapSummary, SavedGame, SavedSeat, SetupRecord};
use h3_protocol::wire::WireU64;
use h3_view::shell::scenario::Record;

use super::*;
use crate::saves::Which;

/// A save named `name` of the game 4 of the server at `address`: Ann on red, Bob on blue, three
/// humans at its begin, the third lost since.
pub(crate) fn kept(name: &str, address: &str, save: &str) -> Kept {
    let seat = |human: bool, lost: bool, name: &str| SavedSeat {
        human,
        lost,
        name: name.to_owned(),
        record: SetupRecord {
            town: Some(2),
            ..SetupRecord::default()
        },
    };
    let mut seats: [SavedSeat; 8] = Default::default();
    seats[0] = seat(true, false, "Ann");
    seats[1] = seat(true, false, "Bob");
    seats[2] = seat(true, true, "Cleo");
    let mut summary = MapSummary {
        name: "Two Neighbours".to_owned(),
        description: "Near.".to_owned(),
        size: 36,
        levels: 1,
        format: None,
        difficulty: 1,
        victory: None,
        standard: true,
        loss: None,
        seats: Default::default(),
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
        save: Some(Box::new(SavedGame {
            name: name.to_owned(),
            game: 4,
            made_ms: WireU64(1_798_000_000_123),
            began: 3,
            difficulty: 3,
            duration: 4,
            seats,
        })),
    };
    for seat in &mut summary.seats[..4] {
        (seat.human, seat.computer, seat.factions) = (true, true, 0x1FF);
    }
    Kept {
        address: address.to_owned(),
        save: save.to_owned(),
        key: format!("key of {save}"),
        summary,
    }
}

/// An empty folder of the test's own.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("h3-client-kept-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_server_s_save_is_its_player_s_file_and_a_row_of_its_own() {
    let dir = folder("file");
    let friday = kept("Friday", "ws://a:1", "4-0-1");
    let path = dir.join(friday.file());
    write(&path, &friday).unwrap();
    assert_eq!(read(&path), Ok(Some(friday.clone())));
    // The key is its owner's alone.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let row = entry("Friday.GM3".to_owned(), &friday);
    assert_eq!(
        (row.file.as_str(), row.name.as_str()),
        ("Friday.GM3", "Two Neighbours")
    );
    let saved = row.saved.unwrap();
    assert_eq!((saved.difficulty, saved.duration), (3, 4));
    assert_eq!(saved.time, 1_798_000_000);
    assert!(saved.offset.is_some());
    // The humans that still played, the colour that had lost, each colour's records.
    assert_eq!(saved.humans[..4], [true, true, false, false]);
    assert_eq!(saved.lost[..4], [false, false, true, false]);
    let Record { town, colour, .. } = saved.records[0];
    assert_eq!((town, colour), (Some(2), None));
    // Another's file, none, a cut one, one of another version.
    fs::write(dir.join("own.GM1"), "# A saved game of the h3-view shell\n").unwrap();
    assert_eq!(read(&dir.join("own.GM1")), Ok(None));
    assert_eq!(read(&dir.join("none.GM1")), Ok(None));
    fs::write(dir.join("short.GM1"), "# A").unwrap();
    assert_eq!(read(&dir.join("short.GM1")), Ok(None));
    let later = friday.write().replace("version = 1", "version = 9");
    fs::write(dir.join("later.GM1"), later).unwrap();
    let why = read(&dir.join("later.GM1")).unwrap_err();
    assert!(why.contains("later.GM1: version 9"), "{why}");
    let mut bytes = BEGINS.as_bytes().to_vec();
    bytes.push(0xFF);
    fs::write(dir.join("bytes.GM1"), bytes).unwrap();
    assert!(read(&dir.join("bytes.GM1")).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn each_list_shows_the_saves_that_are_its_own() {
    let dir = folder("lists");
    let games = dir.join("games");
    fs::create_dir_all(&games).unwrap();
    // Three of the server at a (one dialed by another name of it), one of b's, one that does not
    // read, one of this machine's.
    for (file, save) in [
        ("Friday.GM3", kept("Friday", "ws://a:1", "4-0-1")),
        ("AUTOSAVE.GM3", kept("AUTOSAVE", "ws://a:1", "4-0")),
        ("Named.GM3", kept("Named", "ws://a.example:1", "9-1-1")),
        ("Other.GM3", kept("Other", "ws://b:1", "4-0-1")),
    ] {
        write(&games.join(file), &save).unwrap();
    }
    let broken = kept("x", "ws://a:1", "1")
        .write()
        .replace("save = ", "sav = ");
    fs::write(games.join("Broken.GM3"), broken).unwrap();
    fs::write(games.join("own.GM1"), "# A saved game of the h3-view shell").unwrap();
    let pins = dir.join("pins.txt");
    let names = |address: &str, pins: &Path| {
        let (filed, unread) = of_server(&games, address, pins);
        let names: Vec<String> = filed.into_iter().map(|f| f.file).collect();
        (names, unread)
    };
    let (own, unread) = names("ws://a:1", &pins);
    assert_eq!(own, ["AUTOSAVE.GM3", "Friday.GM3"]);
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert!(unread[0].contains("Broken.GM3"));
    // The same key at both addresses: one server.
    for (address, key) in [("ws://a:1", 1), ("ws://a.example:1", 1), ("ws://b:1", 2)] {
        h3_battle_client::connect::pin(&pins, address, [key; 32]).unwrap();
    }
    let (own, _) = names("ws://a:1", &pins);
    assert_eq!(own, ["AUTOSAVE.GM3", "Friday.GM3", "Named.GM3"]);
    assert_eq!(names("ws://b:1", &pins).0, ["Other.GM3"]);
    assert!(of_server(&dir.join("none"), "ws://a:1", &pins).0.is_empty());
    // This machine's load lists none of them, Save's screen each: the unread one as any broken one.
    let rules = h3_battle_client::maps::rules().unwrap();
    let told = crate::saves::Broken {
        name: "Broken".to_owned(),
        description: String::new(),
    };
    let listed = |which| {
        let listing = crate::saves::listing(&games, &dir, &rules, &told, which);
        let mut files: Vec<String> = listing.entries.iter().map(|e| e.file.clone()).collect();
        files.sort();
        (files, listing)
    };
    assert_eq!(listed(Which::Own).0, ["own.GM1"]);
    let (all, listing) = listed(Which::All);
    assert_eq!(all.len(), 6);
    let named = |file: &str| {
        let entry = listing.entries.iter().find(|e| e.file == file).unwrap();
        entry.name.clone()
    };
    assert_eq!(named("Friday.GM3"), "Two Neighbours");
    assert_eq!(
        (named("Broken.GM3"), named("own.GM1")),
        ("Broken".into(), "Broken".into())
    );
    assert_eq!(listing.unread.len(), 2);
    fs::remove_dir_all(&dir).unwrap();
}
