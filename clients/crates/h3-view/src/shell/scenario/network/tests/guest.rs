//! A guest's screen: what the host's told setup shows, what it may press, its waits.

use super::super::super::{BAR, COLUMNS, DESCRIPTION};
use super::*;
use crate::shell::keys::Scroll;

/// The guest's screen of [`Table::two`], the host's advanced options shown.
fn with_options() -> Table {
    let mut table = Table::two();
    click(table.screen(0), ADVANCED);
    table.pass();
    table.asked.clear();
    table
}

#[test]
fn a_guest_waits_for_the_host_s_list_then_sees_its_map() {
    let single = base(maps(), Bugs::Fixed);
    let mut setup = opened("Ann");
    setup.slots[1] = Some(slot("Bob"));
    setup.you = 1;
    setup.panel = Panel::List;
    let mut s = single
        .opened_network(Hovers::default(), setup.clone())
        .unwrap();
    // GENRLTXT 510 alone, no panel though the host shows its list, the chat there.
    assert_eq!(label(&s, 1202).as_deref(), Some("Receiving"));
    assert_eq!(s.panel(), Panel::None);
    assert_eq!(label(&s, NAME).as_deref(), Some(""));
    assert!(s.chatting());
    // Its switch does nothing meanwhile.
    click(&mut s, CHAT);
    assert!(s.chatting());
    // The list grows, the last piece ends the wait; the host selected nothing yet.
    let list = maps();
    assert_eq!(s.listing(0, list[..2].to_vec(), false), Did::CHANGED);
    assert_eq!(label(&s, 1202).as_deref(), Some("Receiving"));
    s.listing(2, list[2..].to_vec(), true);
    assert_eq!(label(&s, 1202), None);
    assert_eq!(s.entries().len(), 4);
    assert_eq!(s.entry(), None);
    // The selection with its heroes.
    s.offered(list[1].heroes.clone());
    setup.listed = true;
    setup.selection = Some(1);
    setup.panel = Panel::None;
    s.set_up(Cause::Changed, setup.clone(), Vec::new());
    assert_eq!(label(&s, NAME).as_deref(), Some(list[1].name.as_str()));
    assert_eq!(s.entry().unwrap().heroes, list[1].heroes);
    // A selection past the list (never the server's): none.
    setup.selection = Some(9);
    s.set_up(Cause::Changed, setup, Vec::new());
    assert_eq!(s.entry(), None);
    // A shorter list again: the entries past it gone.
    s.listing(0, list[..1].to_vec(), true);
    assert_eq!(s.entries().len(), 1);
}

#[test]
fn a_guest_presses_only_what_is_its_own() {
    let mut table = with_options();
    let s = table.screen(1);
    assert!(s.advanced_showing());
    // Begin, the difficulty, the panels and the flags disabled (the difficulty chosen shows).
    for id in [BEGIN, LIST, ADVANCED, RANDOM, 107, 109, 263, 264] {
        assert_eq!(button(s, id), Some(2), "{id}");
        assert_eq!(click(s, id), Did::default(), "{id}");
    }
    assert_eq!(button(s, 108), Some(3));
    assert_eq!(button(s, BACK), Some(0));
    // The handicaps drawn up, taking no press, their captions the records'.
    assert_eq!(button(s, advanced::HANDICAP), Some(0));
    assert!(!click(s, advanced::HANDICAP).changed);
    assert_eq!(label(s, advanced::HANDICAP).as_deref(), Some("None"));
    // The duration's bar dimmed, neither pressed nor hinted.
    let dimmed = |s: &Scenario, rect: [i32; 4]| {
        s.draws("P")
            .iter()
            .any(|d| matches!(d, Draw::Darken { rect: r } if *r == rect))
    };
    assert!(dimmed(s, [58, 557, 194, 16]));
    assert!(!s.press([70, 565]).changed);
    s.release();
    assert_eq!(s.right([70, 565]), Did::default());
    // No flag highlights.
    s.moved(middle(s, 263));
    assert!(!s.shown.state(263).selected);
    // The names open no edit.
    click(s, 346);
    assert!(!s.advanced.as_ref().unwrap().editing());
    // Its own row's arrows alone.
    for (c, shown) in [(0, false), (1, true), (3, false)] {
        for id in [advanced::TOWN_LEFT, advanced::BONUS_RIGHT] {
            assert_eq!(!s.state(id + c).hidden, shown, "{id} {c}");
        }
    }
    s.row_asked(advanced::FLAG);
    s.row_asked(advanced::HANDICAP + 1);
    s.row_asked(advanced::TOWN_LEFT);
    assert!(s.take_asks().is_empty());
    assert!(!dimmed(table.screen(0), [58, 557, 194, 16]));
}

#[test]
fn a_guest_s_own_town_hero_and_bonus_show_at_once_and_go_to_the_others() {
    let mut table = with_options();
    let s = table.screen(1);
    let town = |s: &Scenario| {
        let draws = s.draws("P").into_iter();
        draws
            .filter_map(|d| match d {
                Draw::Label {
                    x: 164,
                    y: 212,
                    text,
                    ..
                } => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let did = click(s, advanced::TOWN_RIGHT + 1);
    assert!(did.changed && did.sample);
    assert_eq!(town(s), ["town 0"]);
    assert_eq!(town(table.screen(0)), ["Random"]);
    table.pass();
    assert_eq!(table.asked, [(1, Ask::Set(1, Change::Town(Some(0))))]);
    assert_eq!(town(table.screen(1)), ["town 0"]);
    assert_eq!(town(table.screen(0)), ["town 0"]);
    // Its hero from the host's told offers, two presses before any answer.
    table.asked.clear();
    let s = table.screen(1);
    click(s, advanced::HERO_RIGHT + 1);
    click(s, advanced::HERO_RIGHT + 1);
    click(s, advanced::BONUS_LEFT + 1);
    table.pass();
    let changes = [
        Change::Hero(Some(0)),
        Change::Hero(Some(1)),
        Change::Bonus(Bonus::Resource),
    ];
    assert_eq!(table.asked, changes.map(|c| (1, Ask::Set(1, c))));
    let record = table.setup.slots[1].as_ref().unwrap().record;
    assert_eq!((record.hero, record.bonus), (Some(1), Bonus::Resource));
}

#[test]
fn a_state_mid_press_or_with_a_popup_open_or_while_typing_leaves_them() {
    let mut table = with_options();
    // The arrow held as the host exchanges the colours: its row is no longer the guest's.
    let s = table.screen(1);
    let arrow = middle(s, advanced::TOWN_RIGHT + 1);
    s.moved(arrow);
    s.press(arrow);
    click(table.screen(0), advanced::FLAG);
    table.pass();
    table.asked.clear();
    let s = table.screen(1);
    assert!(s.state(advanced::TOWN_RIGHT + 1).hidden);
    s.release();
    assert!(s.take_asks().is_empty());
    // A popup stays, a line half typed too.
    for c in "hel".chars() {
        s.typed(c);
    }
    s.right(middle(s, 370));
    assert!(matches!(s.over, Over::Popup(_)));
    click(table.screen(0), 107);
    table.pass();
    let s = table.screen(1);
    assert!(matches!(s.over, Over::Popup(_)));
    assert_eq!(s.difficulty(), 0);
    s.right_release();
    for c in "lo".chars() {
        s.typed(c);
    }
    assert_eq!(s.network.as_ref().unwrap().chat.edit.text(), "hello");
}

#[test]
fn a_guest_follows_the_host_s_panels_and_list() {
    let mut table = Table::two();
    click(table.screen(1), CHAT);
    click(table.screen(0), LIST);
    table.pass();
    let s = table.screen(1);
    assert_eq!(s.panel(), Panel::List);
    assert_eq!(label(s, 1103).as_deref(), Some("Beta"));
    // Its rows, bar, filters, columns and keys do nothing.
    let row = middle(s, 142);
    assert_eq!(s.press(row), Did::default());
    assert_eq!(s.release(), Did::default());
    assert_eq!(s.press([382, 300]), Did::default());
    assert_eq!(s.right([382, 300]), Did::default());
    assert_eq!(button(s, 137), Some(2));
    assert_eq!(click(s, 138), Did::default());
    assert_eq!(click(s, COLUMNS[0].0), Did::default());
    let before = s.rows();
    s.key(None, Some(Command::List(Scroll::Down)), "Down");
    s.key(None, Some(Command::Dialog(BEGIN)), "Return");
    s.key_up("Return");
    assert_eq!(s.rows(), before);
    assert!(s.take_asks().is_empty());
    let dimmed = s.draws("P").iter().any(|d| {
        matches!(
            d,
            Draw::Darken {
                rect: [375, 92, 16, 480]
            }
        )
    });
    assert!(dimmed);
    // The options in the list's place, then nothing.
    click(table.screen(0), ADVANCED);
    table.pass();
    assert_eq!(table.screen(1).panel(), Panel::Options);
    click(table.screen(0), ADVANCED);
    table.pass();
    assert_eq!(table.screen(1).panel(), Panel::None);
    // A random map's panel (no host of ours shows it yet: MCL-STUB-50) shows none here.
    table.setup.panel = Panel::Random;
    table.tell(&Cause::Changed);
    assert_eq!(table.screen(1).panel(), Panel::None);
    let _ = BAR;
}

#[test]
fn the_wheel_over_the_list_is_the_host_s_until_it_begins() {
    let row = [216, 235];
    let mut table = Table::host_of(base(many(40), Bugs::Fixed), opened("Ann"), Vec::new());
    table.join("Bob");
    click(table.screen(0), LIST);
    table.pass();
    let top = |s: &Scenario| s.rows().1;
    let first = top(table.screen(0));
    assert!(table.screen(0).wheel(row, -1).changed);
    table.pass();
    assert_eq!(top(table.screen(0)), first + 3);
    let before = top(table.screen(1));
    assert!(!table.screen(1).wheel(row, -1).changed);
    assert_eq!(top(table.screen(1)), before);
    table.setup.beginning = true;
    table.tell(&Cause::Changed);
    assert!(!table.screen(0).wheel(row, 1).changed);
    assert!(!table.screen(1).wheel(row, 1).changed);
}

#[test]
fn the_rows_follow_another_map_under_the_open_options() {
    let mut table = with_options();
    let mut lone = arena("Two.h3m", "Two", 36);
    lone.seats[3] = Seat::default();
    table.list.push(lone.clone());
    table.setup.selection = Some(3);
    let (list, setup) = (table.list.clone(), table.view(1));
    let s = table.screen(1);
    assert_eq!(label(s, 348).as_deref(), Some("Computer"));
    s.listing(0, list, true);
    s.offered(lone.heroes);
    s.set_up(Cause::Changed, setup, Vec::new());
    assert_eq!(s.entry().unwrap().name, "Two");
    assert_eq!(label(s, 348), None);
}

#[test]
fn an_arrow_held_as_the_host_begins_asks_nothing() {
    let mut table = with_options();
    let arrow = middle(table.screen(1), advanced::TOWN_LEFT + 1);
    assert!(table.screen(1).press(arrow).sample);
    table.setup.beginning = true;
    table.tell(&Cause::Changed);
    let s = table.screen(1);
    s.release();
    assert!(s.take_asks().is_empty());
}

#[test]
fn a_guest_waits_at_begin_and_the_lines_come_after() {
    let mut table = with_options();
    let s = table.screen(1);
    s.set_wait(a_wait());
    s.right(middle(s, 370));
    assert!(matches!(s.over, Over::Popup(_)));
    assert!(!s.tick(10));
    click(table.screen(0), BEGIN);
    table.pass();
    let s = table.screen(1);
    // The popup gave way to the wait; the creature steps as it opens, then every 200 ms.
    assert_eq!(wait_frame(s), Some(0));
    let steps = [1000, 1100, 1200, 1400, 1600].map(|t| (s.tick(t), wait_frame(s).unwrap()));
    let walk = [(true, 1), (false, 1), (true, 2), (true, 0), (true, 1)];
    assert_eq!(steps, walk);
    // Every input is dropped.
    assert!(!s.typing());
    assert_eq!(s.typed('x'), Did::default());
    assert_eq!(s.press(middle(s, BACK)), Did::default());
    assert_eq!(s.release(), Did::default());
    assert_eq!(s.right(middle(s, 370)), Did::default());
    assert_eq!(
        s.key(None, Some(Command::Dialog(BACK)), "Escape"),
        Did::default()
    );
    // The lines that come are kept (MCL-Q117 (a)), none sounded.
    s.take_sounds();
    s.said("Ann", "soon");
    assert!(s.take_sounds().is_empty());
    assert_eq!(s.chat_lines(), ["Ann: soon"]);
    assert_eq!(label(s, 179).as_deref(), Some(""));
    // The host's Begin fell through: the wait over, the lines shown.
    table.setup.beginning = false;
    table.tell(&Cause::Changed);
    let s = table.screen(1);
    assert_eq!(wait_frame(s), None);
    assert!(!s.tick(2000));
    assert_eq!(label(s, 179).as_deref(), Some("Ann: soon"));
    assert_eq!(s.take_sounds(), [ChatSound::Line]);
}

#[test]
fn the_session_lost_and_the_game_begun_without_it_end_the_screen() {
    let mut table = Table::two();
    let s = table.screen(1);
    s.lost();
    assert_eq!(boxed(s).as_deref(), Some("Lost"));
    assert_eq!(ok(s).ended, Some(Ended::Disconnected));
    let s = table.screen(0);
    s.late();
    assert_eq!(boxed(s).as_deref(), Some("Late"));
    assert_eq!(ok(s).ended, Some(Ended::Scenario(false)));
    // Under the box the wait does not show; without the texts it ends at once.
    let mut table = Table::two();
    table.setup.beginning = true;
    table.tell(&Cause::Changed);
    let s = table.screen(1);
    s.set_wait(a_wait());
    s.lost();
    assert_eq!(s.wait_draws("P"), None);
    let mut table = Table::two();
    let s = table.screen(1);
    s.texts.chat.as_mut().unwrap().lost = None;
    assert_eq!(s.lost().ended, Some(Ended::Disconnected));
}

#[test]
fn a_guest_without_a_colour_has_no_ally_and_no_arrow() {
    let mut table = with_options();
    table.setup.slots[1].as_mut().unwrap().record.colour = None;
    table.tell(&Cause::Changed);
    let s = table.screen(1);
    for c in [0, 1, 3] {
        assert!(s.state(advanced::TOWN_LEFT + c).hidden, "{c}");
    }
    // Every colour an enemy's flag.
    assert!(s.shown.state(112).hidden);
    assert!(!s.shown.state(123).hidden);
    let _ = DESCRIPTION;
}

#[test]
fn a_guest_in_the_original_s_profile_shows_the_same() {
    let mut table = Table::two_in(Bugs::Original);
    click(table.screen(0), LIST);
    table.pass();
    click(table.screen(0), COLUMNS[1].0);
    table.pass();
    let s = table.screen(1);
    assert_eq!(s.entry().unwrap().name, "Alpha");
    assert_eq!(s.panel(), Panel::List);
    click(table.screen(0), ADVANCED);
    table.pass();
    assert_eq!(label(table.screen(1), 346).as_deref(), Some("Bob"));
}
