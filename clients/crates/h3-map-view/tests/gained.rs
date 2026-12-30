//! `h3_map_view::gained` (E24 M6 T6h, `docs/epics/E24-design-m6.md` §6.48): a gain's combination
//! question from the hero's details the engine tells, on the repository's packs and a writer's map
//! (no original data): what a gain completes, where its question goes in a visit, the assembly's
//! position, and a record's gains with the record's answers.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::model::{Pos as Tile, Version};
use h3_map::writer::{self, ObjectTemplate};
use h3_map::{Limits, MAP_IMPORT_VERSION};
use h3_map_view::art::MapArt;
use h3_map_view::asks::Fade;
use h3_map_view::engine::{self, Art, Gained};
use h3_map_view::finds::Gain;
use h3_map_view::gained::{self, Completed};
use h3_map_view::situation::Situation;
use h3_map_view::timeline::{Answer, Fight, Question};
use h3_protocol::RECORD_FORMAT_VERSION;
use h3_protocol::codec;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AdventureCommand, Answer as WireAnswer, Artifact, ArtifactAt, ArtifactPlace, Consent,
    DetailsTold, GameCommand, GameEvent, GameObservation, GameRecordHeader, HeroDetails, Manage,
    MapIdentity, Pos,
};
use h3_ui::message::MessageBox;
use h3_ui::ui::{Def, Dialog, Item, Label, Shown};

/// The Ring of Vitality, the Ring of Life and the Vial of Lifeblood, and the Elixir of Life they
/// make; the Skull Helmet, a part of another; the Centaur's Axe, of none.
const VITALITY: u16 = 94;
const LIFE: u16 = 95;
const VIAL: u16 = 96;
const ELIXIR: u16 = 131;
const HELMET: u16 = 20;
const AXE: u16 = 7;

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

fn artifact(number: u16) -> Artifact {
    Artifact {
        artifact: number,
        spell: None,
    }
}

/// `details` wearing `worn` (by the engine's position) with `backpack`.
fn wearing(details: &HeroDetails, worn: &[(usize, u16)], backpack: &[u16]) -> HeroDetails {
    let mut details = details.clone();
    details.worn = vec![None; 19];
    for &(at, number) in worn {
        details.worn[at] = Some(artifact(number));
    }
    details.backpack = backpack.iter().map(|&n| artifact(n)).collect();
    details
}

/// A game on a writer's map: its file, its art, Red's first view and the record's header.
struct Game {
    bytes: Vec<u8>,
    art: MapArt,
    view: GameObservation,
    header: GameRecordHeader,
}

const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 1 }, { at = [30, 30], owner = 1, class = 9 }]
view = [0, 0, 0]
"#;

fn game() -> Game {
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &[])
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let state = GameState::new(rules(), &setup, 7).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    Game {
        art: MapArt::from_raw(&raw).unwrap(),
        view: observe(&state, rules(), Viewer::Player(PlayerId::new(0))),
        header: GameRecordHeader {
            format: RECORD_FORMAT_VERSION,
            game: 0,
            player: 0,
            manifest: manifest(rules(), identity),
            first: 1,
        },
        bytes,
    }
}

/// Red's hero in `view`.
fn red(view: &GameObservation) -> (u16, &HeroDetails) {
    let heroes = &view.adventure.heroes;
    let id = heroes.iter().find(|h| h.owner == 0).unwrap().id;
    (id, gained::details(view, id).unwrap())
}

#[test]
fn a_winner_without_what_it_took_of_the_beaten() {
    // E24 L4 (design-last §9.43): one of each artifact taken, a worn one first, one it does not
    // hold left out.
    let g = game();
    let (_, details) = red(&g.view);
    let after = wearing(details, &[(6, LIFE), (9, VIAL)], &[LIFE, HELMET, AXE]);
    let before = gained::without(&after, &[LIFE, HELMET, VITALITY]);
    assert_eq!(before, wearing(details, &[(9, VIAL)], &[LIFE, AXE]));
    let before = gained::without(&after, &[LIFE, LIFE]);
    assert_eq!(before, wearing(details, &[(9, VIAL)], &[HELMET, AXE]));
}

#[test]
fn a_part_gained_and_worn_completes_its_combination_once() {
    let g = game();
    let (id, details) = red(&g.view);
    assert_eq!(gained::details(&g.view, id + 1000), None);
    let core = rules().core();
    let two = wearing(details, &[(6, LIFE), (9, VIAL)], &[]);
    let three = wearing(details, &[(6, LIFE), (7, VITALITY), (9, VIAL)], &[]);
    let mut memory = BTreeSet::new();
    let whole = Completed {
        whole: u32::from(ELIXIR),
        parts: vec![u32::from(VITALITY)],
    };
    assert_eq!(
        gained::completed(core, (&two, &three), &mut memory),
        std::slice::from_ref(&whole)
    );
    // Asked once per player and combination.
    assert_eq!(memory, BTreeSet::from([u32::from(ELIXIR)]));
    assert_eq!(gained::completed(core, (&two, &three), &mut memory), []);
    // Two parts gained at once: asked once, with both; one combination after the other.
    let one = wearing(details, &[(6, LIFE)], &[]);
    let both = Completed {
        parts: vec![u32::from(VITALITY), u32::from(VIAL)],
        ..whole.clone()
    };
    let mut memory = BTreeSet::new();
    assert_eq!(gained::completed(core, (&one, &three), &mut memory), [both]);
    // A part carried, a part short of the others, an artifact of no combination: nothing.
    let mut memory = BTreeSet::new();
    let carried = wearing(details, &[(6, LIFE), (9, VIAL)], &[VITALITY]);
    let helmet = wearing(details, &[(0, HELMET), (6, LIFE), (9, VIAL)], &[]);
    let axe = wearing(details, &[(3, AXE), (6, LIFE), (9, VIAL)], &[]);
    // A second part of a kind worn already, its combination short of another.
    let again = wearing(details, &[(6, LIFE), (7, LIFE), (9, VIAL)], &[]);
    for after in [&carried, &helmet, &axe, &again, &two] {
        assert_eq!(gained::completed(core, (&two, after), &mut memory), []);
    }
    assert!(memory.is_empty());
    // A combination itself is remembered, worn or carried, and asks nothing.
    for whole in [
        wearing(details, &[(6, LIFE), (9, VIAL)], &[ELIXIR]),
        wearing(details, &[(6, LIFE), (9, VIAL), (10, ELIXIR)], &[]),
    ] {
        let mut memory = BTreeSet::new();
        assert_eq!(gained::completed(core, (&two, &whole), &mut memory), []);
        assert_eq!(memory, BTreeSet::from([u32::from(ELIXIR)]));
    }
    // The assembly's position: the highest worn part's.
    let at = |details, whole: u32| gained::part_at(core, details, whole);
    assert_eq!(at(&three, u32::from(ELIXIR)), Some(9));
    assert_eq!(at(&axe, 132), None);
    assert_eq!(at(&three, u32::MAX), None);
    assert_eq!(at(&three, 9999), None);
}

/// A box showing the frame `frame` of `def`, named by its place.
fn boxed(x: i32, def: &str, frame: u32) -> Arc<MessageBox> {
    showing(x, def, &[frame])
}

/// A box showing the frames `frames` of `def` in their order, named by its place.
fn showing(x: i32, def: &str, frames: &[u32]) -> Arc<MessageBox> {
    let label = "id = 1\nat = [0, 0]\nsize = [1, 1]\nfont = \"a\"\nfont_palette = \"b\"\ncolour = 1\nalign = 0";
    let label = Item::Label(toml::from_str::<Label>(label).unwrap());
    let picture: Def = toml::from_str("id = 2\nat = [0, 0]\nsize = [44, 44]").unwrap();
    let pictures = frames.iter().map(|&frame| {
        Item::Def(Def {
            def: Some(def.into()),
            frame,
            ..picture.clone()
        })
    });
    let items = std::iter::once(label).chain(pictures).collect();
    Arc::new(MessageBox {
        dialog: Dialog {
            place: [x, 0],
            shadow: None,
            items,
        },
        shown: Shown::default(),
    })
}

/// A gain's question, hosted as play's.
fn question() -> Question {
    Question {
        asked: boxed(9, "artifact.def", u32::from(ELIXIR)),
        chooses: false,
        yes: None,
        no: None,
        attacker: None,
        second: None,
        hosted: Some(gained::FIRST),
        window: false,
        shipyard: None,
    }
}

#[test]
fn a_reward_s_question_comes_at_its_part_s_gift() {
    let gold = boxed(1, "resour82.def", 6);
    let ring = boxed(2, "artifact.def", u32::from(VITALITY));
    let of = |whole: u32, parts: &[u32]| Completed {
        whole,
        parts: parts.to_vec(),
    };
    let elixir = of(u32::from(ELIXIR), &[u32::from(VITALITY)]);
    let places = |boxes: &[&Arc<MessageBox>], granted, asked: &[Completed]| {
        let boxes = boxes.iter().map(|b| &***b);
        let placed = gained::places(boxes, "artifact.def", granted, asked.to_vec());
        (placed.into_iter())
            .map(|(at, gain)| (at, gain.whole))
            .collect::<Vec<_>>()
    };
    let asked = [elixir.clone()];
    // Pandora's before the box that shows it, a visit's after its boxes; one no box shows last.
    assert_eq!(places(&[&gold, &ring], true, &asked), [(1, 131)]);
    assert_eq!(places(&[&gold, &ring], false, &asked), [(2, 131)]);
    assert_eq!(places(&[&gold], true, &asked), [(1, 131)]);
    assert_eq!(places(&[], true, &asked), [(0, 131)]);
    // A box of eight (`grant_rewards` 0x4A0458): shown before its eighth's gift; the ninth's own
    // box after it. Several in their gifts' order, a combination's by its last part.
    let eight = showing(3, "artifact.def", &[7, 20, 55, 54, 40, 56, 41, 94]);
    let more = showing(4, "artifact.def", &[96, 60]);
    let boxes = [&gold, &eight, &more];
    assert_eq!(places(&boxes, true, &asked), [(2, 131)]);
    let several = [
        of(137, &[60]),
        of(u32::from(ELIXIR), &[94, 95]),
        of(130, &[56, 54, 55]),
    ];
    assert_eq!(
        places(&boxes, true, &several),
        [(1, 130), (2, 137), (3, 131)]
    );
    let several = [of(137, &[60]), elixir, of(130, &[56, 54, 55])];
    assert_eq!(
        places(&boxes, true, &several),
        [(1, 130), (2, 131), (2, 137)]
    );
    assert_eq!(
        places(&boxes, false, &several),
        [(3, 130), (3, 131), (3, 137)]
    );
    let gain = Gain {
        experience: 5,
        ..Gain::default()
    };
    let fight = Fight {
        attacker: Some(0),
        battle: 3,
        winner: 0,
        after: h3_map_view::timeline::AfterBattle::of_guards(0, false),
        experience: 0,
        object: None,
        army: None,
        mana: None,
        defender: None,
        defender_levels: Vec::new(),
        defender_wait: None,
        hidden: None,
        wake: Default::default(),
    };
    let whole = Answer {
        boxes: vec![
            (Arc::clone(&gold), Gain::default()),
            (Arc::clone(&ring), Gain::default()),
        ],
        gain,
        taken: Some((4, Fade::Pickup)),
        fight: Some(fight.clone()),
        ..Answer::default()
    };
    let mut answer = whole.clone();
    let mut rest = None;
    gained::pose(&mut answer, 1, |left| {
        rest = Some(left);
        question()
    });
    // The boxes before it, the battle first; then the question; the rest its answer's, either.
    assert_eq!(answer.boxes, [(Arc::clone(&gold), Gain::default())]);
    assert_eq!(answer.fight, Some(fight));
    assert_eq!(answer.then.as_deref(), Some(&question()));
    assert_eq!((answer.gain, answer.taken), (Gain::default(), None));
    let rest = rest.unwrap();
    assert_eq!(rest.boxes, [(ring, Gain::default())]);
    assert_eq!((rest.gain, rest.taken), (gain, Some((4, Fade::Pickup))));
    assert!(rest.marks && rest.fight.is_none() && rest.then.is_none());
    // Past the last box: after them all.
    let mut answer = whole;
    gained::pose(&mut answer, usize::MAX, |left| {
        assert!(left.boxes.is_empty());
        question()
    });
    assert_eq!(answer.boxes.len(), 2);
}

/// A recorded question's own answer, and the rest after each of a chain of them.
#[test]
fn the_next_question_of_an_answer_goes_in_what_the_one_before_it_left() {
    let mut answer = Answer {
        boxes: vec![
            (boxed(1, "artifact.def", 94), Gain::default()),
            (boxed(2, "artifact.def", 56), Gain::default()),
        ],
        ..Answer::default()
    };
    let recorded = |yes| {
        move |rest| Question {
            yes: if yes {
                Some(Answer::clone(&rest))
            } else {
                None
            },
            no: if yes { None } else { Some(rest) },
            ..question()
        }
    };
    gained::pose(&mut answer, 0, recorded(true));
    let rest = gained::rest_after(&mut answer, 1).unwrap();
    assert_eq!(rest.boxes.len(), 2);
    gained::pose(rest, 1, recorded(false));
    assert_eq!(gained::rest_after(&mut answer, 1).unwrap().boxes.len(), 1);
    assert_eq!(gained::rest_after(&mut answer, 2).unwrap().boxes.len(), 1);
    assert!(gained::rest_after(&mut answer, 0).unwrap().boxes.is_empty());
    assert_eq!(gained::rest_after(&mut answer, 3), None);
    // A hosted question has none of its own.
    assert_eq!(gained::own(&mut question()), None);
}

#[test]
fn a_find_s_question_comes_before_its_object_is_taken() {
    let at = Tile { x: 3, y: 4, z: 0 };
    let gain = Gain {
        experience: 5,
        ..Gain::default()
    };
    // Taken: its gain at the dissolve's end.
    let mut found = gained::alone(at, 7);
    (found.gain, found.taken) = (gain, Some(4));
    let mut rest = None;
    gained::pose_find(&mut found, |left| {
        rest = Some(left);
        question()
    });
    assert_eq!((found.at, found.walk), (at, Some(7)));
    assert_eq!(found.ask, Some(question()));
    assert_eq!((found.gain, found.taken), (Gain::default(), None));
    let rest = rest.unwrap();
    assert_eq!(rest.taken, Some((4, Fade::Pickup)));
    assert_eq!((rest.gain, rest.after), (Gain::default(), gain));
    assert!(rest.marks);
    // Standing: its gain at once.
    let mut found = gained::alone(at, 7);
    found.gain = gain;
    gained::pose_find(&mut found, |left| {
        assert_eq!(
            (left.gain, left.after, left.taken),
            (gain, Gain::default(), None)
        );
        question()
    });
}

#[test]
fn an_event_s_question_comes_before_the_box_that_shows_its_artifact() {
    // `grant_rewards` 0x49FA90 at an event (0x4A0FAA): the boxes before it the event's, the others the
    // question's answer's.
    let at = Tile { x: 3, y: 4, z: 0 };
    let shows = |mana| Gain {
        mana,
        ..Gain::default()
    };
    let told = |found: &h3_map_view::timeline::Found| {
        let boxes = found.first.iter().map(|(_, gain)| gain.mana);
        boxes.collect::<Vec<_>>()
    };
    for (cut, before, after) in [(1, vec![1], vec![2, 3]), (9, vec![1, 2, 3], vec![])] {
        let mut found = gained::alone(at, 7);
        found.first = (1..=3)
            .map(|k| (boxed(k, "artifact.def", 7), shows(k)))
            .collect();
        found.gain = shows(4);
        let mut rest = None;
        gained::pose_event(&mut found, cut, |left| {
            rest = Some(left);
            question()
        });
        assert_eq!((told(&found), &found.ask), (before, &Some(question())));
        let rest = rest.unwrap();
        let left: Vec<_> = rest.boxes.iter().map(|(_, gain)| gain.mana).collect();
        assert_eq!((left, rest.gain, rest.taken), (after, shows(4), None));
    }
}

/// The gains of a record of `messages` on `g`'s map.
fn gains(g: &Game, messages: Vec<ServerMessage>) -> Vec<Gained> {
    gains_in(Version::Sod, g, messages)
}

/// [`gains`], the map of `version`.
fn gains_in(version: Version, g: &Game, messages: Vec<ServerMessage>) -> Vec<Gained> {
    let mut lines = vec![codec::encode_text(&g.header), String::new()];
    let first = ServerMessage::GameSnapshot {
        n: 1,
        observation: g.view.clone(),
    };
    lines.extend([first].iter().chain(&messages).map(codec::encode_text));
    let mut loaded = engine::load(&lines.join("\n"), &g.bytes, rules()).unwrap();
    loaded.file.as_mut().unwrap().raw.header.version = version;
    let templates: Vec<ObjectTemplate> = Vec::new();
    engine::played(&loaded, Art::File(&g.art), rules(), &templates)
        .unwrap()
        .gains
}

#[test]
fn a_record_s_gains_are_asked_once_with_the_record_s_answer() {
    let mut g = game();
    let (id, details) = red(&g.view);
    let bare = details.clone();
    let two = wearing(&bare, &[(6, LIFE), (9, VIAL)], &[]);
    let three = wearing(&bare, &[(6, LIFE), (7, VITALITY), (9, VIAL)], &[]);
    let info = g.view.heroes.iter_mut().find(|h| h.id == id).unwrap();
    info.details = Some(two.clone());
    let command = |command| ServerMessage::GameAccepted {
        n: 50,
        seq: 5,
        command,
    };
    let events = || ServerMessage::GameEvents {
        n: 51,
        events: Vec::<GameEvent>::new(),
    };
    let told = |details: &HeroDetails| ServerMessage::GameDetails {
        n: 52,
        details: vec![DetailsTold {
            hero: id,
            details: details.clone(),
        }],
    };
    let walk = || {
        let path = vec![Pos {
            x: 11,
            y: 10,
            level: 0,
        }];
        command(GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero: id, path },
        })
    };
    let manage = |manage| command(GameCommand::Manage { manage });
    let assemble = |at| manage(Manage::Assemble { hero: id, at });
    let completed = Completed {
        whole: u32::from(ELIXIR),
        parts: vec![u32::from(VITALITY)],
    };
    let gained = |visit, answer, yes| Gained {
        visit,
        answer,
        completed: completed.clone(),
        yes,
    };
    // A walk's visit's, assembled next; the part of another combination assembled answers none.
    let picked = || vec![walk(), events(), told(&three)];
    let then = |more: Vec<ServerMessage>| gains(&g, picked().into_iter().chain(more).collect());
    assert_eq!(then(vec![assemble(9), events()]), [gained(0, None, true)]);
    assert_eq!(then(vec![assemble(0), events()]), [gained(0, None, false)]);
    // Another walk between: its answer was no.
    assert_eq!(
        then(vec![walk(), events(), assemble(9), events()]),
        [gained(0, None, false)]
    );
    // An answer's, past a visit without details told; the hero's details told again change nothing.
    let accept = command(GameCommand::Answer {
        answer: WireAnswer::Offer {
            consent: Consent::Accept,
        },
    });
    let boxed = vec![
        walk(),
        events(),
        accept,
        events(),
        told(&three),
        told(&three),
    ];
    assert_eq!(gains(&g, boxed), [gained(0, Some(0), false)]);
    // A drop that completes it (the hero screen's question) is remembered, no visit's.
    let drop = manage(Manage::Artifact {
        from: ArtifactAt {
            hero: id,
            place: ArtifactPlace::Backpack { index: 0 },
        },
        to: ArtifactAt {
            hero: id,
            place: ArtifactPlace::Worn { position: 7 },
        },
    });
    let dropped = vec![
        drop,
        events(),
        told(&three),
        walk(),
        events(),
        told(&two),
        walk(),
        events(),
        told(&three),
    ];
    assert_eq!(gains(&g, dropped), []);
    // Details told after no command, or for a hero not the viewer's: nothing.
    assert_eq!(gains(&g, vec![told(&three)]), []);
    let end = command(GameCommand::EndTurn {});
    assert_eq!(gains(&g, vec![end, events(), told(&three)]), []);
    // Before SoD nothing is asked.
    assert_eq!(gains_in(Version::Ab, &g, picked()), []);
}
