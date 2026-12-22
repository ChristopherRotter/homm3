//! The presses shown before the server answers (E24 M8 T7e): many against late answers, a refusal
//! among them, another player's change in between, the host leaving with asks open.

use super::super::super::COLUMNS;
use super::*;
use crate::shell::keys::Scroll;

/// The host and Bob, the host's options shown.
fn options() -> Table {
    let mut table = Table::two();
    click(table.screen(0), ADVANCED);
    table.pass();
    table.asked.clear();
    table
}

/// Slot `slot`'s screen shows the server's setup, nothing asked open.
fn agreed(table: &Table, slot: u8) {
    let screen = table.screens[usize::from(slot)].as_ref().unwrap();
    assert_eq!(screen.setup(), Some(&table.view(slot)));
    assert!(screen.network.as_ref().unwrap().open.is_empty());
}

/// Slot `slot`'s record as slot `of`'s screen shows it.
fn record(table: &Table, of: usize, slot: usize) -> Record {
    let setup = table.screens[of].as_ref().unwrap().setup().unwrap();
    setup.slots[slot].as_ref().unwrap().record
}

/// Bob's town, hero and bonus as his screen shows them.
fn shown(table: &Table) -> (Option<u8>, Option<u8>, Bonus) {
    let record = record(table, 1, 1);
    (record.town, record.hero, record.bonus)
}

#[test]
fn many_quick_presses_add_up_and_no_late_answer_takes_one_back() {
    let mut table = options();
    let mut wanted = Vec::new();
    for _ in 0..12 {
        click(table.screen(1), advanced::TOWN_RIGHT + 1);
        wanted.push(shown(&table).0);
    }
    // Castle to Conflux, Random, then Castle to Rampart: each press a step.
    let steps = (0..9).map(Some).chain([None, Some(0), Some(1)]);
    assert_eq!(wanted, steps.collect::<Vec<_>>());
    click(table.screen(1), advanced::HERO_RIGHT + 1);
    click(table.screen(1), advanced::HERO_RIGHT + 1);
    click(table.screen(1), advanced::BONUS_RIGHT + 1);
    let last = (Some(1), Some(4), Bonus::Artifact);
    assert_eq!(shown(&table), last);
    table.take();
    assert_eq!(table.waiting.len(), 15);
    // Each answer is another player's screen's change, never this one's.
    for left in (0..15).rev() {
        table.answer();
        assert_eq!(shown(&table), last, "{left}");
        let network = table.screen(1).network.as_ref().unwrap();
        assert_eq!(network.open.len(), left);
    }
    assert_eq!(record(&table, 0, 1), record(&table, 1, 1));
    agreed(&table, 1);
}

#[test]
fn a_refusal_in_the_middle_takes_its_own_press_alone_back() {
    let mut table = options();
    let s = table.screen(1);
    click(s, advanced::TOWN_RIGHT + 1);
    click(s, advanced::BONUS_RIGHT + 1);
    click(s, advanced::HERO_RIGHT + 1);
    table.take();
    table.answer();
    let all = (Some(0), Some(0), Bonus::Artifact);
    assert_eq!(shown(&table), all);
    // The bonus refused: the server's again, the hero still on its way.
    assert_eq!(table.refuse(1), Did::CHANGED);
    assert_eq!(shown(&table), (Some(0), Some(0), Bonus::Random));
    table.answer();
    assert_eq!(shown(&table), (Some(0), Some(0), Bonus::Random));
    agreed(&table, 1);
    // A press not sent yet stays with the refusal of an earlier one.
    let s = table.screen(1);
    click(s, advanced::BONUS_RIGHT + 1);
    table.take();
    click(table.screen(1), advanced::TOWN_RIGHT + 1);
    table.refuse(1);
    assert_eq!(shown(&table), (Some(1), None, Bonus::Random));
    table.pass();
    assert_eq!(shown(&table), (Some(1), None, Bonus::Random));
    // The host's: its panel and its difficulty, the panel refused.
    click(table.screen(0), LIST);
    table.take();
    click(table.screen(0), 110);
    table.take();
    table.refuse(0);
    let s = table.screen(0);
    assert_eq!((s.panel(), s.difficulty()), (Panel::Options, 3));
    table.pass();
    let s = table.screen(1);
    assert_eq!((s.panel(), s.difficulty()), (Panel::Options, 3));
}

#[test]
fn another_player_s_change_in_between_shows_with_the_open_presses() {
    let mut table = options();
    click(table.screen(0), 110);
    click(table.screen(0), 107);
    table.take();
    // (Two in one breath: the last one alone goes.)
    assert_eq!(table.waiting.len(), 1);
    click(table.screen(0), 110);
    table.take();
    assert_eq!(table.waiting.len(), 2);
    // Bob's town arrives before the answers: his town, the host's own difficulty.
    let host = mem::take(&mut table.waiting);
    click(table.screen(1), advanced::TOWN_RIGHT + 1);
    table.take();
    table.waiting.extend(host);
    table.answer();
    let s = table.screen(0);
    assert_eq!(s.difficulty(), 3);
    assert_eq!(record(&table, 0, 1).town, Some(0));
    // The first answer's difficulty (0) never shows, though the setup was there before.
    table.answer();
    assert_eq!(table.setup.difficulty, 0);
    assert_eq!(table.screen(0).difficulty(), 3);
    assert_eq!(table.screen(1).difficulty(), 0);
    table.answer();
    assert_eq!(table.screen(1).difficulty(), 3);
}

#[test]
fn the_host_s_flags_handicaps_and_list_show_at_once_one_after_the_other() {
    let mut table = options();
    // Blue's town, then the colours exchanged, red to nobody, blue's new player's handicap.
    click(table.screen(1), advanced::TOWN_RIGHT + 1);
    table.pass();
    let s = table.screen(0);
    click(s, advanced::FLAG);
    assert_eq!(s.setup().unwrap().colours()[..2], [Some(1), Some(0)]);
    click(s, advanced::FLAG);
    assert_eq!(s.setup().unwrap().colours()[..2], [Some(1), None]);
    click(s, advanced::HANDICAP + 1);
    assert_eq!(label(s, 208).as_deref(), Some("Mild"));
    // A slot whose colour changed has its town Random, as the server says it later.
    let guess = [0, 1].map(|slot| record(&table, 0, slot));
    assert_eq!((guess[1].town, guess[0].handicap), (None, 1));
    table.pass();
    assert_eq!([0, 1].map(|slot| record(&table, 1, slot)), guess);
    // Another map: its colours given anew, before the answer; then a colour of it.
    click(table.screen(0), CHAT);
    click(table.screen(0), LIST);
    let s = table.screen(0);
    s.key(None, Some(Command::List(Scroll::Up)), "Up");
    click(s, ADVANCED);
    click(s, advanced::FLAG + 3);
    table.take();
    let s = table.screen(0);
    assert_eq!(s.entry().unwrap().name, "Alpha");
    let setup = s.setup().unwrap().clone();
    assert_eq!(setup.colours()[..2], [Some(3), Some(1)]);
    assert_eq!(setup.panel, Panel::Options);
    while !table.waiting.is_empty() {
        table.answer();
        assert_eq!(table.screen(0).setup(), Some(&setup));
        assert_eq!(table.screen(0).entry().unwrap().name, "Alpha");
    }
    assert_eq!(table.view(0), setup);
    agreed(&table, 1);
}

#[test]
fn a_state_of_before_leaves_the_host_s_open_list_and_a_filter_without_maps() {
    let mut table = Table::two();
    click(table.screen(0), LIST);
    click(table.screen(0), COLUMNS[1].0);
    click(table.screen(0), 140);
    table.take();
    table.tell(&Cause::Changed);
    let s = table.screen(0);
    assert_eq!((s.panel(), s.listed().count()), (Panel::List, 0));
    assert_eq!(s.setup().unwrap().selection, None);
    assert_eq!(s.setup().unwrap().colours(), [None; 8]);
    assert!(s.take_asks().is_empty());
}

#[test]
fn the_host_leaves_with_asks_open() {
    let mut table = options();
    table.join("Cid");
    table.pass();
    // Bob's and Cid's presses on their way, one of Bob's not even sent.
    click(table.screen(1), advanced::TOWN_RIGHT + 1);
    click(table.screen(2), advanced::BONUS_RIGHT + 3);
    table.take();
    click(table.screen(1), advanced::BONUS_RIGHT + 1);
    assert_eq!(shown(&table), (Some(0), None, Bonus::Artifact));
    table.leave(0);
    // They went with the map: no colour, nothing of theirs shown, the new host's list on its way.
    assert_eq!(record(&table, 1, 1), Record::NEW);
    assert_eq!(record(&table, 2, 2), Record::NEW);
    assert_eq!(table.screen(1).panel(), Panel::List);
    assert_eq!(label(table.screen(1), 1203).as_deref(), Some("Reading"));
    // The server refuses the two; the new host's own asks stay.
    table.take();
    for slot in [1, 2] {
        assert_eq!(table.refuse(slot), Did::CHANGED);
    }
    assert_eq!(table.screen(1).entry().unwrap().file, "Beta.h3m");
    assert_eq!(label(table.screen(1), 1203).as_deref(), Some("Reading"));
    let seated = [Some(0), Some(1)];
    let shows = table.screen(1).setup().unwrap().colours();
    assert_eq!(shows[1..3], seated);
    table.pass();
    assert_eq!(table.setup.colours()[1..3], seated);
    assert_eq!(label(table.screen(1), 1203), None);
    agreed(&table, 1);
    agreed(&table, 2);
}

#[test]
fn what_the_server_refuses_changes_nothing_here() {
    let mut table = options();
    let sent: Vec<String> = table.list.iter().map(|e| e.file.clone()).collect();
    let (list, heroes) = (table.list.clone(), table.heroes.clone());
    let done = |setup: &Setup, ask: Ask| {
        let mut after = setup.clone();
        judge::done(&ask, &mut after, (&sent, &list), &heroes);
        after
    };
    let same = |setup: &Setup, asks: Vec<Ask>| {
        for ask in asks {
            assert_eq!(done(setup, ask.clone()), *setup, "{ask:?}");
        }
    };
    let set = |colour, change| Ask::Set(colour, change);
    table.setup.slots[0].as_mut().unwrap().record.town = Some(0);
    table.setup.slots[0].as_mut().unwrap().record.hero = Some(1);
    table.setup.slots[1].as_mut().unwrap().record.town = Some(0);
    let guest = table.view(1);
    let mut colours = guest.colours();
    colours.swap(0, 1);
    let nobody_s = [
        // The host's alone, asked by the guest.
        Ask::List(Vec::new()),
        Ask::Select(None, Box::default()),
        Ask::View(ListView {
            key: 1,
            ..ListView::default()
        }),
        Ask::Panel(Panel::List),
        Ask::Colours(colours),
        Ask::Options(4, 0),
        Ask::Begin(String::new()),
        Ask::Say(String::new()),
        Ask::Ping,
        // Another's record, a computer's, a handicap of its own.
        set(0, Change::Town(None)),
        set(3, Change::Town(Some(1))),
        set(1, Change::Handicap(1)),
        // A colour of no player, one past the last, no such town, a hero of another town, one
        // another slot holds.
        set(5, Change::Bonus(Bonus::Gold)),
        set(9, Change::Bonus(Bonus::Gold)),
        set(1, Change::Town(Some(9))),
        set(1, Change::Hero(Some(3))),
        set(1, Change::Hero(Some(1))),
    ];
    same(&guest, nobody_s.to_vec());
    let hero = done(&guest, set(1, Change::Hero(Some(2))));
    assert_eq!(hero.slots[1].as_ref().unwrap().record.hero, Some(2));
    let host = table.view(0);
    let given = |k: usize, colour| {
        let mut colours = host.colours();
        colours[k] = colour;
        Ask::Colours(colours)
    };
    let refused = [
        Ask::Say(String::new()),
        // Twice one, no human's, an empty slot's.
        given(1, Some(0)),
        given(1, Some(5)),
        given(4, Some(3)),
        set(1, Change::Town(Some(1))),
        set(3, Change::Hero(Some(0))),
    ];
    same(&host, refused.to_vec());
    // A random town offers no hero.
    let random = done(&guest, set(1, Change::Town(None)));
    same(&random, vec![set(1, Change::Hero(Some(2)))]);
    // A selection past the list as it came so far (never the server's).
    let past = Setup {
        selection: Some(9),
        ..guest.clone()
    };
    same(&past, vec![set(1, Change::Town(None))]);
    // Nothing is selected: no record to change.
    let none = done(&host, Ask::Select(None, Box::default()));
    assert_eq!(none.colours(), [None; 8]);
    same(
        &none,
        vec![set(0, Change::Bonus(Bonus::Gold)), given(0, Some(0))],
    );
}
