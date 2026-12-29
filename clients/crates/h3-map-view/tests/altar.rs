//! `h3_map_view::altar` (E24 M6 T6f, `docs/epics/E24-design-m6.md` §6.43 to §6.45): the Altar of
//! Sacrifice's window over the engine's own Altar, on a game the engine builds and plays on a
//! writer's map with the repository's packs (no original data, an invented pack): the artifacts' screen (the cursor, the lit positions, the altar's places, the
//! backpack, the buttons, the give-back and the moves after it), the creatures' (the slots, the
//! bar, its most, every creature but one, the last-creature rule in both profiles), the hints and
//! right presses, the sacrifices with their level-ups over the window.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameState, Viewer};
use h3_heroes::{ArtifactPlace, HeroDetails, Position};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_map_view::altar::stage::{PLACES, Refused, Stage};
use h3_map_view::altar::{self, Answer, Child, LevelBox, Open, Opening};
use h3_map_view::hero::engine_worn;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::levels::{self, LevelUp, Offer};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{command_to_engine, events, observe};
use h3_protocol::wire::game::{
    AdventureCommand, AltarAnswer, Answer as WireAnswer, ArtifactPlace as WirePlace, Decision,
    GameCommand, GameEvent, GameObservation, MovedArtifact, Pos, SkillOffer,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, MessageBox};
use h3_ui::stats::{Hints, Memory, Modal};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Button, Def, Dialog, Draw, Frames, Item, Shown};

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// An invented pack: the texts the tests read, the rest their keys.
fn catalogue() -> Catalogue {
    let mut hints = String::new();
    for key in [
        "done",
        "backpack",
        "all",
        "to-creatures",
        "army-count",
        "army",
        "given-count",
        "given",
        "bar",
        "max",
        "all-creatures",
        "to-artifacts",
        "slot-count",
        "place",
        "place-value",
        "sacrifice-artifacts",
        "sacrifice-creatures",
    ] {
        write!(hints, "\"{key}\": \"hint {key}\", ").unwrap();
    }
    let json = format!(
        r#"{{ "map": {{ "altar": {{ "next-level": "476", "total": "477", "artifacts": "478",
            "move-artifacts": "479", "hero-creatures": "{{{{hero}}}}'s creatures", "title": "480",
            "creatures": "481", "selected": "Sacrifice {{{{creature}}}}",
            "experience": "{{{{experience}}}} exp", "select": "Select {{{{creature}}}}",
            "kept": "483", "selected-box": "484", "hint": {{ {hints} "x": "" }},
            "help": {{ "done": "help done", "sacrifice": "help sacrifice", "max": "help max",
                "arrow": "help arrow" }} }},
        "hero": {{ "box": {{ "full": "153", "large": "no {{{{artifact}}}}" }} }} }},
        "artifact": {{ "0": "Book", "3": "Catapult", "4": "Ballista", "7": "Axe", "12": "Gladius",
            "19": "Helm", "46": "Clover", "47": "Cards", "49": "Badge" }},
        "artifact-slot": {{ "2": "Neck" }},
        "creature": {{ "84_one": "Goblin", "84_other": "Goblins", "86_one": "Wolf",
            "86_other": "Wolves" }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

/// The creatures' original numbers: their handles in these tests.
fn numbers(handle: u16) -> Option<u16> {
    Some(handle)
}

/// A game the engine plays for Red.
struct Game {
    state: GameState,
    view: GameObservation,
}

const RED: PlayerId = PlayerId::new(0);

impl Game {
    /// Red's hero of `class` with the map's fields `spec`, stepped onto an Altar.
    fn new(class: u8, spec: &str) -> Self {
        let text = format!(
            "size = 36\nterrain = \"grass\"\nheroes = [\n    {{ at = [10, 10], class = {class}, \
             {spec} }},\n    {{ at = [30, 30], owner = 1, class = 9 }},\n]\nobjects = [{{ def = \
             \"AvXAltar.def\", at = [10, 9] }}]\nview = [0, 0, 0]\n"
        );
        let template = "AvXAltar.def 001111111111111111111111111111111111111111111111 \
                        100000000000000000000000000000000000000000000000 111111111 011111111 2 0 0 0";
        let templates = [ObjectTemplate::from_objects_txt(template).unwrap()];
        let (map, extras) = Situation::parse(&text)
            .unwrap()
            .build(&BTreeMap::new(), &templates)
            .unwrap();
        let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
        let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
        let setup = h3_map::import(&raw, rules()).unwrap();
        let state = GameState::new(rules(), &setup, 7).unwrap();
        let view = observe(&state, rules(), Viewer::Player(RED));
        let mut game = Self { state, view };
        let hero = game.view.hero_list[0];
        assert!(open(&game.view, Bugs::Original).is_none());
        let command = AdventureCommand::MoveHero {
            hero,
            path: vec![Pos {
                x: 10,
                y: 9,
                level: 0,
            }],
        };
        game.play(GameCommand::Adventure { command }).unwrap();
        game
    }

    /// `command` played: its events, or none when the engine refused it.
    fn play(&mut self, command: GameCommand) -> Option<Vec<GameEvent>> {
        let engine = command_to_engine(command).unwrap();
        let mut told = Vec::new();
        let red = Actor::Player(RED);
        h3_game::apply(&mut self.state, rules(), red, engine, &mut told).ok()?;
        self.view = observe(&self.state, rules(), Viewer::Player(RED));
        Some(events(&told, Viewer::Player(RED)))
    }

    /// The hero's worn artifacts by the original's position, and its backpack.
    fn hero(&self) -> (Vec<(usize, u16)>, Vec<u16>) {
        let id = h3_contracts::HeroId::new(self.view.hero_list[0]);
        listed(self.state.hero(id).unwrap())
    }

    /// Its experience.
    fn experience(&self) -> u32 {
        let id = h3_contracts::HeroId::new(self.view.hero_list[0]);
        self.state.hero(id).unwrap().experience
    }
}

fn positions() -> Vec<usize> {
    engine_worn(rules(), &layout().hero.positions).unwrap()
}

/// `hero`'s worn artifacts by the original's position, and its backpack.
fn listed(hero: &HeroDetails) -> (Vec<(usize, u16)>, Vec<u16>) {
    let worn = (positions().iter().enumerate())
        .filter_map(|(p, &q)| Some((p, hero.worn[q]?.artifact.raw())))
        .collect();
    let bag = hero.backpack.iter().map(|a| a.artifact.raw()).collect();
    (worn, bag)
}

fn open(view: &GameObservation, bugs: Bugs) -> Option<Open> {
    altar::open(
        (&catalogue(), &numbers),
        (rules().core(), positions()),
        view,
        (&layout().altar, 0, bugs),
    )
}

/// The centre of the window's item `id`.
fn centre(open: &Open, id: u16) -> [i32; 2] {
    let window = &open.window;
    let [px, py] = window.dialog.place;
    let ([x, y], [w, h]) = window.dialog.item(id).and_then(Item::area).unwrap();
    [px + x + w / 2, py + y + h / 2]
}

fn hover(open: &mut Open, id: u16) -> String {
    let at = centre(open, id);
    open.moved(rules().core(), at);
    open.status().to_owned()
}

/// A click on item `id`: what its press answered, else its release's.
fn click(open: &mut Open, id: u16) -> Answer {
    let at = centre(open, id);
    open.moved(rules().core(), at);
    let pressed = open.press(rules().core(), at);
    match open.release(rules().core()) {
        Answer::Nothing => pressed,
        other => other,
    }
}

fn right(open: &mut Open, id: u16) -> Answer {
    let at = centre(open, id);
    open.right_press(at)
}

fn worn(p: u16) -> u16 {
    altar::WORN + 2 * p
}

fn place(k: u16) -> u16 {
    altar::PLACE_PICTURES + 2 * k
}

fn slot(s: u16) -> u16 {
    altar::SLOTS + 3 * s + 2
}

fn text(open: &Open, id: u16) -> Option<&str> {
    let shown = &open.window.shown;
    (!shown.state(id).hidden).then(|| shown.texts[&id].as_str())
}

fn frame(open: &Open, id: u16) -> Option<u32> {
    let shown = &open.window.shown;
    (!shown.state(id).hidden).then(|| shown.frames[&id])
}

fn disabled(open: &Open, id: u16) -> bool {
    open.window.shown.state(id).disabled
}

/// A box with an OK at the screen's corner.
fn laid() -> MessageBox {
    MessageBox {
        dialog: Dialog {
            place: [0, 0],
            shadow: Some([100, 50]),
            items: vec![Item::Button(Button {
                id: message::OK,
                def: "ok.def".into(),
                at: [10, 10],
                size: [20, 20],
                frames: Frames::default(),
                hint: None,
                caption: None,
            })],
        },
        shown: Shown::default(),
    }
}

/// The good hero: a Knight at 21 500 experience, its worn artifacts and seven carried.
const KNIGHT: &str = "experience = 0, map_army = [[0, 10]], map_secondary = [[22, 1], [23, 1]], \
                      worn = [[0, 19], [3, 7], [9, 46], [13, 4], [17, 0], [18, 47]], \
                      backpack = [12, 49, 20, 13, 45, 53, 8]";

#[test]
fn a_good_hero_s_altar_opens_on_the_artifacts() {
    let game = Game::new(0, KNIGHT);
    let window = altar::altar(&game.view).unwrap();
    assert!(window.artifacts && !window.creatures);
    let mut open = open(&game.view, Bugs::Original).unwrap();
    assert!(open.shows_artifacts());
    assert_eq!(open.boxes(), [[100, 3, 600, 593]]);
    assert_eq!(text(&open, altar::NEXT), Some("1,000"));
    assert_eq!(text(&open, altar::TOTAL), Some("0"));
    assert_eq!(text(&open, altar::ARTIFACTS_LABEL), Some("478"));
    assert_eq!(frame(&open, worn(0)), Some(19));
    assert_eq!(frame(&open, worn(16)), Some(3));
    assert_eq!(frame(&open, worn(2)), None);
    assert_eq!(frame(&open, altar::BACKPACK + 4), Some(45));
    assert_eq!(frame(&open, place(0)), None);
    // The creatures' screen's items neither drawn nor taking the mouse; its button disabled.
    assert!(open.window.shown.state(altar::CREATURES_BACKGROUND).hidden);
    for (id, off) in [
        (altar::SACRIFICE, true),
        (altar::TO_CREATURES, true),
        (altar::ALL, false),
        (altar::FROM_BACKPACK, false),
        (altar::LEFT, false),
        (altar::DONE, false),
    ] {
        assert_eq!(disabled(&open, id), off, "{id}");
    }
    // The hints.
    for (id, hint) in [
        (worn(0), "Helm"),
        (worn(2), "Neck"),
        (altar::BACKPACK, "Gladius"),
        (place(3), "hint place"),
        (place(3) - 1, ""),
        (altar::HELD, "hint place"),
        (altar::HELD_TEXT, ""),
        (altar::ALL, "hint all"),
        (altar::DONE, "hint done"),
        // Disabled: the background's.
        (altar::TO_CREATURES, ""),
        (altar::DONE, "hint done"),
        (altar::SACRIFICE, ""),
        (altar::RIGHT, ""),
    ] {
        assert_eq!(hover(&mut open, id), hint, "{id}");
    }
    hover(&mut open, altar::DONE);
    // Off the window nothing; the same item nothing.
    assert!(!open.moved(rules().core(), [5, 5]));
    assert_eq!(open.status(), "hint done");
    assert!(open.draws("P", "G").len() > 20);
    assert!(open.cursor().is_none() && open.child().is_none() && open.level().is_none());
    // Before SoD: eighteen positions, its background.
    let mut before = positions();
    before.pop();
    let open = altar::open(
        (&catalogue(), &numbers),
        (rules().core(), before),
        &game.view,
        (&layout().altar, 0, Bugs::Original),
    )
    .unwrap();
    assert!(open.window.dialog.item(worn(18)).is_none());
    assert!(open.draws("P", "G").iter().any(|d| matches!(
        d,
        Draw::Picture { picture, .. } if picture == "AltarArt.pcx"
    )));
    assert!(open.stage().worn(18).is_none() && open.stage().positions() == 18);
    // Without its hero or its hero's details none; a creature the client does not know not shown.
    let mut gone = game.view.clone();
    gone.heroes[0].details = None;
    assert!(self::open(&gone, Bugs::Original).is_none());
    gone.heroes.clear();
    assert!(self::open(&gone, Bugs::Original).is_none());
    assert!(altar::of((&catalogue(), &numbers), &gone).is_none());
    let facts = altar::of((&catalogue(), &|_| None), &game.view).unwrap();
    assert!(facts.army.iter().all(Option::is_none));
    assert_eq!(altar::number(1_234_567), "1,234,567");
    assert_eq!(altar::number(123), "123");
}

#[test]
fn an_artifact_goes_between_the_hero_the_cursor_and_the_altar() {
    let mut game = Game::new(0, KNIGHT);
    let mut open = open(&game.view, Bugs::Original).unwrap();
    // Taken: its place, the total, its position lit.
    assert_eq!(click(&mut open, worn(0)), Answer::Changed);
    assert_eq!(open.cursor(), Some(19));
    assert_eq!(
        (open.total(), text(&open, altar::HELD_TEXT)),
        (1000, Some("1,000"))
    );
    assert_eq!(frame(&open, worn(0)), Some(144));
    assert_eq!(hover(&mut open, altar::HELD), "Helm");
    assert_eq!(hover(&mut open, altar::HELD_TEXT), "hint place-value");
    assert!(!disabled(&open, altar::SACRIFICE));
    // Where it does not go nothing, back where it does.
    assert_eq!(click(&mut open, worn(3)), Answer::Nothing);
    assert_eq!(open.cursor(), Some(19));
    click(&mut open, worn(0));
    assert_eq!((open.cursor(), open.total()), (None, 0));
    assert_eq!(frame(&open, worn(0)), Some(19));
    // An empty position, an empty backpack's place and an empty altar's place nothing.
    assert_eq!(click(&mut open, worn(2)), Answer::Nothing);
    assert_eq!(click(&mut open, place(5)), Answer::Nothing);
    assert_eq!(
        right(&mut open, altar::BACKPACK),
        Answer::Open(Opening::Artifact {
            artifact: 12,
            spell: None
        })
    );
    // The cursor's place with nothing held: not drawn, its hint in a box all the same.
    assert_eq!(
        right(&mut open, altar::HELD),
        Answer::Open(Opening::Popup("hint place".into()))
    );
    // Pressed without a move before it: its event's move writes its hint.
    let at = centre(&open, worn(0));
    open.moved(rules().core(), centre(&open, altar::DONE));
    let at_two = centre(&open, worn(2));
    assert_eq!(open.press(rules().core(), at_two), Answer::Changed);
    assert_eq!(open.status(), "Neck");
    open.moved(rules().core(), at);
    // A backpack's worn: the position's onto the cursor, lit over what it shows.
    click(&mut open, altar::BACKPACK);
    assert_eq!(frame(&open, worn(3)), Some(144));
    assert_eq!(frame(&open, worn(3) - 1), Some(7));
    assert_eq!(frame(&open, altar::BACKPACK), Some(49));
    click(&mut open, worn(3));
    assert_eq!((open.cursor(), frame(&open, worn(3))), (Some(7), Some(144)));
    assert_eq!(frame(&open, worn(3) - 1), Some(12));
    // Into the backpack; the altar's places exchange with the cursor.
    click(&mut open, altar::BACKPACK + 1);
    assert_eq!(
        (open.cursor(), frame(&open, altar::BACKPACK + 1)),
        (None, Some(7))
    );
    click(&mut open, altar::BACKPACK + 1);
    click(&mut open, place(21));
    assert_eq!(
        (frame(&open, place(21)), text(&open, place(21) - 1)),
        (Some(7), Some("1,000"))
    );
    // The item it was pressed on keeps its hint until another is entered.
    assert_eq!(hover(&mut open, place(21)), "hint place");
    assert_eq!(hover(&mut open, place(21) - 1), "hint place-value");
    assert_eq!(hover(&mut open, place(21)), "Axe");
    click(&mut open, worn(0));
    click(&mut open, place(21));
    assert_eq!(
        (open.cursor(), frame(&open, place(21))),
        (Some(7), Some(19))
    );
    assert_eq!(open.total(), 2000);
    // The right button: an altar's artifact's box; with one held none but the cursor's hint.
    assert_eq!(right(&mut open, worn(9)), Answer::Nothing);
    assert_eq!(
        right(&mut open, altar::HELD),
        Answer::Open(Opening::Popup("Axe".into()))
    );
    click(&mut open, place(0));
    assert_eq!(
        right(&mut open, place(0)),
        Answer::Open(Opening::Artifact {
            artifact: 7,
            spell: None
        })
    );
    // Done: the Axe to its place taken off (the backpack), the Helm worn again; the engine's
    // hero moved the same way after the leave.
    let Answer::Leave(leave, moves) = click(&mut open, altar::DONE) else {
        panic!("done");
    };
    let left = listed(&open.stage().left());
    assert!(left.0.contains(&(0, 19)) && left.0.contains(&(3, 12)));
    assert_eq!(left.1, [49, 20, 13, 45, 53, 8, 7]);
    game.play(leave).unwrap();
    for command in moves {
        game.play(command).unwrap();
    }
    assert_eq!(game.hero(), left);
    assert!(game.view.decision.is_none());
}

#[test]
fn the_altar_refuses_the_catapult_and_the_backpack_a_machine() {
    let game = Game::new(0, KNIGHT);
    let mut open = open(&game.view, Bugs::Original).unwrap();
    assert_eq!(click(&mut open, worn(17)), Answer::Open(Opening::Book));
    // Its host's book closed (§6.64) by a key: the status line as it was; by the mouse: the item
    // under it looked at again.
    let status = open.status().to_owned();
    let at = centre(&open, altar::DONE);
    open.back(at, true);
    assert_eq!(open.status(), status);
    open.back(at, false);
    assert_ne!(open.status(), status);
    assert_eq!(open.give(None), Answer::Nothing);
    assert_eq!(
        click(&mut open, worn(16)),
        Answer::Open(Opening::Told("483".into()))
    );
    // The Ballista: no experience, refused by the backpack, still held under the box.
    click(&mut open, worn(13));
    assert_eq!((open.cursor(), open.total()), (Some(4), 0));
    assert!(disabled(&open, altar::SACRIFICE));
    assert_eq!(
        click(&mut open, altar::BACKPACK),
        Answer::Open(Opening::Told("no Ballista".into()))
    );
    let boxed = Child::Box(message::Open::new(laid()));
    assert_eq!(open.give(Some(boxed.clone())), Answer::Changed);
    assert!(open.cursor().is_none() && open.child().is_some());
    assert_eq!(open.boxes()[1], [0, 0, 100, 50]);
    assert_eq!(right(&mut open, worn(0)), Answer::Nothing);
    assert_eq!(open.right_release(rules().core()), Answer::Nothing);
    // The box takes the mouse and the keys until its OK.
    assert!(!open.moved(rules().core(), [300, 300]));
    assert_eq!(open.press(rules().core(), [300, 300]), Answer::Nothing);
    assert_eq!(open.press(rules().core(), [15, 15]), Answer::Changed);
    assert!(open.moved(rules().core(), [300, 300]));
    open.moved(rules().core(), [15, 15]);
    assert_eq!(open.release(rules().core()), Answer::Changed);
    assert_eq!(open.cursor(), Some(4));
    assert_eq!(open.sounds(), [] as [String; 0]);
    // The OK the left button holds clicks at the right one's release too (§6.63).
    open.give(Some(boxed.clone()));
    assert_eq!(open.press(rules().core(), [15, 15]), Answer::Changed);
    assert_eq!(open.right_release(rules().core()), Answer::Changed);
    assert!(open.child().is_none());
    open.sounds();
    open.give(Some(boxed));
    assert_eq!(open.key(Scan::plain(0x10), "Q"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert_eq!(open.key_up(rules().core(), "Return"), Answer::Changed);
    assert!(open.child().is_none());
    // Its own position again.
    click(&mut open, worn(13));
    assert_eq!((open.cursor(), frame(&open, worn(13))), (None, Some(4)));
}

#[test]
fn the_buttons_lay_the_backpack_and_everything() {
    let game = Game::new(0, KNIGHT);
    let mut open = open(&game.view, Bugs::Original).unwrap();
    click(&mut open, altar::RIGHT);
    assert_eq!(frame(&open, altar::BACKPACK), Some(49));
    click(&mut open, altar::LEFT);
    click(&mut open, altar::LEFT);
    assert_eq!(frame(&open, altar::BACKPACK), Some(8));
    click(&mut open, altar::RIGHT);
    click(&mut open, altar::FROM_BACKPACK);
    assert_eq!(frame(&open, place(6)), Some(8));
    assert!(disabled(&open, altar::LEFT) && !disabled(&open, altar::FROM_BACKPACK));
    assert_eq!(frame(&open, altar::BACKPACK), None);
    assert_eq!(hover(&mut open, altar::BACKPACK), "");
    assert_eq!(click(&mut open, altar::BACKPACK), Answer::Nothing);
    // The worn ones but the Catapult, the book and the fifth misc position after them.
    click(&mut open, altar::ALL);
    assert_eq!(
        (7..12).map(|k| frame(&open, place(k))).collect::<Vec<_>>(),
        [Some(19), Some(7), Some(46), Some(4), None]
    );
    assert_eq!(frame(&open, worn(18)), Some(47));
    // With an empty backpack an arrow turns nothing; one put back into it.
    click(&mut open, place(0));
    click(&mut open, altar::BACKPACK + 3);
    assert_eq!(frame(&open, altar::BACKPACK), Some(12));
    // The buttons' helps, held by the right button; the disabled ones' too.
    for (id, help) in [
        (altar::DONE, "help done"),
        (altar::SACRIFICE, "help sacrifice"),
        (altar::LEFT, "help arrow"),
    ] {
        assert_eq!(
            right(&mut open, id),
            Answer::Open(Opening::Popup(help.into()))
        );
    }
    for id in [altar::BACKGROUND, place(0) - 1, altar::NEXT, worn(2)] {
        assert_eq!(right(&mut open, id), Answer::Nothing, "{id}");
    }
    open.sounds();
    let alone = open.draws("P", "G").len();
    open.give(Some(Child::Held(laid())));
    assert_eq!(open.boxes(), [[100, 3, 600, 593], [0, 0, 100, 50]]);
    assert!(open.draws("P", "G").len() > alone);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key_up(rules().core(), "Return"), Answer::Nothing);
    assert!(!open.moved(rules().core(), [15, 15]) && open.sounds().is_empty());
    assert_eq!(open.right_release(rules().core()), Answer::Changed);
    // A left press or release ends it too, its click dropped (`popup_run_held` 0x602A40; E24 M6 T8).
    let done = centre(&open, altar::DONE);
    open.give(Some(Child::Held(laid())));
    assert_eq!(open.press(rules().core(), done), Answer::Changed);
    assert!(open.child().is_none());
    // Its release is a move there too: the status line names Done, nothing is clicked.
    assert_eq!(open.release(rules().core()), Answer::Changed);
    assert!(open.sounds().is_empty());
    open.give(Some(Child::Held(laid())));
    assert_eq!(open.release(rules().core()), Answer::Changed);
    assert!(open.child().is_none() && open.sounds().is_empty());
    // A button held: no hover, no other press; the right release clicks it (its own loop).
    let at = centre(&open, altar::DONE);
    open.press(rules().core(), at);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert_eq!(right(&mut open, altar::LEFT), Answer::Nothing);
    assert_eq!(open.press(rules().core(), at), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert!(open.moved(rules().core(), [300, 300]));
    assert!(open.moved(rules().core(), at));
    assert!(matches!(
        open.right_release(rules().core()),
        Answer::Leave(..)
    ));
    // Off the window nothing.
    assert_eq!(open.press(rules().core(), [5, 5]), Answer::Nothing);
    assert_eq!(open.right_press([5, 5]), Answer::Nothing);
    // Enter is Done's, Escape no key.
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert!(matches!(
        open.key_up(rules().core(), "Return"),
        Answer::Leave(..)
    ));
}

#[test]
fn everything_s_button_asks_the_worn_ones_and_after_each_move_in_the_fixed_profile() {
    // A hero that wears a Helm, the book and the fifth misc position's, and carries nothing.
    let spec = "experience = 0, map_army = [[0, 10]], worn = [[0, 19], [17, 0], [18, 47]]";
    let game = Game::new(0, spec);
    let shown = |open: &Open| [altar::FROM_BACKPACK, altar::ALL].map(|id| !disabled(open, id));
    // As the screen opens; the Helm put into the backpack; everything laid (in the original the
    // button is dead, so that the Helm stays); the Helm on the cursor again, then worn.
    for (bugs, open_at, carried, laid, worn_again) in [
        (
            Bugs::Original,
            [false; 2],
            [false; 2],
            [false; 2],
            [false; 2],
        ),
        (
            Bugs::Fixed,
            [false, true],
            [true; 2],
            [false; 2],
            [false, true],
        ),
    ] {
        let mut open = open(&game.view, bugs).unwrap();
        assert_eq!(shown(&open), open_at, "{bugs:?}");
        click(&mut open, worn(0));
        click(&mut open, altar::BACKPACK);
        assert_eq!(shown(&open), carried, "{bugs:?}");
        click(&mut open, altar::ALL);
        assert_eq!(shown(&open), laid, "{bugs:?}");
        let fixed = bugs == Bugs::Fixed;
        assert_eq!(frame(&open, place(0)).is_some(), fixed);
        click(&mut open, if fixed { place(0) } else { altar::BACKPACK });
        assert_eq!((open.cursor(), shown(&open)), (Some(19), laid));
        click(&mut open, worn(0));
        assert_eq!(shown(&open), worn_again, "{bugs:?}");
        // What it never lays: the book and the fifth misc position's stay.
        assert_eq!(frame(&open, worn(18)), Some(47));
    }
}

#[test]
fn escape_is_done_s_in_the_fixed_profile_alone() {
    let game = Game::new(0, KNIGHT);
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut open = open(&game.view, bugs).unwrap();
        click(&mut open, worn(0));
        let down = open.key(Scan::plain(ESCAPE), "Escape");
        let up = open.key_up(rules().core(), "Escape");
        if bugs == Bugs::Original {
            assert_eq!((down, up), (Answer::Nothing, Answer::Nothing));
            assert_eq!(open.cursor(), Some(19));
        } else {
            assert_eq!(down, Answer::Changed);
            assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
            // As Done's: what is held given back, no move of the hero's.
            let Answer::Leave(_, moves) = up else {
                panic!("not left: {up:?}");
            };
            assert!(moves.is_empty() && open.stage().held().is_none());
        }
    }
}

#[test]
fn the_book_s_question_names_what_the_window_holds_elsewhere() {
    // `altar_worn_click` 0x5632A0: a carried helm put on, the worn one on the cursor.
    let spec = "experience = 0, map_army = [[0, 10]], worn = [[0, 19]], backpack = [20]";
    let game = Game::new(0, spec);
    let mut open = open(&game.view, Bugs::Fixed).unwrap();
    assert_eq!(open.moved_artifacts(), []);
    click(&mut open, altar::BACKPACK);
    click(&mut open, worn(0));
    assert_eq!(open.cursor(), Some(19));
    let on = u16::try_from(positions()[0]).unwrap();
    let mut moved = open.moved_artifacts();
    moved.sort_unstable_by_key(|moved| moved.to);
    let off = |from, to| MovedArtifact { from, to };
    assert_eq!(
        moved,
        [
            off(WirePlace::Worn { position: on }, None),
            off(WirePlace::Backpack { index: 0 }, Some(on)),
        ]
    );
}

#[test]
fn more_artifacts_than_places_stay() {
    let carried: Vec<String> = (49..69).chain(20..26).map(|a: u16| a.to_string()).collect();
    let spec = format!(
        "experience = 0, map_army = [[0, 10]], worn = [[0, 19], [1, 42]], backpack = [{}]",
        carried.join(", ")
    );
    let mut game = Game::new(0, &spec);
    let mut open = open(&game.view, Bugs::Fixed).unwrap();
    click(&mut open, altar::ALL);
    assert!((0..22).all(|k| frame(&open, place(k)).is_some()));
    assert_eq!(open.stage().bag().len(), 6);
    click(&mut open, altar::ALL);
    // The Helm worn again and one more laid: a full altar takes no worn one either.
    click(&mut open, place(0));
    click(&mut open, worn(0));
    click(&mut open, altar::FROM_BACKPACK);
    click(&mut open, altar::ALL);
    assert_eq!(frame(&open, worn(0)), Some(19));
    assert_eq!(open.stage().bag().len(), 5);
    click(&mut open, altar::FROM_BACKPACK);
    // One more on the cursor: the engine's 23.
    click(&mut open, altar::BACKPACK);
    let all = open.total();
    let Answer::Sacrifice(command) = click(&mut open, altar::SACRIFICE) else {
        panic!("sacrifice");
    };
    game.play(command).unwrap();
    assert_eq!(game.experience(), all);
    open.sacrificed((&catalogue(), &numbers), rules().core(), &game.view);
    assert_eq!((open.cursor(), open.stage().bag().len()), (None, 4));
    // The total as it was until the Altar is given again.
    assert_eq!(open.total(), all);
    let (worn, bag) = game.hero();
    assert_eq!(listed(&open.stage().left()), (worn, bag));
    // The level-ups' decision: no Altar yet.
    assert!(!open.again((&catalogue(), &numbers), rules().core(), &game.view));
    // Its hero gone from the view: the window's own kept.
    let mut gone = game.view.clone();
    gone.heroes.clear();
    open.sacrificed((&catalogue(), &numbers), rules().core(), &gone);
    assert_eq!(open.stage().bag().len(), 4);
}

#[test]
fn a_full_backpack_refuses() {
    let carried = vec!["49"; 64].join(", ");
    let spec =
        format!("experience = 0, map_army = [[0, 10]], worn = [[0, 19]], backpack = [{carried}]");
    let game = Game::new(0, &spec);
    let mut open = open(&game.view, Bugs::Original).unwrap();
    assert_eq!(open.stage().bag().len(), 64);
    click(&mut open, worn(0));
    assert_eq!(
        click(&mut open, altar::BACKPACK),
        Answer::Open(Opening::Told("153".into()))
    );
    assert_eq!(open.cursor(), Some(19));
}

/// A neutral hero: a Barbarian's two screens.
const BARBARIAN: &str = "experience = 0, map_army = [[84, 10], [86, 4]], map_secondary = [[22, \
                         1], [10, 1]], worn = [[3, 7]], backpack = [12, 49]";

/// A creature type's dialog run modally, its creature's picture an item more.
fn creature_dialog(bugs: Bugs) -> Box<Modal> {
    let mut window = laid();
    window.dialog.items.push(Item::Def(Def {
        id: h3_ui::stats::CREATURE,
        def: Some("creature.def".into()),
        at: [0, 0],
        size: [10, 10],
        frame: 0,
        mirrored: false,
        group: 2,
        creature: true,
        frames_of: None,
        repeat: None,
    }));
    let hints = Hints {
        descriptions: vec!["described".into(); 15],
        ..Hints::default()
    };
    Box::new(Modal::new(window, hints, &mut Memory::new(bugs)))
}

#[test]
fn a_creature_dialog_opened_again_takes_the_mouse_anew_in_the_fixed_profile() {
    // The item last entered outlives the original's dialog (§6.4): the next one's first move onto
    // it changes nothing there.
    let game = Game::new(12, BARBARIAN);
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut open = open(&game.view, bugs).unwrap();
        let entered = [(); 2].map(|()| {
            open.give(Some(Child::Creature(creature_dialog(bugs))));
            open.moved(rules().core(), [15, 15])
        });
        assert_eq!(entered, [true, bugs == Bugs::Fixed]);
    }
}

#[test]
fn the_creatures_are_given_slot_by_slot() {
    let game = Game::new(12, BARBARIAN);
    let mut open = open(&game.view, Bugs::Original).unwrap();
    assert!(!disabled(&open, altar::TO_CREATURES));
    click(&mut open, altar::FROM_BACKPACK);
    click(&mut open, altar::TO_CREATURES);
    assert!(!open.shows_artifacts());
    assert_eq!((open.total(), open.stage().bag().len()), (0, 2));
    assert_eq!(text(&open, altar::SLOTS), Some("10"));
    assert_eq!(frame(&open, slot(0) - 1), Some(86));
    assert_eq!(text(&open, altar::SELECTED_LABEL), None);
    for id in [altar::BAR, altar::MAX, altar::SACRIFICE] {
        assert!(disabled(&open, id), "{id}");
    }
    let dark = |open: &Open| {
        (open.draws("P", "G").iter()).any(|d| matches!(d, Draw::Darken { rect } if rect[1] == 482))
    };
    assert!(dark(&open));
    assert_eq!(hover(&mut open, slot(0)), "Select Goblins");
    assert_eq!(hover(&mut open, slot(5)), "");
    assert_eq!(hover(&mut open, altar::SLOTS), "hint slot-count");
    assert_eq!(hover(&mut open, altar::ALL_CREATURES), "hint all-creatures");
    assert_eq!(hover(&mut open, altar::PICKED), "hint army");
    // No slot selected: the large pictures' press nothing, their right press the box.
    assert_eq!(click(&mut open, altar::GIVEN), Answer::Nothing);
    // The bar disabled: its hint, its press nothing; the bar's, a count's hints held.
    assert_eq!(hover(&mut open, altar::BAR), "hint bar");
    assert_eq!(click(&mut open, altar::BAR), Answer::Nothing);
    for (id, hint) in [(altar::BAR, "hint bar"), (altar::SLOTS, "hint slot-count")] {
        assert_eq!(
            right(&mut open, id),
            Answer::Open(Opening::Popup(hint.into()))
        );
    }
    assert_eq!(
        right(&mut open, altar::PICKED),
        Answer::Open(Opening::Popup("484".into()))
    );
    // A text not drawn: its hint, no box.
    let empty = altar::SLOTS + 15;
    assert_eq!(hover(&mut open, empty), "hint slot-count");
    assert_eq!(right(&mut open, empty), Answer::Nothing);
    // Selected: its frame on both sides, the bar up to its count.
    click(&mut open, slot(0));
    assert_eq!((open.selected(), open.bar().ticks()), (Some(0), 11));
    assert_eq!(
        text(&open, altar::SELECTED_LABEL),
        Some("Sacrifice Goblins")
    );
    assert!(!open.window.shown.state(slot(0)).hidden && !open.window.shown.state(slot(7)).hidden);
    assert_eq!(text(&open, altar::PICKED_TEXT), Some("0"));
    assert!(!dark(&open));
    // Again: its creature's dialog while some stay; the altar's side while some are given.
    let creature = |held| Answer::Open(Opening::Creature { creature: 84, held });
    assert_eq!(click(&mut open, slot(0)), creature(false));
    assert_eq!(click(&mut open, altar::PICKED), creature(false));
    assert_eq!(right(&mut open, altar::PICKED), creature(true));
    assert_eq!(right(&mut open, slot(7)), Answer::Nothing);
    assert_eq!(right(&mut open, slot(6)), Answer::Nothing);
    // The bar: its right arrow at the release, its track at the press.
    let [px, py] = open.window.dialog.place;
    let arrow = [px + 230 + 138 - 8, py + 479 + 8];
    open.moved(rules().core(), arrow);
    assert_eq!(open.press(rules().core(), arrow), Answer::Changed);
    assert!(open.bar().held());
    assert_eq!(open.press(rules().core(), arrow), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert!(open.moved(rules().core(), arrow));
    assert_eq!(open.release(rules().core()), Answer::Changed);
    assert_eq!(open.amounts()[0], 1);
    let one = open.total();
    assert_eq!(
        text(&open, altar::GIVEN_SLOTS),
        Some(format!("{one} exp").as_str())
    );
    assert_eq!(click(&mut open, slot(7)), creature(false));
    // The most, the whole stack while the Wolves stay; then the Wolves but one.
    click(&mut open, altar::MAX);
    assert_eq!((open.amounts()[0], open.total()), (10, 10 * one));
    assert_eq!(click(&mut open, altar::PICKED), Answer::Nothing);
    click(&mut open, slot(1));
    assert_eq!(open.bar().ticks(), 4);
    click(&mut open, slot(6));
    assert_eq!((open.selected(), open.bar().ticks()), (Some(6), 1));
    assert!(disabled(&open, altar::MAX) && text(&open, altar::SELECTED_LABEL).is_none());
    // Back on the artifacts' screen the total 0; the creatures' again cleared.
    click(&mut open, altar::TO_ARTIFACTS);
    assert_eq!((open.total(), open.shows_artifacts()), (0, true));
    click(&mut open, altar::TO_CREATURES);
    assert_eq!(open.amounts(), [0; 7]);
    let modal = creature_dialog(Bugs::Original);
    assert!(open.creature_mut().is_none() && open.modal_mut().is_none());
    open.sounds();
    open.give(Some(Child::Creature(modal.clone())));
    // Its hints and its cursor follow the mouse as its procedure sets them (0x5F4E30): the default
    // cursor's frame 1 over an item, 0 off it.
    assert_eq!(open.modal_mut().unwrap().cursor, None);
    assert!(open.moved(rules().core(), [15, 15]));
    assert_eq!(open.modal_mut().unwrap().cursor, Some(1));
    assert!(open.moved(rules().core(), [700, 590]));
    assert_eq!(open.modal_mut().unwrap().cursor, Some(0));
    // A right press on its OK holds the description over it until the right button's release or a
    // left press, which is taken (E24 M6 T9, `creature_dialog_proc` 0x5F4850).
    assert_eq!(open.right_press([700, 590]), Answer::Nothing);
    assert_eq!(open.right_release(rules().core()), Answer::Nothing);
    let described = Answer::Described("described".into(), None);
    for left in [false, true] {
        assert_eq!(open.right_press([15, 15]), described);
        assert_eq!(open.describe(laid()), Answer::Changed);
        assert_eq!(open.boxes().len(), 3);
        assert_eq!(open.right_press([15, 15]), Answer::Nothing);
        assert!(!open.moved(rules().core(), [15, 15]));
        let ended = if left {
            open.press(rules().core(), [15, 15])
        } else {
            open.right_release(rules().core())
        };
        assert_eq!((ended, open.boxes().len()), (Answer::Changed, 2));
    }
    open.moved(rules().core(), [15, 15]);
    assert_eq!(open.press(rules().core(), [15, 15]), Answer::Changed);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert_eq!(open.release(rules().core()), Answer::Changed);
    open.give(Some(Child::Creature(modal)));
    open.creature_mut().unwrap().frame = 3;
    assert_eq!(open.boxes().len(), 2);
    assert_eq!(open.key(Scan::plain(0x10), "Q"), Answer::Nothing);
    // Closed by its key with the mouse left over another item: the line as before it, until the
    // mouse moves there (recorded: `creature-described`).
    let line = open.status().to_owned();
    let other = centre(&open, altar::DONE);
    open.moved(rules().core(), other);
    open.key(Scan::plain(ESCAPE), "Escape");
    open.key_up(rules().core(), "Escape");
    assert!(open.child().is_none());
    assert_eq!(open.status(), line);
    assert!(open.moved(rules().core(), other));
    assert_ne!(open.status(), line);
    // A description given with no creature dialog: nothing shows.
    open.describe(laid());
    assert_eq!(open.boxes().len(), 1);
}

#[test]
fn every_creature_but_one_and_the_most_after_it() {
    let game = Game::new(12, BARBARIAN);
    // The original's bar keeps the most of the slot's selection: the most button then gives the
    // whole army, which the engine refuses (MCL-Q235).
    let amounts = |bugs: Bugs| {
        let mut open = open(&game.view, bugs).unwrap();
        // What the cursor held is given back; the original's keeps its picture (MCL-Q239).
        click(&mut open, worn(3));
        click(&mut open, altar::TO_CREATURES);
        assert!(open.stage().held().is_none());
        let kept = (bugs == Bugs::Original).then_some(7);
        assert_eq!(open.cursor(), kept);
        click(&mut open, slot(0));
        click(&mut open, altar::ALL_CREATURES);
        let all = open.amounts();
        click(&mut open, altar::MAX);
        (all, open.amounts(), open)
    };
    let (all, most, mut whole) = amounts(Bugs::Original);
    assert_eq!(
        (all[..2].to_vec(), most[..2].to_vec()),
        (vec![9, 4], vec![10, 4])
    );
    let Answer::Sacrifice(command) = click(&mut whole, altar::SACRIFICE) else {
        panic!("sacrifice");
    };
    let mut refused = Game::new(12, BARBARIAN);
    assert!(refused.play(command).is_none());
    let (all, most, mut open) = amounts(Bugs::Fixed);
    assert_eq!((all, most), (all, all));
    // The engine takes it: the army as it left it, the bar and the most button disabled.
    let mut game = Game::new(12, BARBARIAN);
    let total = open.total();
    let Answer::Sacrifice(command) = click(&mut open, altar::SACRIFICE) else {
        panic!("sacrifice");
    };
    assert_eq!(
        command,
        GameCommand::Answer {
            answer: WireAnswer::Altar {
                answer: AltarAnswer::Creatures {
                    amounts: [9, 4, 0, 0, 0, 0, 0]
                }
            }
        }
    );
    game.play(command).unwrap();
    open.sacrificed((&catalogue(), &numbers), rules().core(), &game.view);
    assert_eq!(game.experience(), total);
    assert_eq!(open.army()[0].as_ref().unwrap().count, 1);
    assert!(open.army()[1].is_none() && open.selected().is_none());
    assert!(disabled(&open, altar::ALL_CREATURES) && disabled(&open, altar::BAR));
}

/// A level-up's dialog of `offers` offers over the window.
fn level(offers: usize, asks: bool) -> LevelBox {
    let up = LevelUp {
        hero: 0,
        level: 2,
        primary: 0,
        offers: vec![Offer { skill: 1, level: 1 }; offers],
    };
    let dialog = levels::dialog(&layout().level_up, &up, BTreeMap::new(), "x.pcx", 0);
    let described = (0..offers).map(|n| format!("offer {n}")).collect();
    LevelBox::new(dialog, described, asks)
}

#[test]
fn a_sacrifice_s_level_ups_show_over_the_window() {
    let mut game = Game::new(12, BARBARIAN);
    let mut open = open(&game.view, Bugs::Fixed).unwrap();
    // The Badge worn first, then the Axe off the hero: the places named are the engine's.
    click(&mut open, altar::BACKPACK + 1);
    click(&mut open, worn(9));
    click(&mut open, altar::BACKPACK);
    click(&mut open, place(0));
    let Answer::Sacrifice(command) = click(&mut open, altar::SACRIFICE) else {
        panic!("sacrifice");
    };
    let told = game.play(command).unwrap();
    assert!((told.iter()).any(|e| matches!(e, GameEvent::LevelUpOpened { .. })));
    open.sacrificed((&catalogue(), &numbers), rules().core(), &game.view);
    assert_eq!(
        (open.total(), text(&open, altar::NEXT)),
        (6000, Some("1,000"))
    );
    assert_eq!(frame(&open, place(0)), None);
    // Two levels: the first asks, the second tells.
    open.level_up(level(2, true));
    open.level_up(level(0, false));
    assert_eq!(open.boxes().len(), 2);
    assert!(open.level().is_some() && open.draws("P", "G").len() > 20);
    assert_eq!(right(&mut open, worn(3)), Answer::Nothing);
    assert_eq!(open.right_release(rules().core()), Answer::Nothing);
    // No choice yet: the OK disabled; the keys 1 and 2, a press on a picture, elsewhere nothing.
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(2), "1"), Answer::Changed);
    let shown = open.level().unwrap().message();
    let [x, y] = shown.dialog.place;
    let (at, size) = shown
        .dialog
        .item(levels::PICTURES[1])
        .unwrap()
        .area()
        .unwrap();
    let second = [x + at[0] + size[0] / 2, y + at[1] + size[1] / 2];
    // A right press on an offer holds its skill's description, elsewhere nothing (E24 L3).
    let popup = Answer::Open(Opening::Popup("offer 1".into()));
    assert_eq!(open.right_press(second), popup);
    let held = open.level().unwrap().message().clone();
    open.give(Some(Child::Held(held)));
    assert_eq!(open.right_press(second), Answer::Nothing);
    assert_eq!(open.boxes().len(), 3);
    assert_eq!(open.right_release(rules().core()), Answer::Changed);
    assert!(open.child().is_none() && open.level().is_some());
    assert_eq!(open.right_press([x + 5, y + 5]), Answer::Nothing);
    assert_eq!(open.press(rules().core(), second), Answer::Changed);
    assert_eq!(open.press(rules().core(), [x + 5, y + 5]), Answer::Nothing);
    assert!(!open.moved(rules().core(), second));
    open.sounds();
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert_eq!(
        open.key_up(rules().core(), "Return"),
        Answer::Level(Some(SkillOffer::Second))
    );
    // The told one: no offer, its OK by the mouse; no answer to send.
    assert_eq!(open.key(Scan::plain(3), "2"), Answer::Nothing);
    let shown = open.level().unwrap().message();
    let (at, size) = shown.dialog.item(message::OK).unwrap().area().unwrap();
    let ok = [x + at[0] + size[0] / 2, y + at[1] + size[1] / 2];
    open.press(rules().core(), ok);
    assert_eq!(open.release(rules().core()), Answer::Level(None));
    // One offer's OK takes it (by the right button's release over the held one, §6.63).
    open.level_up(level(1, true));
    open.press(rules().core(), ok);
    assert_eq!(
        open.right_release(rules().core()),
        Answer::Level(Some(SkillOffer::First))
    );
    // The engine's level-ups answered, its Altar again: the texts written, the window's order kept.
    while matches!(game.view.decision, Some(Decision::LevelUp { .. })) {
        let answer = WireAnswer::LevelUp {
            offer: SkillOffer::First,
        };
        game.play(GameCommand::Answer { answer }).unwrap();
    }
    assert!(open.again((&catalogue(), &numbers), rules().core(), &game.view));
    assert_eq!(open.total(), 0);
    assert_eq!(text(&open, altar::NEXT), Some("200"));
    assert_eq!(frame(&open, worn(9)), Some(49));
    let Answer::Leave(leave, moves) = click(&mut open, altar::DONE) else {
        panic!("done");
    };
    game.play(leave).unwrap();
    assert_eq!(moves.len(), 1);
    for command in moves {
        game.play(command).unwrap();
    }
    assert!(game.hero().0.contains(&(9, 49)));
}

fn details(worn: &[(usize, u16)], bag: &[u16]) -> HeroDetails {
    let game = Game::new(0, "worn = [], backpack = []");
    let id = h3_contracts::HeroId::new(game.view.hero_list[0]);
    let mut hero = game.state.hero(id).unwrap().clone();
    let item = |a: u16| h3_content::ArtifactTypeId::from_raw(a).into();
    for &(p, a) in worn {
        hero.worn[positions()[p]] = Some(item(a));
    }
    hero.backpack = bag.iter().map(|&a| item(a)).collect();
    hero
}

#[test]
fn the_stage_gives_back_and_moves_as_the_hero_model_takes_it() {
    let core = rules().core();
    let mut stage = Stage::new(details(&[(0, 19), (13, 4)], &[20, 49]), positions());
    // The Helm off, the Skull Helmet worn in its place: at the give-back the Helm goes to the
    // first position that takes it, none, so the backpack.
    stage.take_worn(0);
    stage.exchange(0);
    stage.take_carried(0);
    stage.wear(0);
    assert!(stage.held().is_none());
    stage.give_back(core);
    assert_eq!(
        listed(&stage.left()),
        (vec![(0, 20), (13, 4), (16, 3)], vec![49, 19])
    );
    let hero = stage.hero().clone();
    let moves = stage.moves(core);
    assert_eq!(moves.len(), 2, "{moves:?}");
    // Picked up from the backpack and put back at its place (play's, the user 2026-12-22), else at
    // its end; one off a worn position, the altar or none at all: nothing to put back.
    let picked = |put_back: bool| {
        let mut stage = Stage::new(details(&[(0, 19)], &[20, 49, 47]), positions());
        stage.take_carried(1);
        if put_back {
            stage.put_back();
        }
        stage.give_back(core);
        (listed(&stage.left()).1, stage.moves(core).len())
    };
    assert_eq!(picked(true), (vec![20, 49, 47], 0));
    assert_eq!(picked(false), (vec![20, 47, 49], 1));
    let mut other = Stage::new(details(&[(0, 19)], &[20]), positions());
    other.put_back();
    other.take_worn(0);
    other.put_back();
    assert!(other.held().is_some());
    other.exchange(0);
    other.take_carried(0);
    other.exchange(0);
    other.put_back();
    assert!(other.held().is_some_and(|t| t.at == Some(0)));
    // Past the ends nothing; an artifact the engine holds elsewhere than the window's: as it is.
    stage.take_carried(9);
    stage.take_worn(99);
    stage.exchange(99);
    assert!(stage.held().is_none() && !stage.lit(core, 0));
    assert_eq!(stage.carry(core, 0), Ok(()));
    stage.renewed(details(&[(0, 19)], &[]));
    assert_eq!(listed(&stage.left()), (vec![(0, 19), (16, 3)], vec![]));
    // A full backpack refuses; what came off it goes on the hero, or stays off it.
    let full: Vec<u16> = vec![49; 64];
    let mut stage = Stage::new(details(&[(0, 19)], &full), positions());
    stage.take_worn(0);
    assert_eq!(stage.carry(core, 0), Err(Refused::Full));
    assert!(stage.worn(99).is_none() && !stage.lit(core, 99));
    // One off a backpack filled up again behind it: worn where it goes.
    let mut stage = Stage::new(
        details(&[(9, 46)], &[vec![19], vec![49; 63]].concat()),
        positions(),
    );
    stage.take_carried(0);
    stage.exchange(0);
    stage.take_worn(9);
    assert_eq!(stage.carry(core, 0), Ok(()));
    stage.give_back(core);
    let left = listed(&stage.left());
    assert_eq!((left.0, left.1.len()), (vec![(0, 19), (16, 3)], 64));
    // Worn on an earlier position of its kind: one move; where it does not go: none.
    let mut stage = Stage::new(details(&[(12, 46)], &[19]), positions());
    stage.take_worn(12);
    stage.wear(9);
    assert_eq!(stage.moves(core).len(), 1);
    stage.take_carried(0);
    stage.wear(3);
    assert_eq!(stage.moves(core).len(), 1);
    // Off the backpack onto the altar and a machine worn elsewhere: each where it goes.
    let mut stage = Stage::new(details(&[(9, 46)], &[49, 47]), positions());
    stage.take_worn(9);
    stage.wear(12);
    stage.turn(true);
    stage.lay_carried();
    assert_eq!(stage.taken().count(), 2);
    stage.give_back(core);
    stage.turn(false);
    let left = listed(&stage.left());
    let moves = stage.moves(core);
    assert!(!moves.is_empty());
    let mut empty = Stage::new(details(&[], &[]), positions());
    empty.turn(true);
    assert_eq!(empty.moves(core), []);
    assert_eq!(left.0, [(12, 46), (16, 3)]);
    assert!(PLACES == 22 && hero.worn.len() == 19);
    let worn = ArtifactPlace::Worn(Position(0));
    assert!(empty.artifact(worn).is_none());
}

#[test]
fn what_the_window_took_off_or_put_on_is_told_for_the_book() {
    // `altar_worn_click` 0x5632A0: the hero's book as it wears its artifacts in the window; the
    // backpack's order and what lies on the altar off it tell nothing.
    let mut stage = Stage::new(details(&[(9, 46), (12, 47)], &[89, 49]), positions());
    let place = |p: usize| ArtifactPlace::Worn(Position(positions()[p]));
    let machine = place(16);
    assert!(stage.worn(16) == Some(machine) && stage.moved().is_empty());
    stage.turn(true);
    stage.take_carried(0);
    stage.exchange(0);
    assert!(stage.moved().is_empty());
    // One on the cursor, then on the altar; the other onto the first's position; the Tome worn.
    stage.take_worn(9);
    assert_eq!(stage.moved(), [(place(9), None)]);
    stage.exchange(1);
    stage.take_worn(12);
    stage.wear(9);
    stage.take_carried(0);
    stage.wear(12);
    let carried = ArtifactPlace::Backpack(0);
    let mut moved = stage.moved();
    moved.sort_unstable_by_key(|(_, to)| *to);
    let mut on = [
        (place(12), Some(positions()[9])),
        (carried, Some(positions()[12])),
    ];
    on.sort_unstable_by_key(|(_, to)| *to);
    assert_eq!(moved, [&[(place(9), None)][..], &on].concat());
}
