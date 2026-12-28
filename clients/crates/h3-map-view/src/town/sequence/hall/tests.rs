use super::super::tests::{at, bar, panel, town, zone};
use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_assets::fnt::Glyph;
use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;

use crate::garrison::Bar;
use crate::town::dwelling::TownCreatures;
use crate::town::hover::ClickMap;
use crate::town::panel::TownLayout;
use crate::town::sequence::{Opening, Picture, Shows, Timed, Town, Visit, Window, WindowKit};
use crate::town::{Buildings, Faction, PieceArt, Table, View, flashed};

/// The Castle's hall's points (`hall-cancel`'s): the Tavern's slot, the Village Hall's, Build,
/// Cancel, Exit, the kingdom bar's first amount, the background.
const TAVERN: [i32; 2] = [497, 72];
const VILLAGE: [i32; 2] = [109, 72];
const BUILD: [i32; 2] = [279, 501];
const CANCEL: [i32; 2] = [524, 501];
const EXIT: [i32; 2] = [772, 576];
const AMOUNT: [i32; 2] = [40, 586];
const BACKGROUND: [i32; 2] = [790, 300];
/// The Dungeon's guild's slot (`hall-build-vortex`'s).
const GUILD: [i32; 2] = [303, 176];
/// The view's first piece's zone (every pixel of 4 × 2 at its place).
const FIRST: [i32; 2] = [11, 21];

/// What the screens are laid out from.
struct Fixture {
    layout: TownLayout,
    table: Table,
    font: Font,
    record: Record,
    sizes: BTreeMap<String, [i32; 2]>,
    texts: Catalogue,
    panel: Dialog,
    bar: Dialog,
}

impl Fixture {
    fn new() -> Self {
        let table = Table::parse(&[include_str!("../../../../../../map/town/base.toml")]).unwrap();
        let json = r#"{ "map.town.hall-title": "Hall" }"#;
        Self {
            layout: TownLayout::parse(include_str!("../../../../../../map/layouts/town.toml"))
                .unwrap(),
            table,
            font: Font {
                height: 10,
                y_offset: 0,
                glyphs: (0..256)
                    .map(|_| Glyph {
                        left: 1,
                        width: 4,
                        right: 1,
                        pixels: Vec::new(),
                    })
                    .collect(),
            },
            record: Record::default(),
            sizes: ["d4", "d5", "d11", "d12", "d19", "d20", "d27"]
                .into_iter()
                .map(|d| (d.to_string(), [50, 40]))
                .collect(),
            texts: Catalogue {
                packs: vec![Pack::from_json("en", json).unwrap()],
            },
            panel: panel(),
            bar: bar(),
        }
    }

    /// The hall's art of the town of `faction` (the faction's slots).
    fn kit(&self, faction: u8) -> HallKit<'_> {
        HallKit {
            layout: &self.layout.hall,
            art: self.table.faction(faction).unwrap().hall.as_ref().unwrap(),
            icons: "hallcstl.def",
            build: &self.layout.build,
            font: &self.font,
            record: &self.record,
            kingdom: &self.layout.kingdom_bar,
            sizes: &self.sizes,
        }
    }
}

/// A view of the town of `faction` with `standing`: a piece per building of `pieces` (its DEF
/// "d<building>", four frames, twenty for the Vortex), the first at (10, 20), the others 100 apart,
/// each with an outline.
fn view(faction: u8, pieces: &[u8], standing: &[u8]) -> View {
    let pieces: Vec<PieceArt> = (0..)
        .zip(pieces)
        .map(|(n, &building)| PieceArt {
            building,
            def: format!("d{building}"),
            x: 10 + 100 * n,
            y: 20,
            outline: format!("o{building}"),
        })
        .collect();
    let table = Table {
        factions: vec![Faction {
            index: faction,
            background: "Back.pcx".to_string(),
            music: String::new(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces,
        }],
    };
    let town = Buildings {
        standing,
        every_built: &[],
    };
    View::load(&table, faction, town, &|def| {
        Some(if def == "d21" { 20 } else { 4 })
    })
    .unwrap()
}

/// The town of `faction` with the pieces `pieces` and `standing`.
fn town_of<'a>(faction: u8, pieces: &[u8], standing: &'a [u8]) -> Town<'a> {
    let view = view(faction, pieces, standing);
    let map = ClickMap::build(&view, &zone).unwrap();
    let mut town = town(view, map, standing);
    town.facts.faction = faction;
    town
}

/// The screen of `town`, the facts `after` it, with the hall's `kit`, played to 299.
fn screen<'a>(
    f: &'a Fixture,
    (town, after): (Town<'a>, Vec<Town<'a>>),
    kit: Option<HallKit<'a>>,
) -> Screen<'a> {
    screen_as(Bugs::Original, f, (town, after), kit)
}

/// [`screen`] in the profile `bugs`.
fn screen_as<'a>(
    bugs: Bugs,
    f: &'a Fixture,
    (town, after): (Town<'a>, Vec<Town<'a>>),
    kit: Option<HallKit<'a>>,
) -> Screen<'a> {
    let mut screen = Screen::open(Opening {
        town,
        after,
        outlines: true,
        pointer: [233, 470],
        poll_ms: 33,
        bugs,
        panel: &f.panel,
        bar: &f.bar,
        towns: 1,
        music: false,
        texts: &f.texts,
        hall: kit,
        windows: None,
    });
    screen.play(&[], 299).unwrap();
    screen
}

/// The Castle's hall's facts: the City Hall standing, the Tavern buildable (paid when `paid`).
fn facts(faction: u8, buildable: &[u8], paid: bool) -> HallFacts {
    HallFacts {
        faction,
        viewer: 0,
        standing: vec![12],
        every_built: vec![10, 11, 12],
        built_today: false,
        possible: buildable.to_vec(),
        buildable: buildable.to_vec(),
        payable: if paid { buildable.to_vec() } else { Vec::new() },
        holds_capitol: false,
        water: false,
        own: true,
    }
}

/// `input` at `t`.
fn play(screen: &mut Screen<'_>, t: u32, input: Input) -> Result<(), Unmodelled> {
    screen.play(&[Timed { at: t, input }], t)
}

/// The hall's status text.
fn status(screen: &Screen<'_>) -> String {
    screen.hall_open().unwrap().0.status().to_string()
}

#[test]
fn a_click_on_the_hall_s_building_opens_the_hall_and_its_keys_close_it() {
    let f = Fixture::new();
    let mut s = screen(&f, (town_of(0, &[12], &[12]), Vec::new()), Some(f.kit(0)));
    assert_eq!(s.ask(Input::Click(FIRST)), Some(Ask::Hall));
    // The host's facts not given: not modelled.
    let refused = play(&mut s, 300, Input::Click(FIRST)).unwrap_err();
    assert_eq!(refused.what, "the hall without its facts");
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 301, Input::Click(FIRST)).unwrap();
    // The building named at 300; within it nothing again (E24 M7 T6e4: the last move's item).
    assert_eq!(
        at(&s, 300),
        ["due 450", "counters 3", "hovered 12", "hovered -1"]
    );
    assert_eq!(at(&s, 301), ["top hall"]);
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_none()));
    assert_eq!(
        (s.display(), s.view().len()),
        (Display::Whole, s.drawn.len())
    );
    // Nothing asked over the hall without a building's dialog.
    assert_eq!(s.ask(Input::Click(TAVERN)), None);
    // Its hover: a slot's text once, nothing again for the same item; the frame steps wait.
    play(&mut s, 310, Input::Pointer(TAVERN)).unwrap();
    assert!(!status(&s).is_empty());
    assert_eq!(s.changes().last(), Some(&310));
    play(&mut s, 320, Input::Pointer(TAVERN)).unwrap();
    assert_eq!(s.changes().last(), Some(&310));
    s.play(&[], 500).unwrap();
    assert!(
        s.lines()
            .iter()
            .all(|(t, kind, _)| *t <= 301 || kind != "due")
    );
    // A key not the hall's, Escape's release before its press: not modelled, the hall kept.
    for (t, input) in [
        (510, Input::KeyDown(Key::Space)),
        (511, Input::KeyUp(Key::Escape)),
    ] {
        assert!(play(&mut s, t, input).is_err());
        assert!(s.hall_open().is_some());
    }
    // A click on the background does nothing.
    play(&mut s, 520, Input::Click(BACKGROUND)).unwrap();
    assert!(s.hall_open().is_some() && s.popup.is_none());
    // Escape presses Exit, its release ends the hall: the screen refreshed twice, the frame steps
    // due at once; the mouse moved since the click: the town's hover there.
    play(&mut s, 600, Input::KeyDown(Key::Escape)).unwrap();
    let (hall, _) = s.hall_open().unwrap();
    assert!(hall.shown.states[&hall::id::EXIT].pressed);
    play(&mut s, 650, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.hall_open().is_none());
    let lines = at(&s, 650);
    assert_eq!(lines[0], "top town");
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("counters")).count(),
        4
    );
    assert!(lines.contains(&"due 800".to_string()));
    // Opened again (its facts asked again), closed by Enter where the mouse stayed: no hover.
    assert!(play(&mut s, 700, Input::Click(FIRST)).is_err());
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 701, Input::Click(FIRST)).unwrap();
    play(&mut s, 710, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 720, Input::KeyUp(Key::Return)).unwrap();
    assert!(!at(&s, 720).iter().any(|l| l.starts_with("hovered")));
}

#[test]
fn no_switch_is_found_while_the_hall_is_open() {
    // E24 M7 T4d1: play asks the switch's town before the model plays a key or a click; over the
    // hall none (its keys and clicks are the hall's).
    let f = Fixture::new();
    let mut town = town_of(0, &[12], &[12]);
    town.place = Some(0);
    let mut s = Screen::open(Opening {
        town,
        after: Vec::new(),
        outlines: true,
        pointer: [233, 470],
        poll_ms: 33,
        bugs: Bugs::Original,
        panel: &f.panel,
        bar: &f.bar,
        towns: 2,
        music: false,
        texts: &f.texts,
        hall: Some(f.kit(0)),
        windows: None,
    });
    s.play(&[], 299).unwrap();
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), Some(1));
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 301, Input::Click(FIRST)).unwrap();
    assert_eq!(s.switch_place(Input::KeyUp(Key::Down)), None);
}

#[test]
fn exit_s_click_ends_the_hall() {
    let f = Fixture::new();
    let mut s = screen(&f, (town_of(0, &[12], &[12]), Vec::new()), Some(f.kit(0)));
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 400, Input::Click(EXIT)).unwrap();
    assert!(s.hall_open().is_none());
    assert!(at(&s, 400).contains(&"top town".to_string()));
}

#[test]
fn no_hall_where_its_art_or_its_building_is_missing() {
    let f = Fixture::new();
    // Without the hall's art the click on the hall's building is not modelled (play's notice).
    let mut s = screen(&f, (town_of(0, &[12], &[12]), Vec::new()), None);
    assert_eq!(s.ask(Input::Click(FIRST)), None);
    let refused = play(&mut s, 300, Input::Click(FIRST)).unwrap_err();
    assert_eq!(
        (refused.what.as_str(), refused.window),
        ("a left click there", Some(12))
    );
    // Play gives the art of each town's faction (E24 M7 T4d1): the hall then asked, then none again.
    s.give_hall_kit(Some(f.kit(0)));
    assert_eq!(s.ask(Input::Click(FIRST)), Some(Ask::Hall));
    s.give_hall_kit(None);
    assert_eq!(s.ask(Input::Click(FIRST)), None);
    // Another building, the view where no building is, a point with no item: no ask.
    let s = screen(&f, (town_of(0, &[5], &[5]), Vec::new()), Some(f.kit(0)));
    assert_eq!(s.ask(Input::Click(FIRST)), None);
    assert_eq!(s.ask(Input::Click([700, 300])), None);
    assert_eq!(s.ask(Input::Click([-1, -1])), None);
    // No item there: nothing, no refusal (E24 M7 T8b, K9).
    let mut s = screen(&f, (town_of(0, &[5], &[5]), Vec::new()), Some(f.kit(0)));
    play(&mut s, 300, Input::Click([-1, -1])).unwrap();
    assert_eq!((s.popup.as_ref(), s.window()), (None, None));
}

#[test]
fn a_building_s_dialog_its_cancel_and_its_build_then_the_show() {
    let f = Fixture::new();
    let after = town_of(0, &[12, 5], &[12, 5]);
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), vec![after]),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    // The Tavern's slot opens its dialog; its hover; a click elsewhere in it does nothing.
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    assert_eq!(at(&s, 310), ["top build"]);
    play(&mut s, 320, Input::Pointer(BUILD)).unwrap();
    assert_eq!(s.changes().last(), Some(&320));
    play(&mut s, 325, Input::Click([300, 200])).unwrap();
    assert!(at(&s, 325).is_empty());
    // A key not the dialog's is not modelled.
    assert!(play(&mut s, 326, Input::KeyDown(Key::Space)).is_err());
    // Cancel: the hall again, its hover at the mouse.
    play(&mut s, 330, Input::Click(CANCEL)).unwrap();
    assert!(at(&s, 330).contains(&"top hall".to_string()));
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_none()));
    // Build: asked first, then the show.
    play(&mut s, 340, Input::Click(TAVERN)).unwrap();
    assert_eq!(s.ask(Input::Pointer(BUILD)), None);
    assert_eq!(s.ask(Input::Click(BUILD)), Some(Ask::Build(5)));
    let before = s.drawn.clone();
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    assert!(s.hall_open().is_none() && s.showing());
    let lines = at(&s, 350);
    assert_eq!(lines[0], "top town");
    assert!(lines.contains(&"shown 1 1".to_string()));
    // The show's first draw is shown; from the dissolve's first step its rectangle blended.
    assert_eq!(s.display(), Display::Whole);
    assert_ne!(s.view(), &before[..]);
    assert_ne!(s.view(), &s.drawn[..]);
    s.play(&[], 415).unwrap();
    assert!(!s.changes().contains(&415));
    s.play(&[], 416).unwrap();
    let rect = [110, 20, 160, 60];
    assert_eq!(s.display(), Display::Blend { rect, eighths: 1 });
    assert_eq!(s.changes().last(), Some(&416));
    // No input but the mouse's moves; nothing asked.
    play(&mut s, 420, Input::Pointer(BUILD)).unwrap();
    assert!(play(&mut s, 421, Input::Click(BUILD)).is_err());
    assert_eq!(s.ask(Input::Click(BUILD)), None);
    // The flash from 350 + 528: the Tavern hovered, its outline flashed, 100 ms a step.
    s.play(&[], 878).unwrap();
    assert!(at(&s, 878).contains(&"hovered 5".to_string()));
    assert_eq!(s.display(), Display::Blend { rect, eighths: 8 });
    let outline = flashed("o5", 128);
    assert!(s.drawn.iter().any(|d| matches!(
        d,
        Draw::Picture { picture, .. } if *picture == outline
    )));
    // A click during the flash, the Tavern hovered by the show: dropped, never the refusal of a
    // building's window not built (play's notice, E24 M7 T8, R2-1); the show runs on.
    assert_eq!(s.hovered, Some(5));
    let refused = play(&mut s, 928, Input::Click([130, 40])).unwrap_err();
    assert_eq!(
        (refused.what.as_str(), refused.window),
        ("an input during a build's show", None)
    );
    assert!(s.popup.is_none() && s.showing());
    s.play(&[], 978).unwrap();
    assert!(s.drawn.iter().any(|d| matches!(
        d,
        Draw::Picture { picture, .. } if *picture == flashed("o5", 129)
    )));
    // The restore at 878 + 700: nothing hovered, the panel's facts the new ones, the steps due.
    s.play(&[], 1577).unwrap();
    assert!(s.showing());
    assert_eq!(s.taken(), 0);
    s.play(&[], 1578).unwrap();
    assert!(!s.showing());
    assert_eq!(s.taken(), 1);
    assert_eq!(s.display(), Display::Whole);
    let lines = at(&s, 1578);
    assert!(lines.contains(&"hovered -1".to_string()));
    assert!(lines.contains(&"due 1728".to_string()));
}

#[test]
fn a_show_waits_for_its_sample_where_it_is_heard() {
    // E24 M6 T9 (`town_screen_show_build` 0x5D6E6A, `town_tavern_click` 0x5D843C: `wait_for_sample`
    // after the pictures): the build's flash ends at 1 228 from Build, its `buildtwn` at 2 400: the
    // screen stands with the building's outline until then, then what followed at once before; at
    // most 4 000 ms from the flash's end; none for a shorter one, or once it is no longer heard.
    let f = Fixture::new();
    let built = |length: Option<u32>| {
        let after = town_of(0, &[12, 5], &[12, 5]);
        let mut s = screen(
            &f,
            (town_of(0, &[12, 5], &[12]), vec![after]),
            Some(f.kit(0)),
        );
        s.sample_heard(length);
        s.give_hall(facts(0, &[5], true));
        play(&mut s, 300, Input::Click(FIRST)).unwrap();
        play(&mut s, 310, Input::Click(TAVERN)).unwrap();
        play(&mut s, 350, Input::Click(BUILD)).unwrap();
        s
    };
    let end = |length| {
        let mut s = built(length);
        s.play(&[], 1_577).unwrap();
        assert!(s.showing());
        let (mut due, mut last) = (Vec::new(), 1_577);
        while s.showing() {
            last = s.next_due().unwrap();
            due.push(last);
            s.play(&[], last).unwrap();
        }
        assert_eq!((s.taken(), s.hovered), (1, None));
        (last, due)
    };
    assert_eq!(end(None), (1_578, vec![1_578]));
    assert_eq!(end(Some(900)), (1_578, vec![1_578]));
    assert_eq!(end(Some(2_400)), (2_750, vec![1_578, 2_750]));
    assert_eq!(end(Some(9_000)), (5_578, vec![1_578, 5_578]));
    let mut s = built(Some(2_400));
    s.play(&[], 2_000).unwrap();
    assert_eq!((s.showing(), s.taken(), s.hovered), (true, 0, Some(5)));
    assert_eq!(s.changes().last(), Some(&1_578));
    assert_eq!(s.ended(), [""; 0]);
    // The focus lost stops the sample (`sound_focus_lost` 0x599C40) and so the wait, which cuts it.
    s.focus(2_001, false);
    assert_eq!(s.next_due(), Some(2_001));
    s.play(&[], 2_001).unwrap();
    assert_eq!(
        (s.showing(), s.ended(), s.ended()),
        (false, vec![String::from(BUILD_SAMPLE)], vec![])
    );
    // Lost before the wait: none; lost and regained before it, the sample ends that much later.
    let focused = |changes: &[(u32, bool)]| {
        let mut s = built(Some(2_400));
        for &(t, on) in changes {
            s.play(&[], t).unwrap();
            s.focus(t, on);
        }
        s.play(&[], 1_578).unwrap();
        let end = s.showing().then(|| s.next_due().unwrap());
        s.play(&[], end.unwrap_or(1_579)).unwrap();
        assert!(!s.showing());
        (end, s.ended())
    };
    let cut = vec![String::from(BUILD_SAMPLE)];
    assert_eq!(focused(&[(1_000, false)]), (None, cut));
    assert_eq!(
        focused(&[(1_000, false), (1_300, true)]),
        (Some(3_050), vec![])
    );
    // A tavern's hire: from its dissolve's end (264).
    let mut s = tavern_town(&f, 0, false);
    s.sample_heard(Some(2_400));
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    play(&mut s, 1_700, Input::Release([522, 430])).unwrap();
    s.window_closed(1_700, true).unwrap();
    s.play(&[], 1_964).unwrap();
    assert!(s.showing() && s.next_due() == Some(4_100));
    s.play(&[], 4_099).unwrap();
    assert!(s.showing());
    s.play(&[], 4_100).unwrap();
    assert!(!s.showing());
}

#[test]
fn a_building_s_dialog_s_keys_press_cancel_and_build_acting_at_the_release() {
    // E24 M7 T8 (R2-2; design-m7 §7.25: Build 0x7802 Enter's, Cancel 0x7801 Escape's, as the
    // Blacksmith's pair): the key presses its button, the release acts.
    let f = Fixture::new();
    let after = town_of(0, &[12, 5], &[12, 5]);
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), vec![after]),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    let pressed = |s: &Screen<'_>, id: u16| {
        let (_, build) = s.hall_open().unwrap();
        build
            .unwrap()
            .shown
            .states
            .get(&id)
            .is_some_and(|s| s.pressed)
    };
    // A release with no key held does nothing.
    play(&mut s, 315, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_some()));
    // Escape: Cancel pressed; its release the hall again, its hover at the mouse.
    play(&mut s, 320, Input::KeyDown(Key::Escape)).unwrap();
    assert!(pressed(&s, build::id::CANCEL));
    assert_eq!(s.changes().last(), Some(&320));
    assert_eq!(s.ask(Input::KeyUp(Key::Escape)), None);
    play(&mut s, 330, Input::KeyUp(Key::Escape)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_none()));
    assert!(at(&s, 330).contains(&"top hall".to_string()));
    assert!(!status(&s).is_empty());
    // Enter: Build pressed; its release asks the build, then the show.
    play(&mut s, 340, Input::Click(TAVERN)).unwrap();
    play(&mut s, 350, Input::KeyDown(Key::Return)).unwrap();
    assert!(pressed(&s, build::id::BUILD));
    assert_eq!(s.ask(Input::KeyUp(Key::Return)), Some(Ask::Build(5)));
    play(&mut s, 360, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.hall_open().is_none() && s.showing());
    // Build disabled (not paid): Enter presses nothing, asks nothing; Escape still cancels.
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], false));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    play(&mut s, 320, Input::KeyDown(Key::Return)).unwrap();
    assert!(!pressed(&s, build::id::BUILD));
    assert_eq!(s.changes().last(), Some(&310));
    assert_eq!(s.ask(Input::KeyUp(Key::Return)), None);
    play(&mut s, 330, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_some()));
    play(&mut s, 340, Input::KeyDown(Key::Escape)).unwrap();
    play(&mut s, 350, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_none()));
}

#[test]
fn a_right_press_on_a_slot_holds_its_building_s_popup_until_the_release() {
    // E24 M7 T8 (R2-2; design-m7 §7.25, the still `build-popup`): the slot's dialog without
    // Build, Cancel and their boxes, no cursor drawn, every input dropped until the release.
    let f = Fixture::new();
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    assert!(!s.hall_held());
    play(&mut s, 310, Input::RightPress(TAVERN)).unwrap();
    assert!(s.hall_held());
    assert_eq!(at(&s, 310).last(), Some(&"top build".to_string()));
    let (_, build) = s.hall_open().unwrap();
    let shown = &build.unwrap().shown;
    for item in [build::id::BUILD, build::id::CANCEL] {
        assert!(shown.states[&item].hidden);
    }
    // Held: nothing asked, a click, a key and a move dropped (the point kept).
    assert_eq!(s.ask(Input::Click(BUILD)), None);
    for (t, input) in [
        (320, Input::Click(BUILD)),
        (325, Input::KeyDown(Key::Return)),
        (340, Input::KeyUp(Key::Return)),
        (350, Input::Pointer(VILLAGE)),
    ] {
        play(&mut s, t, input).unwrap();
        assert!(s.hall_held() && !s.showing());
        assert!(!s.changes().contains(&t));
    }
    // The release: the hall again, its hover at the mouse.
    play(&mut s, 400, Input::RightRelease(VILLAGE)).unwrap();
    assert!(!s.hall_held());
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_none()));
    assert!(at(&s, 400).contains(&"top hall".to_string()));
    assert_eq!(s.changes().last(), Some(&400));
    // A right press on the background shows nothing, its release nothing either; over a modal
    // dialog not modelled.
    play(&mut s, 410, Input::RightPress(BACKGROUND)).unwrap();
    play(&mut s, 420, Input::RightRelease(BACKGROUND)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_none()));
    play(&mut s, 440, Input::Click(TAVERN)).unwrap();
    assert!(play(&mut s, 450, Input::RightPress(TAVERN)).is_err());
    assert!(!s.hall_held());
}

#[test]
fn a_press_on_the_hall_s_kingdom_bar_shows_its_help_box() {
    // E24 M7's leftovers (`MCL-STUB-206` lifted; design-m7 §7.82, recorded `hall-bar`): the hover
    // at the press, then the box: left an OK box closed by Enter's release with no hover, right a
    // held one whose release hovers where the mouse is.
    let f = Fixture::new();
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    // A left press: the amount's hover and its OK box, the default cursor at the mouse.
    play(&mut s, 310, Input::Press(AMOUNT)).unwrap();
    let hovered = status(&s);
    assert!(!hovered.is_empty());
    let popup = s.popup.clone().unwrap();
    assert!(!popup.held && !popup.ok);
    assert!(matches!(
        popup.shows,
        Shows::Message {
            picture: None,
            at: [-1, -1],
            ..
        }
    ));
    assert_eq!(
        at(&s, 310),
        ["top message".to_string(), "cursor 0 0 40 586".to_string()]
    );
    // The press's release, a press, a right press and its release, Escape and the keys' other
    // edges are the box's: nothing changes.
    for (t, input) in [
        (320, Input::Release(AMOUNT)),
        (321, Input::Press(TAVERN)),
        (322, Input::Click(EXIT)),
        (323, Input::RightPress(AMOUNT)),
        (324, Input::RightRelease(AMOUNT)),
        (325, Input::KeyDown(Key::Escape)),
        (326, Input::KeyUp(Key::Escape)),
        (327, Input::KeyUp(Key::Return)),
        (328, Input::Pointer(TAVERN)),
    ] {
        play(&mut s, t, input).unwrap();
        assert_eq!(s.popup.as_ref(), Some(&popup));
        assert!(!s.changes().contains(&t));
    }
    // Enter: OK pressed (its sample once, a repeat none), its release the hall again with the
    // arrow at the mouse; the status bar keeps the amount's text though the mouse is over a slot.
    s.sounds();
    play(&mut s, 340, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| p.ok));
    assert_eq!(s.sounds().len(), 1);
    play(&mut s, 341, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.sounds().is_empty());
    play(&mut s, 350, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.popup.is_none() && s.hall_open().is_some_and(|(_, build)| build.is_none()));
    assert_eq!(
        at(&s, 350),
        ["top hall".to_string(), "cursor 1 0 496 72".to_string()]
    );
    assert_eq!(status(&s), hovered);
    // A click is the press's box.
    play(&mut s, 360, Input::Click(AMOUNT)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| !p.held));
    play(&mut s, 361, Input::KeyDown(Key::Return)).unwrap();
    play(&mut s, 362, Input::KeyUp(Key::Return)).unwrap();
    // A right press: held (Enter nothing), gone at the button's release wherever the mouse is.
    play(&mut s, 370, Input::RightPress(AMOUNT)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| p.held));
    play(&mut s, 371, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.popup.as_ref().is_some_and(|p| p.held && !p.ok));
    play(&mut s, 380, Input::RightRelease(TAVERN)).unwrap();
    assert!(s.popup.is_none());
    assert_eq!(at(&s, 380).first(), Some(&"top hall".to_string()));
    assert_ne!(status(&s), hovered, "the slot under the release hovered");
    // A left press elsewhere nothing, a slot's its building's dialog at the press (E24 M7 T9), the
    // bar's under it nothing.
    play(&mut s, 390, Input::Press(BACKGROUND)).unwrap();
    play(&mut s, 395, Input::Release(BACKGROUND)).unwrap();
    assert!(s.popup.is_none() && s.hall_open().is_some_and(|(_, build)| build.is_none()));
    play(&mut s, 400, Input::Press(TAVERN)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_some()));
    play(&mut s, 405, Input::Release(TAVERN)).unwrap();
    play(&mut s, 410, Input::Press(AMOUNT)).unwrap();
    assert!(s.popup.is_none() && s.hall_open().is_some_and(|(_, build)| build.is_some()));
}

#[test]
fn build_greyed_asks_nothing_and_a_build_needs_its_facts_and_its_piece() {
    let f = Fixture::new();
    // Not paid: Build greyed, its click nothing.
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], false));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    assert_eq!(s.ask(Input::Click(BUILD)), None);
    play(&mut s, 320, Input::Click(BUILD)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_some()));
    // Paid without the facts after it: not modelled.
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    let refused = play(&mut s, 320, Input::Click(BUILD)).unwrap_err();
    assert_eq!(refused.what, "a build without the facts after it");
    // The building without a piece's size: not modelled.
    let after = town_of(0, &[12, 16], &[12, 16]);
    let mut s = screen(
        &f,
        (town_of(0, &[12, 16], &[12]), vec![after]),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[16], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click([691, 72])).unwrap();
    let refused = play(&mut s, 320, Input::Click(BUILD)).unwrap_err();
    assert_eq!(
        refused.what,
        "the show of the building 16 without its piece"
    );
}

#[test]
fn on_another_players_turn_build_is_greyed_even_paid() {
    // E24 M8 T5b2c3b (`build_dialog_owner_test` 0x5D5AE2: the town's owner not the current
    // player): the hall as ever, its building's Build greyed, its click nothing.
    let f = Fixture::new();
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.wait();
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    let (_, build) = s.hall_open().unwrap();
    assert!(build.unwrap().shown.state(build::id::BUILD).disabled);
    assert_eq!(s.ask(Input::Click(BUILD)), None);
    play(&mut s, 320, Input::Click(BUILD)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, build)| build.is_some()));
}

#[test]
fn a_rampart_s_hall_dissolves_with_its_companion_in_33_ms_steps() {
    let f = Fixture::new();
    let hall = |pieces: &'static [u8], standing: &'static [u8]| {
        let after = town_of(1, pieces, standing);
        let mut s = screen(&f, (town_of(1, pieces, &[10]), vec![after]), Some(f.kit(0)));
        let mut given = facts(1, &[11], true);
        given.standing = vec![10];
        given.every_built = vec![10];
        s.give_hall(given);
        play(&mut s, 300, Input::Click(FIRST)).unwrap();
        play(&mut s, 310, Input::Click(VILLAGE)).unwrap();
        assert_eq!(s.ask(Input::Click(BUILD)), Some(Ask::Build(11)));
        play(&mut s, 320, Input::Click(BUILD)).unwrap();
        s.play(&[], 353).unwrap();
        s.display()
    };
    // The union of the hall's piece and its companion's.
    assert_eq!(
        hall(&[10, 11, 27], &[11, 27]),
        Display::Blend {
            rect: [110, 20, 260, 60],
            eighths: 1
        }
    );
    // Without the companion's piece the hall's alone, in 66 ms steps.
    assert_eq!(hall(&[10, 11], &[11]), Display::Whole);
}

/// The Vortex's counter (the third piece's) and the frames of it last drawn.
fn vortex(s: &Screen<'_>) -> (u32, Vec<u32>) {
    let frames = (s.drawn.iter())
        .filter_map(|d| match d {
            Draw::Button { def, frame, .. } if def == "d21.def" => Some(*frame),
            _ => None,
        })
        .collect();
    (s.opening.town.view.pieces[2].counter, frames)
}

#[test]
fn the_dungeon_s_fifth_guild_steps_its_vortex_on_by_ten() {
    // In both profiles: without the guild at the opening the client's counter starts at 0 too, and
    // its new facts' step into the loop leaves none for the build's.
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let f = Fixture::new();
        let after = town_of(5, &[12, 4, 21], &[12, 4, 21]);
        let mut s = screen_as(
            bugs,
            &f,
            (town_of(5, &[12, 4, 21], &[12, 3, 21]), vec![after]),
            Some(f.kit(5)),
        );
        assert_eq!(vortex(&s), (2, vec![0, 1]));
        let mut given = facts(5, &[4], true);
        given.standing = vec![3, 21];
        given.every_built = vec![0, 1, 2, 3, 21];
        s.give_hall(given);
        play(&mut s, 300, Input::Click(FIRST)).unwrap();
        play(&mut s, 310, Input::Click(GUILD)).unwrap();
        play(&mut s, 320, Input::Click(BUILD)).unwrap();
        let (counter, frames) = vortex(&s);
        assert!((12..20).contains(&counter), "{counter}");
        assert_eq!(frames, [10, counter - 1], "{bugs:?}");
    }
}

#[test]
fn the_vortex_loops_with_the_fifth_guild_from_each_load_in_the_client_s_profile_alone() {
    // MCL-Q301 (b) (the user, 2026-12-23): the counter 10 at the opening and at a switch's load,
    // the original's 0 (its first nine steps the guildless frames over frame 10).
    let standing = &[12, 4, 21];
    let f = Fixture::new();
    for (bugs, first) in [(Bugs::Original, 0), (Bugs::Fixed, 10)] {
        let mut next = town_of(5, standing, standing);
        next.place = Some(1);
        let town = town_of(5, standing, standing);
        let mut s = screen_as(bugs, &f, (town, vec![next]), None);
        assert_eq!(vortex(&s), (first + 2, vec![10, first + 1]));
        s.play(&[], 400).unwrap();
        s.switch_to(400, 1, 0).unwrap();
        assert_eq!(vortex(&s).0, first);
        s.play(&[], 550).unwrap();
        let drawn = if first == 0 { vec![10, 0] } else { vec![10] };
        assert_eq!(vortex(&s), (first + 1, drawn));
    }
}

#[test]
fn the_vortex_enters_its_loop_with_new_facts_in_the_client_s_profile_alone() {
    // The Vortex built with the guild standing: hidden from the load on, its counter kept. The
    // guild in a late answer's facts beside the Vortex: ten on.
    let f = Fixture::new();
    let whole = &[12, 4, 21];
    for (standing, bugs, kept, renewed) in [
        (&[12, 4], Bugs::Original, 0, 0),
        (&[12, 4], Bugs::Fixed, 10, 10),
        (&[12, 21], Bugs::Original, 2, 2),
        (&[12, 21], Bugs::Fixed, 2, 12),
    ] {
        let mut s = screen_as(bugs, &f, (town_of(5, whole, standing), Vec::new()), None);
        assert_eq!(vortex(&s).0, kept);
        s.renew(town_of(5, whole, whole));
        assert_eq!(vortex(&s).0, renewed);
        s.renew(town_of(5, whole, whole));
        assert_eq!(vortex(&s).0, renewed);
    }
}

#[test]
fn an_upgraded_dwelling_beside_its_base_horde_shows_the_upgraded_horde() {
    let f = Fixture::new();
    let creatures = TownCreatures {
        hordes: vec![(18, 2), (19, 9)],
        ..TownCreatures::default()
    };
    let shown = |standing: &'static [u8]| {
        let mut town = town_of(0, &[18], standing);
        town.facts.creatures = &creatures;
        let s = screen(&f, (town, Vec::new()), Some(f.kit(0)));
        [s.shown_of(39), s.shown_of(32)]
    };
    assert_eq!(shown(&[18, 32]), [19, 32]);
    assert_eq!(shown(&[32]), [39, 32]);
}

/// The Castle's screen with the Tavern buildable and paid, its building's dialog open at 310, the
/// facts after its build given.
fn tavern_open(f: &Fixture) -> Screen<'_> {
    let after = town_of(0, &[12, 5], &[12, 5]);
    let mut s = screen(
        f,
        (town_of(0, &[12, 5], &[12]), vec![after]),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    s
}

/// Enter pressed at `t` and released a millisecond later.
fn enter(s: &mut Screen<'_>, t: u32) {
    play(s, t, Input::KeyDown(Key::Return)).unwrap();
    play(s, t + 1, Input::KeyUp(Key::Return)).unwrap();
}

#[test]
fn a_build_s_visit_shows_its_boxes_and_level_ups_before_the_show() {
    // E24 M7 T7c1 (design-m7 §7.59, recorded: `hall-build-scholars`): the visit's first box over
    // the show's first draw at Build's millisecond, each level-up right after the box before it,
    // nothing drawn under them; the facts after the build, the second draw and the dissolve from
    // the last close on, no frame step there.
    let f = Fixture::new();
    let mut s = tavern_open(&f);
    let scholars = Visit::Box("scholars".to_string(), Some(Picture::Of(17, 1000)));
    s.build_visit(vec![
        scholars.clone(),
        Visit::LevelUp,
        scholars,
        Visit::LevelUp,
    ]);
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    assert!(s.hall_open().is_none() && !s.showing() && s.popup.is_some());
    let lines = at(&s, 350);
    assert_eq!(lines[0], "top town");
    assert!(lines.contains(&"top message".to_string()));
    assert!(lines.contains(&"cursor 0 0 278 501".to_string()));
    assert!(!lines.iter().any(|l| l.starts_with("shown")));
    let first = s.drawn.clone();
    assert_eq!(s.view(), &first[..]);
    assert_eq!(s.display(), Display::Whole);
    // A box's Enter: the level-up's dialog; its close the next box; the frames wait.
    enter(&mut s, 400);
    assert_eq!(s.window(), Some(Window::LevelUp));
    // The mouse moved over the Tavern's piece under the dialog (it takes the move).
    play(&mut s, 450, Input::Pointer([111, 21])).unwrap();
    s.play(&[], 500).unwrap();
    s.window_closed(500, false).unwrap();
    assert!(s.popup.is_some() && !s.showing());
    enter(&mut s, 600);
    assert_eq!(s.window(), Some(Window::LevelUp));
    s.play(&[], 700).unwrap();
    assert_eq!(s.drawn, first);
    assert!(!s.changes().contains(&416));
    // The last close: the show begun, the facts after it taken, the view drawn again unseen.
    s.window_closed(700, false).unwrap();
    assert!(s.showing() && s.window().is_none());
    let lines = at(&s, 700);
    assert!(lines.contains(&"shown 1 1".to_string()));
    assert!(!lines.iter().any(|l| l.starts_with("due")));
    assert_eq!(s.view(), &first[..]);
    assert_ne!(s.drawn, first);
    s.play(&[], 765).unwrap();
    assert_eq!(s.display(), Display::Whole);
    s.play(&[], 766).unwrap();
    let rect = [110, 20, 160, 60];
    assert_eq!(s.display(), Display::Blend { rect, eighths: 1 });
    // The flash at 700 + 528, the restore 700 ms after it.
    s.play(&[], 1228).unwrap();
    assert!(at(&s, 1228).contains(&"hovered 5".to_string()));
    s.play(&[], 1927).unwrap();
    assert!(s.showing() && s.taken() == 0);
    s.play(&[], 1928).unwrap();
    assert!(!s.showing() && s.taken() == 1);
    // No hover at the show's end: the visit's dialog took the mouse's move.
    let lines = at(&s, 1928);
    assert!(lines.contains(&"due 2078".to_string()));
    assert!(lines.contains(&"hovered -1".to_string()));
    assert!(!lines.contains(&"hovered 5".to_string()));
}

#[test]
fn a_build_s_boxes_alone_begin_the_show_at_the_last_close_without_a_hover() {
    // E24 M7 T7c1 (recorded: `hall-build-stables`, the garrison hero's box then the visitor's):
    // at the last box's close the arrow back at the mouse and the show begun, no hover.
    let f = Fixture::new();
    let mut s = tavern_open(&f);
    let stables = Visit::Box("stables".to_string(), None);
    s.build_visit(vec![stables.clone(), stables]);
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    let status = s.status.clone();
    enter(&mut s, 400);
    assert!(s.popup.is_some() && !s.showing());
    enter(&mut s, 500);
    assert!(s.popup.is_none() && s.showing());
    assert_eq!(
        at(&s, 501),
        [
            "top town",
            "cursor 1 0 278 501",
            "shown 1 1",
            "counters 2 1"
        ]
    );
    assert_eq!(s.status, status);
    s.play(&[], 567).unwrap();
    assert!(matches!(s.display(), Display::Blend { eighths: 1, .. }));
    // A build without a visit given after it shows at once again (the steps are the build's).
    assert!(s.build_visit.is_empty());
}

#[test]
fn the_screen_s_end_drops_a_show_waiting_for_its_visit() {
    let f = Fixture::new();
    let mut s = tavern_open(&f);
    s.build_visit(vec![Visit::Box("stables".to_string(), None)]);
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    s.cancel();
    assert_eq!(s.closed, Some(351));
    assert!(s.built.is_none() && !s.showing());
}

#[test]
fn the_hall_s_buttons_report_their_press_sample_a_greyed_build_none() {
    // E24 M7 T8b (`h3_ui::press`; since T9 at the mouse's own press, `super::super::held`): the
    // hall's Exit its `button.wav`; over a building's dialog a greyed Build none, Cancel its own; under a
    // right press's popup none; by their keys once per key down.
    let f = Fixture::new();
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), Vec::new()),
        Some(f.kit(0)),
    );
    s.give_hall(facts(0, &[5], false));
    play(&mut s, 300, Input::Click(FIRST)).unwrap();
    // A press that puts a button down, released away from it.
    let down = |s: &mut Screen<'_>, t: u32, point: [i32; 2]| {
        play(s, t, Input::Press(point)).unwrap();
        let down = s.pressed().is_some();
        play(s, t + 1, Input::Release(BACKGROUND)).unwrap();
        down
    };
    assert!(down(&mut s, 301, EXIT) && !down(&mut s, 303, BACKGROUND));
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 310, Input::Click(TAVERN)).unwrap();
    assert!(!down(&mut s, 311, BUILD) && down(&mut s, 313, CANCEL));
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 320, Input::KeyDown(Key::Return)).unwrap();
    assert!(s.sounds().is_empty());
    play(&mut s, 330, Input::KeyDown(Key::Escape)).unwrap();
    play(&mut s, 335, Input::KeyDown(Key::Escape)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 340, Input::KeyUp(Key::Escape)).unwrap();
    play(&mut s, 350, Input::RightPress(TAVERN)).unwrap();
    assert!(!down(&mut s, 351, CANCEL) && !down(&mut s, 353, EXIT) && s.hall_held());
    play(&mut s, 360, Input::RightRelease(TAVERN)).unwrap();
    play(&mut s, 370, Input::KeyDown(Key::Escape)).unwrap();
    play(&mut s, 375, Input::KeyDown(Key::Escape)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
}

#[test]
fn a_build_s_show_plays_buildtwn_as_its_dissolve_begins() {
    // E24 M7 T8b (`town_screen_show_build` 0x5D6D35: `buildtwn.82M` after the second draw, before
    // the dissolve): at Build's click without a visit; with one, at its last close, not before.
    let f = Fixture::new();
    let mut s = tavern_open(&f);
    assert!(s.sounds().is_empty());
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    assert!(s.showing());
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE, BUILD_SAMPLE]);
    s.play(&[], 1578).unwrap();
    assert!(!s.showing() && s.sounds().is_empty());
    let mut s = tavern_open(&f);
    s.build_visit(vec![Visit::Box("stables".to_string(), None)]);
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 400, Input::KeyDown(Key::Return)).unwrap();
    assert_eq!(s.sounds(), [h3_ui::press::SAMPLE]);
    play(&mut s, 401, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.showing());
    assert_eq!(s.sounds(), [BUILD_SAMPLE]);
}

#[test]
fn a_build_s_show_is_due_at_each_dissolve_step_then_each_flash_step() {
    // E24 M7 T8b (K2, `Screen::show_due` through `Screen::next_due`): from Build's click at 350
    // the dissolve's eight steps 66 ms apart, then the flash's seven 100 ms apart (its last the
    // restore), each played with no input until the show ends; a late play's next the step after
    // it.
    let f = Fixture::new();
    let mut s = tavern_open(&f);
    assert_eq!(s.show_due(350), None, "no show");
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    let mut dues = Vec::new();
    while s.showing() && dues.len() < 40 {
        let due = s.next_due().unwrap();
        s.play(&[], due).unwrap();
        dues.push(due);
    }
    let dissolve = (1..=8).map(|k| 350 + 66 * k);
    let flash = (1..=7).map(|k| 350 + 528 + 100 * k);
    assert_eq!(dues, dissolve.chain(flash).collect::<Vec<u32>>());
    let mut s = tavern_open(&f);
    play(&mut s, 350, Input::Click(BUILD)).unwrap();
    s.play(&[], 400).unwrap();
    assert_eq!(s.next_due(), Some(416));
    s.play(&[], 900).unwrap();
    assert_eq!(s.next_due(), Some(978));
}

#[test]
fn a_build_s_show_waits_for_its_sample_s_end() {
    // E24 M7 T9 (`wait_for_sample` 0x5D6E6A after the flash; at most 4 s from there): the flash's
    // own end drawn at its time, the building still the hovered one in the outline's own colour,
    // then nothing until the sample's end, the show's end there; a sample shorter than the show
    // (0: silent, the recordings) waits for nothing.
    let f = Fixture::new();
    let ends = |lasts: u32| {
        let mut s = tavern_open(&f);
        s.sample_heard((lasts > 0).then_some(lasts));
        play(&mut s, 350, Input::Click(BUILD)).unwrap();
        s.play(&[], 1578).unwrap();
        assert_eq!(s.flash, None);
        assert_eq!(
            (s.showing(), s.hovered),
            (lasts > 1228, (lasts > 1228).then_some(5))
        );
        if s.showing() {
            assert_eq!(s.changes().last(), Some(&1578));
            assert_eq!(s.taken(), 0);
        }
        let end = s.frees_at();
        while s.showing() {
            let due = s.next_due().unwrap();
            s.play(&[], due - 1).unwrap();
            assert!(s.showing());
            s.play(&[], due).unwrap();
        }
        assert_eq!((s.taken(), s.hovered), (1, None));
        assert_eq!(s.changes().last(), Some(&s.now()));
        assert!(end.is_none_or(|end| end == s.now()));
        s.now()
    };
    assert_eq!(ends(0), 1578);
    assert_eq!(ends(1000), 1578);
    assert_eq!(ends(2400), 2750);
    assert_eq!(ends(60_000), 5578);
}

#[test]
fn a_tavern_s_hire_waits_for_its_sample_s_end() {
    // E24 M7 T9 (`wait_for_sample` 0x5D843C after the dissolve): the new bar whole at the
    // dissolve's end, the click's end at the sample's.
    let f = Fixture::new();
    let mut s = tavern_town(&f, 0, false);
    s.sample_heard(Some(2_400));
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    play(&mut s, 1700, Input::Release([522, 430])).unwrap();
    s.window_closed(1700, true).unwrap();
    s.play(&[], 1964).unwrap();
    assert!(s.showing() && s.changes().contains(&1964));
    assert_eq!(s.next_due(), Some(4100));
    s.play(&[], 4099).unwrap();
    assert!(s.showing());
    s.play(&[], 4100).unwrap();
    assert!(!s.showing());
}

#[test]
fn the_hall_s_buttons_follow_the_mouse_that_holds_them() {
    // E24 M7 T9 (recorded, `hold-hall`): the hall and a slot's dialog at the press; Cancel and
    // Build held off, on and released off nothing; Build asked at its release over it, one refused
    // up again ([`Screen::let_go`]), by its key too; the hall's Exit by its click.
    let f = Fixture::new();
    let after = town_of(0, &[12, 5], &[12, 5]);
    let mut s = screen(
        &f,
        (town_of(0, &[12, 5], &[12]), vec![after]),
        Some(f.kit(0)),
    );
    assert_eq!(s.ask(Input::Press(FIRST)), Some(Ask::Hall));
    s.give_hall(facts(0, &[5], true));
    play(&mut s, 300, Input::Press(FIRST)).unwrap();
    assert!(s.hall_open().is_some());
    play(&mut s, 310, Input::Release(FIRST)).unwrap();
    play(&mut s, 320, Input::Press(TAVERN)).unwrap();
    play(&mut s, 330, Input::Release(TAVERN)).unwrap();
    let down = |s: &Screen<'_>, id: u16| {
        s.hall_open()
            .and_then(|(_, build)| build)
            .is_some_and(|b| b.shown.state(id).pressed)
    };
    play(&mut s, 340, Input::Press(CANCEL)).unwrap();
    assert!(down(&s, build::id::CANCEL) && s.next_due().is_none());
    play(&mut s, 350, Input::Pointer(BUILD)).unwrap();
    assert!(!down(&s, build::id::CANCEL) && !down(&s, build::id::BUILD));
    play(&mut s, 360, Input::Pointer(CANCEL)).unwrap();
    assert!(down(&s, build::id::CANCEL));
    play(&mut s, 370, Input::Release(BUILD)).unwrap();
    assert!(!down(&s, build::id::CANCEL) && s.hall_open().is_some_and(|(_, b)| b.is_some()));
    // Build's click refused by the engine: the button up, the dialog kept; its key's likewise.
    play(&mut s, 380, Input::Press(BUILD)).unwrap();
    assert_eq!(s.ask(Input::Release(CANCEL)), None);
    assert_eq!(s.ask(Input::Release(BUILD)), Some(Ask::Build(5)));
    s.let_go(385);
    assert!(!down(&s, build::id::BUILD) && s.held.is_none() && s.hall_open().is_some());
    play(&mut s, 390, Input::KeyDown(Key::Return)).unwrap();
    assert!(down(&s, build::id::BUILD));
    s.let_go(395);
    assert!(!down(&s, build::id::BUILD));
    s.let_go(396);
    assert_eq!(s.changes().last(), Some(&395), "nothing held");
    play(&mut s, 400, Input::KeyUp(Key::Return)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, b)| b.is_some()));
    play(&mut s, 410, Input::Press(CANCEL)).unwrap();
    play(&mut s, 420, Input::Release(CANCEL)).unwrap();
    assert!(s.hall_open().is_some_and(|(_, b)| b.is_none()));
    // The hall's Exit.
    let exit = |s: &Screen<'_>| {
        s.hall_open()
            .is_some_and(|(hall, _)| hall.shown.state(hall::id::EXIT).pressed)
    };
    play(&mut s, 430, Input::Press(EXIT)).unwrap();
    assert!(exit(&s));
    play(&mut s, 440, Input::Pointer(BACKGROUND)).unwrap();
    assert!(!exit(&s));
    play(&mut s, 450, Input::Release(EXIT)).unwrap();
    assert!(s.hall_open().is_none());
}

/// The windows' art of the fixture's layout (E24 M7 T6e1: a Shipyard's click asks with it).
fn windows(f: &Fixture) -> WindowKit<'_> {
    WindowKit {
        fort: &f.layout.fort,
        guild: &f.layout.guild,
        icons: "hallcstl.def",
        kingdom: &f.layout.kingdom_bar,
        smith: &f.layout.smith,
        transformer: &f.layout.transformer,
        creature_frame: f.layout.creature_frame,
    }
}

/// A Castle with its Shipyard (the first piece) and the ship's piece, the ship standing in the
/// facts after it, with the hall's art when `hall`, played to 299.
fn shipyard(f: &Fixture, hall: bool) -> Screen<'_> {
    let mut screen = Screen::open(Opening {
        town: town_of(0, &[6, 20], &[6]),
        after: vec![town_of(0, &[6, 20], &[6, 20])],
        outlines: true,
        pointer: [233, 470],
        poll_ms: 33,
        bugs: Bugs::Original,
        panel: &f.panel,
        bar: &f.bar,
        towns: 1,
        music: false,
        texts: &f.texts,
        hall: hall.then(|| f.kit(0)),
        windows: Some(windows(f)),
    });
    screen.play(&[], 299).unwrap();
    screen
}

/// Whether Exit is drawn disabled now.
fn exit_disabled(screen: &Screen<'_>) -> bool {
    let mut shown = h3_ui::ui::Shown::default();
    screen.over(&mut shown);
    shown.states.get(&id::EXIT).is_some_and(|s| s.disabled)
}

#[test]
fn the_shipyard_s_dialog_steps_on_the_town_s_deadline_and_its_cancel_hovers_by_a_click_alone() {
    // E24 M7 T6e1 (design-m7 §7.65, recorded `shipyard-poor`, `shipyard-build`): the host's
    // dialog, the deadline kept at its opening and moved on by 100 ms, Exit set aside.
    let f = Fixture::new();
    let mut s = shipyard(&f, true);
    assert_eq!(s.ask(Input::Click(FIRST)), Some(Ask::Shipyard));
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    assert_eq!(s.window(), Some(Window::Shipyard));
    assert!(at(&s, 400).contains(&"top boat".to_string()));
    assert!(exit_disabled(&s));
    let due = s.deadline();
    assert_eq!(s.next_due(), Some(due));
    s.play(&[], due).unwrap();
    assert_eq!(s.deadline(), due + 100);
    // Escape's release closes it: the town again, no hover, no step before the deadline.
    play(&mut s, due + 5, Input::Pointer([700, 300])).unwrap();
    play(&mut s, due + 10, Input::KeyUp(Key::Escape)).unwrap();
    s.window_closed(due + 10, false).unwrap();
    assert_eq!(at(&s, due + 10), ["top town"]);
    assert_eq!(s.seen, FIRST, "no hover");
    assert!(!exit_disabled(&s));
    // Again, closed by a click away from the piece: the hover where the mouse moved.
    play(&mut s, due + 20, Input::Click(FIRST)).unwrap();
    play(&mut s, due + 30, Input::Click([700, 300])).unwrap();
    s.window_closed(due + 30, false).unwrap();
    assert_eq!(s.seen, [700, 300], "hovered there");
}

#[test]
fn the_shipyard_s_build_shows_the_ship_with_exit_set_aside_until_its_end() {
    let f = Fixture::new();
    let mut s = shipyard(&f, true);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    s.window_closed(400, true).unwrap();
    assert!(s.shows() && s.ship_shows() && exit_disabled(&s));
    assert!(at(&s, 400).contains(&"item 30720 14 4".to_string()));
    assert!(at(&s, 400).contains(&"shown 1 1".to_string()));
    assert_eq!(s.started.last().map(String::as_str), Some(BUILD_SAMPLE));
    s.play(&[], 2000).unwrap();
    assert!(!s.shows() && !exit_disabled(&s));
    let back = (s.lines().iter()).filter(|(_, kind, value)| kind == "item 30720" && value == "6 4");
    assert_eq!(back.count(), 1);
    // Without the hall's art the ship's show is not modelled.
    let mut s = shipyard(&f, false);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    assert!(s.window_closed(400, true).is_err());
}

/// A town of `faction` with its Tavern (the first piece) and its building 22 (the second), no hero
/// in it, the facts after a hire given unless `bare` (the hired hero the visitor), played to 299.
fn tavern_town(f: &Fixture, faction: u8, bare: bool) -> Screen<'_> {
    let mut hired = town_of(faction, &[5, 22], &[5, 22]);
    hired.facts.visitor.hero = Some("Hired");
    let mut screen = Screen::open(Opening {
        town: town_of(faction, &[5, 22], &[5, 22]),
        after: if bare { Vec::new() } else { vec![hired] },
        outlines: true,
        pointer: [233, 470],
        poll_ms: 33,
        bugs: Bugs::Original,
        panel: &f.panel,
        bar: &f.bar,
        towns: 1,
        music: false,
        texts: &f.texts,
        hall: None,
        windows: Some(windows(f)),
    });
    screen.play(&[], 299).unwrap();
    screen
}

/// The second piece's point.
const SECOND: [i32; 2] = [111, 21];

#[test]
fn the_tavern_and_a_castle_s_brotherhood_open_the_tavern_dialog() {
    // E24 M7 T6e2 (design-m7 §7.69: building 5's case 0x5D36A3, building 22's Castle case
    // 0x5D3B5C): every faction's Tavern, the Castle's 22 alone.
    let f = Fixture::new();
    let s = tavern_town(&f, 0, false);
    assert_eq!(s.ask(Input::Click(FIRST)), Some(Ask::Tavern));
    assert_eq!(s.ask(Input::Click(SECOND)), Some(Ask::Tavern));
    let s = tavern_town(&f, 1, false);
    assert_eq!(s.ask(Input::Click(FIRST)), Some(Ask::Tavern));
    assert_ne!(s.ask(Input::Click(SECOND)), Some(Ask::Tavern));
}

#[test]
fn the_tavern_s_dialog_holds_the_screen_and_its_cancel_draws_the_view_again() {
    // E24 M7 T6e2 (recorded `tavern-visitor`): no tick under it (its clip the host's), what shows
    // over it the host's; at Cancel's click the case's refresh (the view drawn again), the hover
    // where the mouse moved, the overdue steps.
    let f = Fixture::new();
    let mut s = tavern_town(&f, 0, false);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    assert_eq!(s.window(), Some(Window::Tavern));
    assert!(at(&s, 400).contains(&"top tavern".to_string()));
    assert_eq!(s.next_due(), None);
    let due = s.deadline();
    s.play(&[], 700).unwrap();
    assert_eq!(s.deadline(), due, "its deadline kept");
    s.window_top(700, "hero");
    assert!(at(&s, 700).contains(&"top hero".to_string()));
    s.window_top(750, "tavern");
    let counters = |s: &Screen<'_>| {
        (s.lines().iter())
            .filter(|(_, kind, _)| kind == "counters")
            .count()
    };
    let before = counters(&s);
    play(&mut s, 790, Input::Pointer([700, 300])).unwrap();
    play(&mut s, 800, Input::Release([700, 300])).unwrap();
    s.window_closed(800, false).unwrap();
    assert!(at(&s, 800).contains(&"top town".to_string()));
    assert_eq!(s.seen, [700, 300], "hovered there");
    assert!(s.deadline() > 800);
    assert!(counters(&s) > before, "the view drawn again");
    assert!(!s.shows(), "no hire");
}

#[test]
fn a_tavern_s_hire_dissolves_the_lower_bar_in_33_ms_steps_then_hovers_and_steps() {
    // E24 M7 T6e2 (recorded `tavern-hire`: Recruit at 1 700, the dissolve's steps 1 733 to 1 931,
    // the new bar, the hover and the overdue steps at 1 964): the panel the facts after it from
    // the first step, `buildtwn` as it begins.
    let f = Fixture::new();
    let mut s = tavern_town(&f, 0, false);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    play(&mut s, 1690, Input::Pointer([522, 430])).unwrap();
    play(&mut s, 1700, Input::Release([522, 430])).unwrap();
    s.window_closed(1700, true).unwrap();
    assert!(s.shows() && s.showing());
    assert_eq!(s.started.last().map(String::as_str), Some(BUILD_SAMPLE));
    assert_eq!((s.taken(), s.display()), (0, Display::Whole));
    assert_eq!(s.next_due(), Some(1733));
    s.play(&[], 1733).unwrap();
    let blend = |eighths| Display::Blend {
        rect: [241, 483, 735, 547],
        eighths,
    };
    assert_eq!((s.taken(), s.display()), (1, blend(1)));
    s.play(&[], 1931).unwrap();
    assert_eq!(s.display(), blend(7));
    assert_eq!(s.next_due(), Some(1964));
    s.play(&[], 1964).unwrap();
    assert!(!s.shows());
    assert_eq!((s.taken(), s.display()), (1, Display::Whole));
    assert_eq!(s.seen, [522, 430], "hovered there");
    assert!(s.deadline() > 1964);
    // Recruit by its key (Enter): no hover at the end.
    let mut s = tavern_town(&f, 0, false);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    play(&mut s, 690, Input::Pointer([522, 430])).unwrap();
    play(&mut s, 700, Input::KeyUp(Key::Return)).unwrap();
    s.window_closed(700, true).unwrap();
    s.play(&[], 964).unwrap();
    assert!(!s.shows());
    assert_eq!(s.seen, FIRST, "no hover");
    // Without the facts after it the hire is not modelled.
    let mut s = tavern_town(&f, 0, true);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    assert!(s.window_closed(400, true).is_err());
}

#[test]
fn a_hired_hero_s_visit_shows_its_boxes_after_the_dissolve() {
    // E24 M7 T6e2 (`town_tavern_click`'s `town_visit_buildings` 0x5D846C; recorded,
    // `tavern-hire-visit`): the host's visit's steps after the dissolve's end.
    let f = Fixture::new();
    let mut s = tavern_town(&f, 0, false);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    s.build_visit(vec![Visit::Box("stables".to_string(), None)]);
    s.play(&[], 500).unwrap();
    s.window_closed(500, true).unwrap();
    s.play(&[], 763).unwrap();
    assert!(s.popup.is_none());
    s.play(&[], 764).unwrap();
    assert!(s.popup.is_some(), "the visit's box");
}

#[test]
fn a_hired_hero_s_visit_ends_with_the_click_s_refresh_and_no_hover() {
    // T6E-8 (`town_screen_proc`'s `town_screen_refresh` 0x5D36AA after `town_tavern_click`): at the
    // last step's close the view drawn again and the overdue steps run, the mouse's moves the
    // visit's; after a box and after a level-up's dialog alike.
    let f = Fixture::new();
    let box_ = || Visit::Box("scholars".to_string(), None);
    for steps in [vec![box_()], vec![box_(), Visit::LevelUp]] {
        let mut s = tavern_town(&f, 0, false);
        play(&mut s, 400, Input::Click(FIRST)).unwrap();
        s.build_visit(steps.clone());
        play(&mut s, 490, Input::Pointer([522, 430])).unwrap();
        play(&mut s, 500, Input::Release([522, 430])).unwrap();
        s.window_closed(500, true).unwrap();
        s.play(&[], 764).unwrap();
        let counters = |s: &Screen<'_>| -> Vec<u32> {
            s.opening
                .town
                .view
                .pieces
                .iter()
                .map(|p| p.counter)
                .collect()
        };
        let (before, status) = (counters(&s), s.status.clone());
        play(&mut s, 900, Input::KeyDown(Key::Return)).unwrap();
        play(&mut s, 910, Input::KeyUp(Key::Return)).unwrap();
        let end = if steps.len() == 2 {
            assert_eq!(s.window(), Some(Window::LevelUp));
            assert_eq!(counters(&s), before, "no refresh between the steps");
            s.play(&[], 1000).unwrap();
            s.window_closed(1000, false).unwrap();
            1000
        } else {
            910
        };
        assert!(s.popup.is_none() && s.window().is_none());
        assert_ne!(counters(&s), before, "the refresh");
        assert_eq!(s.changes().last(), Some(&end));
        assert!(s.deadline() > end, "the overdue steps run");
        assert_eq!(s.status, status, "no hover");
        assert_eq!(s.seen, s.pointer);
    }
}

#[test]
fn a_tavern_s_hire_ends_the_split_mode_and_keeps_the_selection() {
    // T6E-2 (`town_tavern_click`: +0x1C4 cleared at 0x5D83DE, +0x12C and +0x130 not written).
    let f = Fixture::new();
    let mut s = tavern_town(&f, 0, false);
    play(&mut s, 400, Input::Click(FIRST)).unwrap();
    s.selected = Some((Bar::Upper, 2));
    s.split = true;
    s.play(&[], 500).unwrap();
    s.window_closed(500, true).unwrap();
    assert!(!s.split);
    assert_eq!(s.selected, Some((Bar::Upper, 2)));
    assert_eq!(at(&s, 500).last(), Some(&"split 0".to_string()));
}
