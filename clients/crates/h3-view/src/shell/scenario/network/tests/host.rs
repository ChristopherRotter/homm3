//! The host's screen: its list, its panels, the colours, the options, Begin, the role passed on.

use super::super::super::{BAR, COLUMNS, SIZE};
use super::*;
use crate::shell::keys::Scroll;

/// The asks taken since the last look.
fn asks(table: &mut Table) -> Vec<Ask> {
    mem::take(&mut table.asked)
        .into_iter()
        .map(|(_, ask)| ask)
        .collect()
}

#[test]
fn the_host_lists_its_maps_and_selects_the_kept_one() {
    let mut table = Table::host();
    let asked = asks(&mut table);
    let [Ask::List(list), Ask::Select(Some(at), heroes)] = &asked[..] else {
        panic!("{asked:?}")
    };
    // In the built order: the format, then the name; without the heroes, which go with the
    // selection.
    let names: Vec<&str> = list.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Beta", "Alpha", "Gamma"]);
    assert!(list.iter().all(|e| e.heroes == Heroes::default()));
    assert_eq!(*at, 2);
    assert_eq!(heroes.offers[0][0], [0, 1, 2]);
    // The server seated it on red; nothing more is asked.
    assert_eq!(table.setup.colours()[0], Some(0));
    assert!(table.screen(0).take_asks().is_empty());
    // Everything is the host's to press.
    let s = table.screen(0);
    for id in [LIST, ADVANCED, RANDOM, BEGIN, BACK] {
        assert_eq!(button(s, id), Some(0), "{id}");
    }
    assert_eq!(button(s, 108), Some(3));
    assert_eq!(label(s, NAME).as_deref(), Some("Gamma"));
}

#[test]
fn the_host_s_look_at_its_list_goes_to_the_others() {
    let mut table = Table::two();
    asks(&mut table);
    click(table.screen(0), LIST);
    table.pass();
    assert_eq!(asks(&mut table).last(), Some(&Ask::Panel(Panel::List)));
    assert_eq!(table.screen(1).panel(), Panel::List);
    // The size's column: its first row selected, by its place as sent.
    click(table.screen(0), COLUMNS[1].0);
    table.pass();
    let view = ListView {
        key: 1,
        ..ListView::default()
    };
    let asked = asks(&mut table);
    assert!(asked.contains(&Ask::View(view)), "{asked:?}");
    assert!(matches!(asked[0], Ask::Select(Some(1), _)), "{asked:?}");
    let shown = |s: &Scenario| s.listed().map(|e| e.name.clone()).collect::<Vec<_>>();
    assert_eq!(shown(table.screen(0)), ["Alpha", "Gamma", "Beta"]);
    assert_eq!(shown(table.screen(1)), ["Alpha", "Gamma", "Beta"]);
    assert_eq!(table.screen(1).entry().unwrap().name, "Alpha");
    // The medium maps alone, then none at all: no selection, on both.
    click(table.screen(0), 138);
    table.pass();
    assert_eq!(shown(table.screen(1)), ["Beta"]);
    assert_eq!(table.screen(1).entry().unwrap().name, "Beta");
    click(table.screen(0), 140);
    table.pass();
    assert_eq!(table.setup.selection, None);
    assert_eq!(shown(table.screen(1)), [""; 0]);
    assert_eq!(table.screen(1).entry(), None);
    // Begin has no map there (GENRLTXT 530).
    click(table.screen(0), BEGIN);
    assert_eq!(boxed(table.screen(0)).as_deref(), Some("No maps"));
    ok(table.screen(0));
    // Every size again, a row pressed, the keys, the list hidden.
    click(table.screen(0), 141);
    table.pass();
    let s = table.screen(0);
    let row = middle(s, 142 + 2);
    s.moved(row);
    s.press(row);
    s.release();
    table.pass();
    assert_eq!(table.screen(1).entry().unwrap().name, "Beta");
    click(table.screen(0), CHAT);
    let up = Some(Command::List(Scroll::Up));
    table.screen(0).key(None, up, "Up");
    table.pass();
    assert_eq!(table.screen(1).entry().unwrap().name, "Gamma");
    click(table.screen(0), LIST);
    table.pass();
    assert_eq!(table.screen(1).panel(), Panel::None);
}

#[test]
fn a_selection_made_before_the_last_was_answered_replaces_it() {
    let mut table = Table::host();
    asks(&mut table);
    let s = table.screen(0);
    click(s, CHAT);
    click(s, LIST);
    let first = s.take_asks();
    assert_eq!(first, [Ask::Panel(Panel::List)]);
    for _ in 0..2 {
        s.key(None, Some(Command::List(Scroll::Up)), "Up");
    }
    // Two steps, one ask; a state told meanwhile leaves the screen's own selection.
    let asked = s.take_asks();
    assert!(matches!(asked[..], [Ask::Select(Some(0), _)]), "{asked:?}");
    let setup = table.view(0);
    let s = table.screen(0);
    let open = asked.iter().filter_map(Ask::kept).collect();
    s.set_up(Cause::Changed, setup, open);
    assert_eq!(s.entry().unwrap().name, "Beta");
    assert!(s.take_asks().is_empty());
    // Refused, the screen goes back to what the setup says.
    assert_eq!(s.not_taken(Vec::new()), Did::CHANGED);
    assert_eq!(s.entry().unwrap().name, "Gamma");
    assert_eq!(s.panel(), Panel::None);
    assert!(s.take_asks().is_empty());
    // The answer to a request the link lost sight of: everything answered, the setup as it is.
    s.key(None, Some(Command::List(Scroll::Up)), "Up");
    click(s, LIST);
    s.take_asks();
    let setup = table.view(0);
    let s = table.screen(0);
    s.set_up(Cause::Changed, setup, Vec::new());
    assert_eq!(s.panel(), Panel::None);
}

#[test]
fn a_flag_gives_its_colour_to_the_next_player_all_at_once() {
    let mut table = Table::two();
    click(table.screen(0), ADVANCED);
    table.pass();
    asks(&mut table);
    let both = [Some(0), Some(1), None, None, None, None, None, None];
    assert_eq!(table.setup.colours(), both);
    // Red's flag: its holder and the next exchange (CLT-Q94's rule, one request).
    click(table.screen(0), advanced::FLAG);
    let exchanged = [Some(1), Some(0), None, None, None, None, None, None];
    // The host sees it at once, the guest at the answer.
    assert_eq!(label(table.screen(0), 345).as_deref(), Some("Bob"));
    assert_eq!(label(table.screen(1), 345).as_deref(), Some("Ann"));
    table.pass();
    assert_eq!(asks(&mut table), [Ask::Colours(exchanged)]);
    for k in 0..2 {
        assert_eq!(label(table.screen(k), 345).as_deref(), Some("Bob"));
        assert_eq!(label(table.screen(k), 346).as_deref(), Some("Ann"));
    }
    // A computer's colour to the first player; one no human may play to nobody.
    click(table.screen(0), advanced::FLAG + 3);
    table.pass();
    assert_eq!(table.setup.colours()[..2], [Some(3), Some(0)]);
    asks(&mut table);
    let flags = table.screen(0).state(advanced::FLAG + 2);
    assert!(flags.hidden);
}

#[test]
fn the_original_s_cycle_keeps_its_memory_between_the_presses() {
    let mut table = Table::two_in(Bugs::Original);
    click(table.screen(0), ADVANCED);
    table.pass();
    // Red to Bob, who leaves blue; red again: Bob back to blue, red to nobody.
    click(table.screen(0), advanced::FLAG);
    table.pass();
    assert_eq!(table.setup.colours()[..2], [None, Some(0)]);
    click(table.screen(0), advanced::FLAG);
    table.pass();
    assert_eq!(table.setup.colours()[..2], [None, Some(1)]);
}

#[test]
fn the_host_sets_the_difficulty_the_duration_and_the_handicaps() {
    let mut table = Table::two();
    asks(&mut table);
    let s = table.screen(0);
    click(s, 110);
    assert_eq!((s.difficulty(), button(s, 110)), (3, Some(3)));
    assert_eq!(table.screen(1).difficulty(), 1);
    table.pass();
    assert_eq!(asks(&mut table), [Ask::Options(3, 10)]);
    for k in 0..2 {
        assert_eq!(table.screen(k).difficulty(), 3);
        assert_eq!(button(table.screen(k), 110), Some(3));
        assert_eq!(label(table.screen(k), 1008).as_deref(), Some("160%"));
    }
    click(table.screen(0), ADVANCED);
    table.pass();
    asks(&mut table);
    // The duration's bar dragged to its left end, then right again under the mouse while a state
    // comes: the thumb stays the mouse's.
    let s = table.screen(0);
    s.moved([150, 565]);
    s.press([150, 565]);
    s.moved([78, 565]);
    let setup = table.view(0);
    let s = table.screen(0);
    s.set_up(Cause::Changed, setup, Vec::new());
    assert_eq!(s.duration(), Some(0));
    s.release();
    table.pass();
    assert_eq!(asks(&mut table).last(), Some(&Ask::Options(3, 0)));
    assert_eq!(table.screen(1).duration(), Some(0));
    assert_eq!(label(table.screen(1), 1032).as_deref(), Some("duration 0"));
    // Two handicaps of blue's in one breath: the second reckons with the first.
    let s = table.screen(0);
    click(s, advanced::HANDICAP + 1);
    click(s, advanced::HANDICAP + 1);
    table.pass();
    assert_eq!(
        asks(&mut table),
        [
            Ask::Set(1, Change::Handicap(1)),
            Ask::Set(1, Change::Handicap(2))
        ]
    );
    assert_eq!(label(table.screen(1), 208).as_deref(), Some("Severe"));
}

#[test]
fn the_host_changes_its_own_row_and_a_computer_s_never_a_guest_s() {
    let mut table = Table::two();
    click(table.screen(0), ADVANCED);
    table.pass();
    asks(&mut table);
    let s = table.screen(0);
    // The arrows: red's its own, green's the computer's; blue's the guest's, hidden.
    for (c, shown) in [(0, true), (1, false), (3, true)] {
        for id in [advanced::TOWN_LEFT, advanced::BONUS_RIGHT] {
            assert_eq!(!s.state(id + c).hidden, shown, "{id} {c}");
        }
    }
    assert!(s.state(advanced::HERO_LEFT + 3).hidden);
    click(s, advanced::TOWN_RIGHT);
    click(s, advanced::TOWN_RIGHT + 3);
    click(s, advanced::BONUS_RIGHT + 3);
    table.pass();
    assert_eq!(
        asks(&mut table),
        [
            Ask::Set(0, Change::Town(Some(0))),
            Ask::Set(3, Change::Town(Some(0))),
            Ask::Set(3, Change::Bonus(Bonus::Artifact)),
        ]
    );
    // The guest's handicap alone, though its row shows its resource under a Random town as Random.
    table.setup.slots[1].as_mut().unwrap().record.bonus = Bonus::Resource;
    table.tell(&Cause::Changed);
    click(table.screen(0), advanced::HANDICAP + 1);
    table.pass();
    let handicap = Ask::Set(1, Change::Handicap(1));
    assert_eq!(asks(&mut table), [handicap]);
    // A click of the guest's row's button, were one there: nothing.
    table.screen(0).row_asked(advanced::TOWN_LEFT + 1);
    table.screen(0).row_asked(270);
    assert!(table.screen(0).take_asks().is_empty());
    // The hero of the town, then the town back to Random: the resource with it.
    let s = table.screen(0);
    click(s, advanced::HERO_RIGHT);
    for _ in 0..3 {
        click(s, advanced::BONUS_RIGHT);
    }
    table.pass();
    assert_eq!(table.setup.slots[0].as_ref().unwrap().record.hero, Some(0));
    assert_eq!(
        table.setup.slots[0].as_ref().unwrap().record.bonus,
        Bonus::Resource
    );
    asks(&mut table);
    click(table.screen(0), advanced::TOWN_LEFT);
    table.pass();
    assert_eq!(
        asks(&mut table),
        [
            Ask::Set(0, Change::Town(None)),
            Ask::Set(0, Change::Bonus(Bonus::Random))
        ]
    );
}

#[test]
fn begin_takes_two_placed_players_the_host_among_them() {
    let mut table = Table::host();
    asks(&mut table);
    click(table.screen(0), BEGIN);
    assert_eq!(boxed(table.screen(0)).as_deref(), Some("Too few"));
    assert_eq!(ok(table.screen(0)), Did::CHANGED);
    table.join("Bob");
    table.pass();
    table.setup.slots[0].as_mut().unwrap().record.colour = None;
    table.tell(&Cause::Changed);
    click(table.screen(0), BEGIN);
    assert_eq!(boxed(table.screen(0)).as_deref(), Some("Unplaced"));
    ok(table.screen(0));
    table.setup.slots[0].as_mut().unwrap().record.colour = Some(0);
    table.tell(&Cause::Changed);
    asks(&mut table);
    let s = table.screen(0);
    click(s, CHAT);
    s.key(None, Some(Command::Dialog(BEGIN)), "Return");
    s.key_up("Return");
    // Once: a second press waits for the answer.
    click(s, BEGIN);
    assert_eq!(s.take_asks(), [Ask::Begin(String::from("Arrogance.h3m"))]);
    // It holds still meanwhile, but for the chat and Back.
    click(s, LIST);
    click(s, 110);
    assert_eq!(s.panel(), Panel::None);
    assert!(!s.press(middle(s, 109)).changed);
    s.release();
    click(s, CHAT);
    assert!(s.chatting());
    assert_eq!(click(s, BACK).ended, Some(Ended::Scenario(false)));
    assert!(s.take_asks().is_empty());
}

#[test]
fn a_refused_begin_says_why_and_the_setup_goes_on() {
    let cases = [
        (NotBegun::NoMap, "No maps"),
        (NotBegun::NoColour, "Unplaced"),
        (NotBegun::TooFew, "Too few"),
        (NotBegun::Other, "Refused"),
    ];
    for (why, text) in cases {
        let mut table = Table::two();
        let s = table.screen(0);
        click(s, BEGIN);
        s.take_asks();
        assert_eq!(s.not_begun(why, Vec::new()), Did::CHANGED);
        assert_eq!(boxed(s).as_deref(), Some(text));
        ok(s);
        click(s, BEGIN);
        assert_eq!(s.take_asks().len(), 1);
    }
}

#[test]
fn a_row_s_double_press_begins() {
    let mut table = Table::two();
    click(table.screen(0), LIST);
    table.pass();
    asks(&mut table);
    let s = table.screen(0);
    s.clock(1000);
    let row = middle(s, 142 + 1);
    for _ in 0..2 {
        s.moved(row);
        s.press(row);
        s.release();
    }
    // The row's map selected first, then Begin with its file.
    let asked = s.take_asks();
    assert!(matches!(asked[0], Ask::Select(Some(1), _)), "{asked:?}");
    assert_eq!(asked[1..], [Ask::Begin(String::from("Alpha.h3m"))]);
}

#[test]
fn begin_s_key_during_a_row_s_double_press_begins_once() {
    let mut table = Table::two();
    click(table.screen(0), CHAT);
    click(table.screen(0), LIST);
    table.pass();
    let s = table.screen(0);
    s.clock(1000);
    let row = middle(s, 142 + 1);
    s.moved(row);
    s.press(row);
    s.release();
    table.pass();
    asks(&mut table);
    let s = table.screen(0);
    s.press(row);
    s.key(None, Some(Command::Dialog(BEGIN)), "Return");
    s.key_up("Return");
    s.release();
    let asked = s.take_asks();
    assert_eq!(asked, [Ask::Begin(String::from("Alpha.h3m"))]);
}

#[test]
fn the_random_map_is_not_a_network_game_s_yet() {
    let mut table = Table::host();
    let s = table.screen(0);
    click(s, RANDOM);
    assert!(!s.random_showing());
    let Over::Notice(open) = &s.over else {
        panic!("no notice")
    };
    let text = &open.message.shown.texts[&message::TEXT];
    assert_eq!(text, "No random maps");
    ok(s);
    assert_eq!(s.panel(), Panel::None);
    // Told it by another program's host, a guest shows no panel.
    let mut table = Table::two();
    click(table.screen(0), LIST);
    table.pass();
    let setup = Setup {
        panel: Panel::Random,
        ..table.view(1)
    };
    let s = table.screen(1);
    s.set_up(Cause::Changed, setup, Vec::new());
    assert_eq!(s.panel(), Panel::None);
}

#[test]
fn an_arrival_takes_a_colour_and_the_chat_says_so() {
    let mut table = Table::host();
    click(table.screen(0), ADVANCED);
    table.pass();
    table.join("Bob");
    table.pass();
    assert_eq!(label(table.screen(0), 346).as_deref(), Some("Bob"));
    let lines = table.screen(0).chat_lines();
    assert_eq!(lines, ["<S>Bob joins"]);
    assert_eq!(table.screen(0).take_sounds(), [ChatSound::Arrival]);
    // The joiner is not told of itself.
    assert!(table.screen(1).chat_lines().is_empty());
    assert_eq!(label(table.screen(0), 182).as_deref(), Some("Ann\nBob\n"));
    table.leave(1);
    assert_eq!(table.screen(0).chat_lines()[1], "<S>Bob left");
    assert_eq!(table.screen(0).take_sounds(), [ChatSound::Leaving]);
    assert_eq!(label(table.screen(0), 346).as_deref(), Some("Computer"));
    assert_eq!(label(table.screen(0), 182).as_deref(), Some("Ann\n"));
}

#[test]
fn the_host_gone_the_first_guest_lists_its_own_maps() {
    let mut table = Table::two();
    table.join("Cid");
    click(table.screen(0), ADVANCED);
    table.pass();
    click(table.screen(1), CHAT);
    click(table.screen(2), CHAT);
    asks(&mut table);
    table.leave(0);
    // The new host: its list shown, 503 in the rows' place until the server has it.
    let s = table.screen(1);
    assert!(!s.guest());
    assert_eq!(s.panel(), Panel::List);
    assert_eq!(label(s, 1203).as_deref(), Some("Reading"));
    assert_eq!(label(s, 1103), None);
    assert_eq!(s.chat_lines()[1..], ["<S>Ann left", "<S>You host"]);
    assert_eq!(
        s.take_sounds()[1..],
        [ChatSound::Leaving, ChatSound::System]
    );
    assert!(!s.chatting());
    // The other waits again, its chat shown.
    let s = table.screen(2);
    assert_eq!(label(s, 1202).as_deref(), Some("Receiving"));
    assert_eq!(s.panel(), Panel::None);
    assert_eq!(s.entry(), None);
    assert!(s.chatting());
    assert_eq!(s.chat_lines(), ["<S>Ann left", "<S>Bob hosts"]);
    table.pass();
    let asked = asks(&mut table);
    assert!(matches!(asked[0], Ask::List(_)));
    assert!(matches!(asked[1], Ask::Select(Some(0), _)), "{asked:?}");
    assert_eq!(asked[2], Ask::Panel(Panel::List));
    let s = table.screen(1);
    assert_eq!(label(s, 1203), None);
    assert_eq!(label(s, 1103).as_deref(), Some("Beta"));
    assert_eq!(s.entry().unwrap().file, "Beta.h3m");
    assert_eq!(button(s, BEGIN), Some(0));
    let s = table.screen(2);
    assert_eq!(label(s, 1202), None);
    assert_eq!(s.entry().unwrap().name, "Beta");
    assert_eq!(s.panel(), Panel::List);
    assert_eq!(table.setup.colours()[1..3], [Some(0), Some(1)]);
}

#[test]
fn the_kept_map_is_the_host_s_own_and_never_a_guest_s() {
    let mut table = Table::two();
    let mut single = base(maps(), Bugs::Fixed);
    single.keep(&table.screens[1].clone().unwrap());
    assert_eq!(single.kept(), super::super::super::KEPT_MAP);
    let s = table.screen(0);
    click(s, CHAT);
    click(s, LIST);
    s.key(None, Some(Command::List(Scroll::Up)), "Up");
    single.keep(s);
    assert_eq!(single.kept(), "Alpha.h3m");
}

#[test]
fn the_list_s_bar_and_the_marks_are_the_single_screen_s_for_the_host() {
    let mut table = Table::host();
    click(table.screen(0), LIST);
    let s = table.screen(0);
    // The bar's press is its own, its right press its help.
    assert!(s.press([382, 300]).changed);
    s.release();
    assert!(s.right([382, 300]).changed);
    assert_eq!(s.over, Over::Help(BAR));
    s.right_release();
    assert_eq!(frame(s, "scnrmpsz.def", [714, 28]), Some(0));
    assert!(!s.state(SIZE).hidden);
}
