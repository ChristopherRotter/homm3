use super::*;
use alloc::format;
use alloc::vec;

use crate::shell::look::parse_layout;
use crate::shell::menu::tests::font;

const LAYOUT: &str = include_str!("../../../../../../layouts/shell.toml");
/// The dialog's corner.
const PLACE: [i32; 2] = [173, 55];

fn row(game: u32, open: bool) -> Row {
    Row {
        game,
        name: format!("Game {game}"),
        host: format!("Host {game}"),
        players: 3,
        open,
        running: false,
    }
}

fn sessions(rows: impl IntoIterator<Item = u32>) -> Sessions {
    sessions_in(Bugs::Fixed, rows)
}

fn sessions_in(bugs: Bugs, rows: impl IntoIterator<Item = u32>) -> Sessions {
    let look = parse_layout(LAYOUT).unwrap().multiplayer_sessions;
    let mut s = Sessions::new(look, bugs);
    s.set_rows(rows.into_iter().map(|g| row(g, true)).collect());
    s
}

/// A row's press and its release on the item `id`.
fn pick(s: &mut Sessions, k: u16) -> Option<bool> {
    assert!(s.press(Some(ROW + k)));
    s.release(Some(ROW + k), false)
}

fn game(s: &Sessions) -> Option<u32> {
    s.selected().map(|r| r.game)
}

/// The list's draws, the words of a running game's row two letters', the font's letters 10 wide.
fn draws(s: &Sessions) -> Vec<Draw> {
    let words = [String::from("<"), String::from(" on>")];
    s.draws(PLACE, (&words, &font(10, 10)))
}

/// The texts drawn, each with its colour and place.
fn texts(s: &Sessions) -> Vec<(String, u32, [i32; 2])> {
    draws(s)
        .into_iter()
        .filter_map(|d| match d {
            Draw::Label {
                item, x, y, text, ..
            } => Some((text, item.colour, [x, y])),
            _ => None,
        })
        .collect()
}

/// The rows' marks: their frames and places.
fn marks(s: &Sessions) -> Vec<(u32, [i32; 2])> {
    draws(s)
        .into_iter()
        .filter_map(|d| match d {
            Draw::Button {
                def, frame, x, y, ..
            } if def == "muGstat.def" => Some((frame, [x, y])),
            _ => None,
        })
        .collect()
}

#[test]
fn an_empty_list_draws_its_bar_alone() {
    let s = sessions([]);
    assert!(s.rows().is_empty() && s.selected().is_none());
    assert_eq!((marks(&s).len(), texts(&s).len()), (0, 0));
    assert_eq!(draws(&s), s.bar.draws(PLACE));
    assert_eq!(s.bar.ticks(), 1);
}

#[test]
fn a_row_is_its_mark_its_names_and_its_players() {
    let mut s = sessions([]);
    let begun = Row {
        name: String::from("{Duel}"),
        ..row(9, false)
    };
    assert!(s.set_rows(vec![row(4, true), begun]));
    // The first is selected, in the look's colour; the closed one keeps its texts, the braces
    // of its name left out.
    assert_eq!(marks(&s), [(1, [191, 167]), (0, [191, 192])]);
    assert_eq!(
        texts(&s),
        [
            (String::from("Game 4"), 5, [216, 167]),
            (String::from("Host 4"), 5, [346, 167]),
            (String::from("3"), 5, [477, 167]),
            (String::from("Duel"), 1, [216, 192]),
            (String::from("Host 9"), 1, [346, 192]),
            (String::from("3"), 1, [477, 192]),
        ]
    );
}

#[test]
fn a_running_game_s_row_says_so_within_its_column() {
    // Twelve letters of the test's font fit the names' 128: five of them the words'.
    let runs = |game, name: &str| Row {
        name: String::from(name),
        running: true,
        ..row(game, true)
    };
    let mut s = sessions([]);
    s.set_rows(vec![
        runs(4, "{Duel}"),
        runs(5, "A long evening"),
        row(6, true),
    ]);
    let names: Vec<String> = texts(&s).into_iter().step_by(3).map(|(t, ..)| t).collect();
    assert_eq!(names, ["<Duel on>", "<A long  on>", "Game 6"]);
    // No room at all: the words alone, the loop's end.
    let words = [String::from("<"), String::from(" on>")];
    assert_eq!(running("Duel", (&words, &font(10, 10)), 20), "< on>");
}

#[test]
fn the_selection_follows_the_game_not_the_row() {
    // MCL-Q116 (a): by the game's id over the refreshes.
    let mut s = sessions([4, 5, 6]);
    assert_eq!(game(&s), Some(4));
    assert_eq!(pick(&mut s, 1), Some(true));
    assert_eq!(game(&s), Some(5));
    // The same list again changes nothing; another order keeps the game.
    let same = s.rows().to_vec();
    assert!(!s.set_rows(same));
    assert!(s.set_rows(vec![row(5, true), row(6, true)]));
    assert_eq!(game(&s), Some(5));
    // It fills while selected: selected still, closed now.
    assert!(s.set_rows(vec![row(5, false), row(6, true)]));
    assert_eq!(s.selected(), Some(&row(5, false)));
    // It goes away: none selected, whatever moved to its row.
    assert!(s.set_rows(vec![row(6, true)]));
    assert_eq!(game(&s), None);
    assert!(s.set_rows(vec![row(6, true), row(7, true)]));
    assert_eq!(game(&s), None);
    // An empty list, then games: the first again, as at the opening.
    assert!(s.set_rows(Vec::new()));
    assert!(s.set_rows(vec![row(7, true), row(8, true)]));
    assert_eq!(game(&s), Some(7));
}

#[test]
fn a_row_is_selected_at_its_release() {
    let mut s = sessions([4, 5]);
    // No release without a press; none outside the rows; a row without a game holds nothing.
    assert_eq!(s.release(Some(ROW), false), None);
    assert!(!s.press(None) && !s.press(Some(BAR)) && !s.press(Some(100)));
    assert!(s.press(Some(ROW + 5)));
    assert_eq!(s.release(Some(ROW + 5), false), None);
    // The client's over the row alone, the original's anywhere.
    assert!(s.press(Some(ROW + 1)));
    assert_eq!(s.release(Some(ROW), false), Some(false));
    assert_eq!(game(&s), Some(4));
    assert!(s.press(Some(ROW + 1)));
    assert_eq!(s.release(None, true), Some(true));
    assert_eq!(game(&s), Some(5));
    // The selected again is no change.
    assert_eq!(pick(&mut s, 1), Some(false));
    // The list changed while the row was held: the pressed game's, wherever it is; gone, none.
    assert!(s.press(Some(ROW)));
    s.set_rows(vec![row(5, true), row(4, true)]);
    assert_eq!(s.release(Some(ROW), false), Some(true));
    assert_eq!(game(&s), Some(4));
    assert!(s.press(Some(ROW)));
    s.set_rows(vec![row(4, true)]);
    assert_eq!(s.release(Some(ROW), false), Some(false));
    // A box over the list takes the release.
    assert!(s.press(Some(ROW)));
    s.close();
    assert_eq!(s.release(Some(ROW), false), None);
}

#[test]
fn a_long_list_scrolls_to_its_last_game() {
    // Twelve rows show; the bar reaches the last of more (MCL-Q125 (b)); the original's ticks are
    // the games less twelve, one short.
    let names = |s: &Sessions| -> Vec<String> {
        texts(s).into_iter().step_by(3).map(|(t, _, _)| t).collect()
    };
    let foot = [345, 405];
    for (bugs, ticks, last) in [
        (Bugs::Fixed, [2, 4], ["Game 13", "Game 15"]),
        (Bugs::Original, [1, 3], ["Game 12", "Game 14"]),
    ] {
        for (k, games) in [13, 15].into_iter().enumerate() {
            let mut s = sessions_in(bugs, 1..=games);
            assert_eq!((s.bar.ticks(), marks(&s).len()), (ticks[k], 12));
            assert_eq!(names(&s).last().unwrap(), "Game 12");
            for _ in 0..5 {
                s.bar.press(foot);
                s.bar.release();
            }
            assert_eq!(s.bar.value(), ticks[k] - 1);
            assert_eq!(names(&s).last().unwrap(), last[k], "{bugs:?}");
        }
        // A list no longer than the shown ones does not scroll.
        let mut s = sessions_in(bugs, 1..=12);
        s.bar.press(foot);
        s.bar.release();
        assert_eq!((s.bar.value(), names(&s)[0].as_str()), (0, "Game 1"));
    }
    // The bottom arrow twice: the third row at the top.
    let mut s = sessions(1..=15);
    for _ in 0..2 {
        s.bar.press(foot);
        s.bar.release();
    }
    assert_eq!((s.bar.value(), names(&s)[0].as_str()), (2, "Game 3"));
    // A row's press takes the game there.
    assert_eq!(pick(&mut s, 0), Some(true));
    assert_eq!(game(&s), Some(3));
    // A shorter list pulls the top back; the selection stays though it left the page.
    s.set_rows((1..=13).map(|g| row(g, true)).collect());
    assert_eq!(s.bar.value(), 1);
    s.set_rows((1..=3).map(|g| row(g, true)).collect());
    assert_eq!((s.bar.value(), game(&s)), (0, Some(3)));
}

#[test]
fn the_lists_assets_are_named() {
    let look = parse_layout(LAYOUT).unwrap().multiplayer_sessions;
    let names = sessions_names(&look);
    for name in ["muGstat.def", "SlideBuV.def", "sliderV.pcx", "bigfont.fnt"] {
        assert!(names.iter().any(|n| n == name), "{name}");
    }
}
