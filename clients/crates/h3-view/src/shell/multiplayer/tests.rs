use super::*;
use alloc::format;

use h3_ui::edit::{self, Caret};
use h3_ui::keys::Keys;

use crate::message::{self, Style};
use crate::shell::Game;
use crate::shell::keys;
use crate::shell::look::parse_layout;
use crate::shell::menu::BOX_PLAYER;
use crate::shell::menu::tests::{font, game_type};

const LAYOUT: &str = include_str!("../../../../../layouts/shell.toml");

/// The dialog as it opens (the shell's layout), each item's hint `hint <name>`, each popup and
/// the notice laid out in fonts of 8-wide glyphs, the hot seat's title `Names`.
pub(crate) fn multiplayer(bugs: Bugs) -> Multiplayer {
    let layout = parse_layout(LAYOUT).unwrap();
    let (medium, small) = (font(8, 16), font(5, 10));
    let laid = |text: &str, style| {
        message::layout(
            &layout.message,
            (&medium, &small),
            text,
            style,
            None,
            (BOX_PLAYER, bugs),
        )
    };
    let mut hints = BTreeMap::new();
    let mut help = BTreeMap::new();
    for &(id, name) in TEXTED.iter().chain(&HOT_SEAT_TEXTED).chain(&HOST_TEXTED) {
        hints.insert(id, format!("hint {name}"));
        help.insert(id, laid("{Help}\n\nThe help.", Style::Popup));
    }
    let texts = Texts {
        hints,
        help,
        network: laid("Not yet.", Style::Ok),
        title: String::from("Names"),
        address: [String::from("At:\n"), String::from("!")],
        headings: [String::from("Game"), String::from("Host")],
        running: [String::new(), String::from(" (running)")],
        host_labels: [String::from("Its name"), String::from("Secret")],
        search_labels: [String::from("Where"), String::from("Secret?")],
        session: String::from("My Game"),
        failures: Failure::ALL
            .iter()
            .map(|&(failure, name)| (failure, laid(name, Style::Ok)))
            .collect(),
        reasons: Reason::ALL
            .iter()
            .map(|&(reason, name)| (reason, laid(name, Style::Ok)))
            .collect(),
        edit_font: font(10, 10),
    };
    Multiplayer::new(layout.multiplayer_dialogs(), texts, bugs)
}

/// The dialog over New Game's menu, the pointer parked.
fn opened(bugs: Bugs) -> Multiplayer {
    multiplayer(bugs).opened(game_type(Game::New, bugs), [400, 300])
}

/// Each button's middle on the screen.
const HOT: [i32; 2] = [578, 157];
const IPX: [i32; 2] = [578, 214];
const ONLINE_AT: [i32; 2] = [578, 442];
const CANCEL_AT: [i32; 2] = [578, 503];
const MAP: [i32; 2] = [300, 300];
const NAME_AT: [i32; 2] = [250, 500];
const OK_AT: [i32; 2] = [345, 450];
const BACK: [i32; 2] = [455, 450];

/// The hot seat's edit `k`'s middle.
const fn edit_at(k: i32) -> [i32; 2] {
    [417, 187 + 30 * k]
}

/// `text` typed as the profile takes it: the window's text input in the client's, each US key's
/// scan code in the original's.
fn typed(m: &mut Multiplayer, text: &str) {
    for c in text.chars() {
        let did = if m.bugs == Bugs::Fixed {
            m.typed(c)
        } else {
            let scan = u8::try_from(c).ok().and_then(edit::scan_of);
            m.key(scan, None, "x")
        };
        assert!(did.changed, "{c}");
    }
}

/// A key down as the window or a replay gives it (E27 M2 T7b): `name` (`shift+` holding Shift)
/// read as the original reads it and through the shell's default key table.
fn down(m: &mut Multiplayer, name: &str) -> Did {
    let (shift, bare) = keys::shifted(name);
    let command = keys::command_for(&Keys::original(), &m.contexts(), shift, bare);
    m.key(keys::scan(name), command, bare)
}

fn plain(code: u8) -> Option<Scan> {
    Some(Scan::plain(code))
}

fn click(m: &mut Multiplayer, at: [i32; 2]) -> Did {
    m.moved(at);
    m.press(at);
    m.release()
}

/// The edit drawn for item `id`, if any: its text and caret.
fn edit_of(draws: &[Draw], id: u16) -> Option<(String, Option<u32>)> {
    draws.iter().find_map(|d| match d {
        Draw::Edit {
            item, text, caret, ..
        } if item.id == id => Some((text.clone(), *caret)),
        _ => None,
    })
}

#[test]
fn the_dialog_opens_on_its_first_stage_with_the_name_focused() {
    let m = opened(Bugs::Fixed);
    assert_eq!((m.name(), m.status()), ("", ""));
    assert_eq!(m.context(), Context::Multiplayer);
    assert!(m.cursor() && !m.noticing() && m.hot_seat().is_none() && m.names().is_empty());
    assert_eq!(m.under().map(Menu::kind), Some(Kind::GameType(Game::New)));
    let draws = m.draws("");
    assert_eq!(edit_of(&draws, NAME), Some((String::new(), Some(0))));
    // The status line's box filled black before its text, inside the dialog.
    let fill = draws
        .iter()
        .position(|d| matches!(d, Draw::Fill { .. }))
        .unwrap();
    assert_eq!(
        draws[fill],
        Draw::Fill {
            rect: [181, 520, 438, 18],
            palette: String::from("game.pal"),
            entry: STATUS_BACKGROUND,
        }
    );
    assert!(matches!(&draws[fill + 1], Draw::Label { item, .. } if item.id == STATUS));
    assert!(m.box_draws("").is_empty());
    assert!(multiplayer(Bugs::Fixed).under().is_none());
}

#[test]
fn a_move_writes_the_hint_of_a_new_item_under_the_mouse() {
    let mut m = opened(Bugs::Fixed);
    assert!(m.moved(HOT).changed);
    assert_eq!(m.status(), "hint hot-seat");
    assert!(!m.moved([HOT[0] + 1, HOT[1]]).changed);
    // The map's picture and the name's edit have none.
    assert!(m.moved(MAP).changed);
    assert_eq!(m.status(), "");
    assert!(!m.moved(NAME_AT).changed);
    // Off every item.
    assert!(!m.moved([5, 5]).changed);
    m.moved(CANCEL_AT);
    assert_eq!(m.status(), "hint cancel");
}

#[test]
fn a_button_held_runs_its_own_loop_and_the_hint_follows_its_end() {
    let mut m = opened(Bugs::Fixed);
    m.moved(HOT);
    let down = m.press(HOT);
    assert!(down.changed && down.sample);
    // Its moves change no hint; released off it, no command, the hover taken there.
    m.moved(MAP);
    assert_eq!(m.status(), "hint hot-seat");
    let up = m.release();
    assert!(up.changed && up.ended.is_none());
    assert!(m.hot_seat().is_none());
    assert_eq!(m.status(), "");
    // A release with nothing held changes nothing.
    assert_eq!(m.release(), Did::default());
}

#[test]
fn hot_seat_opens_the_names_with_the_dialogs_name() {
    let mut m = opened(Bugs::Fixed);
    m.moved(NAME_AT);
    typed(&mut m, "Anna");
    assert_eq!(m.name(), "Anna");
    // Enter is not the name's, nor any hotkey here.
    assert_eq!(down(&mut m, "Return"), Did::default());
    let did = click(&mut m, HOT);
    assert!(did.changed && did.ended.is_none());
    assert_eq!(m.context(), Context::HotSeat);
    let h = m.hot_seat().unwrap();
    assert_eq!((h.focus(), h.ok_enabled()), (0, false));
    let draws = m.draws("");
    assert_eq!(
        edit_of(&draws, NAMES[0]),
        Some((String::from("Anna"), Some(4)))
    );
    assert_eq!(edit_of(&draws, NAME), Some((String::from("Anna"), Some(4))));
    assert!(
        draws
            .iter()
            .any(|d| matches!(d, Draw::Label { item, text, .. }
        if item.id == TITLE && text == "Names"))
    );
    assert_eq!(
        draws
            .iter()
            .filter(|d| matches!(d, Draw::Fill { .. }))
            .count(),
        2
    );
    // The hot seat's shadow.
    assert!(draws.iter().any(|d| matches!(d, Draw::Darken { .. })));
}

#[test]
fn the_names_move_round_their_ring_and_ok_needs_two() {
    // Both profiles alike: by scan code in the original's, by the key table in the client's.
    for bugs in [Bugs::Fixed, Bugs::Original] {
        let mut m = opened(bugs);
        click(&mut m, HOT);
        typed(&mut m, "a");
        let focus = |m: &Multiplayer| m.hot_seat().unwrap().focus();
        assert!(down(&mut m, "Tab").changed);
        assert_eq!(focus(&m), 1);
        typed(&mut m, "b");
        assert!(m.hot_seat().unwrap().ok_enabled());
        down(&mut m, "BackSpace");
        assert!(!m.hot_seat().unwrap().ok_enabled());
        typed(&mut m, "c");
        down(&mut m, "Up");
        assert_eq!(focus(&m), 0);
        down(&mut m, "shift+Tab");
        assert_eq!(focus(&m), 7);
        down(&mut m, "Down");
        assert_eq!(focus(&m), 0);
        // A press on an edit gives it the focus.
        assert!(m.press(edit_at(3)).changed);
        assert_eq!(focus(&m), 3);
        assert!(m.press(edit_at(3)).changed);
        assert_eq!(focus(&m), 3);
        assert_eq!(m.hot_seat().unwrap().names(), ["a", "c"], "{bugs:?}");
    }
}

#[test]
fn the_client_types_what_the_keyboard_prints() {
    // E27 M2 T7b (decision 39): the window's text input, the edits' keys through the key table.
    let mut m = opened(Bugs::Fixed);
    assert!(m.typing());
    assert_eq!(m.contexts(), [Context::Edit, Context::Multiplayer]);
    typed(&mut m, "Jörg");
    assert_eq!(m.name(), "Jörg");
    assert!(down(&mut m, "Home").changed);
    typed(&mut m, "ß");
    assert!(down(&mut m, "End").changed);
    assert!(down(&mut m, "BackSpace").changed);
    assert_eq!(m.name(), "ßJör");
    // A brace is no change; the scan codes are not read (Tab is nothing here).
    assert!(!m.typed('{').changed);
    assert_eq!(m.key(plain(0x1E), None, "A"), Did::default());
    assert_eq!(down(&mut m, "Tab"), Did::default());
    assert_eq!(m.name(), "ßJör");
    // The hot seat's edits alike; Enter with OK disabled moves on (hot-seat-ok's command).
    click(&mut m, HOT);
    assert_eq!(
        m.contexts(),
        [Context::Edit, Context::HotSeat, Context::Ring]
    );
    down(&mut m, "Left");
    typed(&mut m, "é");
    let draws = m.draws("");
    assert_eq!(
        edit_of(&draws, NAMES[0]),
        Some((String::from("ßJöér"), Some(4)))
    );
    assert!(down(&mut m, "Return").changed);
    assert_eq!(m.hot_seat().unwrap().focus(), 1);
    typed(&mut m, "Ån");
    assert!(m.hot_seat().unwrap().ok_enabled());
    for caret in [Caret::Left, Caret::Delete] {
        assert!(m.key(None, Some(Command::Edit(caret)), "x").changed);
    }
    assert_eq!(m.hot_seat().unwrap().names(), ["ßJöér", "Å"]);
    assert!(m.hot_seat().unwrap().ok_enabled());
    // A help popup over the names takes no text.
    m.right(OK_AT);
    assert!(!m.typing());
    assert_eq!(m.typed('x'), Did::default());
    m.right_release();
    // Nor the notice; nor the original's profile, whose edits read scan codes.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, IPX);
    assert_eq!((m.typing(), m.contexts()), (false, vec![Context::Question]));
    assert_eq!(m.typed('x'), Did::default());
    let mut m = opened(Bugs::Original);
    assert_eq!(
        (m.typing(), m.contexts()),
        (false, vec![Context::Multiplayer])
    );
    assert_eq!(m.typed('x'), Did::default());
    assert_eq!(
        m.key(None, Some(Command::Edit(Caret::Home)), "Home"),
        Did::default()
    );
    assert_eq!(m.name(), "");
}

#[test]
fn enter_presses_an_enabled_ok_but_in_the_originals_profile() {
    // Fixed (CLT-Q107, decision 22): Enter with OK enabled is OK's hotkey.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, HOT);
    typed(&mut m, "a");
    // OK disabled: Enter moves on.
    down(&mut m, "Return");
    assert_eq!(m.hot_seat().unwrap().focus(), 1);
    typed(&mut m, "b");
    let pressed = down(&mut m, "Return");
    assert!(pressed.changed && pressed.sample);
    let up = m.key_up("Return");
    assert_eq!(up.ended, Some(Ended::Multiplayer(true)));
    assert_eq!(m.names(), ["a", "b"]);
    // The original's: to the next edit.
    let mut m = opened(Bugs::Original);
    click(&mut m, HOT);
    typed(&mut m, "a");
    down(&mut m, "Tab");
    typed(&mut m, "b");
    down(&mut m, "Return");
    assert_eq!(m.hot_seat().unwrap().focus(), 2);
    assert_eq!(m.key_up("Return").ended, None);
}

#[test]
fn ok_and_cancel_end_or_close_the_names() {
    let mut m = opened(Bugs::Fixed);
    click(&mut m, HOT);
    // OK disabled takes no press.
    assert!(!m.press(OK_AT).changed);
    m.release();
    let did = click(&mut m, BACK);
    assert!(did.changed && did.ended.is_none());
    assert!(m.hot_seat().is_none());
    // Escape: the edit leaves it, Cancel's hotkey takes it (with Shift too); in the original's
    // profile its edit refuses the scan code first.
    click(&mut m, HOT);
    assert!(down(&mut m, "shift+Escape").sample);
    m.key_up("Escape");
    assert!(m.hot_seat().is_none());
    let mut original = opened(Bugs::Original);
    click(&mut original, HOT);
    assert!(down(&mut original, "Escape").sample);
    original.key_up("Escape");
    assert!(original.hot_seat().is_none());
    // Another command does nothing there.
    click(&mut m, HOT);
    assert_eq!(
        m.key(None, Some(Command::Dialog(CANCEL)), "Escape"),
        Did::default()
    );
    typed(&mut m, "a");
    down(&mut m, "Tab");
    typed(&mut m, "b");
    // Released by the right button (its own loop, CLT-Q72 (a)).
    m.moved(OK_AT);
    m.press(OK_AT);
    assert_eq!(m.right_release().ended, Some(Ended::Multiplayer(true)));
}

#[test]
fn a_right_press_shows_the_items_help_while_held() {
    let mut m = opened(Bugs::Fixed);
    assert_eq!(m.right(MAP), Did::default());
    assert!(m.right(HOT).changed);
    assert!(!m.cursor());
    assert!(!m.box_draws("").is_empty());
    assert_eq!(m.moved(MAP), Did::default());
    assert_eq!(m.right(HOT), Did::default());
    assert_eq!(m.key(plain(0x1E), None, "A"), Did::default());
    assert_eq!(m.key_up("A"), Did::default());
    assert!(m.right_release().changed);
    assert!(m.cursor());
    // A left press or release closes it.
    m.right(HOT);
    assert!(m.press(HOT).changed);
    m.right(HOT);
    assert!(m.release().changed);
    // None while a button is held.
    m.press(IPX);
    assert_eq!(m.right(HOT), Did::default());
    m.moved(MAP);
    m.release();
    // The hot seat's: OK's while disabled, then closed by the release.
    click(&mut m, HOT);
    assert_eq!(m.right([230, 110]), Did::default());
    assert!(m.right(OK_AT).changed);
    assert!(!m.cursor());
    assert!(!m.box_draws("").is_empty());
    assert_eq!(m.moved(MAP), Did::default());
    assert_eq!(m.right(OK_AT), Did::default());
    assert_eq!(m.key(plain(0x1E), None, "A"), Did::default());
    assert_eq!(m.key_up("A"), Did::default());
    assert!(m.right_release().changed);
    m.right(OK_AT);
    assert!(m.press(OK_AT).changed);
    m.right(OK_AT);
    assert!(m.release().changed);
    assert!(m.cursor());
}

#[test]
fn the_network_modes_show_the_notice_and_stay_on_the_first_stage() {
    for at in [IPX, [578, 328], [578, 385], ONLINE_AT] {
        let mut m = opened(Bugs::Fixed);
        let did = click(&mut m, at);
        assert!(did.changed && did.ended.is_none());
        assert!(m.noticing());
        assert_eq!(m.context(), Context::Question);
        assert!(!m.box_draws("").is_empty());
        // The notice takes the keys: its OK by Enter.
        assert_eq!(m.key(None, None, "A"), Did::default());
        let down = m.key(None, Some(Command::Message(message::Key::Ok)), "Return");
        assert!(down.sample);
        assert!(m.key_up("Return").changed);
        assert!(!m.noticing());
        // The hint under the pointer at its close.
        assert_eq!(
            m.status(),
            m.texts.hints.get(&m.part.item_at(at).unwrap()).unwrap()
        );
    }
    // Its OK by the mouse; a move over it; the right button.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, IPX);
    let ok = [400, 300];
    let _ = m.moved(ok);
    assert_eq!(m.right_release(), Did::default());
    assert_eq!(m.right(ok), Did::default());
    let ok_at = notice_ok(&m);
    m.press(ok_at);
    assert!(m.right_release().changed);
    assert!(!m.noticing());
    click(&mut m, IPX);
    let ok_at = notice_ok(&m);
    m.press(ok_at);
    assert!(m.release().changed);
    assert!(!m.noticing());
}

/// The notice's OK on the screen.
fn notice_ok(m: &Multiplayer) -> [i32; 2] {
    let draws = m.box_draws("");
    draws
        .iter()
        .find_map(|d| match d {
            Draw::Button { def, x, y, .. } if def.eq_ignore_ascii_case("iOkay.def") => {
                Some([x + 10, y + 10])
            }
            _ => None,
        })
        .unwrap()
}

#[test]
fn cancel_and_escape_end_the_dialog() {
    let mut m = opened(Bugs::Fixed);
    assert_eq!(
        click(&mut m, CANCEL_AT).ended,
        Some(Ended::Multiplayer(false))
    );
    let mut m = opened(Bugs::Fixed);
    let down = m.key(plain(edit::ESCAPE), Some(Command::Dialog(CANCEL)), "Escape");
    assert!(down.sample);
    assert_eq!(m.key_up("Escape").ended, Some(Ended::Multiplayer(false)));
    // Another command does nothing here; a key without a scan code goes to the table.
    let mut m = opened(Bugs::Fixed);
    assert_eq!(
        m.key(None, Some(Command::Dialog(OK)), "Return"),
        Did::default()
    );
    assert_eq!(m.key(None, None, "F1"), Did::default());
    // A key up that holds nothing.
    assert_eq!(m.key_up("F1"), Did::default());
}

#[test]
fn the_right_button_releases_a_held_button_and_the_notice_answers_every_input() {
    // A button held by the left button and released by the right (CLT-Q72 (a)).
    let mut m = opened(Bugs::Fixed);
    m.moved(HOT);
    m.press(HOT);
    assert!(m.right_release().changed);
    assert!(m.hot_seat().is_some());
    // The notice: a release with nothing held; its OK pressed, left and released off it.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, IPX);
    assert_eq!(m.release(), Did::default());
    let ok = notice_ok(&m);
    m.press(ok);
    assert!(m.moved([5, 5]).changed);
    assert!(m.release().changed);
    assert!(m.noticing());
}

#[test]
fn the_hover_keeps_a_disabled_button_that_the_taking_search_skips() {
    // M2's review (fix 7): the dialogs' search (`Part::item_at`) against `Dialog::item_taking`,
    // every third pixel. The same item everywhere over the Multiplayer dialog and over the hot
    // seat's names but at their OK while disabled: `dialog_item_at` 0x5FF3E0 does not test the
    // 0x20 `dialog_item_enable` sets (design §16.2: its hint and popup kept, recorded), the state
    // the dialogs keep as `disabled`, which `item_taking` reads as the bits 8 and 0x1000 (the
    // spell book's) and skips. So the dialogs keep their own search.
    let differ = |part: &Part| -> Vec<[i32; 2]> {
        (0..600)
            .step_by(3)
            .flat_map(|y| (0..800).step_by(3).map(move |x| [x, y]))
            .filter(|&p| part.item_at(p) != part.dialog.item_taking(p, &part.shown).map(Item::id))
            .collect()
    };
    let mut m = opened(Bugs::Fixed);
    assert_eq!(differ(&m.part), Vec::<[i32; 2]>::new());
    click(&mut m, HOT);
    let hot_seat = |m: &Multiplayer| match &m.over {
        Over::Form(f) => f.part.clone(),
        _ => panic!("the names"),
    };
    let part = hot_seat(&m);
    let at = differ(&part);
    assert!(at.contains(&OK_AT));
    assert!(at.iter().all(|&p| part.item_at(p) == Some(OK)));
    typed(&mut m, "a");
    down(&mut m, "Tab");
    typed(&mut m, "b");
    assert!(m.hot_seat().unwrap().ok_enabled());
    assert_eq!(differ(&hot_seat(&m)), Vec::<[i32; 2]>::new());
}

// Stage 2 (E24 M8 T7c).

const TCP: [i32; 2] = [578, 271];
const HOST_AT: [i32; 2] = [578, 157];
const JOIN_AT: [i32; 2] = [578, 214];
const SEARCH_AT: [i32; 2] = [578, 271];
const ROW_AT: [i32; 2] = [350, 178];
const HOST_OK_AT: [i32; 2] = [342, 353];
const HOST_BACK: [i32; 2] = [458, 353];
const HOST_CANCEL_AT: [i32; 2] = [458, 353];
const PASSWORD_AT: [i32; 2] = [400, 320];
const BAR_AT: [i32; 2] = [518, 300];

fn row(game: u32, open: bool) -> Row {
    Row {
        game,
        name: format!("Game {game}"),
        host: String::from("Bea"),
        players: 1,
        open,
        running: false,
    }
}

/// Stage 2 open on a server with `rows`, the name typed.
fn stage2(bugs: Bugs, rows: Vec<Row>) -> Multiplayer {
    let mut m = opened(bugs);
    typed(&mut m, "Anna");
    assert!(click(&mut m, TCP).changed);
    assert_eq!(m.take_ask(), Some(Ask::Open));
    assert_eq!(m.take_ask(), None);
    assert_eq!(
        m.told(Told::Opened(Some(String::from("10.0.0.1")))),
        Did::CHANGED
    );
    m.told(Told::Games(rows));
    m
}

/// Whether Host, Join and Search are enabled.
fn buttons(m: &Multiplayer) -> [bool; 3] {
    [HOST, JOIN, SEARCH].map(|id| m.enabled(id))
}

/// The address's line, while it shows.
fn line(m: &Multiplayer) -> Option<String> {
    m.draws("").into_iter().find_map(|d| match d {
        Draw::Label { item, text, .. } if item.id == sessions::ADDRESS_LINE => Some(text),
        _ => None,
    })
}

#[test]
fn tcp_ip_opens_the_second_stage_and_asks_for_the_network() {
    let mut m = opened(Bugs::Fixed);
    assert!(m.sessions().is_none() && !m.enabled(HOST));
    assert!(click(&mut m, TCP).changed);
    let list = m.sessions().unwrap();
    assert!(list.rows().is_empty());
    assert_eq!(m.take_ask(), Some(Ask::Open));
    // The types and the map's picture gone, the headings there; Search under the pointer.
    let draws = m.draws("");
    let has = |name: &str| {
        draws.iter().any(|d| match d {
            Draw::Button { def, .. } => def == name,
            Draw::Picture { picture, .. } => picture == name,
            Draw::Label { text, .. } => text == name,
            _ => false,
        })
    };
    for gone in ["muBhot.def", "mubonl.def", "mumap.pcx"] {
        assert!(!has(gone), "{gone}");
    }
    for shown in ["muBhost.def", "muBjoin.def", "muBsrch.def", "Game", "Host"] {
        assert!(has(shown), "{shown}");
    }
    assert_eq!(m.status(), "hint search");
    // Until the server answers and without a name, Search alone; then Host too.
    assert_eq!(buttons(&m), [false, false, true]);
    assert_eq!(line(&m), None);
    typed(&mut m, "Al");
    assert_eq!(buttons(&m), [false, false, true]);
    m.told(Told::Opened(Some(String::from("10.0.0.1"))));
    assert_eq!(buttons(&m), [true, false, true]);
    assert_eq!(line(&m).as_deref(), Some("At:\n10.0.0.1!"));
    // The name removed: Host disabled again; typed: enabled.
    down(&mut m, "BackSpace");
    down(&mut m, "BackSpace");
    assert_eq!(buttons(&m), [false, false, true]);
    typed(&mut m, "A");
    assert_eq!(buttons(&m), [true, false, true]);
    // A network without an address shows no line.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, TCP);
    m.told(Told::Opened(None));
    assert_eq!(line(&m), None);
}

#[test]
fn tcp_ip_from_load_game_is_new_game_s_and_says_whose_it_is() {
    // E24 M8, design-m8 §8.63: function for function New Game's (0x4EF03F).
    let mut m = multiplayer(Bugs::Fixed).opened(game_type(Game::Load, Bugs::Fixed), [400, 300]);
    assert!(m.loads() && !opened(Bugs::Fixed).loads());
    typed(&mut m, "Al");
    click(&mut m, TCP);
    assert!(!m.noticing() && m.sessions().is_some());
    assert_eq!(m.take_ask(), Some(Ask::Open));
    m.told(Told::Opened(None));
    assert_eq!(buttons(&m), [true, false, true]);
    // The server keeps no saves: its box alone, the network closed until it is told open again.
    m.told(Told::Saveless);
    let open = m.question().unwrap();
    assert_eq!(open.message.shown.texts[&message::TEXT], "saves");
    assert_eq!(buttons(&m), [false, false, true]);
    m.told(Told::Opened(None));
    let ok = Command::Message(h3_ui::message::Key::Ok);
    m.key(None, Some(ok), "Return");
    m.key_up("Return");
    assert!(m.question().is_none() && m.sessions().is_some());
    assert_eq!(buttons(&m), [true, false, true]);
}

#[test]
fn join_takes_an_open_selected_game_with_a_name() {
    let mut m = stage2(Bugs::Fixed, vec![row(4, true), row(5, false)]);
    assert_eq!(buttons(&m), [true, true, true]);
    // The same list again changes nothing.
    assert_eq!(
        m.told(Told::Games(vec![row(4, true), row(5, false)])),
        Did::default()
    );
    // A closed game selected: no Join.
    m.moved([350, 200]);
    assert_eq!(m.press([350, 200]), Did::default());
    assert!(m.release().changed);
    assert_eq!(m.sessions().unwrap().selected().unwrap().game, 5);
    assert_eq!(buttons(&m), [true, false, true]);
    assert!(!m.press(JOIN_AT).sample);
    m.release();
    assert_eq!(m.take_ask(), None);
    // The first again; it fills while selected, then a seat comes free.
    click(&mut m, ROW_AT);
    assert!(m.enabled(JOIN));
    m.told(Told::Games(vec![row(4, false), row(5, false)]));
    assert!(!m.enabled(JOIN));
    m.told(Told::Games(vec![row(4, true), row(5, false)]));
    assert!(m.enabled(JOIN));
    // It goes away: no Join, and the row that moved up is not taken.
    m.told(Told::Games(vec![row(5, false), row(6, true)]));
    assert!(!m.enabled(JOIN));
    click(&mut m, [350, 200]);
    assert!(click(&mut m, JOIN_AT).changed);
    assert_eq!(
        m.take_ask(),
        Some(Ask::Join {
            player: String::from("Anna"),
            game: 6
        })
    );
    // Waiting: Host and Join off, the dialog alive; entered: the dialog ends.
    assert_eq!(buttons(&m), [false, false, true]);
    assert_eq!(m.told(Told::Entered).ended, Some(Ended::Network));
    // Join's press with the game gone under it asks nothing.
    let mut m = stage2(Bugs::Fixed, vec![row(4, true)]);
    m.moved(JOIN_AT);
    assert!(m.press(JOIN_AT).sample);
    m.told(Told::Games(Vec::new()));
    assert!(m.release().ended.is_none());
    assert_eq!(m.take_ask(), None);
}

#[test]
fn a_refused_join_shows_the_box_and_stays() {
    let mut m = stage2(Bugs::Fixed, vec![row(4, true)]);
    click(&mut m, JOIN_AT);
    let _ = m.take_ask();
    // Whatever was held is let go without its click.
    m.moved(CANCEL_AT);
    m.press(CANCEL_AT);
    assert!(m.told(Told::Refused(None)).changed);
    assert_eq!(m.context(), Context::Question);
    assert!(m.question().is_some() && !m.noticing() && !m.typing() && m.cursor());
    assert_eq!(m.contexts(), [Context::Question]);
    assert!(!m.box_draws("").is_empty());
    assert_eq!(m.moved([5, 5]), Did::default());
    assert_eq!(m.right(HOST_AT), Did::default());
    assert_eq!(m.right_release(), Did::default());
    assert_eq!(m.release(), Did::default());
    assert_eq!(m.key(None, None, "A"), Did::default());
    let down = m.key(None, Some(Command::Message(message::Key::Ok)), "Return");
    assert!(down.sample);
    let up = m.key_up("Return");
    assert!(up.changed && up.ended.is_none());
    assert!(m.question().is_none());
    // On stage 2 still, Cancel up again, Host and Join once the network is open again.
    assert!(m.sessions().is_some());
    assert!(!m.part.shown.state(CANCEL).pressed);
    assert_eq!(buttons(&m), [false, false, true]);
    m.told(Told::Opened(None));
    assert_eq!(buttons(&m), [true, true, true]);
    // A key's hold is let go too; no box without its text.
    m.key(None, Some(Command::Dialog(CANCEL)), "Escape");
    m.texts.failures.clear();
    m.told(Told::Refused(None));
    assert!(m.question().is_none());
    assert_eq!(m.key_up("Escape"), Did::default());
}

#[test]
fn a_join_refused_for_a_reason_shows_a_second_box_with_it() {
    // E24 M8 T10 (`multiplayer_search` 0x511660): the failure's box, at its OK the reason's, then
    // the dialog again. A failure told meanwhile takes the boxes' place, its own alone.
    let text = |m: &Multiplayer| {
        let labels = m.box_draws("").into_iter().filter_map(|d| match d {
            Draw::Label { text, .. } if !text.is_empty() => Some(text),
            _ => None,
        });
        labels.collect::<Vec<_>>().join(" ")
    };
    let ok = |m: &mut Multiplayer| {
        m.key(None, Some(Command::Message(message::Key::Ok)), "Return");
        m.key_up("Return")
    };
    let mut m = stage2(Bugs::Fixed, vec![row(4, true)]);
    m.told(Told::Refused(Some(Reason::Full)));
    m.told(Told::Opened(None));
    assert!(text(&m).contains("refused"), "{}", text(&m));
    assert!(ok(&mut m).changed);
    assert!(text(&m).contains("full"), "{}", text(&m));
    assert_eq!(m.context(), Context::Question);
    assert!(ok(&mut m).changed && m.question().is_none());
    assert_eq!(buttons(&m), [true, true, true]);
    m.told(Told::Refused(Some(Reason::Seat)));
    m.told(Told::Failed(Failure::Connection));
    assert!(text(&m).contains("connection"), "{}", text(&m));
    assert!(ok(&mut m).changed && m.question().is_none());
}

#[test]
fn no_connection_shows_its_box_and_leaves_search() {
    // At the dial, or lost later with a dialog open (MCL-Q128).
    for later in [false, true] {
        let mut m = opened(Bugs::Fixed);
        typed(&mut m, "Anna");
        click(&mut m, TCP);
        if later {
            m.told(Told::Opened(None));
            click(&mut m, HOST_AT);
            assert!(m.form().is_some());
        }
        m.told(Told::Failed(Failure::Connection));
        assert!(m.form().is_none() && m.question().is_some());
        let ok = notice_ok(&m);
        m.moved(ok);
        assert!(m.press(ok).sample);
        assert_eq!(m.release().ended, None);
        assert!(m.question().is_none() && m.sessions().is_some());
        assert_eq!(buttons(&m), [false, false, true]);
        click(&mut m, SEARCH_AT);
        assert_eq!(m.form().map(Form::which), Some(Which::Search));
    }
}

#[test]
fn the_host_dialog_asks_for_a_game_in_setup() {
    let mut m = stage2(Bugs::Fixed, Vec::new());
    assert!(click(&mut m, HOST_AT).changed);
    assert_eq!(m.form().unwrap().which(), Which::Host);
    assert!(m.hot_seat().is_none());
    assert_eq!(m.context(), Context::HostDialog);
    assert_eq!(
        m.contexts(),
        [Context::Edit, Context::HostDialog, Context::Ring]
    );
    // Its hints in its own line; the popup; the edits' focus by a press.
    m.moved(HOST_OK_AT);
    let status = |m: &Multiplayer| m.form().unwrap().part.shown.texts[&form::HOST_STATUS].clone();
    assert_eq!(status(&m), "hint ok");
    assert_eq!(m.status(), "hint host");
    assert!(m.right(PASSWORD_AT).changed);
    assert!(!m.cursor() && !m.typing());
    assert!(m.right_release().changed);
    assert!(m.press(PASSWORD_AT).changed);
    typed(&mut m, "pw");
    assert_eq!(m.form().unwrap().names(), ["My Game", "pw"]);
    // Tab back, another name, Enter presses OK.
    down(&mut m, "Tab");
    typed(&mut m, "!");
    // While it is open the list goes on.
    m.told(Told::Games(vec![row(4, true)]));
    assert_eq!(m.sessions().unwrap().rows().len(), 1);
    assert!(down(&mut m, "Return").sample);
    assert!(m.key_up("Return").changed);
    assert!(m.form().is_none());
    assert_eq!(
        m.take_ask(),
        Some(Ask::Host {
            player: String::from("Anna"),
            game: String::from("My Game!")
        })
    );
    assert_eq!(buttons(&m), [false, false, true]);
    // Cancel and Escape ask nothing; the name is GENRLTXT 453's again.
    let mut m = stage2(Bugs::Fixed, Vec::new());
    click(&mut m, HOST_AT);
    typed(&mut m, "!");
    click(&mut m, HOST_BACK);
    assert!(m.form().is_none() && m.take_ask().is_none());
    click(&mut m, HOST_AT);
    assert_eq!(m.form().unwrap().first(), "My Game");
    down(&mut m, "Escape");
    m.key_up("Escape");
    assert!(m.form().is_none() && m.take_ask().is_none());
    assert!(m.sessions().is_some());
}

#[test]
fn a_game_not_opened_shows_join_s_boxes_and_stays() {
    // MCL-Q127 (b): the failure's box, the reason's where one is told, stage 2 again.
    let text = |m: &Multiplayer| {
        m.question()
            .map(|q| q.message.shown.texts[&message::TEXT].clone())
    };
    let ok = |m: &mut Multiplayer| {
        m.key(None, Some(Command::Message(message::Key::Ok)), "Return");
        m.key_up("Return")
    };
    for reason in [None, Some(Reason::Games)] {
        let mut m = stage2(Bugs::Fixed, vec![row(4, true)]);
        click(&mut m, HOST_AT);
        click(&mut m, HOST_OK_AT);
        assert!(matches!(m.take_ask(), Some(Ask::Host { .. })));
        let did = m.told(Told::NotHosted(reason));
        assert!(did.changed && did.ended.is_none());
        assert_eq!(buttons(&m), [false, false, true]);
        m.told(Told::Opened(Some(String::from("10.0.0.1"))));
        assert_eq!(text(&m).as_deref(), Some("refused"));
        assert!(ok(&mut m).changed);
        if reason.is_some() {
            assert_eq!(text(&m).as_deref(), Some("games"));
            assert!(ok(&mut m).changed);
        }
        assert!(m.question().is_none() && m.sessions().is_some());
        assert_eq!(buttons(&m), [true, true, true]);
        // Host again: another game's name.
        click(&mut m, HOST_AT);
        assert_eq!(m.form().map(Form::which), Some(Which::Host));
    }
    // The original's: the dialog ends with no box (*recorded*, `net-host`'s `open-refused`).
    let mut m = stage2(Bugs::Original, Vec::new());
    let did = m.told(Told::NotHosted(Some(Reason::Games)));
    assert_eq!(did.ended, Some(Ended::Multiplayer(false)));
    assert!(m.question().is_none());
}

#[test]
fn search_asks_for_another_server() {
    let mut m = stage2(Bugs::Fixed, vec![row(4, true)]);
    click(&mut m, SEARCH_AT);
    assert_eq!(m.form().unwrap().which(), Which::Search);
    assert!(!m.form().unwrap().ok_enabled());
    m.moved([400, 271]);
    assert_eq!(
        m.form().unwrap().part.shown.texts[&form::HOST_STATUS],
        "hint address"
    );
    typed(&mut m, "host:7878");
    click(&mut m, HOST_OK_AT);
    assert_eq!(
        m.take_ask(),
        Some(Ask::Search {
            address: String::from("host:7878")
        })
    );
    // Its answer waited for: the old server's games gone, the line's text its own once it
    // answers.
    assert!(m.sessions().unwrap().rows().is_empty());
    assert_eq!(buttons(&m), [false, false, true]);
    m.told(Told::Opened(Some(String::from("host"))));
    assert_eq!(line(&m).as_deref(), Some("At:\nhost!"));
    m.told(Told::Games(vec![row(1, true)]));
    assert_eq!(buttons(&m), [true, true, true]);
    // Nothing there: the box, stage 2 again.
    click(&mut m, SEARCH_AT);
    typed(&mut m, "x");
    click(&mut m, HOST_OK_AT);
    m.told(Told::Failed(Failure::NotFound));
    let ok = notice_ok(&m);
    assert!(m.press(ok).sample);
    assert_eq!(m.right_release().ended, None);
    assert!(m.question().is_none() && m.sessions().is_some());
}

#[test]
fn cancel_leaves_the_second_stage_for_the_first() {
    let mut m = stage2(Bugs::Fixed, Vec::new());
    assert!(line(&m).is_some());
    let did = click(&mut m, CANCEL_AT);
    assert!(did.changed && did.ended.is_none());
    assert!(m.sessions().is_none());
    assert_eq!(m.take_ask(), Some(Ask::Close));
    // What the network tells a left stage is nothing.
    assert_eq!(m.told(Told::Failed(Failure::Connection)), Did::default());
    assert!(m.enabled(HOT_SEAT) && m.enabled(TCP_IP));
    // The line shows each time (MCL-Q123 (b)), once however often the network opens; the original's
    // is made once a dialog.
    for (bugs, second) in [
        (Bugs::Fixed, Some("At:\n10.0.0.2!")),
        (Bugs::Original, None),
    ] {
        let mut m = stage2(bugs, Vec::new());
        assert_eq!(line(&m).as_deref(), Some("At:\n10.0.0.1!"));
        click(&mut m, CANCEL_AT);
        assert_eq!(line(&m), None);
        click(&mut m, TCP);
        assert_eq!(line(&m), None, "until the network is open");
        for _ in 0..2 {
            m.told(Told::Opened(Some(String::from("10.0.0.2"))));
            assert_eq!(line(&m).as_deref(), second, "{bugs:?}");
        }
        let lines = |i: &Item| i.id() == sessions::ADDRESS_LINE;
        let items = m.part.dialog.items.iter().filter(|i| lines(i)).count();
        assert_eq!(items, usize::from(second.is_some()));
    }
    // Escape: the client's status line follows the pointer (decision 20), the original's keeps
    // the last hint until it moves (net-stages' escaped).
    for (bugs, status) in [(Bugs::Fixed, "hint ipx"), (Bugs::Original, "hint join")] {
        let mut m = stage2(bugs, Vec::new());
        m.moved(JOIN_AT);
        assert_eq!(m.status(), "hint join");
        down(&mut m, "Escape");
        m.key_up("Escape");
        assert!(m.sessions().is_none());
        assert_eq!(m.status(), status);
        m.moved(MAP);
        assert_eq!(m.status(), "");
    }
}

#[test]
fn the_types_are_disabled_once_a_name_is_removed() {
    // `multiplayer_session_list_draw`, recorded by `net-stages`: not at the opening; Online never
    // (MCL-Q124).
    for bugs in [Bugs::Fixed, Bugs::Original] {
        let mut m = opened(bugs);
        let types =
            |m: &Multiplayer| [HOT_SEAT, 103, TCP_IP, 105, 106, ONLINE].map(|id| m.enabled(id));
        assert_eq!(types(&m), [true; 6]);
        typed(&mut m, "A");
        assert_eq!(types(&m), [true; 6]);
        down(&mut m, "BackSpace");
        assert_eq!(types(&m), [false, false, false, false, false, true]);
        assert!(!m.press(HOT).sample);
        m.release();
        assert!(m.hot_seat().is_none());
        // Its hint stays.
        m.moved(HOT);
        assert_eq!(m.status(), "hint hot-seat");
        typed(&mut m, "A");
        assert_eq!(types(&m), [true; 6]);
    }
    // After a stage 2 without a name too.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, TCP);
    click(&mut m, CANCEL_AT);
    assert!(!m.enabled(HOT_SEAT));
}

#[test]
fn the_scroll_bar_takes_its_own_mouse() {
    let rows: Vec<Row> = (1..=20).map(|g| row(g, true)).collect();
    let mut m = stage2(Bugs::Fixed, rows);
    m.moved(BAR_AT);
    assert_eq!(m.status(), "hint scroll-bar");
    assert!(m.right(BAR_AT).changed);
    assert!(m.right_release().changed);
    // A press in the track drags the thumb; its moves follow, with no help meanwhile.
    assert!(m.press(BAR_AT).changed);
    assert!(m.bar_held());
    let top = m.sessions().unwrap().bar.value();
    assert!(top > 0);
    assert_eq!(m.right(BAR_AT), Did::default());
    assert!(m.moved([518, 420]).changed);
    assert!(m.sessions().unwrap().bar.value() > top);
    assert!(m.release().changed);
    assert!(!m.bar_held());
    // A failure while the bar is held lets it go.
    m.press(BAR_AT);
    m.told(Told::Failed(Failure::Refused));
    assert!(!m.bar_held());
}

#[test]
fn a_late_answer_shows_on_the_cursor_until_it_comes() {
    use crate::shell::menu::{Arrow, Front};
    let arrow = |m: &Multiplayer| Front::Multiplayer(Box::new(m.clone())).arrow();
    let mut m = opened(Bugs::Fixed);
    typed(&mut m, "Anna");
    // (The wheel scrolls nothing here.)
    let wheel = Front::Multiplayer(Box::new(m.clone())).wheel([350, 300], 1);
    assert_eq!(wheel, Did::default());
    // Stage 1 asks nothing.
    assert_eq!((m.clock(5), m.clock(900)), Default::default());
    // The first connection: a quarter of a second from the first reading on.
    click(&mut m, TCP);
    assert!(!m.clock(1000).changed && !m.clock(1249).changed);
    assert_eq!(arrow(&m), Arrow::Default);
    assert!(m.clock(1250).changed && m.busy());
    assert_eq!(arrow(&m), Arrow::Busy);
    assert_eq!(m.clock(1300), Did::default());
    // Nothing blocks: the name, Search; the games that come are no answer.
    typed(&mut m, "x");
    click(&mut m, SEARCH_AT);
    assert!(m.form().is_some() && m.busy());
    click(&mut m, HOST_CANCEL_AT);
    m.told(Told::Games(vec![row(3, true)]));
    assert!(m.busy());
    m.told(Told::Opened(None));
    assert!(!m.busy() && !m.clock(1400).changed);
    // Host, Join and Search each, their answers at once or a failure's box.
    m.told(Told::Games(vec![row(3, true)]));
    click(&mut m, JOIN_AT);
    m.clock(2000);
    assert!(m.clock(2300).changed);
    m.told(Told::Failed(Failure::Refused));
    assert!(!m.busy() && m.question().is_some());
    let ok = notice_ok(&m);
    click(&mut m, ok);
    m.told(Told::Opened(None));
    click(&mut m, HOST_AT);
    click(&mut m, HOST_OK_AT);
    m.clock(3000);
    assert!(m.clock(3250).changed);
    m.told(Told::NotHosted(None));
    assert!(!m.busy() && m.question().is_some());
    // Cancel gives the wait up; no server known: none.
    let mut m = opened(Bugs::Fixed);
    typed(&mut m, "Anna");
    click(&mut m, TCP);
    m.clock(0);
    m.clock(400);
    click(&mut m, CANCEL_AT);
    assert!(!m.busy() && !m.clock(500).changed);
    click(&mut m, TCP);
    assert_eq!(m.told(Told::Unnamed), Did::default());
    m.clock(600);
    assert!(!m.clock(1000).changed);
    assert_eq!(buttons(&m), [false, false, true]);
}

#[test]
fn the_name_is_kept_where_something_takes_it() {
    // None typed, none kept; Cancel keeps none.
    let mut m = opened(Bugs::Fixed);
    click(&mut m, HOT);
    assert_eq!(m.take_name(), None);
    click(&mut m, BACK);
    typed(&mut m, "Anna");
    click(&mut m, CANCEL_AT);
    assert_eq!(m.take_name(), None);
    // A connection type, Hot Seat; then Host with the name changed on stage 2.
    for at in [HOT, IPX, TCP] {
        let mut m = opened(Bugs::Fixed);
        typed(&mut m, "Anna");
        click(&mut m, at);
        assert_eq!(m.take_name().as_deref(), Some("Anna"));
        assert_eq!(m.take_name(), None);
    }
    let menu = game_type(Game::New, Bugs::Fixed);
    let kept = multiplayer(Bugs::Fixed).with_name("Anna");
    let mut m = kept.opened(menu.clone(), [400, 300]);
    assert_eq!(m.name(), "Anna");
    click(&mut m, TCP);
    assert_eq!(m.take_name(), None);
    m.told(Told::Opened(None));
    assert_eq!(buttons(&m), [true, false, true]);
    typed(&mut m, "bel");
    click(&mut m, HOST_AT);
    assert_eq!(m.take_name().as_deref(), Some("Annabel"));
    click(&mut m, HOST_CANCEL_AT);
    // (The typed one stays the dialog's; Join the same.)
    m.told(Told::Games(vec![row(3, true)]));
    click(&mut m, JOIN_AT);
    assert_eq!(m.take_name().as_deref(), Some("Annabel"));
    // As much of it as the edit holds.
    let long = kept.with_name("Annabella of Erathia the Second");
    assert_eq!(long.opened(menu, [0, 0]).name(), "Annabella of Erathia");
}
