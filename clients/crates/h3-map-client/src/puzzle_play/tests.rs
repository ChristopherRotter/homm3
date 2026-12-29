//! The puzzle map hosted (E24 L8): on the installation's archives (skipped without them), over the
//! pack's rules: the dissolve's steps and what is given meanwhile, OK, what does not open.

use h3_map_view::compose::FORMAT;
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{PuzzlePictures, TilePicture};

use super::*;

/// Red's puzzle with the pieces `pieces` uncovered, all grass under them.
pub(crate) fn told(pieces: u64) -> Puzzle {
    Puzzle {
        obelisks: 2,
        visited: u8::from(pieces != 0),
        faction: 0,
        pieces: WireU64(pieces),
        columns: 19,
        tiles: vec![2; 19 * 17],
        pictures: PuzzlePictures {
            palette: vec![TilePicture([2, 0, 0, 0, 0, 0, 0])],
            tiles: vec![1; 19 * 17],
            ..PuzzlePictures::default()
        },
    }
}

fn key(k: Key) -> [Input; 2] {
    [
        Input::Event(Event::Key(k), None),
        Input::Event(Event::KeyUp(k), None),
    ]
}

#[test]
fn the_pieces_dissolve_and_what_is_given_meanwhile_waits() {
    let install = files::default_install();
    if !install.join("Data").exists() {
        return;
    }
    let dir = files::default_map();
    let layout = files::load_layout(&dir).unwrap();
    let mut tables = files::load_tables(&dir).unwrap();
    let lods = files::read_archives(&install).unwrap();
    let archives = files::parse_archives(&lods).unwrap();
    tables.texts = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    let rules = h3_battle_client::maps::rules().unwrap();
    let factions = ["base:castle".to_owned()];
    let fixed = Fixed {
        layout: &layout,
        archives: &archives,
        tables: &tables,
        factions: &factions,
        player: 0,
        bugs: Bugs::Original,
    };
    let under = Screen::new(800, 600, FORMAT).unwrap();
    let open = |fixed: Fixed<'_>, puzzle: &Puzzle| {
        let at = (Moment::default(), 1000);
        Window::open(fixed, &rules, puzzle, (Batch::default(), &under), at).map(|_| ())
    };
    let at = (Moment::default(), 1000);
    let over = (Batch::default(), &under);
    let mut w = Window::open(fixed, &rules, &told(1 << 20), over, at).unwrap();
    let mut screen = Screen::new(800, 600, FORMAT).unwrap();
    assert_eq!((w.changed(), w.due()), (true, Some(1220)));
    w.draw(&mut screen).unwrap();
    assert!(!w.changed());
    let first = screen.clone();
    // Enter while they dissolve: kept, until the last step.
    for input in key(Key::Return) {
        w.input(&input, 1300);
    }
    assert_eq!((w.closed(), w.due()), (false, Some(1440)));
    w.draw(&mut screen).unwrap();
    assert!(screen != first);
    w.tick(1310);
    assert!(!w.changed() && w.sounds().is_empty());
    w.tick(1000 + 8 * 220);
    assert!(w.closed() && w.due().is_none());
    assert_eq!(w.sounds(), ["button.wav"]);
    // Nothing more once closed, nor a step.
    for input in key(Key::Escape) {
        w.input(&input, 5000);
    }
    assert!(w.sounds().is_empty());
    // None uncovered: no dissolve; OK by the mouse, the other inputs nothing.
    let over = (Batch::default(), &under);
    let mut w = Window::open(fixed, &rules, &told(0), over, at).unwrap();
    assert_eq!(w.due(), None);
    let click = |down| {
        Input::Event(
            Event::Click {
                down,
                at: (700, 552),
            },
            None,
        )
    };
    let nothing = [
        Input::Typed('a'),
        Input::Event(Event::Pointer(None), None),
        Input::Event(Event::KeyUp(Key::RightButton), None),
        Input::Event(Event::Key(Key::P), None),
        Input::Event(Event::Pointer(Some((10, 10))), None),
    ];
    for input in nothing {
        w.input(&input, 1001);
    }
    assert!(!w.closed());
    w.input(&click(true), 1002);
    w.input(&click(false), 1003);
    assert!(w.closed() && w.changed());
    // No faction of the manifest's, none of the rules'.
    let none = Fixed {
        factions: &[],
        ..fixed
    };
    assert!(open(none, &told(0)).is_err());
    let mut strange = told(0);
    strange.faction = 999;
    assert!(open(fixed, &strange).is_err());
    assert!(open(fixed, &told(1)).is_ok());
}
