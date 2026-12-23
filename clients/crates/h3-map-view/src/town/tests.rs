use super::*;
use alloc::string::ToString;
use alloc::vec;

const BASE: &str = include_str!("../../../../map/town/base.toml");
const AB: &str = include_str!("../../../../map/town/ab.toml");

fn table() -> Table {
    Table::parse(&[BASE, AB]).unwrap()
}

/// A table of one faction with the pieces `pieces` ([building, x]), each DEF named `d<building>`.
fn small(faction: u8, pieces: &[[u8; 2]]) -> Table {
    Table {
        factions: vec![Faction {
            index: faction,
            background: "Back.pcx".to_string(),
            music: "CstleTown".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces: pieces
                .iter()
                .map(|&[building, x]| PieceArt {
                    building,
                    def: format!("d{building}"),
                    x: i32::from(x),
                    y: 7,
                    outline: String::new(),
                })
                .collect(),
        }],
    }
}

fn town<'a>(standing: &'a [u8], every_built: &'a [u8]) -> Buildings<'a> {
    Buildings {
        standing,
        every_built,
    }
}

/// The frames each step draws of the view's only piece, `n` steps.
fn frames_drawn(view: &mut View, town: Buildings<'_>, n: usize) -> Vec<Vec<u32>> {
    (0..n)
        .map(|_| {
            view.step(town)
                .into_iter()
                .filter_map(|d| match d {
                    Draw::Button { frame, .. } => Some(frame),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

#[test]
fn the_tables_hold_every_faction() {
    // base.toml the RoE factions 0 to 7, ab.toml the Conflux (8): design §7.1.
    let table = table();
    for index in 0..9 {
        let faction = table.faction(index).unwrap();
        assert!(faction.background.ends_with("Back.pcx"), "{index}");
        assert!(!faction.pieces.is_empty(), "{index}");
    }
    assert!(table.faction(9).is_none());
    assert_eq!(table.faction(0).unwrap().background, "TBCsBack.pcx");
}

#[test]
fn a_table_that_does_not_load() {
    assert!(matches!(Table::parse(&["x"]), Err(TableError::Parse(_))));
    // ab depends on base: alone, or before it, it does not load.
    assert_eq!(
        Table::parse(&[AB]),
        Err(TableError::Depends("ab".into(), "base".into()))
    );
    assert_eq!(Table::parse(&[BASE, BASE]), Err(TableError::Twice(0)));
    assert_eq!(
        TableError::Parse("bad".into()).to_string(),
        "not a town table: bad"
    );
    assert_eq!(
        TableError::Depends("ab".into(), "base".into()).to_string(),
        "the town table `ab` depends on `base`, not loaded before it"
    );
    assert_eq!(
        TableError::Twice(3).to_string(),
        "the faction 3 is in two town tables"
    );
}

#[test]
fn a_town_without_a_view() {
    let table = small(0, &[[5, 0]]);
    let none = |_: &str| None;
    assert_eq!(
        View::load(&table, 1, town(&[], &[]), &none),
        Err(ViewError::Faction(1))
    );
    assert_eq!(
        View::load(&table, 0, town(&[], &[]), &none),
        Err(ViewError::Def("d5".into()))
    );
    assert_eq!(
        ViewError::Faction(1).to_string(),
        "no town table holds the faction 1"
    );
    assert_eq!(
        ViewError::Def("d5".into()).to_string(),
        "the town piece's DEF d5: not in the archives"
    );
}

#[test]
fn the_view_draws_its_background_then_the_shown_pieces_in_order() {
    // town_screen_frame_step 0x5D33B1: the background at (0, 0), then every piece in the drawing
    // order; a hidden one draws nothing (town_screen_piece_draw's +0x18).
    let table = small(2, &[[7, 10], [9, 20], [5, 30]]);
    let mut view = View::load(&table, 2, town(&[5, 7], &[5, 7]), &|_| Some(1)).unwrap();
    assert_eq!(view.background, "Back.pcx");
    assert_eq!(
        view.pieces.iter().map(|p| p.shown).collect::<Vec<_>>(),
        [true, false, true]
    );
    let draws = view.step(town(&[5, 7], &[5, 7]));
    let button = |def: &str, x| Draw::Button {
        def: def.into(),
        frame: 0,
        x,
        y: 7,
        mirrored: false,
        player: None,
    };
    assert_eq!(
        draws,
        [
            Draw::Picture {
                picture: "Back.pcx".into(),
                x: 0,
                y: 0,
                player: None,
                size: None,
            },
            button("d7.def", 10),
            button("d5.def", 30),
        ]
    );
}

#[test]
fn an_animation_draws_frame_0_under_each_other_frame() {
    // A DEF of more than two frames: frame 0, then the counter's over it when not 0, the counter
    // stepped round the count (§7.2).
    let table = small(1, &[[30, 0]]);
    let mut view = View::load(&table, 1, town(&[30], &[30]), &|_| Some(3)).unwrap();
    assert_eq!(
        frames_drawn(&mut view, town(&[30], &[30]), 4),
        [vec![0], vec![0, 1], vec![0, 2], vec![0]]
    );
    assert_eq!(view.pieces[0].counter, 1);
}

#[test]
fn a_still_piece_draws_its_counter_alone() {
    // One or two frames: the counter's frame alone, never stepped.
    let table = small(1, &[[7, 0]]);
    let mut view = View::load(&table, 1, town(&[7], &[7]), &|_| Some(2)).unwrap();
    assert_eq!(
        frames_drawn(&mut view, town(&[7], &[7]), 3),
        [vec![0], vec![0], vec![0]]
    );
}

#[test]
fn a_hidden_piece_keeps_its_counter() {
    let table = small(1, &[[30, 0]]);
    let mut view = View::load(&table, 1, town(&[], &[]), &|_| Some(4)).unwrap();
    assert_eq!(
        frames_drawn(&mut view, town(&[], &[]), 2),
        [Vec::<u32>::new(), Vec::new()]
    );
    assert_eq!(view.pieces[0].counter, 0);
}

#[test]
fn the_castles_shipyard_shows_the_moat_once_the_citadel_was_built() {
    // 0x5C315C: the Castle's Shipyard (6) and ship (20) at counter 1 with the Citadel (8) ever
    // built, else 0; another faction's Shipyard as any piece.
    let table = small(0, &[[6, 0], [20, 1]]);
    let both = [6, 20];
    let mut view = View::load(&table, 0, town(&both, &[6]), &|_| Some(2)).unwrap();
    assert_eq!(frames_drawn(&mut view, town(&both, &[6]), 1), [vec![0, 0]]);
    assert_eq!(
        frames_drawn(&mut view, town(&both, &[6, 8]), 1),
        [vec![1, 1]]
    );
    let table = small(7, &[[6, 0]]);
    let mut view = View::load(&table, 7, town(&[6], &[6, 8]), &|_| Some(2)).unwrap();
    assert_eq!(frames_drawn(&mut view, town(&[6], &[6, 8]), 1), [vec![0]]);
}

#[test]
fn the_mana_vortex_with_the_fifth_guild_takes_nine_steps_to_its_loop() {
    // 0x5C300D: frame 10 under the counter's, the counter from 0 to 19 then 10 to 19 (MCL-Q301:
    // the first nine steps draw the guildless frames over frame 10; the original's profile's).
    let table = small(5, &[[21, 0]]);
    let guild = [4, 21];
    let mut view = View::load(&table, 5, town(&guild, &guild), &|_| Some(20)).unwrap();
    let drawn = frames_drawn(&mut view, town(&guild, &guild), 22);
    assert_eq!(drawn[0], [10, 0]);
    assert_eq!(drawn[9], [10, 9]);
    assert_eq!(drawn[10], [10]);
    assert_eq!(drawn[19], [10, 19]);
    assert_eq!(drawn[20], [10]);
    assert_eq!(drawn[21], [10, 11]);
}

#[test]
fn the_mana_vortex_enters_the_fifth_guild_s_loop_once() {
    // MCL-Q301 (b), the client's profile's start: the loop's first frame at the first draw.
    let table = small(5, &[[21, 0], [4, 1]]);
    let guild = [4, 21];
    let mut view = View::load(&table, 5, town(&guild, &guild), &|_| Some(20)).unwrap();
    view.enter_vortex_loop(town(&guild, &guild));
    view.enter_vortex_loop(town(&guild, &guild));
    assert_eq!((view.pieces[0].counter, view.pieces[1].counter), (10, 0));
    let drawn = frames_drawn(&mut view, town(&[21, 4], &guild), 11);
    assert_eq!(drawn[0], [10, 0]);
    assert_eq!(drawn[1], [10, 11, 0, 1]);
    assert_eq!(drawn[9], [10, 19, 0, 9]);
    assert_eq!(drawn[10], [10, 0, 10]);
    // Without the guild, and in another faction, nothing.
    for (faction, standing) in [(5, &[21][..]), (0, &[4, 21])] {
        let table = small(faction, &[[21, 0]]);
        let mut view =
            View::load(&table, faction, town(standing, standing), &|_| Some(20)).unwrap();
        view.enter_vortex_loop(town(standing, standing));
        assert_eq!(view.pieces[0].counter, 0);
    }
}

#[test]
fn the_mana_vortex_without_the_guild_loops_on_its_first_ten_frames() {
    let table = small(5, &[[21, 0]]);
    let mut view = View::load(&table, 5, town(&[21], &[21]), &|_| Some(20)).unwrap();
    let drawn = frames_drawn(&mut view, town(&[21], &[21]), 11);
    assert_eq!(drawn[0], [0]);
    assert_eq!(drawn[1], [0, 1]);
    assert_eq!(drawn[9], [0, 9]);
    assert_eq!(drawn[10], [0]);
    // Another faction's building 21 is any piece.
    let table = small(0, &[[21, 0]]);
    let mut view = View::load(&table, 0, town(&[4, 21], &[4, 21]), &|_| Some(2)).unwrap();
    assert_eq!(
        frames_drawn(&mut view, town(&[4, 21], &[4, 21]), 1),
        [vec![0]]
    );
}

#[test]
fn the_openings_draws_by_the_clock() {
    // The load's draw at 150, the steps at 250, 300 and every 150 ms on (design §7.13); the
    // stills' 1 050 is the eighth draw.
    assert_eq!(step_index(150), Some(0));
    assert_eq!(step_index(250), Some(1));
    assert_eq!(step_index(300), Some(2));
    assert_eq!(step_index(450), Some(3));
    assert_eq!(step_index(1050), Some(7));
    for at in [0, 149, 200, 299, 301, 1000] {
        assert_eq!(step_index(at), None, "{at}");
    }
}

/// The kept live parts of the town screen's stills (`h3map.py town`, design §7.12).
const KEPT: [&str; 28] = [
    include_str!("../../../../map/town/kept/castle-all.toml"),
    include_str!("../../../../map/town/kept/castle-few.toml"),
    include_str!("../../../../map/town/kept/castle-heroes.toml"),
    include_str!("../../../../map/town/kept/castle-ship.toml"),
    include_str!("../../../../map/town/kept/castle-shipyard.toml"),
    include_str!("../../../../map/town/kept/castle-skips.toml"),
    include_str!("../../../../map/town/kept/conflux-all.toml"),
    include_str!("../../../../map/town/kept/conflux-few.toml"),
    include_str!("../../../../map/town/kept/dungeon-all.toml"),
    include_str!("../../../../map/town/kept/dungeon-few.toml"),
    include_str!("../../../../map/town/kept/dungeon-portal.toml"),
    include_str!("../../../../map/town/kept/fortress-all.toml"),
    include_str!("../../../../map/town/kept/fortress-few.toml"),
    include_str!("../../../../map/town/kept/inferno-all.toml"),
    include_str!("../../../../map/town/kept/inferno-cityhall.toml"),
    include_str!("../../../../map/town/kept/inferno-few.toml"),
    include_str!("../../../../map/town/kept/list-five.toml"),
    include_str!("../../../../map/town/kept/list-pair.toml"),
    include_str!("../../../../map/town/kept/list-three.toml"),
    include_str!("../../../../map/town/kept/necropolis-all.toml"),
    include_str!("../../../../map/town/kept/necropolis-few.toml"),
    include_str!("../../../../map/town/kept/rampart-all.toml"),
    include_str!("../../../../map/town/kept/rampart-few.toml"),
    include_str!("../../../../map/town/kept/stronghold-all.toml"),
    include_str!("../../../../map/town/kept/stronghold-few.toml"),
    include_str!("../../../../map/town/kept/tower-all.toml"),
    include_str!("../../../../map/town/kept/tower-citadel.toml"),
    include_str!("../../../../map/town/kept/tower-few.toml"),
];

/// The parts of a kept live part the view reads and is checked against.
#[derive(Deserialize)]
struct Kept {
    at: u32,
    faction: u8,
    standing: Vec<u8>,
    every_built: Vec<u8>,
    /// [building, shown, frames, counter, x, y] before the still's step.
    pieces: Vec<[i64; 6]>,
    /// The counters after it.
    stepped: Vec<u32>,
}

#[test]
fn every_still_as_the_original_held_its_pieces() {
    // Each recorded still (design §7.12): the pieces in the original's order, places, shown
    // flags and frame counts as the table and the town's buildings give them, and the counters
    // before and after the still's step as the model steps them from the load.
    let table = table();
    for text in KEPT {
        let kept: Kept = toml::from_str(text).unwrap();
        let frames_of = |def: &str| {
            let art = &table.faction(kept.faction).unwrap().pieces;
            let k = art.iter().position(|p| p.def == def)?;
            u32::try_from(kept.pieces[k][2]).ok()
        };
        let town = town(&kept.standing, &kept.every_built);
        let mut view = View::load(&table, kept.faction, town, &frames_of).unwrap();
        let ours = |view: &View| -> Vec<[i64; 6]> {
            view.pieces
                .iter()
                .map(|p| {
                    [
                        i64::from(p.building),
                        i64::from(p.shown),
                        i64::from(p.frames),
                        i64::from(p.counter),
                        i64::from(p.x),
                        i64::from(p.y),
                    ]
                })
                .collect()
        };
        let still = step_index(kept.at).unwrap();
        for _ in 0..still {
            view.step(town);
        }
        assert_eq!(ours(&view), kept.pieces, "{}", kept.at);
        view.step(town);
        let after: Vec<u32> = view.pieces.iter().map(|p| p.counter).collect();
        assert_eq!(after, kept.stepped);
    }
}

#[test]
fn the_hovered_buildings_outline_follows_its_piece() {
    // Building 9 (shown, an outline), 13 (shown, none), 7 (hidden, an outline).
    let mut table = small(0, &[[9, 1], [13, 2], [7, 3]]);
    for piece in &mut table.factions[0].pieces {
        if piece.building != 13 {
            piece.outline = format!("TO{}", piece.building);
        }
    }
    let town = town(&[9, 13], &[]);
    let mut view = View::load(&table, 0, town, &|_| Some(1)).unwrap();
    let names = |draws: Vec<Draw>| -> Vec<String> {
        draws
            .into_iter()
            .map(|d| match d {
                Draw::Picture { picture, .. } => picture,
                Draw::Button { def, .. } => def,
                _ => String::new(),
            })
            .collect()
    };
    assert_eq!(
        names(view.step_outlined(town, Some(9))),
        ["Back.pcx", "d9.def", "TO9.pcx", "d13.def"]
    );
    assert_eq!(
        names(view.step_outlined(town, Some(13))),
        ["Back.pcx", "d9.def", "d13.def"]
    );
    assert_eq!(
        names(view.step_outlined(town, Some(7))),
        ["Back.pcx", "d9.def", "d13.def"]
    );
    assert_eq!(names(view.step(town)), ["Back.pcx", "d9.def", "d13.def"]);
    // A build's flash (E24 M7 T4c2): the outline's picture named by its flash's entry.
    assert_eq!(
        names(view.step_flashed(town, Some(9), Some(128))),
        ["Back.pcx", "d9.def", "TO9@128.pcx", "d13.def"]
    );
}

#[test]
fn a_flashed_outline_is_named_and_coloured_by_game_pal() {
    assert_eq!(flashed("TOCsTav1", 128), "TOCsTav1@128.pcx");
    assert_eq!(
        flashed_of("TOCSTAV1@130.PCX"),
        Some(("TOCSTAV1.PCX".to_string(), 130))
    );
    for name in ["TOCSTAV1.PCX", "TOCSTAV1@130", "TOCSTAV1@X.PCX"] {
        assert_eq!(flashed_of(name), None, "{name}");
    }
    let mut game = Palette::default();
    game.0[128] = h3_assets::palette::Rgb { r: 1, g: 2, b: 3 };
    let outline = Pcx::Indexed(alloc::boxed::Box::new(h3_assets::pcx::IndexedImage {
        width: 1,
        height: 1,
        pixels: vec![96],
        palette: Palette::default(),
    }));
    let Some(Pcx::Indexed(image)) = flash_picture(&outline, &game, 128) else {
        panic!("no flashed outline");
    };
    assert_eq!(image.palette.0[OUTLINE_ENTRY], game.0[128]);
    assert_eq!(image.palette.0[OUTLINE_ENTRY - 1], Palette::default().0[0]);
    let rgb = Pcx::Rgb(h3_assets::pcx::RgbImage {
        width: 0,
        height: 0,
        pixels: Vec::new(),
    });
    assert_eq!(flash_picture(&rgb, &game, 128), None);
}
