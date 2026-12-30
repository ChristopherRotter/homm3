//! What a battle on the map leaves its winner (E24 L4, `docs/epics/E24-design-last.md` §9.42), by the
//! events the record tells from the battle's end on: the creatures raised, an event's text before it,
//! a monster's treasure, a guarded artifact's prize, a garrison's flag, a reward's level-ups.

use std::path::Path;

use h3_map::model::Pos;
use h3_map_view::engine::visits::{self, Placed, Spoils, Told};
use h3_map_view::engine::{Battled, Held, Visit};
use h3_map_view::finds::spoils::Treasure;
use h3_map_view::finds::{Find, FindArt, Gain};
use h3_map_view::live::Stack;
use h3_map_view::tables;
use h3_protocol::wire::game::{
    AdventureEvent, Answer, ArmyStack, Artifact, Consent, GameEvent, HeroChange, NothingWhy,
    Pos as WirePos, PrimarySkill, SkillOffer, VisitRest,
};
use h3_protocol::wire::{Outcome, Side};

/// The finds' pictures (`clients/map/assets/base.toml`).
fn finds() -> FindArt {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    tables.map.finds
}

const ANCHOR: WirePos = WirePos {
    x: 5,
    y: 4,
    level: 0,
};
const MONSTER: u32 = 54;
const EVENT: u32 = 26;
const SCROLL: u32 = 93;
const GARRISON: u32 = 33;

fn adventure(event: AdventureEvent) -> GameEvent {
    GameEvent::Adventure { event }
}

fn change(change: HeroChange) -> GameEvent {
    GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change,
    }
}

fn artifact(artifact: u16, spell: Option<u16>) -> GameEvent {
    change(HeroChange::AddArtifact {
        artifact: Artifact { artifact, spell },
    })
}

fn resource(resource: u16, amount: u32) -> GameEvent {
    GameEvent::ResourceGained {
        player: 0,
        resource,
        amount,
    }
}

fn removed() -> GameEvent {
    adventure(AdventureEvent::ObjectRemoved {
        object_type: 1,
        anchor: ANCHOR,
    })
}

fn ended(side: Side) -> GameEvent {
    GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result: Outcome::Victory { side },
    }
}

fn raised(hero: u16, count: u32) -> GameEvent {
    GameEvent::CreaturesRaised {
        player: 0,
        hero,
        creature: 56,
        count,
    }
}

const RESUMED: GameEvent = GameEvent::VisitResumed {
    player: 0,
    hero: 0,
    rest: VisitRest::Won,
};

fn opened() -> GameEvent {
    GameEvent::LevelUpOpened {
        player: 0,
        hero: 0,
        level: 2,
        primary: PrimarySkill::Attack,
        offers: [1, 2],
        levels: [0, 0],
    }
}

fn gained() -> GameEvent {
    GameEvent::LevelGained {
        player: 0,
        hero: 0,
        level: 2,
        primary: PrimarySkill::Attack,
        skill: None,
    }
}

fn fired(text: Option<&str>) -> GameEvent {
    adventure(AdventureEvent::EventFired {
        hero: 0,
        tile: ANCHOR,
        text: text.map(String::from),
    })
}

/// A visit whose battle ended with `end`, after the walk's own `events`.
fn visit(events: Vec<GameEvent>, end: Vec<GameEvent>) -> Visit {
    let at = Pos { x: 5, y: 4, z: 0 };
    Visit {
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: Held::default(),
        levels: Vec::new(),
        flag: None,
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: Some(Battled {
            started: 4,
            ended: end,
            tile: Some(at),
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
        scholar: None,
        decision: None,
        errand: None,
    }
}

/// What the won battle's `rest` leaves on an object of `class`.
fn left(class: u32, rest: Vec<GameEvent>) -> Option<Spoils> {
    let mut end = vec![ended(Side::Attacker), RESUMED];
    end.extend(rest);
    visits::spoils(&visit(Vec::new(), end), [class, 0])
}

#[test]
fn the_winner_s_necromancy_is_its_own() {
    let told = |events| visits::raised(&visit(Vec::new(), events));
    let one = Stack {
        creature: 56,
        count: 1,
    };
    assert_eq!(told(vec![ended(Side::Attacker), raised(0, 1)]), Some(one));
    // Another hero's (it defended and won), none raised, a count past what a stack holds.
    assert_eq!(told(vec![ended(Side::Defender), raised(3, 1)]), None);
    assert_eq!(told(vec![ended(Side::Attacker)]), None);
    let most = told(vec![ended(Side::Attacker), raised(0, u32::MAX)]).unwrap();
    assert_eq!(most.count, i32::MAX);
    let peaceful = Visit {
        battle: None,
        ..visit(Vec::new(), Vec::new())
    };
    assert_eq!(visits::raised(&peaceful), None);
}

#[test]
fn an_event_s_guards_are_warned_of() {
    let text = |events, class| visits::warned(&visit(events, Vec::new()), class);
    let own = "Someone waits.";
    assert_eq!(text(vec![fired(Some(own))], EVENT).as_deref(), Some(own));
    assert_eq!(text(vec![fired(None)], EVENT).as_deref(), Some(""));
    assert_eq!(text(vec![fired(Some(own))], MONSTER), None);
    let peaceful = Visit {
        battle: None,
        ..visit(vec![fired(Some(own))], Vec::new())
    };
    assert_eq!(visits::warned(&peaceful, EVENT), None);
}

#[test]
fn a_beaten_monster_leaves_its_treasure() {
    // After its removal: its artifact, or no room for it; each resource. What the battle itself gave
    // before the removal (a captured artifact, a level) is none of it.
    let nothing = |why| {
        adventure(AdventureEvent::NothingGained {
            hero: 0,
            object_type: 1,
            anchor: ANCHOR,
            why,
        })
    };
    let gold = |amount| {
        let mut resources = [0; 7];
        resources[6] = amount;
        resources
    };
    let cases = [
        (
            vec![removed(), artifact(7, None), resource(6, 500)],
            Treasure {
                artifact: Some(7),
                lost: false,
                resources: gold(500),
            },
        ),
        (
            vec![artifact(9, None), removed(), nothing(NothingWhy::Full)],
            Treasure {
                artifact: None,
                lost: true,
                resources: [0; 7],
            },
        ),
        (
            vec![removed(), nothing(NothingWhy::Visited)],
            Treasure::default(),
        ),
        (vec![artifact(9, None)], Treasure::default()),
    ];
    for (rest, treasure) in cases {
        assert_eq!(left(MONSTER, rest), Some(Spoils::Monster(treasure)));
    }
}

#[test]
fn an_artifact_s_or_a_scroll_s_guards_leave_a_prize() {
    let of = |class, rest| match left(class, rest) {
        Some(Spoils::Prize(prize, _)) => Some(prize),
        _ => None,
    };
    assert_eq!(of(5, vec![removed(), artifact(7, None)]), Some((7, None)));
    assert_eq!(of(66, vec![removed(), artifact(9, None)]), Some((9, None)));
    assert_eq!(
        of(SCROLL, vec![removed(), artifact(1, Some(53))]),
        Some((1, Some(53)))
    );
    // Its hero with no room: no prize.
    assert_eq!(of(5, vec![removed()]), None);
}

#[test]
fn an_event_s_and_a_pile_s_guards_leave_their_own() {
    let Some(Spoils::Event(rewards)) = left(EVENT, vec![resource(6, 500)]) else {
        panic!("an event's rewards");
    };
    assert_eq!(rewards.resources[6], 500);
    let Some(Spoils::Find(Find::Pile { .. }, gain)) = left(79, vec![removed(), resource(6, 500)])
    else {
        panic!(
            "a pile's: {:?}",
            left(79, vec![removed(), resource(6, 500)])
        );
    };
    assert_eq!(gain.resources[6], 500);
    // Another player's hero or town, a garrison (its flag the fight's own,
    // `timeline::Defender::Garrison`): what the battle itself gave.
    assert_eq!(left(GARRISON, Vec::new()), None);
    assert_eq!(left(visits::HERO, vec![removed()]), None);
    assert_eq!(left(98, vec![removed()]), None);
}

#[test]
fn a_beaten_hero_s_artifacts_raise_the_winner_s_skills() {
    // By the tables, each one taken; what another hero gets and a visit without a battle none.
    let art = finds();
    let of = |end: Vec<GameEvent>| visits::captures(&visit(Vec::new(), end), &art).skills;
    let axe = art.skills_of(7);
    assert_ne!(axe, [0; 4]);
    let won = || ended(Side::Attacker);
    assert_eq!(of(vec![won(), removed(), artifact(7, None)]), axe);
    let twice = of(vec![won(), artifact(7, None), artifact(7, None)]);
    assert_eq!(twice, axe.map(|skill| skill.saturating_mul(2)));
    let another = GameEvent::HeroChanged {
        player: 0,
        hero: 1,
        change: HeroChange::AddArtifact {
            artifact: Artifact {
                artifact: 7,
                spell: None,
            },
        },
    };
    assert_eq!(of(vec![won(), another]), [0; 4]);
    let peaceful = Visit {
        battle: None,
        ..visit(Vec::new(), Vec::new())
    };
    assert_eq!(visits::captures(&peaceful, &art), Gain::default());
}

#[test]
fn a_reward_s_level_ups_come_after_the_winner_s() {
    let levels = |end: Vec<GameEvent>, count| {
        let mut visit = visit(Vec::new(), end);
        visit.levels = (0..count).collect();
        visits::won_levels(&visit)
    };
    let won = || ended(Side::Attacker);
    // The battle's experience's alone; one of the battle's, one of the reward's, asked and taken.
    assert_eq!(levels(vec![won(), gained()], 1), 1);
    assert_eq!(levels(vec![won(), gained(), RESUMED, gained()], 2), 1);
    // A monster's treasure is told before its winner's level.
    let treasure = vec![won(), removed(), resource(6, 500), opened()];
    assert_eq!(levels(treasure, 1), 1);
    let asked = vec![
        won(),
        opened(),
        gained(),
        RESUMED,
        opened(),
        gained(),
        gained(),
    ];
    assert_eq!(levels(asked, 3), 1);
    let peaceful = Visit {
        battle: None,
        levels: vec![0, 1],
        ..visit(Vec::new(), Vec::new())
    };
    assert_eq!(visits::won_levels(&peaceful), 2);
}

#[test]
fn every_battle_begun_with_no_question_is_told() {
    // A guarded pile's, a garrison's and a mine's guards, live and a record's, ended or not; one whose
    // answer was a level-up's alone; none whose question an answer took.
    let laid = |visit: &Visit, class: u32, live: bool| {
        let placed = |v: &Visit| {
            Some(Placed {
                at: v.at,
                object: 3,
                class: [class, 0],
                word: None,
                beside: true,
            })
        };
        let open = live.then_some(&[][..]);
        let one = core::slice::from_ref(visit);
        visits::lay(one, open, placed, &finds(), |_| String::new()).pop()
    };
    for class in [79, GARRISON, 53] {
        for (end, live) in [
            (Vec::new(), true),
            (vec![ended(Side::Attacker), removed()], true),
            (vec![ended(Side::Attacker), removed()], false),
        ] {
            let laid = laid(&visit(Vec::new(), end), class, live).expect("a fight");
            assert!(matches!(laid.told, Told::Fight { .. }), "{laid:?}");
            assert_eq!((laid.blocks, laid.class), (true, [class, 0]));
        }
    }
    let mut levelled = visit(Vec::new(), vec![ended(Side::Attacker)]);
    let level = Answer::LevelUp {
        offer: SkillOffer::First,
    };
    levelled.answers.push((level, Vec::new()));
    assert!(visits::fought_at_once(&levelled));
    assert!(matches!(
        laid(&levelled, 79, true).map(|l| l.told),
        Some(Told::Fight { .. })
    ));
    let mut asked = visit(Vec::new(), vec![ended(Side::Attacker)]);
    let consent = Consent::Accept;
    asked.answers.push((Answer::Offer { consent }, Vec::new()));
    assert!(!visits::fought_at_once(&asked));
    assert!(!matches!(
        laid(&asked, 79, true).map(|l| l.told),
        Some(Told::Fight { .. })
    ));
}

#[test]
fn a_gain_of_nothing_is_a_whirlpool_s_none() {
    // (`visits::whirlpool` is told before a battle on its exit too: `Told::Fight`'s first box.)
    assert_eq!(visits::whirlpool(&visit(Vec::new(), Vec::new())), None);
    let loss = adventure(AdventureEvent::WhirlpoolLoss {
        hero: 0,
        slot: 0,
        creature: 5,
        count: 4,
    });
    let mut lost = visit(vec![loss], Vec::new());
    lost.held.army[0] = Some(Stack {
        creature: 5,
        count: 9,
    });
    let gain: Gain = visits::whirlpool(&lost).expect("its losses");
    assert_eq!(gain.army[0].map(|s| s.count), Some(5));
}

#[test]
fn a_monster_that_joins_gives_its_treasure() {
    let joined = AdventureEvent::CreaturesJoined {
        hero: 0,
        creature: 56,
        count: 3,
    };
    let yes = Answer::Offer {
        consent: Consent::Accept,
    };
    let answered = |events: Vec<GameEvent>, battle: bool| {
        let mut visit = visit(Vec::new(), Vec::new());
        visit.battle.take_if(|_| !battle);
        visit.answers.push((yes, events));
        visit
    };
    let events = vec![adventure(joined), removed(), resource(0, 5)];
    let mut resources = [0; 7];
    resources[0] = 5;
    let treasure = Treasure {
        resources,
        ..Treasure::default()
    };
    let given = answered(events.clone(), false);
    let told = |visit: &Visit, nth| visits::joined_treasure(visit, MONSTER, nth);
    assert_eq!(told(&given, 0), Some((treasure, true)));
    // Another object, a later answer, one fought, one without a treasure (or let go).
    assert_eq!(visits::joined_treasure(&given, 5, 0), None);
    assert_eq!(visits::joined_treasure(&given, MONSTER, 1), None);
    let fought = answered(events, true);
    assert_eq!(visits::joined_treasure(&fought, MONSTER, 0), None);
    let bare = answered(vec![removed()], false);
    assert_eq!(visits::joined_treasure(&bare, MONSTER, 0), None);
    // With no slot free (R-l4-4): not before the army dialog, whose close shows it, though the engine told
    // it, the monster gone, with the acceptance.
    let stack = ArmyStack {
        slot: 0,
        creature: 56,
        count: 3,
    };
    let dialog = GameEvent::ArmyDialogOpened {
        player: 0,
        hero: 0,
        stack,
    };
    let mut full = answered(vec![removed(), resource(0, 5), dialog], false);
    assert_eq!([0, 1].map(|nth| told(&full, nth)), [None, None]);
    full.answers.push((yes, Vec::new()));
    let shown = Some((treasure, false));
    assert_eq!([0, 1, 2].map(|nth| told(&full, nth)), [None, shown, None]);
}
