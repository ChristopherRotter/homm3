//! `h3_map_view::recruit` (E24 M6 T2a, `docs/epics/E24-design-m6.md` §6.4): the map's recruit
//! dialog of the engine's open hire, on a game the engine builds on a writer's map with the
//! repository's packs and the committed asset tables (no original data, an invented pack): its
//! cards, the treasury, read-only by the source's owner, and the dialog open.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::Sources;
use h3_map_view::engine;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::recruit;
use h3_map_view::recruit::{After, Answer, Child, Kit, Opening};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    Amount, Decision, GameManifest, GameObservation, Hire, HireCreature, HireSeen, HireTarget,
    MapIdentity, Pos,
};
use h3_protocol::wire::game::{
    Answer as WireAnswer, GameCommand, GameReject, HireAnswer, HireReject,
};
use h3_render::Bugs;
use h3_ui::edit::{BACKSPACE, Caret, ESCAPE, RETURN, Scan};
use h3_ui::message::MessageBox;
use h3_ui::recruit::{CANCEL, CARDS, COST_LABEL, MAX, RECRUIT, STATUS, TITLE};
use h3_ui::stats::{Hints, Memory, Modal};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;
use h3_view::tables::{self, Tables};

/// Red's hero on a grass map, Blue's far off with its town in Red's sight.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2 }, { at = [30, 30], owner = 1, class = 9 }]
towns = [{ at = [16, 12], faction = 0, owner = 1, buildings = "fort" }]
view = [0, 0, 0]
"#;

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The battle's committed asset tables, Complete's.
fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let files: Vec<_> = ["base", "ab", "sod"]
            .iter()
            .map(|id| {
                let text = std::fs::read_to_string(dir.join(format!("{id}.toml"))).unwrap();
                tables::parse(&text).unwrap()
            })
            .collect();
        tables::load(&files, "sod").unwrap()
    })
}

/// An invented pack: each creature's names by its number and the dialog's texts.
fn catalogue() -> Catalogue {
    let mut names = String::new();
    for n in 0..150 {
        let comma = if n == 0 { "" } else { ", " };
        write!(
            names,
            r#"{comma}"{n}_one": "one {n}", "{n}_other": "many {n}""#
        )
        .unwrap();
    }
    let json = format!(
        r#"{{ "creature": {{ {names} }},
        "map": {{ "recruit": {{ "title": "{{{{recruit}}}} {{{{creature}}}}", "recruit": "Hire",
            "cost": "Cost", "available": "Here", "total": "Total",
            "no-room": "No room for the {{{{creature}}}}", "no-room-garrison": "Garrison full",
            "hint": {{ "max": "Most", "recruit": "Buy", "cancel": "Leave" }} }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The castle's template (the original's `Objects.txt` line, as `tests/engine.rs`' own).
fn templates() -> Vec<ObjectTemplate> {
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    vec![ObjectTemplate::from_objects_txt(castle).unwrap()]
}

/// Red's first observation and the game's manifest on [`MAP`].
fn game() -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    (
        observe(&state, rules, Viewer::Player(PlayerId::new(0))),
        manifest(rules, identity),
    )
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

fn creature(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

/// A creature sold: `count` of `key` for `gold` and gems.
fn sold(key: &str, count: u32, gold: u32, gems: u32) -> HireCreature {
    let mut cost = vec![Amount {
        resource: 6,
        amount: gold,
    }];
    if gems > 0 {
        cost.push(Amount {
            resource: 5,
            amount: gems,
        });
    }
    // A resource past the seven is no cost the dialog shows.
    cost.push(Amount {
        resource: 9,
        amount: 1,
    });
    HireCreature {
        creature: creature(key),
        count,
        cost,
    }
}

/// `view` with its hire open from `source`, selling `creatures`.
fn hiring(view: &mut GameObservation, source: HireSeen, creatures: Vec<HireCreature>) {
    let hero = view.hero_list[0];
    view.decision = Some(Decision::Hire {
        hire: Hire {
            target: HireTarget::Hero { hero },
            source,
            creatures,
        },
    });
}

/// A dwelling on the map that the view does not hold.
fn nowhere() -> HireSeen {
    HireSeen::Object {
        object_type: 9999,
        anchor: Pos {
            x: 1,
            y: 1,
            level: 0,
        },
    }
}

#[test]
fn it_shows_a_card_per_creature_and_the_treasury() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    assert_eq!(recruit::hire(&view), None);
    hiring(
        &mut view,
        nowhere(),
        vec![
            sold("base:pikeman", 14, 60, 0),
            sold("base:angel", 1, 3_000, 1),
        ],
    );
    let hire = recruit::hire(&view).unwrap().clone();
    let r = recruit::of(&sources, &view, &hire).unwrap();
    assert_eq!(r.cards.len(), 2);
    let pikemen = &r.cards[0];
    assert_eq!(pikemen.title, "Hire many 0");
    assert_eq!(pikemen.def, tables().creatures["base:pikeman"].def);
    assert_eq!((pikemen.town, pikemen.count), (Some(0), 14));
    assert_eq!(pikemen.cost, [0, 0, 0, 0, 0, 0, 60]);
    assert_eq!(r.cards[1].cost, [0, 0, 0, 0, 0, 1, 3_000]);
    // One to hire: the offer's the plural (MCL-Q200: no stack's count).
    assert_eq!(
        (r.cards[1].title.as_str(), r.cards[1].count),
        ("Hire many 12", 1)
    );
    let treasury: Vec<u32> = view.treasury.iter().copied().take(7).collect();
    assert_eq!(r.resources.to_vec(), treasury);
    // A dwelling the view does not show is nobody's: not read-only.
    assert!(!r.read_only);
    // A creature the tables lack: none.
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 1, 60, 0)]);
    let mut hire = recruit::hire(&view).unwrap().clone();
    hire.creatures[0].creature = 9999;
    assert_eq!(recruit::of(&sources, &view, &hire), None);
    // The tables lack its key; the rules lack the creature.
    let pikeman = creature("base:pikeman");
    let mut odd = manifest.clone();
    odd.keys.creatures[usize::from(pikeman)] = String::from("none:such");
    let beyond = u16::try_from(odd.keys.creatures.len()).unwrap();
    odd.keys.creatures.push(String::from("base:pikeman"));
    let sources = Sources {
        manifest: &odd,
        ..sources
    };
    for raw in [pikeman, beyond] {
        hire.creatures[0].creature = raw;
        assert_eq!(recruit::of(&sources, &view, &hire), None);
    }
}

#[test]
fn another_players_source_is_read_only() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let town = view.towns.first().expect("Blue's town in sight");
    assert_eq!(town.owner, Some(1));
    let id = town.town;
    let object = view
        .adventure
        .objects
        .iter()
        .find(|o| o.town == Some(id))
        .unwrap();
    let by_object = HireSeen::Object {
        object_type: object.object_type,
        anchor: object.anchor,
    };
    for source in [
        HireSeen::Town { town: id, index: 0 },
        HireSeen::Portal { town: id },
        by_object,
    ] {
        hiring(&mut view, source, vec![sold("base:pikeman", 4, 60, 0)]);
        let hire = recruit::hire(&view).unwrap().clone();
        assert!(recruit::of(&sources, &view, &hire).unwrap().read_only);
    }
    // A town the view does not hold: nobody's.
    hiring(
        &mut view,
        HireSeen::Town {
            town: id + 50,
            index: 0,
        },
        vec![sold("base:pikeman", 4, 60, 0)],
    );
    let hire = recruit::hire(&view).unwrap().clone();
    assert!(!recruit::of(&sources, &view, &hire).unwrap().read_only);
}

#[test]
fn it_opens_on_the_engines_hire() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    assert!(
        recruit::open(
            &sources,
            &view,
            (&layout.recruit, 0),
            Memory::new(Bugs::Original)
        )
        .is_none()
    );
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 14, 60, 0)]);
    let open = recruit::open(
        &sources,
        &view,
        (&layout.recruit, 0),
        Memory::new(Bugs::Original),
    )
    .unwrap();
    assert_eq!(open.hire, *recruit::hire(&view).unwrap());
    let shown = &open.dialog.window.message.shown;
    assert_eq!(shown.texts[&TITLE], "Hire many 0");
    assert_eq!(shown.texts[&COST_LABEL], "Cost");
    assert_eq!(shown.texts[&STATUS], "");
    assert_eq!(open.dialog.most(), 14);
    // A creature the tables lack: none.
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 1, 60, 0)]);
    if let Some(Decision::Hire { hire }) = view.decision.as_mut() {
        hire.creatures[0].creature = 9999;
    }
    assert!(
        recruit::open(
            &sources,
            &view,
            (&layout.recruit, 0),
            Memory::new(Bugs::Original)
        )
        .is_none()
    );
}

#[test]
fn on_another_players_turn_its_own_towns_hire_is_read_only() {
    // E24 M8 T5b2c3b (design-m8 §8.25): no decision open, the host's hire of the viewer's own
    // town laid out read-only (Recruit, Max and the bar disabled, as `recruit_dialog_show` and
    // `recruit_dialog_select` in a network game for a player not human at this machine).
    let (view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    assert_eq!(recruit::hire(&view), None);
    let mut hire = Hire {
        target: HireTarget::Garrison { town: 0 },
        source: nowhere(),
        creatures: vec![sold("base:pikeman", 14, 60, 0)],
    };
    let waiting = |hire: &Hire| {
        recruit::open_waiting(
            &sources,
            (&view, hire),
            (&layout.recruit, 0),
            Memory::new(Bugs::Original),
        )
    };
    let open = waiting(&hire).unwrap();
    assert_eq!(open.hire, hire);
    let shown = &open.dialog.window.message.shown;
    assert_eq!(shown.texts[&TITLE], "Hire many 0");
    assert!([RECRUIT, MAX].iter().all(|id| shown.states[id].disabled));
    // A creature the tables lack: none.
    hire.creatures[0].creature = 9999;
    assert!(waiting(&hire).is_none());
}

/// A font of blank glyphs (the boxes' layout reads widths alone).
fn font() -> Font {
    Font {
        height: 16,
        y_offset: 0,
        glyphs: vec![
            Glyph {
                left: 0,
                width: 8,
                right: 0,
                pixels: Vec::new(),
            };
            256
        ],
    }
}

/// The centre of item `id` of `message` on the screen.
fn centre(message: &MessageBox, id: u16) -> [i32; 2] {
    let [px, py] = message.dialog.place;
    let ([x, y], [w, h]) = message.dialog.item(id).and_then(Item::area).unwrap();
    [px + x + w / 2, py + y + h / 2]
}

/// A press and a release at `point`, the mouse moved there first: the press's answer when it
/// asks its host, else the release's.
fn click(open: &mut recruit::Open, point: [i32; 2]) -> Answer {
    open.moved(point);
    let pressed = open.press(point);
    if !matches!(pressed, Answer::Nothing | Answer::Changed) {
        return pressed;
    }
    open.release()
}

fn answered(answer: HireAnswer) -> Answer {
    Answer::Command(GameCommand::Answer {
        answer: WireAnswer::Hire { answer },
    })
}

#[test]
fn its_answers_are_the_engine_s_and_the_view_after_them_shows_or_closes_it() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    let two = vec![
        sold("base:pikeman", 14, 60, 0),
        sold("base:archer", 7, 100, 0),
    ];
    hiring(&mut view, nowhere(), two.clone());
    let memory = Memory::new(Bugs::Fixed);
    let mut open = recruit::open(&sources, &view, (&layout.recruit, 0), memory).unwrap();
    let window = |open: &recruit::Open| open.dialog.window.message.clone();
    // Cancel: the close; Escape too.
    let cancel = centre(&window(&open), CANCEL);
    assert_eq!(click(&mut open, cancel), answered(HireAnswer::Close {}));
    let escape = Scan::plain(ESCAPE);
    assert_eq!(open.key(escape, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), answered(HireAnswer::Close {}));
    // Max, then Recruit: the card's creature bought by the amount.
    let max_at = centre(&window(&open), MAX);
    assert_eq!(click(&mut open, max_at), Answer::Changed);
    let buy = answered(HireAnswer::Buy {
        creature: creature("base:pikeman"),
        amount: 14,
    });
    let recruit_at = centre(&window(&open), RECRUIT);
    assert_eq!(click(&mut open, recruit_at), buy);
    // The engine's no-room refusal: its box asked, the dialog as it was.
    let no_room = format!(
        "{:?}",
        GameReject::Hire {
            error: HireReject::NoRoom {}
        }
    );
    assert!(recruit::no_room(&no_room) && !recruit::no_room("CannotPay {}"));
    assert_eq!(open.after(&sources, &view, Some(&no_room)), After::NoRoom);
    assert_eq!(open.dialog.amount(), 14);
    // Another refusal: shown as it is.
    assert_eq!(
        open.after(&sources, &view, Some("CannotPay {}")),
        After::Shown
    );
    assert_eq!(open.dialog.amount(), 14);
    // Taken with the hire still open (a source of several): the counts and the treasury again.
    let mut after = two.clone();
    after[0].count = 0;
    hiring(&mut view, nowhere(), after);
    assert_eq!(open.after(&sources, &view, None), After::Shown);
    assert_eq!((open.dialog.amount(), open.dialog.most()), (0, 0));
    assert_eq!(open.hire.creatures[0].count, 0);
    // The hire closed: closed.
    view.decision = None;
    assert_eq!(open.after(&sources, &view, None), After::Closed);
    // Typed and the edit's own keys reach the dialog.
    hiring(&mut view, nowhere(), two);
    let memory = Memory::new(Bugs::Fixed);
    let mut open = recruit::open(&sources, &view, (&layout.recruit, 0), memory).unwrap();
    let amount = centre(&window(&open), h3_ui::recruit::AMOUNT);
    assert_eq!(open.press(amount), Answer::Changed);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.typed('3'), Answer::Changed);
    assert_eq!(open.caret_key(Caret::End), Answer::Changed);
    assert_eq!(open.dialog.amount(), 3);
    assert_eq!(recruit::status(&open), "");
}

#[test]
fn its_windows_take_every_input_until_they_close() {
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    hiring(
        &mut view,
        nowhere(),
        vec![
            sold("base:pikeman", 14, 60, 0),
            sold("base:archer", 7, 100, 0),
        ],
    );
    let memory = Memory::new(Bugs::Fixed);
    let mut open = recruit::open(&sources, &view, (&layout.recruit, 0), memory).unwrap();
    let font = font();
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        message: &layout.message,
        fonts: (&font, &font),
        player: 0,
    };
    let card = |open: &recruit::Open, k: u16| centre(&open.dialog.window.message, CARDS + k);
    // Nothing over it: its own box and draws alone.
    assert_eq!(open.boxes(), [[143, 16, 485, 395]]);
    assert_eq!(
        open.draws("player.pal").len(),
        open.dialog.draws("player.pal").len()
    );
    // The selected card's left press: its creature type's dialog, modal.
    let first = card(&open, 0);
    let opening = Opening::Creature {
        card: 0,
        held: false,
    };
    assert_eq!(click(&mut open, first), Answer::Open(opening));
    let child = recruit::child(&mut open, &kit, opening);
    assert!(matches!(child, Some(Child::Creature(_))));
    assert_eq!(open.give(child), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert_eq!(open.boxes()[1][..2], [119, 32]);
    assert!(open.draws("player.pal").len() > open.dialog.draws("player.pal").len());
    let Some(Child::Creature(modal)) = open.child() else {
        panic!("no creature dialog");
    };
    let ok = centre(&modal.open.message, h3_ui::stats::OK);
    // Its own: the dialog's inputs go nowhere else while it shows.
    let max = centre(&open.dialog.window.message, MAX);
    assert_eq!(open.right_press(max), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.typed('1'), Answer::Nothing);
    assert_eq!(open.caret_key(Caret::Home), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0x32), "m"), Answer::Nothing);
    assert!(open.child_mut().is_some());
    assert!(open.moved(ok));
    // Over the same item again, no button held: nothing.
    assert!(!open.moved(ok));
    let _ = recruit::status(&open);
    // A right press on its attack holds the description over both, every input its own until the
    // button's release (E24 M6 T9, `creature_dialog_proc` 0x5F4850); off its items nothing.
    let attack = [119 + 160, 32 + 50];
    let Answer::Described(text, None) = open.right_press(attack) else {
        panic!("no description");
    };
    assert!(!text.is_empty());
    let style = h3_ui::message::Style::Popup;
    let popup = || {
        let fonts = (&font, &font);
        let profile = (0, Bugs::Fixed);
        h3_ui::message::layout(&layout.message, fonts, &text, style, None, profile)
    };
    let alone = open.draws("player.pal").len();
    assert_eq!(open.describe(popup()), Answer::Changed);
    assert_eq!(open.boxes().len(), 3);
    assert!(open.draws("player.pal").len() > alone);
    assert_eq!(open.right_press(attack), Answer::Nothing);
    assert!(!open.moved(attack));
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    open.describe(popup());
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.boxes().len(), 2);
    // Its OK by Enter, then by a click.
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    assert_eq!(click(&mut open, first), Answer::Open(opening));
    let child = recruit::child(&mut open, &kit, opening);
    open.give(child);
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Another card's right press: held until its release.
    let second = card(&open, 1);
    let held = Opening::Creature {
        card: 1,
        held: true,
    };
    assert_eq!(open.right_press(second), Answer::Open(held));
    let child = recruit::child(&mut open, &kit, held);
    assert!(matches!(child, Some(Child::Held(_))));
    open.give(child);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("player.pal").len() > open.dialog.draws("player.pal").len());
    let _ = recruit::status(&open);
    assert!(!open.moved(second));
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    // A left press or release ends it too, the click dropped (`popup_run_held`, R6-5).
    assert_eq!(open.right_press(attack), Answer::Nothing);
    let held = open.child().cloned();
    assert_eq!(open.press(second), Answer::Changed);
    assert!(open.child().is_none());
    assert_eq!(open.release(), Answer::Nothing);
    open.give(held.clone());
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Cancel's key held as the right press comes and let go under it: no click (R5-1).
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Changed);
    open.give(held);
    assert_eq!(open.key_up("Escape"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.dialog.selected(), 0);
    // A description given with no creature dialog: nothing shows.
    assert_eq!(open.describe(popup()), Answer::Changed);
    assert_eq!(open.boxes().len(), 1);
    // The no-room box: by the plural, its OK by a key or a click.
    assert_eq!(click(&mut open, max), Answer::Changed);
    let recruit_at = centre(&open.dialog.window.message, RECRUIT);
    assert!(matches!(click(&mut open, recruit_at), Answer::Command(_)));
    let child = recruit::child(&mut open, &kit, Opening::NoRoom);
    let Some(Child::Box(b)) = &child else {
        panic!("no box");
    };
    let text: Vec<&String> = b.message.shown.texts.values().collect();
    assert!(
        text.iter().any(|t| t.contains("No room for the many 0")),
        "{text:?}"
    );
    open.give(child);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("player.pal").len() > open.dialog.draws("player.pal").len());
    let Some(Child::Box(b)) = open.child() else {
        panic!("no box");
    };
    let ok = centre(&b.message, h3_ui::message::OK);
    assert_eq!(open.key(Scan::plain(0x32), "m"), Answer::Nothing);
    assert!(!open.moved([0, 0]));
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    assert_eq!(open.dialog.amount(), 14);
    // The OK the left button holds clicks at either button's release (§6.63), the dialog's own
    // buttons too.
    for right in [false, true] {
        let child = recruit::child(&mut open, &kit, Opening::NoRoom);
        open.give(child);
        assert_eq!(open.right_release(), Answer::Nothing);
        assert_eq!(open.press(ok), Answer::Changed);
        let released = if right {
            open.right_release()
        } else {
            open.release()
        };
        assert_eq!(released, Answer::Changed);
        assert!(open.child().is_none());
    }
    let max_at = centre(&open.dialog.window.message, MAX);
    assert_eq!(open.press(max_at), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(!open.dialog.window.holds_mouse());
    // One asked: the singular.
    let amount_at = centre(&open.dialog.window.message, h3_ui::recruit::AMOUNT);
    assert_eq!(open.press(amount_at), Answer::Changed);
    assert_eq!(open.release(), Answer::Nothing);
    for _ in 0..2 {
        assert_eq!(open.key(Scan::plain(BACKSPACE), "b"), Answer::Changed);
    }
    assert_eq!(open.typed('1'), Answer::Changed);
    assert_eq!(open.dialog.amount(), 1);
    assert!(matches!(click(&mut open, recruit_at), Answer::Command(_)));
    let child = recruit::child(&mut open, &kit, Opening::NoRoom);
    let Some(Child::Box(b)) = &child else {
        panic!("no box");
    };
    assert!(
        b.message
            .shown
            .texts
            .values()
            .any(|t| t.contains("No room for the one 0"))
    );
    // A town's dwelling: the garrison's box.
    let town = HireSeen::Town { town: 0, index: 0 };
    open.hire.source = town;
    let child = recruit::child(&mut open, &kit, Opening::NoRoom);
    let Some(Child::Box(b)) = &child else {
        panic!("no box");
    };
    assert!(
        b.message
            .shown
            .texts
            .values()
            .any(|t| t.contains("Garrison full"))
    );
    open.hire.source = nowhere();
    // What does not lay out: a card past the hire's, a creature the rules or the tables lack.
    let past = Opening::Creature {
        card: 7,
        held: false,
    };
    assert_eq!(recruit::child(&mut open, &kit, past), None);
    open.hire.creatures[0].creature = 9999;
    assert_eq!(recruit::child(&mut open, &kit, opening), None);
    assert_eq!(recruit::child(&mut open, &kit, Opening::NoRoom), None);
    open.hire.creatures[0].creature = creature("base:pikeman");
    let mut odd = manifest.clone();
    odd.keys.creatures[usize::from(creature("base:pikeman"))] = String::from("none:such");
    let odd_sources = Sources {
        manifest: &odd,
        ..sources
    };
    let odd_kit = Kit {
        sources: &odd_sources,
        ..kit
    };
    assert_eq!(recruit::child(&mut open, &odd_kit, Opening::NoRoom), None);
    open.hire.creatures.clear();
    assert_eq!(recruit::child(&mut open, &kit, Opening::NoRoom), None);
    assert_eq!(open.give(None), Answer::Changed);
    assert!(open.child().is_none());
}

#[test]
fn a_button_down_reports_its_press_sample_once_a_disabled_one_none() {
    // E24 M7 T8b (`h3_ui::press`): Recruit disabled at the amount 0: none; Cancel's press its
    // `button.wav`, taken once, its release none; Max by its click its own.
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 0, 60, 0)]);
    let memory = Memory::new(Bugs::Fixed);
    let mut open = recruit::open(&sources, &view, (&layout.recruit, 0), memory).unwrap();
    let message = open.dialog.window.message.clone();
    assert!(message.shown.state(RECRUIT).disabled);
    open.press(centre(&message, RECRUIT));
    open.release();
    assert!(open.sounds().is_empty());
    open.press(centre(&message, CANCEL));
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert!(open.sounds().is_empty());
    open.release();
    assert!(open.sounds().is_empty());
}

#[test]
fn what_shows_over_it_reports_its_buttons_press_samples_a_held_one_none() {
    // E24 M7 T8b (`h3_ui::press`): the no-room box's button and the creature dialog's (here a box
    // of the dialog's own buttons) give their samples through the dialog; a held one none.
    let (mut view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout = layout();
    hiring(&mut view, nowhere(), vec![sold("base:pikeman", 14, 60, 0)]);
    let memory = Memory::new(Bugs::Fixed);
    let mut open = recruit::open(&sources, &view, (&layout.recruit, 0), memory).unwrap();
    let mut laid = open.dialog.window.message.clone();
    let cancel = centre(&laid, CANCEL);
    // Its OK (Recruit's id) enabled: the creature dialog's OK.
    laid.shown.states.entry(RECRUIT).or_default().disabled = false;
    let modal = || {
        Modal::new(
            laid.clone(),
            Hints::default(),
            &mut Memory::new(Bugs::Fixed),
        )
    };
    open.give(Some(Child::Box(h3_ui::message::Open::new(laid.clone()))));
    open.press(cancel);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    open.give(Some(Child::Creature(modal())));
    open.key(Scan::plain(RETURN), "Return");
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    open.give(Some(Child::Held(modal())));
    open.press(cancel);
    open.key(Scan::plain(RETURN), "Return");
    assert!(open.sounds().is_empty());
}
