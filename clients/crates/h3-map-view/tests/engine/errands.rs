//! A Seer's Hut's, a Quest Guard's and a border's visit (E24 L9b, design-last §9.98): a real game's,
//! played by a session and read back from its record, and what the view's facts make of each event.

use h3_contracts::PlayerId;
use h3_map::Limits;
use h3_map::model::Pos;
use h3_map::writer::{self, ObjectTemplate};
use h3_map_view::asks::{Ask, QuestAsk};
use h3_map_view::engine::errands::{Errand, worded};
use h3_map_view::engine::visits::{self, Answered, Laid, Placed, Told};
use h3_map_view::engine::{self, Art, Creatures, Played};
use h3_map_view::finds::plain::Plain;
use h3_map_view::finds::{Find, Gain, Told as Said};
use h3_map_view::hover::contents::Mission;
use h3_map_view::situation::Situation;
use h3_map_view::tables;
use h3_protocol::codec;
use h3_protocol::session::game::{Clock, CommandBounds, GameOptions, GameSession, Spectators};
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, Answer, ArmyStack, Consent, Decision, GameCommand, GameEvent,
    GameObservation, Known, KnownObject, LevelUp, Offer, OfferKind, Pos as WirePos, PrimarySkill,
    QuestLogEntry, QuestMission, QuestRefusal, QuestText, Reward,
};
use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;

use super::{Game, events, game_on, header_on, rules};

/// Red's hero at (10, 10) amid a hut asking level 9 of him by a deadline (its entrance (10, 9)), a
/// guard of a quest he meets (11, 10), a hut without one (its entrance (9, 10)) and a Border Guard
/// (9, 9) whose tent stands on (12, 9); south-east a hut of a quest he meets (its entrance (13, 11)).
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2 }, { at = [34, 34], owner = 1, class = 9 }]
view = [0, 0, 0]
objects = [
    { def = "seer.def", at = [11, 9], quest = { level = 9 }, deadline = 5, reward = { luck = 1 } },
    { def = "guard.def", at = [11, 10], quest = { player = 0 }, texts = ["Halt!", "", "Pass?"] },
    { def = "seer.def", at = [10, 10] },
    { def = "border.def", at = [9, 9] },
    { def = "tent.def", at = [12, 9] },
    { def = "seer.def", at = [14, 11], quest = { player = 0 }, reward = { experience = 100 } },
]
"#;

fn templates() -> Vec<ObjectTemplate> {
    let of = |def: &str, passable: &str, entrance: &str, class: u32| {
        let line =
            format!("{def} {passable:1<48} {entrance:0<48} 111111111 011111111 {class} 0 0 0");
        ObjectTemplate::from_objects_txt(&line).unwrap()
    };
    vec![
        of("seer.def", "10", "01", 83),
        of("guard.def", "0", "1", 215),
        of("border.def", "0", "1", 9),
        of("tent.def", "0", "1", 10),
    ]
}

fn pos(x: u16, y: u16) -> WirePos {
    WirePos { x, y, level: 0 }
}

/// [`MAP`]'s file.
fn file() -> Vec<u8> {
    let (map, extras) = {
        let situation = Situation::parse(MAP).unwrap();
        let (map, extras) = situation.build(&[].into(), &templates()).unwrap();
        (map, (extras, situation))
    };
    let (extras, situation) = extras;
    let layout = situation.layout(&extras);
    let bytes = writer::write_laid_out(&map, &extras, &layout, situation.format()).unwrap();
    writer::gzip(&bytes)
}

/// Red's game on [`MAP`] with `commands` played, as its record tells it.
fn played(commands: &[GameCommand]) -> (Game, Played) {
    played_on(commands, &[])
}

/// [`played`]'s with `messages` told after the commands'.
fn played_on(commands: &[GameCommand], messages: &[ServerMessage]) -> (Game, Played) {
    let g = game_on(file());
    let raw = h3_map::read(&g.bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let options = GameOptions {
        game: 3,
        checkpoint_every: 0,
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let manifest = header_on(&g.bytes).manifest;
    let mut out = Vec::new();
    let prepared = GameSession::prepare(rules(), &setup, 7, manifest, options, true).unwrap();
    let pictures = h3_map_view::art::told::map_pictures(&raw).unwrap();
    let prepared = prepared.pictured(std::sync::Arc::new(pictures)).unwrap();
    let mut session = prepared.launch(&mut out);
    let red = PlayerId::new(0);
    for (seq, command) in (1..).zip(commands) {
        session.play(red, seq, command.clone(), &mut out).unwrap();
    }
    let mut lines = vec![session.record(red).unwrap().trim_end().to_owned()];
    lines.extend(messages.iter().map(codec::encode_text));
    let loaded = engine::load(&lines.join("\n"), &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    (g, played)
}

/// Red's hero's walk to `to`.
fn walk(g: &Game, to: &[(u16, u16)]) -> GameCommand {
    let hero = (g.observation.adventure.heroes.iter())
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let path = to.iter().map(|&(x, y)| pos(x, y)).collect();
    GameCommand::Adventure {
        command: AdventureCommand::MoveHero { hero, path },
    }
}

fn answer(consent: Consent) -> GameCommand {
    let answer = Answer::Offer { consent };
    GameCommand::Answer { answer }
}

/// The seers' and the guards' texts, in short.
fn texts() -> Catalogue {
    let forms = |text: &str| {
        let forms = [
            "seer-1", "seer-2", "seer-3", "guard-1", "guard-2", "guard-3",
        ];
        let rows: Vec<String> = [1, 9]
            .iter()
            .flat_map(|kind| forms.map(|form| format!(r#""{kind}_{form}": "{text} {kind}""#)))
            .collect();
        rows.join(", ")
    };
    let named = |key: &str, text: &str| {
        let forms = [
            "seer-1", "seer-2", "seer-3", "guard-1", "guard-2", "guard-3",
        ];
        forms
            .map(|form| format!(r#""{key}_{form}": "{text}""#))
            .join(", ")
    };
    let json = format!(
        r#"{{ "map": {{ "quest-first": {{ {} }}, "quest-next": {{ {} }}, "quest-done": {{ {} }},
            "quest": {{ {}, {}, {} }} }} }}"#,
        forms("ask"),
        forms("wait"),
        forms("take"),
        named("days", "{{days}} left"),
        named("empty", "empty"),
        named("expired", "late"),
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The boxes of a visit's errand.
fn boxes(visit: &engine::Visit) -> Vec<String> {
    let errand = visit.errand.as_ref().unwrap();
    let told = errand.boxes(&visit.events, &texts(), (0, Bugs::Fixed));
    told.into_iter().map(|(told, _)| told.text).collect()
}

/// `visit` laid out on an object of `class`, with the decision open at its walk's end in play.
fn laid(visit: &engine::Visit, class: u32, beside: bool, open: Option<Decision>) -> Option<Laid> {
    let text = include_str!("../../../../map/assets/base.toml");
    let art = tables::load(&[tables::parse(text).unwrap()], "base").unwrap();
    let placed = |v: &engine::Visit| {
        Some(Placed {
            at: v.at,
            object: 3,
            class: [class, 0],
            word: None,
            beside,
        })
    };
    let open = open.map(|decision| vec![(visit.walk, decision)]);
    let one = core::slice::from_ref(visit);
    visits::lay(one, open.as_deref(), placed, &art.map.finds, |_| {
        String::new()
    })
    .pop()
}

#[test]
fn a_hut_s_visits_tell_its_quest_and_light_the_log() {
    // The proposal, then the progress text, each with the days left; the log's button from the first
    // on, by its walk; a hut without a quest its empty message, its seer known.
    let (g, _) = played(&[]);
    let (_, played) = played(&[
        walk(&g, &[(10, 9)]),
        walk(&g, &[(10, 10)]),
        walk(&g, &[(10, 9)]),
        walk(&g, &[(10, 10)]),
        walk(&g, &[(9, 10)]),
    ]);
    let visits = &played.visits;
    assert_eq!(boxes(&visits[0]), ["ask 1 4 left"]);
    assert_eq!(boxes(&visits[2]), ["wait 1 4 left"]);
    assert_eq!(boxes(&visits[4]), ["empty"]);
    let first = visits[0].errand.as_ref().unwrap();
    let asked = first.asked.as_ref().unwrap();
    assert_eq!(asked.quest.mission, Mission::Level(9));
    assert_eq!((asked.deadline, first.day), (Some(5), 1));
    assert!(asked.seer.is_some() && asked.seer == first.seer);
    let empty = visits[4].errand.as_ref().unwrap();
    assert!(empty.asked.is_none() && empty.seer.is_some() && empty.seer != first.seer);
    assert_eq!(empty.question(&texts()), None);
    assert!(visits[1].errand.is_none());
    assert_eq!(played.logs, [(0, true)]);
    let shown = laid(&visits[0], 83, false, None).unwrap();
    assert_eq!((&shown.told, shown.blocks), (&Told::Errand, false));
}

#[test]
fn a_met_guard_s_question_is_the_player_s_and_its_answer_the_record_s() {
    // At a first visit the map's own proposal, then its own question; declined it stands, asked again
    // with no box; accepted it is gone, and its quest from the log.
    let (g, _) = played(&[]);
    let walks = [(11, 10)];
    let (_, played) = played(&[
        walk(&g, &walks),
        answer(Consent::Decline),
        walk(&g, &walks),
        answer(Consent::Accept),
    ]);
    let [no, yes] = &played.visits[..] else {
        panic!("{:?}", played.visits);
    };
    assert_eq!(boxes(no), ["Halt!"]);
    assert_eq!(boxes(yes), [""; 0]);
    for visit in [no, yes] {
        let told = visit.errand.as_ref().unwrap().question(&texts());
        assert_eq!(
            told.map(|t| (t.text, t.pictures)),
            Some(("Pass?".into(), vec![]))
        );
    }
    // A quest to belong to a colour is in no log.
    assert_eq!(played.logs.last().map(|&(_, lit)| lit), Some(false));
    for (visit, answered) in [(no, Answered::No), (yes, Answered::Yes)] {
        let shown = laid(visit, 215, true, None).unwrap();
        let Told::Ask {
            ask: Ask::Quest(quest),
            answered: told,
            ..
        } = shown.told
        else {
            panic!("{:?}", shown.told);
        };
        assert!(quest.guard && told == answered && shown.blocks);
    }
    assert!(visits::removes(&yes.answers[0].1));
}

#[test]
fn a_met_hut_s_question_shows_its_reward_and_gives_it() {
    let (g, _) = played(&[]);
    let (_, played) = played(&[
        walk(&g, &[(10, 11), (11, 12), (12, 12), (13, 11)]),
        answer(Consent::Accept),
    ]);
    let visit = &played.visits[0];
    let errand = visit.errand.as_ref().unwrap();
    assert_eq!(boxes(visit), ["ask 9"]);
    let told = errand.question(&texts()).unwrap();
    assert_eq!(
        (told.text.as_str(), told.pictures),
        ("take 9", vec![(17, 100)])
    );
    let Told::Ask {
        ask: Ask::Quest(quest),
        ..
    } = laid(visit, 83, false, None).unwrap().told
    else {
        panic!("no question");
    };
    assert_eq!((quest.gain.experience, quest.guard), (100, false));
}

#[test]
fn a_border_tells_its_key() {
    // ADVEVENT 18 without the key, 19 as the tent gives it, 20 as it is held already.
    let (g, _) = played(&[]);
    let (_, played) = played(&[
        walk(&g, &[(9, 9)]),
        walk(&g, &[(11, 9), (12, 9)]),
        walk(&g, &[(11, 9)]),
        walk(&g, &[(12, 9)]),
    ]);
    let plain = |visit: &engine::Visit, class, beside| match laid(visit, class, beside, None)
        .map(|laid| laid.told)
    {
        Some(Told::Find {
            find: Find::Plain(plain),
            ..
        }) => Some(plain),
        _ => None,
    };
    let visits = &played.visits;
    assert_eq!(plain(&visits[0], 9, true), Some(Plain::Locked));
    assert_eq!(plain(&visits[0], 212, true), Some(Plain::Locked));
    // Through a gate whose key is held: nothing.
    assert_eq!(plain(&visits[0], 212, false), None);
    assert_eq!(plain(&visits[1], 10, false), Some(Plain::Key));
    assert_eq!(plain(&visits[3], 10, false), Some(Plain::KeyHeld));
    // A question answered there is its own.
    let mut asked = visits[3].clone();
    asked.answers = vec![(
        Answer::Offer {
            consent: Consent::Decline,
        },
        Vec::new(),
    )];
    assert_eq!(plain(&asked, 10, false), None);
    assert_eq!(plain(&asked, 9, true), None);
}

/// The type of the synthetic quest object at (5, 5).
const HUT: (u16, WirePos) = (
    900,
    WirePos {
        x: 5,
        y: 5,
        level: 0,
    },
);

fn entry(reward: Option<Reward>) -> QuestLogEntry {
    QuestLogEntry {
        object_type: HUT.0,
        anchor: HUT.1,
        mission: QuestMission::Level { level: 1 },
        deadline: None,
        reward,
        variant: 0,
        seer: Some(3),
        hero: None,
    }
}

fn offer(kind: OfferKind) -> Decision {
    Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: HUT.0,
            anchor: HUT.1,
            kind,
        },
    }
}

fn shown(shown: QuestText, text: Option<&str>) -> GameEvent {
    GameEvent::Adventure {
        event: AdventureEvent::QuestShown {
            hero: 0,
            object_type: HUT.0,
            anchor: HUT.1,
            shown,
            text: text.map(String::from),
        },
    }
}

/// Red's first view with nothing known of the quests.
fn view() -> GameObservation {
    played(&[]).0.observation
}

#[test]
fn an_errand_is_what_the_view_knows_as_it_is_told() {
    let creatures = Creatures::new(rules());
    let mut view = view();
    let opened = GameEvent::OfferOpened {
        player: 0,
        hero: 0,
        object_type: HUT.0,
        anchor: HUT.1,
    };
    let told =
        |events: &[GameEvent], view: &GameObservation| Errand::told(events, view, &creatures);
    // An offer of an object no log holds is no quest's; nothing told, none.
    assert_eq!(told(core::slice::from_ref(&opened), &view), None);
    assert_eq!(told(&[], &view), None);
    // Told before its log (`GameQuests` comes after): the log's quest then, its reward's creatures by
    // the original's numbers; once known it stays.
    let first = [shown(QuestText::Proposal, None)];
    let mut errand = told(&first, &view).unwrap();
    assert_eq!((&errand.asked, errand.seer), (&None, None));
    assert_eq!(errand.boxes(&first, &texts(), (0, Bugs::Fixed)), []);
    let handle = (0..).find(|&h| creatures.number(h) == 13).unwrap();
    let mut reward = played_reward();
    reward.creatures = vec![ArmyStack {
        slot: 0,
        creature: handle,
        count: 2,
    }];
    view.quests = vec![entry(Some(reward))];
    errand.log(&view, &creatures);
    assert_eq!(errand.seer, Some(3));
    let question = errand.question(&texts()).unwrap();
    assert_eq!(question.pictures, [(21, (2 << 16) | 13)]);
    let known = errand.clone();
    view.quests.clear();
    errand.log(&view, &creatures);
    assert_eq!(errand, known);
    view.quests = vec![entry(None)];
    assert!(told(&[opened], &view).unwrap().asked.is_some());
    // A hut's seer known without a quest; another object's knowledge is not its.
    view.quests.clear();
    let seen = |object_type, seer| KnownObject {
        object_type,
        anchor: HUT.1,
        known: Known::Seer { seer },
    };
    view.adventure.known = vec![seen(HUT.0 + 1, 8), seen(HUT.0, 7)];
    assert_eq!(told(&first, &view).unwrap().seer, Some(7));
}

/// A reward of nothing.
fn played_reward() -> Reward {
    Reward {
        experience: 0,
        primary: [0; 4],
        skills: vec![],
        mana: 0,
        morale: 0,
        luck: 0,
        artifacts: vec![],
        spells: vec![],
        resources: vec![],
        creatures: vec![],
    }
}

#[test]
fn a_quest_s_question_open_as_the_view_begins_is_its_errand_s() {
    let creatures = Creatures::new(rules());
    let mut view = view();
    let reward = Reward {
        experience: 100,
        ..played_reward()
    };
    view.quests = vec![entry(Some(reward.clone()))];
    let quest = offer(OfferKind::Quest {
        text: Some("Give it?".into()),
        experience: 110,
        reward: Some(reward),
        price: Vec::new(),
    });
    let mut errand = Errand::asking(&quest, &view, &creatures).unwrap();
    let said = Said {
        text: "Give it?".into(),
        pictures: vec![(17, 110)],
    };
    assert_eq!(errand.question(&texts()), Some(said));
    // Another question is none of it.
    let pass = offer(OfferKind::Pass {});
    assert_eq!(Errand::asking(&pass, &view, &creatures), None);
    let before = errand.clone();
    errand.offered(&pass);
    assert_eq!(errand, before);
    let level = Decision::LevelUp {
        level_up: LevelUp {
            hero: 0,
            level: 2,
            primary: PrimarySkill::Attack,
            offers: [0, 1],
            levels: [1, 1],
        },
    };
    assert_eq!(Errand::asking(&level, &view, &creatures), None);
    errand.offered(&level);
    assert_eq!(errand, before);
}

#[test]
fn a_quest_s_question_outside_its_walk_has_its_errand_s_words() {
    // R-l9b-1: over the map, or after another question's answer.
    let creatures = Creatures::new(rules());
    let mut view = view();
    let reward = Reward {
        experience: 100,
        ..played_reward()
    };
    let quest = offer(OfferKind::Quest {
        text: None,
        experience: 110,
        reward: Some(reward.clone()),
        price: Vec::new(),
    });
    let empty = || {
        let ask = visits::opened(&quest, [83, 0], None, "").unwrap();
        assert!(matches!(&ask, Ask::Quest(ask) if ask.told.text.is_empty()));
        ask
    };
    // The view holds no quest there: no box, never one without its words.
    let said = |ask, view: &GameObservation, decision: &Decision| {
        worded(ask, (decision, view, &creatures), &texts())
    };
    assert_eq!(said(empty(), &view, &quest), None);
    view.quests = vec![entry(Some(reward))];
    let question = Errand::asking(&quest, &view, &creatures)
        .and_then(|errand| errand.question(&texts()))
        .unwrap();
    assert!(!question.text.is_empty());
    assert_eq!(question.pictures, [(17, 110)]);
    let Some(Ask::Quest(asked)) = said(empty(), &view, &quest) else {
        panic!("the quest's question");
    };
    assert_eq!(
        *asked,
        QuestAsk {
            told: question,
            gain: Gain::default(),
            guard: false,
        }
    );
    // Another decision's is as it is.
    let pass = offer(OfferKind::Pass {});
    assert_eq!(said(Ask::Pass, &view, &pass), Some(Ask::Pass));
}

fn quests(quests: Vec<QuestLogEntry>) -> ServerMessage {
    ServerMessage::GameQuests { n: 52, quests }
}

#[test]
fn a_quest_gone_in_another_s_turn_is_the_next_walk_s() {
    // R-l9b-5: Red's last visit of his turn lit the button; Blue completes that quest in its turn.
    let turn = |player| {
        events(vec![
            GameEvent::TurnEnded { player: 1 - player },
            GameEvent::TurnStarted { player },
        ])
    };
    let (g, _) = played(&[]);
    let logs = |messages: &[ServerMessage]| {
        let (_, played) = played_on(&[walk(&g, &[(10, 9)])], messages);
        played.logs
    };
    let lit = logs(&[]);
    assert_eq!(lit.last(), Some(&(0, true)));
    let after = |key| [&lit[..], &[(key, false)]].concat();
    assert_eq!(logs(&[quests(Vec::new())]), after(0));
    assert_eq!(logs(&[turn(1), quests(Vec::new())]), after(1));
}

#[test]
fn a_refused_quest_tells_why_after_its_proposal() {
    // MCL-Q567 (b): a first visit's proposal, then the client's own words in a box of their own.
    let creatures = Creatures::new(rules());
    let mut view = view();
    view.quests = vec![entry(None)];
    let events = [
        shown(QuestText::Proposal, None),
        shown(
            QuestText::Refused {
                why: QuestRefusal::LastCreature,
            },
            None,
        ),
    ];
    let errand = Errand::told(&events, &view, &creatures).unwrap();
    let mut texts = texts();
    let own = r#"{ "map": { "quest-refused": { "creature": "none left" } } }"#;
    texts.packs.push(Pack::from_json("en", own).unwrap());
    let told = errand.boxes(&events, &texts, (0, Bugs::Fixed));
    let said: Vec<_> = (told.iter())
        .map(|(t, list)| (t.text.as_str(), *list))
        .collect();
    assert_eq!(said[1..], [("none left", false)]);
    assert!(said[0].0.starts_with("ask 1") && told[1].0.pictures.is_empty());
}

#[test]
fn an_expired_guard_tells_its_variant() {
    let creatures = Creatures::new(rules());
    let events = [shown(QuestText::Expired { variant: 2 }, None)];
    let errand = Errand::told(&events, &view(), &creatures).unwrap();
    let told = errand.boxes(&events, &texts(), (0, Bugs::Fixed));
    assert_eq!(told[0].0.text, "late");
}

#[test]
fn a_quest_s_question_in_play_is_open_until_answered() {
    let (g, _) = played(&[]);
    let (_, asked) = played(&[walk(&g, &[(11, 10)])]);
    let (_, taken) = played(&[
        walk(&g, &[(10, 11), (11, 12), (12, 12), (13, 11)]),
        answer(Consent::Accept),
    ]);
    let quest = offer(OfferKind::Quest {
        text: None,
        experience: 0,
        reward: None,
        price: Vec::new(),
    });
    // Answered, what the engine gave (the record's).
    let told = laid(&taken.visits[0], 83, false, Some(quest.clone()))
        .unwrap()
        .told;
    let Told::Ask {
        ask: Ask::Quest(given),
        answered: Answered::Yes,
        ..
    } = told
    else {
        panic!("{told:?}");
    };
    assert_eq!((given.gain.experience, given.guard), (100, false));
    let shown = laid(&asked.visits[0], 215, true, Some(quest)).unwrap();
    let Told::Ask { ask, answered, .. } = shown.told else {
        panic!("{:?}", shown.told);
    };
    assert!(matches!(ask, Ask::Quest(ref quest) if quest.guard));
    assert_eq!(
        (answered, shown.at),
        (Answered::Open, Pos { x: 11, y: 10, z: 0 })
    );
}
