//! `h3_map_view::university` (E24 M6 T6b, `docs/epics/E24-design-m6.md` §6.32): the University's
//! dialog of the engine's open University, on an observation the engine makes of a writer's map
//! with the repository's packs (no original data, an invented pack), its decision written: the
//! skills and their states, the price, the treasury, the places, the boxes over it and the
//! engine's answers.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::Situation;
use h3_map_view::university::{self, After, Answer, Child, Kit, Opening};
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, Decision, GameCommand, GameObservation, ObjectRef, Pos,
    SlotState, UniversityAnswer, UniversitySeen, UniversityVisit,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::university::{self as ui, Slot};

const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2 }, { at = [30, 30], owner = 1, class = 9 }]
towns = [{ at = [16, 12], faction = 0, owner = 1, buildings = "fort" }]
view = [0, 0, 0]
"#;

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// An invented pack: the dialog's texts by their records, the skills' by their numbers.
fn catalogue() -> Catalogue {
    let json = r#"{ "map": { "university": { "title": "603", "clerk": "604", "known": "605",
        "barred": "606", "no-room": "607",
        "cost": "{{level}} {{skill}} costs {{price}}",
        "tuition": "{{level}} {{skill}} for {{price}}", "purchase": "Buy {{skill}}",
        "gold": "626", "resources": "243", "hint": { "cancel": "631a", "ok": "632a" },
        "help": { "cancel": "631b", "ok": "632b" },
        "learn": "Learn {{level}} {{skill}} for {{price}}" } },
        "skill-level": { "0": "Basic" },
        "secondary-skill": { "14": "Fire", "7": "Learning", "12": "Necromancy", "3": "Archery" },
        "secondary-skill-text": { "14_basic": "about Fire", "7_basic": "about Learning" } }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn templates() -> Vec<ObjectTemplate> {
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    vec![ObjectTemplate::from_objects_txt(castle).unwrap()]
}

/// Red's first observation on [`MAP`].
fn game() -> GameObservation {
    let rules = rules();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    observe(&state, rules, Viewer::Player(PlayerId::new(0)))
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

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

/// `view` with a University open at `place`, its four slots in `slots`, `gold` in the treasury.
fn studying(view: &mut GameObservation, place: UniversitySeen, slots: [SlotState; 4], gold: u32) {
    let hero = view.hero_list[0];
    view.decision = Some(Decision::University {
        visit: UniversityVisit {
            hero,
            place,
            skills: vec![14, 7, 12, 3],
            price: vec![
                Amount {
                    resource: 6,
                    amount: 2000,
                },
                Amount {
                    resource: 0,
                    amount: 1,
                },
            ],
        },
        slots: slots.to_vec(),
    });
    view.treasury[6] = gold;
}

fn on_map() -> UniversitySeen {
    UniversitySeen::Object {
        object: ObjectRef {
            object_type: 104,
            anchor: Pos {
                x: 12,
                y: 10,
                level: 0,
            },
        },
    }
}

/// The rules' gold.
const GOLD: Option<u16> = Some(6);

const SLOTS: [SlotState; 4] = [
    SlotState::Open,
    SlotState::Known,
    SlotState::Barred,
    SlotState::NoRoom,
];

/// The screen's point of `at` from the map's dialog's corner.
fn at([x, y]: [i32; 2]) -> [i32; 2] {
    [ui::PLACE[0] + x, ui::PLACE[1] + y]
}

fn scan(code: u8) -> Scan {
    Scan { code, shift: false }
}

#[test]
fn it_shows_the_engine_s_skills_states_and_price() {
    let mut view = game();
    assert_eq!(university::university(&view), None);
    assert_eq!(
        university::open(&catalogue(), (&view, GOLD), (&layout().university, 0)),
        None
    );
    studying(&mut view, on_map(), SLOTS, 5000);
    let (visit, slots) = university::university(&view).unwrap();
    // Its price and the treasury's gold in the rules' gold (E24 M6 T8, R5-5).
    assert_eq!(university::gold_of(rules()), GOLD);
    assert_eq!(university::price(visit, GOLD), 2000);
    assert_eq!(university::price(visit, Some(0)), 1);
    assert_eq!(university::gold(&view, GOLD), 5000);
    let none = (
        university::price(visit, None),
        university::gold(&view, None),
    );
    assert_eq!(none, (0, 0));
    let (u, texts) = university::of(&catalogue(), (visit, slots), [2000, 5000]);
    assert!(!u.town);
    assert_eq!(
        u.skills.iter().map(|s| s.slot).collect::<Vec<_>>(),
        [Slot::Open, Slot::Known, Slot::Barred, Slot::NoRoom]
    );
    let fire = &u.skills[0];
    assert_eq!(
        (
            fire.name.as_str(),
            fire.description.as_str(),
            fire.cost.as_str()
        ),
        ("Fire", "about Fire", "Basic Fire costs 2000")
    );
    assert_eq!(fire.tuition, "Basic Fire for 2000");
    assert_eq!(fire.purchase, "Buy Fire");
    assert_eq!(fire.learn, "Learn Basic Fire for 2000");
    assert_eq!(
        (texts.title.as_str(), texts.price.as_str()),
        ("603", "2000")
    );
    assert_eq!(texts.ok, ["632a".to_string(), "632b".to_string()]);
    // The map's centred; a town's at its own place.
    let open = university::open(&catalogue(), (&view, GOLD), (&layout().university, 0)).unwrap();
    assert_eq!(open.dialog.window.dialog.place, ui::PLACE);
    assert_eq!(open.boxes(), [[167, 106, 465, 388]]);
    studying(&mut view, UniversitySeen::Town { town: 0 }, SLOTS, 5000);
    let town = university::open(&catalogue(), (&view, GOLD), (&layout().university, 0)).unwrap();
    assert_eq!(town.dialog.window.dialog.place, ui::TOWN_PLACE);
}

#[test]
fn its_answers_are_the_engine_s() {
    let mut view = game();
    studying(&mut view, on_map(), SLOTS, 5000);
    let catalogue = catalogue();
    let mut open = university::open(&catalogue, (&view, GOLD), (&layout().university, 0)).unwrap();
    let font = font();
    let message = layout().message;
    let kit = Kit {
        message: &message,
        fonts: (&font, &font),
        picture: ("secsk82.def", [82, 93]),
        player: 0,
        bugs: Bugs::Original,
    };
    // A refused slot: its box, the dialog's inputs its until its OK (E24 M7 T6e1: the timeline's
    // `top` the box's, `message`).
    assert_eq!(open.top(), "university");
    assert!(open.moved(at([164, 240])));
    let refused = open.press(at([164, 240]));
    assert_eq!(refused, Answer::Open(Opening::Refused("605".into())));
    let Answer::Open(opening) = refused else {
        panic!("not a box")
    };
    let child = university::child(&open, &kit, &opening);
    assert_eq!(open.give(child), Answer::Changed);
    assert!(matches!(open.child(), Some(Child::Box(_))));
    assert_eq!(open.top(), "message");
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 20);
    assert_eq!(open.right_press(at([60, 240])), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(scan(0x30), "b"), Answer::Nothing);
    // A box of style 1: Enter alone is its OK's (E24 M6 T8; the Hill Fort's `told-none-escape`).
    assert_eq!(open.key(scan(ESCAPE), "Escape"), Answer::Nothing);
    assert_eq!(open.key_up("Escape"), Answer::Nothing);
    let [x, y, w, h] = open.boxes()[1];
    let _ = open.moved([x + w / 2, y + h - 30]);
    assert_eq!(open.press([0, 0]), Answer::Nothing);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.key(scan(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    // The OK the left button holds clicks at the right one's release too (§6.63).
    let child = university::child(&open, &kit, &opening);
    open.give(child);
    let Some(Child::Box(shown)) = open.child() else {
        panic!("no box");
    };
    let boxed = &shown.message;
    let [x, y] = boxed.dialog.place;
    let button = boxed.dialog.item(h3_ui::message::OK).unwrap();
    let (at_ok, size) = button.area().unwrap();
    let ok = [x + at_ok[0] + size[0] / 2, y + at_ok[1] + size[1] / 2];
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    assert!(open.draws("PLAYERS.PAL").len() > 20);
    // Nothing to answer: a right press and release on a bar's text, a press there after another
    // item's hover (its event a move: the line written).
    assert_eq!(open.right_press(at([30, 215])), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert!(open.moved(at([164, 240])));
    assert!(
        !open.moved(at([165, 240])),
        "the same item: nothing written"
    );
    assert_eq!(open.press(at([30, 215])), Answer::Changed);
    assert_eq!(open.release(), Answer::Nothing);
    // A learnable slot's purchase: Buy the engine's command.
    assert_eq!(open.press(at([60, 240])), Answer::Changed);
    assert_eq!(open.dialog.chosen(), Some(0));
    assert_eq!(open.top(), "university_buy");
    // Buy's popup with the skill's picture, held by the right button.
    let popup = open.right_press(at([160, 315]));
    let Answer::Open(opening) = popup else {
        panic!("{popup:?}")
    };
    let child = university::child(&open, &kit, &opening);
    let Child::Held(held) = &child else {
        panic!("{child:?}")
    };
    assert!(held.dialog.items.len() > 2);
    assert_eq!(open.give(child), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 20);
    assert!(!open.moved(at([160, 315])));
    assert_eq!(open.key(scan(ESCAPE), "Escape"), Answer::Nothing);
    assert_eq!(open.key_up("Escape"), Answer::Nothing);
    // A left press or release ends it too, the click dropped (`popup_run_held`, R6-5).
    let held = open.child().cloned().unwrap();
    assert_eq!(open.press(at([160, 315])), Answer::Changed);
    assert!(open.child().is_none());
    open.give(held.clone());
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Cancel's key held as the right press comes and let go under it: no click (R5-1).
    assert_eq!(open.key(scan(ESCAPE), "Escape"), Answer::Changed);
    open.give(held);
    assert_eq!(open.key_up("Escape"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.dialog.chosen(), Some(0));
    // A popup of no picture (gold's).
    let Answer::Open(opening) = open.right_press(at([220, 215])) else {
        panic!("gold's popup")
    };
    assert!(matches!(
        university::child(&open, &kit, &opening),
        Child::Held(_)
    ));
    assert_eq!(open.press(at([160, 315])), Answer::Changed);
    let buy = open.release();
    assert_eq!(
        buy,
        Answer::Command(GameCommand::Answer {
            answer: WireAnswer::University {
                answer: UniversityAnswer::Buy { slot: 0 }
            }
        })
    );
    // The engine's view after it: the skills' page with its slots and gold.
    studying(
        &mut view,
        on_map(),
        [
            SlotState::Known,
            SlotState::Known,
            SlotState::Barred,
            SlotState::NoRoom,
        ],
        3000,
    );
    assert_eq!(open.after(&view), After::Shown);
    assert_eq!(open.dialog.chosen(), None);
    assert_eq!(open.dialog.skills()[0].slot, Slot::Known);
    // Escape is OK's on the skills' page: the leave.
    assert_eq!(open.key(scan(ESCAPE), "Escape"), Answer::Changed);
    assert_eq!(
        open.key_up("Escape"),
        Answer::Command(GameCommand::Answer {
            answer: WireAnswer::University {
                answer: UniversityAnswer::Leave {}
            }
        })
    );
    view.decision = None;
    assert_eq!(open.after(&view), After::Closed);
}

#[test]
fn its_buttons_and_its_box_s_give_their_press_samples_a_disabled_buy_none() {
    // E24 M7 T8b (`h3_ui::press`): OK's press its `button.wav`, taken once; the refused slot's box's
    // OK by Enter its own; a held popup none; a slot's icon none; Buy disabled (the treasury
    // short) none.
    let sample = || vec![h3_ui::press::SAMPLE.to_string()];
    let mut view = game();
    studying(&mut view, on_map(), SLOTS, 1999);
    let catalogue = catalogue();
    let mut open = university::open(&catalogue, (&view, GOLD), (&layout().university, 0)).unwrap();
    let font = font();
    let message = layout().message;
    let kit = Kit {
        message: &message,
        fonts: (&font, &font),
        picture: ("secsk82.def", [82, 93]),
        player: 0,
        bugs: Bugs::Original,
    };
    assert!(open.sounds().is_empty());
    open.press(at([230, 330]));
    assert_eq!(open.sounds(), sample());
    assert!(open.sounds().is_empty());
    let _ = open.moved([0, 0]);
    open.release();
    assert!(open.sounds().is_empty());
    let Answer::Open(opening) = open.press(at([164, 240])) else {
        panic!("not a box")
    };
    assert!(open.sounds().is_empty());
    let child = university::child(&open, &kit, &opening);
    open.give(child);
    // Closed by its key with the mouse left over another item: the line as before it, until the
    // mouse moves there (recorded: `refused-enter`).
    let line = open.dialog.status().to_owned();
    open.moved(at([60, 240]));
    open.key(scan(RETURN), "Return");
    assert_eq!(open.sounds(), sample());
    open.key_up("Return");
    assert!(open.child().is_none() && open.sounds().is_empty());
    assert_eq!(open.dialog.status(), line);
    assert!(open.moved(at([60, 240])));
    assert_ne!(open.dialog.status(), line);
    let Answer::Open(opening) = open.right_press(at([230, 330])) else {
        panic!("OK's popup")
    };
    let child = university::child(&open, &kit, &opening);
    open.give(child);
    open.press(at([230, 330]));
    assert!(open.sounds().is_empty());
    open.right_release();
    assert_eq!(open.press(at([60, 240])), Answer::Changed);
    assert!(!open.dialog.buys());
    open.press(at([160, 315]));
    assert!(open.sounds().is_empty());
}

#[test]
fn a_town_s_boat_costs_what_the_rules_say() {
    // E24 M6 T8 (R5-5): the town's boat dialog's price the engine's (`TownParams::boat_price`),
    // the original's 10 wood and 1 000 gold in the packs.
    let price: Vec<(usize, u32)> = h3_map_view::shipyard::town_price(rules())
        .iter()
        .map(|&(resource, amount)| (resource.index(), amount))
        .collect();
    assert_eq!(price, [(0, 10), (6, 1000)]);
}

#[test]
fn on_another_players_turn_a_town_s_university_lays_out_from_the_view() {
    // E24 M7 T6e2 (MCL-STUB-208 lifted, design-m7 §7.72): the town part's four schools and price,
    // each slot's state for the student as `h3_heroes::university_slot` gives it from the view's
    // facts of the hero; laid out at the town's place with no gold (Buy disabled).
    let mut view = game();
    let student = view.hero_list[0];
    let (visit, slots) = university::waiting(&view, rules(), (0, student)).unwrap();
    assert_eq!(visit.hero, student);
    assert_eq!(visit.place, UniversitySeen::Town { town: 0 });
    assert_eq!(visit.skills, [14, 15, 16, 17], "the four schools");
    assert_eq!(
        visit.price,
        [Amount {
            resource: 6,
            amount: 2000
        }]
    );
    assert_eq!(slots.len(), 4);
    let info = view.heroes.iter_mut().find(|h| h.id == student).unwrap();
    let details = info.details.as_mut().unwrap();
    details.skills = vec![h3_protocol::wire::game::SkillLevel {
        skill: 14,
        level: 1,
    }];
    let (_, slots) = university::waiting(&view, rules(), (0, student)).unwrap();
    assert_eq!(slots[0], SlotState::Known, "Fire known");
    // Eight other skills known: a school the class weighs has no room.
    let info = view.heroes.iter_mut().find(|h| h.id == student).unwrap();
    let details = info.details.as_mut().unwrap();
    details.skills = (0..8)
        .map(|skill| h3_protocol::wire::game::SkillLevel { skill, level: 1 })
        .collect();
    let (_, full) = university::waiting(&view, rules(), (0, student)).unwrap();
    assert!(full.contains(&SlotState::NoRoom), "{full:?}");
    let open = university::open_visit(
        &catalogue(),
        (&visit, &slots),
        (GOLD, 0),
        (&layout().university, 0),
    );
    assert_eq!(open.dialog.window.dialog.place, ui::TOWN_PLACE);
    // No facts of the student, or no such hero: none.
    assert_eq!(university::waiting(&view, rules(), (0, u16::MAX)), None);
    let info = view.heroes.iter_mut().find(|h| h.id == student).unwrap();
    info.details = None;
    assert_eq!(university::waiting(&view, rules(), (0, student)), None);
}
