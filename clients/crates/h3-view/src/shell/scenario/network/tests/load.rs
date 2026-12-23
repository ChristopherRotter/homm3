//! A network game's screen in its load mode (E24 M8, design-m8 §8.63): the host's saves, the guests'
//! view of them, the colours, Load, and what a load's screen lets nobody change.

use super::super::super::{COLUMNS, DATE, Saved, TITLE};
use super::*;
use crate::shell::keys::Command;
use crate::shell::scenario::advanced::FLAG;

/// `map` saved as `file`: red and blue its humans, green a computer's, each colour's records its
/// colour's own.
fn saved(file: &str, map: Entry) -> Entry {
    let mut saved = Saved {
        difficulty: 3,
        time: 1_009_838_340,
        duration: 4,
        ..Saved::default()
    };
    (saved.humans[0], saved.humans[1]) = (true, true);
    for (c, record) in (0..).zip(&mut saved.records) {
        (record.town, record.hero) = (Some(c % 4), Some(16 * (c % 4)));
        record.bonus = Bonus::Artifact;
    }
    Entry {
        file: file.to_string(),
        heroes: Heroes::default(),
        saved: Some(saved),
        ..map
    }
}

/// The host's saves: two of one map, the older before blue lost, and one of a map one human may play,
/// never listed in a network game.
fn saves() -> Vec<Entry> {
    let mut lone = saved("Lone.GM1", arena("L.h3m", "Lone", 36));
    for c in [1, 3] {
        lone.seats[c].human = false;
    }
    let mut late = saved("Saturday.GM2", arena("Beta.h3m", "Beta", 72));
    let known = late.saved.as_mut().unwrap();
    (known.humans[1], known.lost[1]) = (false, true);
    vec![
        saved("Friday.GM2", arena("Alpha.h3m", "Alpha", 36)),
        late,
        lone,
    ]
}

/// The load mode's screen over `saves`, as the shell keeps it.
fn loads(saves: Vec<Entry>, bugs: Bugs) -> Scenario {
    let layout = parse_layout(LAYOUT).unwrap();
    let mut single = base(Vec::new(), bugs).loading(&layout.scenario.load_begin, 0);
    let boxed = |text: &str| {
        let mut message = chat_texts(bugs).lost.unwrap();
        message.shown.texts.insert(message::TEXT, text.to_string());
        message
    };
    single.texts.no_saves = Some(boxed("No saves"));
    single.set_entries(saves);
    single
}

/// The setup of a load as the server opens one.
fn opened_load() -> Setup {
    Setup {
        load: true,
        ..opened("Ann")
    }
}

/// The host's screen of a load over [`saves`], the server's the same.
fn table(bugs: Bugs) -> Table {
    // The server knows the map's heroes, the client a summary alone.
    let mut kept = saves();
    for save in &mut kept {
        save.heroes.main_names[0] = String::from("Christian");
    }
    Table::host_of(loads(saves(), bugs), opened_load(), kept)
}

#[test]
fn a_load_s_options_and_records_are_the_save_s() {
    let mut setup = opened_load();
    let before = setup.clone();
    for ask in [
        Ask::Options(4, 9),
        Ask::Set(0, Change::Bonus(Bonus::Gold)),
    ] {
        judge::done(&ask, &mut setup, (&[], &[]), &Heroes::default());
        assert_eq!(setup, before, "{ask:?}");
    }
}

/// The names of the rows shown.
fn rows(s: &Scenario) -> Vec<String> {
    s.listed().map(|e| e.file.clone()).collect()
}

#[test]
fn a_load_s_host_lists_its_saves_and_the_guests_see_them() {
    for bugs in [Bugs::Fixed, Bugs::Original] {
        let mut t = table(bugs);
        t.join("Bob");
        t.pass();
        let friday = (0, String::from("Friday.GM2"));
        assert!(
            t.asked
                .contains(&(0, Ask::Save(friday.0, friday.1.clone()))),
            "{:?}",
            t.asked
        );
        for slot in [0, 1] {
            let s = t.screen(slot);
            assert!(s.is_load() && s.is_network() && s.setup().unwrap().load);
            // The load mode's list shows at the opening, a row by its file's name.
            assert_eq!(s.panel(), Panel::List, "{slot}");
            assert_eq!(rows(s), ["Friday.GM2", "Saturday.GM2"], "{slot}");
            assert_eq!(label(s, NAME).as_deref(), Some("Alpha"));
            assert!(label(s, DATE).is_some_and(|date| date.contains("2001")));
            assert_eq!(label(s, TITLE), Some(s.texts.load_title.clone()));
            // The difficulty the save's, its buttons no one's to press.
            assert_eq!(s.difficulty(), 3);
            for id in DIFFICULTIES {
                assert!(s.state(id).disabled, "{id}");
                click(s, id);
            }
            assert_eq!(s.difficulty(), 3);
        }
        // The heroes of the server's own reading, on the host's too.
        for slot in [0, 1] {
            let heroes = &t.screen(slot).entry().unwrap().heroes;
            assert_eq!(heroes.main_names[0], "Christian");
        }
        assert!(t.screen(1).state(BEGIN).disabled && !t.screen(0).state(BEGIN).disabled);
        // Nothing more is asked by it.
        t.asked.clear();
        t.pass();
        assert!(t.asked.is_empty(), "{:?}", t.asked);
        // A row: the save before a colour was lost, or after.
        click(t.screen(0), COLUMNS[1].0);
        let row = crate::shell::scenario::ROW + 1;
        click(t.screen(0), row);
        t.pass();
        for slot in [0, 1] {
            assert_eq!(t.screen(slot).entry().unwrap().file, "Saturday.GM2");
        }
        assert!(t.screen(0).rows().0 == t.screen(1).rows().0);
    }
}

#[test]
fn the_save_s_humans_come_first_and_the_host_moves_anyone() {
    let mut t = table(Bugs::Fixed);
    t.join("Bob");
    t.join("Cleo");
    t.pass();
    // By order of arrival: the save's humans red and blue, then a computer's (green).
    let colours = |t: &Table| t.setup.colours()[..3].to_vec();
    assert_eq!(colours(&t), [Some(0), Some(1), Some(3)]);
    let record = |t: &Table, slot: usize| t.setup.slots[slot].as_ref().unwrap().record;
    assert_eq!(record(&t, 2).town, Some(3));
    assert_eq!((t.setup.difficulty, t.setup.duration), (3, 4));
    // The rows: the names, no arrows, the duration the save's and its bar taking no press.
    click(t.screen(0), ADVANCED);
    t.pass();
    let name = |s: &Scenario, c: u16| label(s, advanced::PLAYER + c);
    for slot in [0, 1] {
        let s = t.screen(slot);
        assert_eq!(s.panel(), Panel::Options);
        let names: Vec<_> = [0, 1, 3].map(|c| name(s, c).unwrap()).into();
        assert_eq!(names, ["Ann", "Bob", "Cleo"]);
        for id in [
            advanced::TOWN_LEFT,
            advanced::HERO_LEFT,
            advanced::BONUS_LEFT,
        ] {
            assert!(s.state(id).hidden, "{id}");
        }
        assert!(!s.takes(HANDICAPPED));
        assert_eq!(s.duration(), Some(4));
        s.press([240, 565]);
        s.release();
    }
    t.asked.clear();
    t.pass();
    assert!(t.asked.is_empty(), "{:?}", t.asked);
    // The host's flag on green: the name there passed on, though green is a computer's in the save;
    // each takes the record of its colour.
    let before = colours(&t);
    click(t.screen(0), FLAG + 3);
    t.pass();
    assert_ne!(colours(&t), before);
    assert_eq!(record(&t, 0).colour, Some(3));
    assert_eq!(record(&t, 0).town, Some(3));
    assert_eq!(record(&t, 0).bonus, Bonus::Artifact);
    // A guest's flags are none of its business.
    t.asked.clear();
    click(t.screen(1), FLAG);
    t.pass();
    assert!(t.asked.is_empty());
    // A colour lost in the save is nobody's: its flag gone, its row the computer's.
    click(t.screen(0), LIST);
    let row = crate::shell::scenario::ROW + 1;
    click(t.screen(0), row);
    click(t.screen(0), ADVANCED);
    t.pass();
    assert_eq!(t.screen(0).entry().unwrap().file, "Saturday.GM2");
    assert_eq!(colours(&t), [Some(0), Some(3), None]);
    let s = t.screen(0);
    assert!(s.state(FLAG + 1).hidden && !s.state(FLAG + 3).hidden);
    assert_eq!(name(s, 1).as_deref(), Some("Computer"));
}

/// Red's handicap.
const HANDICAPPED: u16 = advanced::HANDICAP;

#[test]
fn load_needs_two_players_and_no_colour_of_the_host_s() {
    let mut t = table(Bugs::Fixed);
    click(t.screen(0), BEGIN);
    assert_eq!(boxed(t.screen(0)).as_deref(), Some("Too few"));
    ok(t.screen(0));
    t.join("Bob");
    t.join("Cleo");
    // The host on none: a new game's 531 is not a load's.
    let slot = t.setup.slots[0].as_mut().unwrap();
    slot.record = Record::NEW;
    t.tell(&Cause::Changed);
    t.asked.clear();
    click(t.screen(0), BEGIN);
    assert_eq!(boxed(t.screen(0)), None);
    // Ahead of the answer the game begins already; asked once.
    assert!(t.screen(0).setup().unwrap().beginning);
    click(t.screen(0), BEGIN);
    t.pass();
    assert_eq!(t.asked, [(0, Ask::Load)]);
    assert!(t.setup.beginning && t.screen(1).held_still());
    // The load not made: why, the setup going on.
    t.setup.beginning = false;
    t.tell(&Cause::Changed);
    t.screen(0).not_begun(NotBegun::Unreadable, Vec::new());
    assert_eq!(boxed(t.screen(0)).as_deref(), Some("Unreadable"));
    ok(t.screen(0));
    // The screen is no single load: nothing of it is this machine's to load, or to delete.
    let s = t.screen(0);
    assert_eq!((s.loaded(), s.seated()), (None, None));
    assert!(s.begun().is_none());
    s.key(None, Some(Command::Delete), "Delete");
    assert!(s.question().is_none() && s.take_deleted().is_none());
}

#[test]
fn a_save_the_server_has_no_more_is_said_and_another_selected() {
    let mut t = table(Bugs::Fixed);
    t.kept.retain(|kept| kept.file != "Saturday.GM2");
    let row = crate::shell::scenario::ROW + 1;
    click(t.screen(0), row);
    t.pass();
    assert_eq!(boxed(t.screen(0)).as_deref(), Some("Gone"));
    ok(t.screen(0));
    // The screen as the server has it: the save selected before.
    assert_eq!(t.screen(0).entry().unwrap().file, "Friday.GM2");
    assert_eq!(t.setup.selection, Some(0));
    // None of them there: nothing selected, Load says so.
    let mut t = Table::host_of(loads(saves(), Bugs::Fixed), opened_load(), Vec::new());
    assert_eq!(boxed(t.screen(0)).as_deref(), Some("Gone"));
    ok(t.screen(0));
    assert_eq!(t.screen(0).entry(), None);
    click(t.screen(0), BEGIN);
    assert_eq!(boxed(t.screen(0)).as_deref(), Some("No maps"));
}

#[test]
fn a_host_without_a_save_is_told_a_guest_is_not() {
    let empty = loads(Vec::new(), Bugs::Fixed);
    let mut t = Table::host_of(empty, opened_load(), Vec::new());
    assert_eq!(boxed(t.screen(0)).as_deref(), Some("No saves"));
    ok(t.screen(0));
    assert!(t.screen(0).state(BEGIN).disabled);
    // A guest of the same lobby with none of its own: nothing said, until it is the host.
    t.join("Bob");
    t.pass();
    assert_eq!(boxed(t.screen(1)), None);
    t.leave(0);
    t.pass();
    assert_eq!(boxed(t.screen(1)).as_deref(), Some("No saves"));
    // One with saves lists its own.
    let mut t = table(Bugs::Fixed);
    t.join("Bob");
    t.pass();
    t.leave(0);
    t.pass();
    let s = t.screen(1);
    assert!(!s.guest() && s.is_load() && boxed(s).is_none());
    assert_eq!(rows(s), ["Friday.GM2", "Saturday.GM2"]);
    assert_eq!(t.setup.colours()[1], Some(0));
}

#[test]
fn random_map_does_nothing_in_a_load() {
    // The original's button is there and dead, the client's not made (CLT-Q161 (b)).
    let mut t = table(Bugs::Original);
    assert!(click(t.screen(0), RANDOM).changed);
    assert!(boxed(t.screen(0)).is_none() && !t.screen(0).random_showing());
    let mut t = table(Bugs::Fixed);
    assert!(t.screen(0).state(RANDOM).hidden);
    // Outside a network game the server's word of a save is none's.
    let mut single = loads(saves(), Bugs::Fixed);
    let before = single.clone();
    assert_eq!(single.listed_anew(0, &saves()[0]), Did::default());
    assert_eq!(single, before);
    // Past the list, nothing.
    assert_eq!(t.screen(0).listed_anew(9, &saves()[0]), Did::default());
}
