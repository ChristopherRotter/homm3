//! `h3_map_view::ending` (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.49, §8.50): what a player is
//! told of the eliminations and of the game's end, on an observation the engine makes of a
//! writer's map with the repository's packs (no original data, an invented pack), its players,
//! conditions and result written: each row of the design's tables.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_map_view::ending::{Fact, GIFT_MS, KEYS, Standing, VANQUISHED_MS, Words, report};
use h3_map_view::engine::Creatures;
use h3_map_view::finds::{CREST, Told};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{
    Conditions, Defeat, DefeatReason, EndReason, EndTown, GameEvent, GameObservation, GameResult,
    Goal, GoalKind, HeroLook, ListedName, Loss, LossKind, Player, Score, TypeLook, Victory,
};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;

const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2 },
    { at = [30, 30], owner = 1, class = 9 },
    { at = [30, 4], owner = 3, class = 9 },
]
towns = [{ at = [16, 12], faction = 0, owner = 0, buildings = "fort" }]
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

fn templates() -> Vec<ObjectTemplate> {
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    vec![ObjectTemplate::from_objects_txt(castle).unwrap()]
}

/// Red's first observation on [`MAP`]: Red, Blue and Green (their places 0 to 2), each a team of
/// its own but where a test makes them allies.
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

/// An invented pack: each key's own end and its arguments, the names by their numbers.
fn catalogue() -> Catalogue {
    let mut groups: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut plain = Vec::new();
    let line = |name: &str| {
        let args = [
            "player", "town", "hero", "artifact", "amount", "creature", "resource",
        ];
        let used: Vec<String> = (args.iter())
            .filter(|a| takes(name, a))
            .map(|a| format!("{{{{{a}}}}}"))
            .collect();
        format!("{name}[{}]", used.join("|"))
    };
    for key in KEYS {
        let Some(rest) = key.strip_prefix("map.end.") else {
            continue;
        };
        match rest.split_once('.') {
            Some((goal, form)) => {
                let entry = format!(r#""{form}": "{}""#, line(rest));
                groups.entry(goal).or_default().push(entry);
            }
            None => plain.push(format!(r#""{rest}": "{}""#, line(rest))),
        }
    }
    plain.extend(
        groups
            .iter()
            .map(|(g, forms)| format!(r#""{g}": {{ {} }}"#, forms.join(", "))),
    );
    let json = format!(
        r#"{{ "map": {{ "end": {{ {} }}, "turn": {{ "town-lost": "7[{{{{player}}}}]" }},
            "gift": {{ "sent": "359[{{{{player}}}}]",
                "asked": "360[{{{{player}}}}|{{{{resource}}}}]",
                "asked-several": "361[{{{{player}}}}]" }} }},
            "artifact": {{ "5": "the Axe" }}, "resource": {{ "6": "Gold" }},
            "creature": {{ "13_one": "Archangel", "13_other": "Archangels" }},
            "hero": {{ "9": "Solmyr" }}, "town-name": {{ "3": "Listed" }} }}"#,
        plain.join(", ")
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// Whether the text `name` takes the argument `arg`, as the original's records do.
fn takes(name: &str, arg: &str) -> bool {
    let (goal, form) = name.split_once('.').unwrap_or((name, ""));
    match arg {
        "player" => {
            matches!(goal, "vanquished" | "banished" | "ally-hero-lost")
                || matches!(form, "ally" | "one" | "several")
        }
        "town" => matches!(goal, "town-lost" | "capture"),
        "hero" => matches!(goal, "hero-lost" | "ally-hero-lost" | "hero"),
        "artifact" => goal == "artifact",
        "amount" => matches!(goal, "creatures" | "resources"),
        "creature" => goal == "creatures",
        _ => goal == "resources",
    }
}

fn name(player: u8) -> String {
    ["Red", "Blue", "Green", "Tan"][usize::from(player)].into()
}

/// The words over `view`, seen by `viewer`, `online` or not.
fn told<T>(
    view: &GameObservation,
    viewer: u8,
    online: bool,
    ask: impl FnOnce(&Words<'_>) -> T,
) -> T {
    let texts = catalogue();
    let creatures = Creatures::new(rules());
    let words = Words {
        texts: &texts,
        view,
        viewer,
        online,
        timed: false,
        name: &name,
        creature: &|handle| creatures.number(handle),
    };
    ask(&words)
}

/// The end `result` as `viewer` is told it: its text ("-" for no box) and whether it won.
fn end(view: &GameObservation, viewer: u8, online: bool, result: GameResult) -> (String, bool) {
    let (told, won) = told(view, viewer, online, |w| w.end(result));
    (told.map_or_else(|| "-".into(), |t| t.text), won)
}

/// Three teams: Red with Tan, Blue, Green. The map's fourth player is Red's ally.
fn teams() -> GameObservation {
    let mut view = game();
    let green = view.players[2];
    view.players.push(Player { colour: 3, ..green });
    for (player, team) in view.players.iter_mut().zip([0, 1, 2, 0]) {
        player.team = team;
    }
    view
}

fn goal(goal: Goal) -> Conditions {
    Conditions {
        victory: Victory::Special {
            goal,
            standard_also: false,
            computers_too: false,
        },
        loss: Loss::Standard {},
    }
}

/// The end of a goal of the kind `goal` met by `player` for its team.
fn met(view: &GameObservation, goal: GoalKind, player: u8) -> GameResult {
    GameResult {
        winner: Some(view.players[usize::from(player)].team),
        why: EndReason::Goal { goal, player },
    }
}

#[test]
fn a_defeat_is_told_once_and_the_last_town_only_in_the_viewer_s_own_turn() {
    let view = game();
    let me = 0;
    let mut standing = Standing::default();
    assert_eq!(standing.looked(me), 0);
    // Before a view nothing is known: an event of the days alone is told nobody.
    standing.begin(me, 0, None);
    let lost = GameEvent::LastTownLost { player: 0 };
    assert_eq!(standing.tell(me, 1, std::slice::from_ref(&lost), None), []);
    standing.begin(me, 3, Some(&view));
    assert_eq!(standing.looked(me), 3);
    let defeated = |player| GameEvent::PlayerDefeated {
        player,
        why: DefeatReason::NoHeroNoTown,
    };
    let out = |player| Fact::Defeated {
        player,
        why: DefeatReason::NoHeroNoTown,
    };
    // In its own turn (acting at the view's first message), then as its turn ended.
    let events = [
        lost.clone(),
        defeated(2),
        defeated(2),
        GameEvent::LastTownLost { player: 1 },
        GameEvent::TurnEnded { player: 0 },
        lost.clone(),
        GameEvent::TurnStarted { player: 1 },
        lost.clone(),
        GameEvent::TurnEnded { player: 1 },
        lost.clone(),
        GameEvent::TurnStarted { player: 0 },
        lost,
    ];
    let facts = standing.tell(me, 9, &events, Some(&view));
    let town = |ended| Fact::TownLost { ended };
    assert_eq!(facts, [town(false), out(2), town(true), town(false)]);
    assert_eq!(standing.looked(me), 9);
    // Another seat of the machine is told no defeat again; its own turn's by its own events.
    let blue = 1;
    standing.begin(blue, 0, Some(&view));
    assert_eq!(
        standing.tell(blue, 4, &[defeated(2), defeated(0)], None),
        [out(0)]
    );
    // A defeat only a snapshot tells (the seat was away).
    let mut view = view;
    let why = DefeatReason::DaysOut;
    view.players[1].defeated = Some(Defeat { day: 3, why });
    let facts = standing.tell(blue, 5, &[], Some(&view));
    assert_eq!(facts, [Fact::Defeated { player: 1, why }]);
    // Told afresh: whose turn runs is the view's.
    view.players[1].acting = true;
    standing.turned(blue, Some(&view));
    let own = GameEvent::LastTownLost { player: 1 };
    assert_eq!(
        standing.tell(blue, 2, &[own], None),
        [Fact::TownLost { ended: false }]
    );
    standing.turned(7, Some(&view));
    assert_eq!(standing.looked(7), 0);
    // Known at the start, none is told.
    let mut standing = Standing::default();
    standing.begin(blue, 5, Some(&view));
    assert_eq!(standing.tell(blue, 6, &[], Some(&view)), []);
}

#[test]
fn an_elimination_s_box_by_who_reads_it() {
    let view = game();
    let fact = |online, fact| told(&view, 0, online, |w| w.fact(&fact));
    let crest = |player: usize| vec![(CREST, i32::from(view.players[player].colour))];
    let out = |player, why| Fact::Defeated { player, why };
    let (beaten, banished) = (DefeatReason::NoHeroNoTown, DefeatReason::DaysOut);
    for online in [false, true] {
        let town = fact(online, Fact::TownLost { ended: true });
        assert_eq!((town.told.text.as_str(), town.ms), ("7[Red]", None));
        assert_eq!(town.told.pictures, crest(0));
        // Its own: 96, no picture; another's: 6 or 9, in a network game for five seconds.
        let own = fact(online, out(0, beaten));
        let text = String::from("eliminated[]");
        let pictures = Vec::new();
        assert_eq!((own.told, own.ms), (Told { text, pictures }, None));
        let ms = online.then_some(VANQUISHED_MS);
        for (why, text) in [(beaten, "vanquished[Blue]"), (banished, "banished[Blue]")] {
            let other = fact(online, out(1, why));
            assert_eq!((other.told.text.as_str(), other.ms), (text, ms));
            assert_eq!(other.told.pictures, crest(1));
        }
    }
    // The days run out: a network game's own machine 96, a hot seat 9 with its own name.
    assert_eq!(fact(true, out(0, banished)).told.text, "eliminated[]");
    let own = fact(false, out(0, banished));
    assert_eq!((own.told.text.as_str(), own.ms), ("banished[Red]", None));
    // A player the view does not hold: no crest.
    let stray = told(&view, 0, true, |w| w.fact(&out(3, beaten)));
    let named = told(&view, 0, true, |w| format!("{w:?}"));
    assert_eq!(named, "Words { viewer: 0, online: true, .. }");
    assert_eq!(stray.told.pictures, []);
}

// E24 M6 T9 (design-m6 §6.60): `market_transfer_proc` 0x5ED610, `ai_ally_resource_share` 0x4293B9,
// `network_gift_received` 0x406BF0.
#[test]
fn what_a_player_sent_is_told_by_who_sent_it_and_where_the_game_is_played() {
    let mut view = game();
    view.players[1].human = true;
    view.players[2].human = false;
    let sent = |from, resource, amount| GameEvent::ResourceSent {
        player: 0,
        from,
        resource,
        amount,
    };
    let other = GameEvent::ResourceSent {
        player: 1,
        from: 2,
        resource: 6,
        amount: 7,
    };
    let events = [
        sent(1, 6, 500),
        sent(2, 0, 5),
        other,
        sent(2, 6, u32::MAX),
        sent(1, 3, 1),
    ];
    let mut standing = Standing::default();
    standing.begin(0, 0, Some(&view));
    let facts = standing.tell(0, 1, &events, Some(&view));
    let gift = |from, gifts: &[(u16, u32)]| Fact::Sent {
        from,
        gifts: gifts.to_vec(),
    };
    let each = [
        gift(1, &[(6, 500)]),
        gift(2, &[(0, 5)]),
        gift(2, &[(6, u32::MAX)]),
        gift(1, &[(3, 1)]),
    ];
    assert_eq!(facts, each);
    // Over a server each its own; on one machine a human's none, the computer's one box; a giver
    // the view does not hold is no human.
    assert_eq!(told(&view, 0, true, |w| w.boxes(facts.clone())), each);
    let gathered = told(&view, 0, false, |w| w.boxes(facts));
    assert_eq!(gathered, [gift(2, &[(0, 5), (6, u32::MAX)])]);
    let lost = Fact::TownLost { ended: false };
    let apart = [
        gift(2, &[(0, 5)]),
        lost,
        gift(2, &[(1, 5)]),
        gift(9, &[(1, 2)]),
    ];
    let kept = told(&view, 0, false, |w| w.boxes(apart.to_vec()));
    assert_eq!(kept, apart);
    for (online, ms) in [(true, Some(GIFT_MS)), (false, None)] {
        let notice = told(&view, 0, online, |w| w.fact(&gathered[0]));
        assert_eq!((notice.told.text.as_str(), notice.ms), ("359[Green]", ms));
        assert_eq!(notice.told.pictures, [(0, 5), (6, i32::MAX)]);
        assert_eq!(notice.adds, [5, 0, 0, 0, 0, 0, i32::MAX]);
        assert!(notice.listed);
    }
}

// E24 L5b (design-last §9.117): `ai_ally_resource_share` 0x429521, 0x429741, `network_gift_asked`
// 0x406A20.
#[test]
fn a_computer_ally_s_request_is_told_after_its_gifts_and_names_what_it_wants() {
    let mut view = game();
    view.players[2].human = false;
    let asked = |player, resource| GameEvent::ResourceAsked {
        player,
        from: 2,
        resource,
    };
    let sent = GameEvent::ResourceSent {
        player: 0,
        from: 2,
        resource: 0,
        amount: 5,
    };
    let events = [sent, asked(0, 6), asked(1, 3), asked(0, 1)];
    let mut standing = Standing::default();
    standing.begin(0, 0, Some(&view));
    let facts = standing.tell(0, 1, &events, Some(&view));
    let gift = Fact::Sent {
        from: 2,
        gifts: vec![(0, 5)],
    };
    let wants = |from, wanted: &[u16]| Fact::Asked {
        from,
        wanted: wanted.to_vec(),
    };
    // Only what the viewer was asked; each its own over a server, one box on one machine, but
    // another's request apart.
    let each = [gift.clone(), wants(2, &[6]), wants(2, &[1])];
    assert_eq!(facts, each);
    assert_eq!(told(&view, 0, true, |w| w.boxes(facts.clone())), each);
    let together = [gift, wants(2, &[6, 1]), wants(1, &[1])];
    let both = facts.into_iter().chain([wants(1, &[1])]).collect();
    assert_eq!(told(&view, 0, false, |w| w.boxes(both)), together);
    // One resource by its name, several by their pictures alone, no amounts and nothing gained; by
    // itself over a server, on one machine while the turns are timed.
    let texts = [
        (wants(2, &[6]), "360[Green|Gold]", vec![(6, 0)]),
        (wants(2, &[6, 1]), "361[Green]", vec![(6, 0), (1, 0)]),
    ];
    let closes = [
        (true, false, Some(GIFT_MS)),
        (false, true, Some(GIFT_MS)),
        (false, false, None),
    ];
    for (fact, text, pictures) in &texts {
        for (online, timed, ms) in closes {
            let notice = told(&view, 0, online, |w| Words { timed, ..*w }.fact(fact));
            assert_eq!((notice.told.text.as_str(), notice.ms), (*text, ms));
            assert_eq!((&notice.told.pictures, notice.adds), (pictures, [0; 7]));
            assert!(notice.listed);
        }
    }
}

#[test]
fn a_conquest_the_time_and_no_human_left() {
    let mut view = teams();
    let conquest = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    for online in [false, true] {
        assert_eq!(end(&view, 0, online, conquest), ("conquest[]".into(), true));
        assert_eq!(end(&view, 3, online, conquest), ("conquest[]".into(), true));
        assert_eq!(end(&view, 1, online, conquest), ("beaten[]".into(), false));
        // A seat out of the players' list wins nothing.
        assert_eq!(end(&view, 9, online, conquest), ("beaten[]".into(), false));
    }
    let why = DefeatReason::NoHeroNoTown;
    view.players[1].defeated = Some(Defeat { day: 1, why });
    assert_eq!(end(&view, 1, true, conquest), ("-".into(), false));
    let none = |why| GameResult { winner: None, why };
    let time = none(EndReason::TimeOut);
    assert_eq!(end(&view, 0, true, time), ("time-out[]".into(), false));
    let alone = none(EndReason::NoHumanLeft);
    assert_eq!(end(&view, 0, false, alone), ("-".into(), false));
}

/// A town of the map's own name, as the end tells it.
fn own() -> EndTown {
    EndTown {
        name: "Own".into(),
        listed: None,
    }
}

#[test]
fn a_goal_s_words_for_who_met_it_its_ally_and_an_enemy() {
    let rules = rules();
    let creatures = Creatures::new(rules);
    let archangel = (0..200).find(|&h| creatures.number(h) == 13).unwrap();
    let mut view = teams();
    let town = view.towns[0].town;
    // Told with the end (E24 M8 T10), whether the viewer ever saw the town or not.
    view.end_town = Some(EndTown {
        name: "Its text".into(),
        listed: Some(ListedName {
            faction: 0,
            index: 3,
        }),
    });
    // Each goal, its kind, and its texts: to who met it, its ally, an enemy; a hot seat's loser.
    let grail = Goal::Grail { town: None };
    let upgrade = Goal::Upgrade {
        town,
        hall: 0,
        fort: 1,
    };
    let creature = |count| Goal::Creatures {
        creature: archangel,
        count,
    };
    let gold = Goal::Resources {
        resource: 6,
        amount: 500,
    };
    let artifact = Goal::Artifact { artifact: 5 };
    let hero = Goal::Hero { hero_type: Some(9) };
    let transport = Goal::Transport { artifact: 5, town };
    let rows = [
        (
            artifact,
            GoalKind::Artifact,
            [
                "artifact.won[the Axe]",
                "artifact.ally[Red|the Axe]",
                "artifact.several[Red & Tan|the Axe]",
                "artifact.lost[the Axe]",
            ],
        ),
        (
            creature(1),
            GoalKind::Creatures,
            [
                "creatures.won[1|Archangel]",
                "creatures.won[1|Archangel]",
                "creatures.several[Red & Tan|1|Archangel]",
                "creatures.lost[1|Archangel]",
            ],
        ),
        (
            creature(20),
            GoalKind::Creatures,
            [
                "creatures.won[20|Archangels]",
                "creatures.won[20|Archangels]",
                "creatures.several[Red & Tan|20|Archangels]",
                "creatures.lost[20|Archangels]",
            ],
        ),
        (
            gold,
            GoalKind::Resources,
            [
                "resources.won[500|Gold]",
                "resources.won[500|Gold]",
                "resources.several[Red & Tan|500|Gold]",
                "resources.lost[500|Gold]",
            ],
        ),
        (
            upgrade,
            GoalKind::Upgrade,
            [
                "upgrade.won[]",
                "upgrade.ally[Red]",
                "upgrade.several[Red & Tan]",
                "upgrade.lost[]",
            ],
        ),
        (
            grail,
            GoalKind::Grail,
            [
                "grail.won[]",
                "grail.ally[Red]",
                "grail.several[Red & Tan]",
                "grail.lost[]",
            ],
        ),
        (
            hero,
            GoalKind::Hero,
            ["hero.won[Solmyr]", "hero.won[Solmyr]", "-", "-"],
        ),
        (
            Goal::Capture { town },
            GoalKind::Capture,
            [
                "capture.won[Listed]",
                "capture.won[Listed]",
                "capture.lost[Listed]",
                "capture.lost[Listed]",
            ],
        ),
        (
            Goal::Monster {},
            GoalKind::Monster,
            [
                "monster.won[]",
                "monster.ally[Red]",
                "monster.several[Red & Tan]",
                "monster.lost[]",
            ],
        ),
        (
            Goal::Dwellings {},
            GoalKind::Dwellings,
            [
                "dwellings.won[]",
                "dwellings.won[]",
                "dwellings.several[Red & Tan]",
                "dwellings.lost[]",
            ],
        ),
        (
            Goal::Mines {},
            GoalKind::Mines,
            [
                "mines.won[]",
                "mines.won[]",
                "mines.several[Red & Tan]",
                "mines.lost[]",
            ],
        ),
        (
            transport,
            GoalKind::Transport,
            [
                "transport.won[]",
                "transport.ally[Red]",
                "transport.several[Red & Tan]",
                "transport.lost[]",
            ],
        ),
    ];
    for (of, kind, [own, ally, enemy, seat]) in rows {
        view.conditions = goal(of);
        let result = met(&view, kind, 0);
        assert_eq!(end(&view, 0, true, result), (own.into(), true));
        assert_eq!(end(&view, 3, true, result), (ally.into(), true));
        assert_eq!(end(&view, 1, true, result), (enemy.into(), false));
        assert_eq!(end(&view, 0, false, result), (own.into(), true));
        assert_eq!(end(&view, 3, false, result), (own.into(), true));
        assert_eq!(end(&view, 1, false, result), (seat.into(), false));
    }
    // One winner: the text for one.
    view.conditions = goal(grail);
    let blue = met(&view, GoalKind::Grail, 1);
    let one = ("grail.one[Blue]".to_owned(), false);
    assert_eq!(end(&view, 0, true, blue), one);
    // A town the view does not hold by the map's own name; not told (no server's) and a hero
    // without a type: no name.
    view.conditions = goal(Goal::Capture { town: 99 });
    let result = met(&view, GoalKind::Capture, 0);
    view.end_town = None;
    assert_eq!(end(&view, 0, true, result).0, "capture.won[]");
    view.end_town = Some(own());
    assert_eq!(end(&view, 0, true, result).0, "capture.won[Own]");
    view.conditions = goal(Goal::Hero { hero_type: None });
    let result = met(&view, GoalKind::Hero, 0);
    assert_eq!(end(&view, 0, true, result).0, "hero.won[]");
    // A hero's own name in the game over its type's.
    let look = HeroLook {
        name: Some("Sir Test".into()),
        portrait: None,
    };
    view.hero_looks.types = vec![TypeLook { hero_type: 9, look }];
    view.conditions = goal(hero);
    assert_eq!(end(&view, 0, true, result).0, "hero.won[Sir Test]");
    // A goal the scenario does not have (no server tells it): no box.
    view.conditions.victory = Victory::Standard {};
    assert_eq!(end(&view, 0, true, result), ("-".into(), true));
}

#[test]
fn a_special_loss_s_words_for_the_losing_team_alone() {
    let mut view = teams();
    view.end_town = Some(own());
    let town = view.towns[0].town;
    let lost = |loss, player| GameResult {
        winner: None,
        why: EndReason::Lost { loss, player },
    };
    view.conditions.loss = Loss::Town { town };
    let result = lost(LossKind::Town, 0);
    for (viewer, text) in [(0, "town-lost[Own]"), (3, "town-lost[Own]"), (1, "-")] {
        assert_eq!(end(&view, viewer, true, result), (text.into(), false));
    }
    view.conditions.loss = Loss::Hero { hero_type: Some(9) };
    let result = lost(LossKind::Hero, 0);
    let ally = "ally-hero-lost[Red|Solmyr]";
    for (viewer, text) in [(0, "hero-lost[Solmyr]"), (3, ally), (1, "-")] {
        assert_eq!(end(&view, viewer, false, result), (text.into(), false));
    }
    // A loss the scenario does not have: no box.
    for loss in [Loss::Standard {}, Loss::Time { days: 3 }] {
        view.conditions.loss = loss;
        assert_eq!(end(&view, 0, true, result).0, "-");
    }
}

#[test]
fn a_team_s_names_joined_by_commas_and_one_last_and() {
    let mut view = teams();
    let names = |view: &GameObservation, met| told(view, 1, true, |w| w.team(met));
    assert_eq!(names(&view, 1), ("Blue".into(), false));
    assert_eq!(names(&view, 0), ("Red & Tan".into(), true));
    // Three and more: the last joint alone with "&" (MCL-Q174 (b)).
    view.players[2].team = 0;
    assert_eq!(names(&view, 0), ("Red, Green, & Tan".into(), true));
    view.players[1].team = 0;
    assert_eq!(names(&view, 0), ("Red, Blue, Green, & Tan".into(), true));
    // The defeated aside.
    let why = DefeatReason::NoHeroNoTown;
    for player in 1..4 {
        view.players[player].defeated = Some(Defeat { day: 1, why });
    }
    assert_eq!(names(&view, 0), ("Red".into(), false));
}

#[test]
fn a_report_names_the_end() {
    let mut view = game();
    let me = 0;
    assert_eq!(report(&view, me), None);
    let why = EndReason::Conquest;
    let winner = Some(view.players[0].team);
    view.result = Some(GameResult { winner, why });
    let base = 150;
    view.score = Some(Score { base, total: 120 });
    let won = "the game ended: won, Conquest, score 120 (base 150)";
    assert_eq!(report(&view, me).as_deref(), Some(won));
    view.score = None;
    let lost = "the game ended: lost, Conquest";
    assert_eq!(report(&view, 1).as_deref(), Some(lost));
    let why = EndReason::TimeOut;
    view.result = Some(GameResult { winner: None, why });
    let lost = "the game ended: lost, TimeOut";
    assert_eq!(report(&view, 9).as_deref(), Some(lost));
}
