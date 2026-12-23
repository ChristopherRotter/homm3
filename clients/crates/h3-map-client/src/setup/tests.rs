//! The setup link's conversions and pieces (E24 M8 T7b3; the link itself runs in
//! `remote::tests::setups`, against the loopback host): each row to the wire and back, the texts'
//! cut, the list and the heroes in messages the server takes, the shipped maps' summaries the
//! server's own reading.

use std::collections::BTreeMap;
use std::path::Path;

use h3_battle_client::maps;
use h3_protocol::codec;
use h3_protocol::wire::ClientMessage;
use h3_protocol::wire::setup::{CustomHero, DESCRIPTION_BYTES, MapFormat, SUMMARY_NAME_BYTES};
use h3_sim::adventure::replay::map_content_hash;
use h3_view::shell::scenario::{Bonus, Format, Record};

use super::convert::{FRAME, add_heroes, hero_pieces, list_pieces};
use super::headless::coloured;
use super::{
    Asked, MapSummary, Outbox, Request, SLOTS, SetupBonus, SetupChoice, SetupHeroes, SetupLook,
    SetupRecord, SetupSlot, SetupView, bonus, entry, heroes, record, shown_bonus, shown_heroes,
    shown_record, summary,
};

/// The fixture map `name`'s entry.
fn fixture(name: &str) -> h3_view::shell::scenario::Entry {
    let maps = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps");
    let bytes = std::fs::read(maps.join(name)).unwrap();
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
    maps::entry(name.to_owned(), &raw, &maps::rules().unwrap())
}

/// The bytes of `message` on the wire.
fn size(message: &ClientMessage) -> usize {
    codec::encode_text(message).len()
}

#[test]
fn a_slot_left_without_a_colour_is_given_a_free_one() {
    // E24 M8 T10: the host's colours, given as a guest came, left the guest's slot without one.
    let slot = |colour| {
        Some(SetupSlot {
            name: String::new(),
            colour,
            record: SetupRecord::default(),
        })
    };
    let mut view = SetupView {
        game: 1,
        name: String::new(),
        rules: String::new(),
        slots: [const { None }; SLOTS],
        host: 0,
        you: 0,
        computers: [SetupRecord::default(); SLOTS],
        difficulty: 1,
        duration: 10,
        selection: Some(0),
        look: SetupLook::default(),
        panel: 2,
        beginning: false,
        load: false,
    };
    let human = |c: usize| c != 0;
    view.slots[0] = slot(Some(1));
    assert_eq!(coloured(&view, human), None);
    view.slots[2] = slot(None);
    let mut given = [None; SLOTS];
    (given[0], given[2]) = (Some(1), Some(2));
    assert_eq!(coloured(&view, human), Some(given));
    // No colour is left for a human.
    assert_eq!(coloured(&view, |c| c == 1), None);
}

#[test]
fn a_row_goes_to_the_wire_and_back() {
    let mut start = fixture("e10-start-36.h3m");
    let guest = entry(&summary(&start));
    // The guest has no file and gets the heroes apart.
    let shown = shown_heroes(&heroes(&start.heroes));
    assert_eq!(shown, start.heroes);
    let file = std::mem::take(&mut start.file);
    assert_eq!(file, "e10-start-36.h3m");
    start.heroes = guest.heroes.clone();
    assert_eq!(guest, start);
    for (format, wire) in [
        (Some(Format::RoE), Some(MapFormat::RoE)),
        (Some(Format::Ab), Some(MapFormat::Ab)),
        (Some(Format::SoD), Some(MapFormat::SoD)),
        (None, None),
    ] {
        start.format = format;
        let row = summary(&start);
        assert_eq!((row.format, entry(&row).format), (wire, format));
    }
    for (screen, wire) in [
        (Bonus::Artifact, SetupBonus::Artifact),
        (Bonus::Gold, SetupBonus::Gold),
        (Bonus::Resource, SetupBonus::Resource),
        (Bonus::Random, SetupBonus::Random),
    ] {
        assert_eq!((bonus(screen), shown_bonus(wire)), (wire, screen));
    }
    let own = Record {
        colour: Some(3),
        town: Some(1),
        hero: Some(20),
        bonus: Bonus::Gold,
        handicap: 2,
    };
    let wire = SetupRecord {
        town: Some(1),
        hero: Some(20),
        bonus: SetupBonus::Gold,
        handicap: 2,
    };
    assert_eq!(record(&own), wire);
    assert_eq!(shown_record(&wire, Some(3)), own);
}

#[test]
fn a_text_is_cut_to_whole_characters_within_the_wire_s_bound() {
    let mut start = fixture("e10-start-36.h3m");
    // Three bytes each: twenty fill the name's sixty, 333 the description's thousand but one.
    start.name = "\u{2019}".repeat(21);
    start.description = "\u{2019}".repeat(400);
    start.heroes.main_names[0] = "e\u{2019}".repeat(40);
    let row = summary(&start);
    assert_eq!(row.name.len(), SUMMARY_NAME_BYTES);
    assert_eq!(row.description.len(), DESCRIPTION_BYTES - 1);
    let names = heroes(&start.heroes).main_names;
    assert_eq!(names[0], "e\u{2019}".repeat(15));
}

#[test]
fn a_list_goes_in_pieces_the_server_takes() {
    let start = summary(&fixture("e10-start-36.h3m"));
    assert_eq!(list_pieces(Vec::new()), [Vec::new()]);
    let list: Vec<MapSummary> = (0..30)
        .map(|k| MapSummary {
            name: format!("Map {k}"),
            description: "\"\n".repeat(k * 16),
            ..start.clone()
        })
        .collect();
    let pieces = list_pieces(list.clone());
    let message = |entries: &Vec<MapSummary>| ClientMessage::SetupMaps {
        from: 29,
        entries: entries.clone(),
        last: false,
    };
    assert!(pieces.iter().all(|piece| size(&message(piece)) <= FRAME));
    // None that the piece before still had room for.
    for pair in pieces.windows(2) {
        let mut more = pair[0].clone();
        more.push(pair[1][0].clone());
        assert!(size(&message(&more)) > FRAME - 10, "a piece half empty");
    }
    assert_eq!(pieces.concat(), list);
    // One too long for a message by its escapes: cut until it fits, the next one whole.
    let long = MapSummary {
        description: "\u{1}".repeat(DESCRIPTION_BYTES),
        ..start.clone()
    };
    let pieces = list_pieces(vec![long, start.clone()]);
    assert!(pieces.iter().all(|piece| size(&message(piece)) <= FRAME));
    let cut = pieces.concat();
    assert_eq!(cut[1], start);
    assert!((1..DESCRIPTION_BYTES).contains(&cut[0].description.len()));
}

/// Checks that `heroes` go in pieces the server takes and add up again.
fn goes_whole(heroes: &SetupHeroes) -> usize {
    let pieces = hero_pieces(heroes.clone());
    let mut whole = SetupHeroes::default();
    for (k, piece) in pieces.iter().enumerate() {
        let heroes = Box::new(piece.clone());
        let entry = Some(511);
        let message = if k == 0 {
            ClientMessage::SetupSelect { entry, heroes }
        } else {
            ClientMessage::SetupHeroes { heroes }
        };
        assert!(size(&message) <= FRAME);
        add_heroes(&mut whole, piece);
    }
    assert_eq!(whole, *heroes);
    pieces.len()
}

#[test]
fn the_heroes_go_in_pieces_the_server_takes() {
    assert_eq!(goes_whole(&SetupHeroes::default()), 1);
    let custom = |k: u8| CustomHero {
        hero_type: k,
        portrait: Some(k),
        name: "N".repeat(60),
    };
    let full = SetupHeroes {
        offers: std::array::from_fn(|_| std::array::from_fn(|_| (140..156).collect())),
        main_names: std::array::from_fn(|_| "M".repeat(60)),
        custom: (0..=255).map(custom).collect(),
    };
    assert!(goes_whole(&full) > 5);
}

/// `summary`'s hash as `h3_server::shipped::summary_hash` makes it of its own reading: the wire's
/// text, each text its first 200 characters, a character only Windows-1252 has as `?`.
fn summary_hash(summary: &MapSummary) -> u64 {
    let text = |text: &str| {
        let own = |c: char| match c {
            '\u{80}'..='\u{9f}' | '\u{100}'.. => '?',
            c => c,
        };
        text.chars().take(200).map(own).collect()
    };
    let summary = MapSummary {
        name: text(&summary.name),
        description: text(&summary.description),
        ..summary.clone()
    };
    map_content_hash(codec::encode_text(&summary).as_bytes())
}

#[test]
fn every_shipped_map_s_summary_is_the_server_s_reading() {
    // Begin refuses a map whose summary the server reads otherwise (design-m8 §8.43). The server's
    // readings are committed beside its table of the shipped maps and checked there against the
    // same files (`h3-server`'s `original_data`).
    let install = std::env::var_os("H3_INSTALL").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../original-data/install"),
        std::path::PathBuf::from,
    );
    let Ok(folder) = std::fs::read_dir(install.join(maps::MAPS)) else {
        return;
    };
    let table = include_str!("../../../../../crates/h3-server/shipped-summaries.txt");
    let table: BTreeMap<&str, &str> = table.lines().filter_map(|l| l.split_once(' ')).collect();
    let rules = maps::rules().unwrap();
    let mut rows = Vec::new();
    for file in folder {
        let path = file.unwrap().path();
        let bytes = std::fs::read(&path).unwrap();
        let hash = format!("{:#018x}", map_content_hash(&bytes));
        let Some(&read) = table.get(hash.as_str()) else {
            continue;
        };
        let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
        let entry = maps::entry(String::new(), &raw, &rules);
        let row = summary(&entry);
        assert_eq!(format!("{:#018x}", summary_hash(&row)), read, "{path:?}");
        // Whole on the wire, but for a description past its bound.
        assert_eq!(row.name, entry.name, "{path:?}");
        assert!(goes_whole(&heroes(&entry.heroes)) <= 3, "{path:?}");
        rows.push(row);
    }
    assert_eq!(rows.len(), table.len());
    let pieces = list_pieces(rows.clone());
    assert_eq!(pieces.concat(), rows);
    println!("{} maps in {} pieces", rows.len(), pieces.len());
}

#[test]
fn what_is_not_answered_is_told_in_the_server_s_order_and_a_record_s_field_asked_again_replaces() {
    let mut outbox = Outbox::new();
    let set = |colour, choice| {
        let request = Request::Set { colour, choice };
        Asked::new(request, ClientMessage::SetupSet { colour, choice })
    };
    let open = |outbox: &Outbox| outbox.open().collect::<Vec<_>>();
    let sent = |outbox: &mut Outbox| std::iter::from_fn(|| outbox.go(false)).count();
    // A list in two pieces, a selection with its heroes in two, a line, the lobby's list, Begin:
    // the first pieces, and what no state shows yet.
    let piece = |from| {
        let message = ClientMessage::SetupMaps {
            from,
            entries: Vec::new(),
            last: from > 0,
        };
        Asked::new(Request::Maps, message)
    };
    outbox.push_list([piece(0), piece(1)].into());
    let heroes = Box::<SetupHeroes>::default;
    let first = ClientMessage::SetupSelect {
        entry: None,
        heroes: heroes(),
    };
    outbox.push(Asked::new(Request::Select(None), first));
    let more = ClientMessage::SetupHeroes { heroes: heroes() };
    outbox.push(Asked::new(Request::Select(None), more));
    outbox.push(Asked::new(Request::Say, ClientMessage::Leave {}));
    outbox.push(Asked::new(
        Request::List,
        ClientMessage::ListGames { seq: 1 },
    ));
    assert_eq!(open(&outbox), [Request::Maps, Request::Select(None)]);
    // A burst's six sent, all open as before.
    assert_eq!(sent(&mut outbox), 6);
    let begin = ClientMessage::SetupBegin { seq: 2, size: 1 };
    outbox.push(Asked::new(Request::Begin, begin));
    let before = [Request::Maps, Request::Select(None), Request::Begin];
    assert_eq!(open(&outbox), before);
    // Many quick presses past the burst: of each field of a colour's record the last one waits.
    outbox.clear();
    let (town, hero) = (
        |t| SetupChoice::Town(Some(t)),
        |h| SetupChoice::Hero(Some(h)),
    );
    for choice in [town(1), town(2), hero(4), hero(5), town(3), hero(7)] {
        outbox.push(set(1, choice));
    }
    for choice in [
        SetupChoice::Bonus(SetupBonus::Gold),
        SetupChoice::Bonus(SetupBonus::Artifact),
        SetupChoice::Handicap(1),
        SetupChoice::Handicap(2),
    ] {
        outbox.push(set(1, choice));
    }
    outbox.push(set(2, SetupChoice::Handicap(0)));
    let asked = [
        (1, town(3)),
        (1, hero(7)),
        (1, SetupChoice::Bonus(SetupBonus::Artifact)),
        (1, SetupChoice::Handicap(2)),
        (2, SetupChoice::Handicap(0)),
    ];
    let asked = asked.map(|(colour, choice)| Request::Set { colour, choice });
    assert_eq!(open(&outbox), asked);
}
