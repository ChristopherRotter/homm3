use std::net::Ipv4Addr;
use std::sync::Arc;

use h3_protocol::wire::WireU64;
use h3_protocol::wire::save::SavedGame;

use super::*;
use crate::shipped::Shipped;

const HOME: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const AWAY: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 9));

const BOUNDS: Bounds = Bounds {
    per_seat: 2,
    per_address: 4,
    all: 6,
    bytes: 1_000,
    kept: Some(Duration::from_secs(60)),
};

/// A fresh data directory.
fn data() -> PathBuf {
    let random = crate::game::os_u64().unwrap();
    std::env::temp_dir().join(format!("h3-saves-{random:016x}"))
}

/// The saves of `data` as a start opens them.
fn opened(data: &Path, bounds: Bounds) -> Saves {
    let maps = Store::new(data, Shipped::default(), usize::MAX);
    Saves::open(data, bounds, Arc::new(maps))
}

/// What a list shows of a save named `name`: a map with nobody on it.
fn summary(name: &str) -> MapSummary {
    MapSummary {
        name: String::from("Four Winds"),
        description: String::from("Four \"winds\".\nA line more."),
        size: 72,
        levels: 1,
        format: None,
        difficulty: 1,
        victory: None,
        standard: false,
        loss: Some(2),
        seats: Default::default(),
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
        save: Some(Box::new(SavedGame {
            name: name.to_owned(),
            game: 7,
            made_ms: WireU64(u64::MAX),
            began: 2,
            difficulty: 1,
            duration: 10,
            seats: Default::default(),
        })),
    }
}

/// A seat's save of game `game`, created at `origin`, named `name` or automatic, opened by its own
/// text: its id.
fn make(
    saves: &Saves,
    (game, player, origin): (u32, u8, IpAddr),
    name: Option<&str>,
) -> Result<String, Refusal> {
    let of = Of {
        game,
        player,
        origin,
    };
    let key = name.unwrap_or("token");
    let moment = Moment {
        bytes: 3,
        hash: 0xfe,
    };
    saves.make(
        of,
        (name, key),
        moment,
        &summary(name.unwrap_or("AUTOSAVE")),
    )
}

/// Game `game`'s journal of `len` bytes beside the running games': its path.
fn journaled(data: &Path, game: u32, len: usize) -> PathBuf {
    let path = journal::dir(data).join(format!("{game}.journal"));
    fs::create_dir_all(journal::dir(data)).unwrap();
    fs::write(&path, "x".repeat(len)).unwrap();
    path
}

/// The names of the files in the directory `dir`, in order.
fn names(dir: &Path) -> Vec<String> {
    let files = fs::read_dir(dir).into_iter().flatten().flatten();
    let files = files.filter(|entry| entry.path().is_file());
    let mut names: Vec<String> = files
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_save_opens_with_its_key_alone_and_outlives_a_restart() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    let path = journaled(&data, 7, 9);
    assert_eq!(make(&saves, (7, 0, HOME), None).unwrap(), "7-0");
    assert_eq!(make(&saves, (7, 0, HOME), Some("Friday")).unwrap(), "7-0-1");
    // The other seat's of the same name is its own.
    assert_eq!(make(&saves, (7, 1, HOME), Some("Friday")).unwrap(), "7-1-1");
    for saves in [&saves, &opened(&data, BOUNDS)] {
        let (mark, at) = saves.find("7-0-1", "Friday").unwrap();
        assert_eq!(at, path);
        assert_eq!((mark.game, mark.player, mark.bytes), (7, 0, 3));
        assert_eq!((mark.name.as_deref(), mark.origin), (Some("Friday"), HOME));
        assert_eq!(mark.hash, "0x00000000000000fe");
        assert_eq!(mark.summary, summary("Friday"));
        assert_eq!(saves.find("7-0", "token").unwrap().0.name, None);
        // Another's key, none, no such save, and what is no id at all: alike.
        for (id, key) in [
            ("7-0-1", "token"),
            ("7-0-1", ""),
            ("7-0-2", "Friday"),
            ("8-0", "token"),
            ("", ""),
            ("../7-0", "token"),
            ("games/7", "token"),
            ("7-0.toml", "token"),
        ] {
            assert_eq!(saves.find(id, key), Err(Refusal::NoSuchSave), "{id}");
            saves.drop_save(id, key);
        }
    }
    // The key itself is in no file.
    let text = fs::read_to_string(dir(&data).join("7-0-1.toml")).unwrap();
    assert!(text.contains(&digest("Friday")) && !text.contains("key = \"Friday\""));
    // A mark that does not read any more, though the index holds it.
    fs::write(dir(&data).join("7-0-1.toml"), "format = 1").unwrap();
    assert_eq!(saves.find("7-0-1", "Friday"), Err(Refusal::SaveUnreadable));
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn the_same_name_replaces_and_a_full_server_refuses_with_nothing_changed() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    let full = Err(Refusal::TooManySaves);
    // A seat's two; the same name again takes no third place, and the old one goes.
    assert_eq!(make(&saves, (1, 0, HOME), Some("a")).unwrap(), "1-0-1");
    assert_eq!(make(&saves, (1, 0, HOME), Some("b")).unwrap(), "1-0-2");
    assert_eq!(make(&saves, (1, 0, HOME), Some("c")), full);
    assert_eq!(make(&saves, (1, 0, HOME), Some("a")).unwrap(), "1-0-3");
    assert_eq!(saves.find("1-0-1", "a"), Err(Refusal::NoSuchSave));
    assert_eq!(names(&dir(&data)), ["1-0-2.toml", "1-0-3.toml"]);
    // The address's four, whatever its games; a running game's automatic ones count for nothing.
    make(&saves, (1, 1, HOME), Some("a")).unwrap();
    make(&saves, (2, 0, HOME), Some("a")).unwrap();
    for player in 0..8 {
        make(&saves, (2, player, HOME), None).unwrap();
    }
    assert_eq!(make(&saves, (3, 0, HOME), Some("a")), full);
    // Another address's: the server's six.
    make(&saves, (4, 0, AWAY), Some("a")).unwrap();
    make(&saves, (4, 0, AWAY), Some("b")).unwrap();
    assert_eq!(make(&saves, (4, 1, AWAY), Some("a")), full);
    assert_eq!(make(&saves, (4, 0, AWAY), Some("b")).unwrap(), "4-0-3");
    // A dropped one makes room.
    saves.drop_save("1-0-2", "b");
    make(&saves, (4, 1, AWAY), Some("a")).unwrap();
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_save_that_does_not_write_leaves_what_was_there() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    make(&saves, (1, 0, HOME), None).unwrap();
    make(&saves, (1, 0, HOME), Some("a")).unwrap();
    // A directory in the place of the files they would write.
    for id in ["1-0", "1-0-2"] {
        let _ = fs::remove_file(saves.file(id));
        fs::create_dir_all(saves.file(id)).unwrap();
    }
    let failed = Err(Refusal::SaveFailed);
    assert_eq!(make(&saves, (1, 0, HOME), Some("a")), failed);
    assert_eq!(make(&saves, (1, 0, HOME), None), failed);
    assert!(saves.find("1-0-1", "a").is_ok());
    assert!(Saves::opens(&saves.held(), "1-0", "token"));
    assert_eq!(saves.held().marks.len(), 2);
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_game_s_journal_is_kept_until_its_last_save_goes() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    let path = journaled(&data, 5, 40);
    // Without a save it is the caller's.
    assert!(!saves.any(5) && !saves.keep(5, &path));
    assert!(path.exists());
    make(&saves, (5, 0, HOME), Some("a")).unwrap();
    make(&saves, (5, 1, HOME), None).unwrap();
    assert!(!saves.stopped(5, 1, Some("token")), "it runs");
    assert!(saves.keep(5, &path));
    let kept = saves.kept_file(5);
    assert!(!path.exists() && kept.exists());
    assert_eq!(saves.find("5-0-1", "a").unwrap().1, kept);
    // Its seat's token says that it stopped, another's nothing.
    assert!(saves.stopped(5, 1, Some("token")));
    for (player, token) in [
        (1, None),
        (1, Some("other")),
        (0, Some("a")),
        (2, Some("token")),
    ] {
        assert!(!saves.stopped(5, player, token));
    }
    let again = opened(&data, BOUNDS);
    assert_eq!(again.held().bytes(), 40);
    let [(5, 2, path)] = &again.games()[..] else {
        panic!("{:?}", again.games())
    };
    assert_eq!(*path, again.journal(5));
    again.sweep();
    assert!(kept.exists());
    saves.drop_save("5-0-1", "a");
    assert!(kept.exists());
    saves.drop_save("5-1", "token");
    assert!(!kept.exists());
    assert!(names(&dir(&data)).is_empty());
    // Decided: its automatic saves go, the named one stays.
    make(&saves, (6, 0, HOME), None).unwrap();
    make(&saves, (6, 0, HOME), Some("a")).unwrap();
    saves.decided(6);
    assert_eq!(names(&dir(&data)), ["6-0-1.toml"]);
    // Void: kept for it.
    let path = journaled(&data, 6, 10);
    saves.void(&path, "6", "a test");
    assert!(saves.kept_file(6).exists());
    // Without one: void as any.
    let path = journaled(&data, 8, 10);
    saves.void(&path, "8", "a test");
    assert!(!path.exists() && !saves.kept_file(8).exists());
    assert_eq!(names(&data.join("void")).len(), 1);
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn stopped_games_automatic_saves_make_room_the_oldest_of_their_address_first() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    let stop = |game: u32, origin: IpAddr, len: usize| {
        let path = journaled(&data, game, len);
        for player in 0..2 {
            make(&saves, (game, player, origin), None).unwrap();
        }
        let kept = saves.keep(game, &path);
        (kept, path.exists())
    };
    assert_eq!(stop(1, HOME, 10), (true, false));
    assert_eq!(stop(2, HOME, 10), (true, false));
    assert_eq!(stop(3, AWAY, 10), (true, false));
    // The address's four are full: its oldest game's two go, the other address's stay.
    saves.held().marks.get_mut("2-0").unwrap().used_ms = 1;
    saves.held().marks.get_mut("2-1").unwrap().used_ms = 2;
    assert_eq!(stop(4, HOME, 10), (true, false));
    let games = |saves: &Saves| saves.games().iter().map(|g| g.0).collect::<Vec<_>>();
    assert_eq!(games(&saves), [1, 3, 4]);
    assert!(!saves.kept_file(2).exists() && saves.kept_file(1).exists());
    // Past the bytes though all of its address's went: not kept, its saves gone, its journal the
    // caller's.
    assert_eq!(stop(5, HOME, 991), (false, true));
    assert_eq!(games(&saves), [3]);
    // One with a named save is kept whatever it takes; no other is made then.
    make(&saves, (6, 0, AWAY), Some("a")).unwrap();
    let path = journaled(&data, 6, 2_000);
    assert!(saves.keep(6, &path));
    assert_eq!(games(&saves), [6], "the automatic ones of its address went");
    assert_eq!(
        make(&saves, (7, 0, HOME), Some("a")),
        Err(Refusal::TooManySaves)
    );
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_save_expires_after_its_time_since_it_was_made_or_loaded() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    make(&saves, (1, 0, HOME), Some("a")).unwrap();
    make(&saves, (1, 0, HOME), None).unwrap();
    let path = journaled(&data, 2, 10);
    make(&saves, (2, 0, HOME), None).unwrap();
    assert!(saves.keep(2, &path));
    for id in ["1-0-1", "1-0", "2-0"] {
        saves.held().marks.get_mut(id).unwrap().used_ms = 1_000;
    }
    saves.expire(60_999);
    assert_eq!(saves.games().len(), 2);
    // Loaded: kept from now on again, after a restart too.
    saves.loaded("1-0-1");
    saves.loaded("9-9");
    saves.expire(61_000);
    // The running game's automatic one stays; the stopped game's goes, its journal with it.
    assert_eq!(names(&dir(&data)), ["1-0-1.toml", "1-0.toml"]);
    assert!(!saves.kept_file(2).exists());
    let forever = Bounds {
        kept: None,
        ..BOUNDS
    };
    opened(&data, forever).expire(u64::MAX);
    assert_eq!(names(&dir(&data)).len(), 2);
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_start_clears_what_a_crash_left_but_not_beside_a_mark_it_cannot_read() {
    let data = data();
    let saves = opened(&data, BOUNDS);
    // A mark without its journal, a kept journal without a mark, a write cut short.
    make(&saves, (1, 0, HOME), Some("a")).unwrap();
    make(&saves, (2, 0, HOME), Some("a")).unwrap();
    journaled(&data, 2, 10);
    let kept = saves.kept_file(3);
    fs::create_dir_all(crate::parent(&kept)).unwrap();
    fs::write(&kept, "x").unwrap();
    fs::write(dir(&data).join("4-0.toml.part"), "x").unwrap();
    fs::write(dir(&data).join("later.toml"), "format = 2").unwrap();
    let saves = opened(&data, BOUNDS);
    saves.sweep();
    assert_eq!(names(&dir(&data)), ["2-0-1.toml", "later.toml"]);
    assert!(kept.exists(), "a mark that does not read may be of it");
    fs::remove_file(dir(&data).join("later.toml")).unwrap();
    opened(&data, BOUNDS).sweep();
    assert!(!kept.exists());
    fs::remove_dir_all(&data).unwrap();
}
