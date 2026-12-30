//! The scenario information's words and rows (E24 L8b): each condition with what it names, each
//! player as the game was begun.

#[cfg(test)]
extern crate std;

use alloc::collections::BTreeMap;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use std::path::Path;

use h3_contracts::PlayerId;
use h3_game::{GameState, Viewer};
use h3_map::{Limits, writer};
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{
    BegunPlayer, FirstHero, HeroLook, ListedName, NamedMonster, OwnLook, TypeLook,
};
use h3_ui::text::pack::Pack;

use super::*;
use crate::situation::Situation;

/// Red's view of a new game of two.
fn view() -> GameObservation {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
    let ids = ["base", "ab", "sod"].map(String::from);
    let rules = h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap();
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [3, 3] }, { at = [30, 30], owner = 1 }]\nview = [0, 0, 0]\n";
    let situation = Situation::parse(text).unwrap();
    let (map, extras) = situation.build(&BTreeMap::new(), &[]).unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, &rules).unwrap();
    let state = GameState::new(&rules, &setup, 7).unwrap();
    observe(&state, &rules, Viewer::Player(PlayerId::new(0)))
}

/// Every text with its arguments between bars.
fn texts() -> Catalogue {
    let json = r#"{ "map": { "scenario": {
        "victory": { "standard": "all", "standard-also": " or all", "grail-artifact": "find it",
            "artifact": "take {{artifact}}", "creatures": "{{amount}}|{{creature}}",
            "resources": "{{amount}}|{{resource}}", "upgrade": "upgrade {{town}}",
            "grail": "build it", "grail-town": "build it in {{town}}", "hero": "beat {{hero}}",
            "capture": "take the {{kind}}|{{town}}", "monster": "beat {{creature}}|{{place}}",
            "monster-underground": "beat below {{creature}}|{{place}}", "dwellings": "dwellings",
            "mines": "mines", "transport": "{{artifact}} to {{town}}" },
        "loss": { "standard": "none left", "town": "lose the {{kind}}|{{town}}",
            "hero": "lose {{hero}}", "time": "{{month}}|{{week}}|{{day}}" },
        "castle": "castle", "town": "town" } },
        "artifact": { "7": "Axe" }, "resource": { "6": "Gold" }, "hero": { "20": "Orrin" },
        "rumour-region": { "3": "south-east" }, "town-name": { "17": "Alpha" },
        "creature": { "113_one": "Angel", "113_other": "Angels" } }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn told() -> Scenario {
    let town = |listed, fortified| NamedTown {
        town: 0,
        name: "Own".to_string(),
        listed,
        fortified,
    };
    Scenario {
        map: None,
        difficulty: 1,
        players: vec![
            BegunPlayer {
                faction: Some(3),
                hero: Some(FirstHero {
                    hero: 4,
                    hero_type: 20,
                }),
            },
            BegunPlayer {
                faction: None,
                hero: None,
            },
        ],
        victory_town: Some(town(
            Some(ListedName {
                faction: 1,
                index: 1,
            }),
            true,
        )),
        loss_town: Some(town(None, false)),
        victory_hero: Some(4),
        loss_hero: Some(9),
        monster: Some(NamedMonster {
            creature: 13,
            direction: 3,
            underground: false,
        }),
    }
}

/// `goal`'s words with `told`, the standard victory too or not.
fn victory(goal: Goal, told: &Scenario, standard_also: bool) -> String {
    let mut view = view();
    view.conditions.victory = Victory::Special {
        goal,
        standard_also,
        computers_too: false,
    };
    let creature = |handle: u16| handle + 100;
    let sources = Sources {
        view: &view,
        told,
        texts: &texts(),
        creature: &creature,
    };
    assert!(format!("{sources:?}").starts_with("Sources"));
    sources.victory()
}

#[test]
fn every_victory_says_what_it_asks() {
    let told = told();
    let cases = [
        (Goal::Artifact { artifact: 2 }, "find it"),
        (Goal::Artifact { artifact: 7 }, "take Axe"),
        (
            Goal::Creatures {
                creature: 13,
                count: 40,
            },
            "40|Angels",
        ),
        (
            Goal::Resources {
                resource: 6,
                amount: 9000,
            },
            "9000|Gold",
        ),
        (
            Goal::Upgrade {
                town: 0,
                hall: 1,
                fort: 1,
            },
            "upgrade Alpha",
        ),
        (Goal::Grail { town: None }, "build it"),
        (Goal::Grail { town: Some(0) }, "build it in Alpha"),
        (
            Goal::Hero {
                hero_type: Some(20),
            },
            "beat Orrin",
        ),
        (Goal::Hero { hero_type: None }, "beat "),
        (Goal::Capture { town: 0 }, "take the castle|Alpha"),
        (Goal::Monster {}, "beat Angels|south-east"),
        (Goal::Dwellings {}, "dwellings"),
        (Goal::Mines {}, "mines"),
        (
            Goal::Transport {
                artifact: 7,
                town: 0,
            },
            "Axe to Alpha",
        ),
    ];
    for (goal, words) in cases {
        assert_eq!(victory(goal, &told, false), words);
        assert_eq!(victory(goal, &told, true), format!("{words} or all"));
    }
    // A monster below; nothing named where the game names nothing.
    let mut below = told.clone();
    below.monster.as_mut().unwrap().underground = true;
    let words = "beat below Angels|south-east";
    assert_eq!(victory(Goal::Monster {}, &below, false), words);
    let none = Scenario {
        victory_town: None,
        monster: None,
        ..told
    };
    assert_eq!(victory(Goal::Monster {}, &none, false), "beat |");
    assert_eq!(
        victory(Goal::Capture { town: 0 }, &none, false),
        "take the town|"
    );
}

#[test]
fn the_losses_and_the_standard_victory_say_theirs() {
    let (mut view, told, texts) = (view(), told(), texts());
    let creature = |handle: u16| handle;
    let mut words = |loss| {
        view.conditions.loss = loss;
        let sources = Sources {
            view: &view,
            told: &told,
            texts: &texts,
            creature: &creature,
        };
        assert_eq!(sources.victory(), "all");
        sources.loss()
    };
    assert_eq!(words(Loss::Standard {}), "none left");
    assert_eq!(words(Loss::Town { town: 0 }), "lose the town|Own");
    let hero = Loss::Hero {
        hero_type: Some(20),
    };
    assert_eq!(words(hero), "lose Orrin");
    // The last day by its month, week and day, each from 1.
    let days = [1, 7, 8, 28, 29, 84, 90].map(|days| words(Loss::Time { days }));
    let told = [
        "1|1|1", "1|1|7", "1|2|1", "1|4|7", "2|1|1", "3|4|7", "4|1|6",
    ];
    assert_eq!(days, told);
}

#[test]
fn the_pictures_are_the_settled_conditions() {
    // The review's R-l8b-1: by the game's own conditions, as the words; the map's own tell another
    // where the build dropped a goal or a loss that cannot count (GAM-VIC-002).
    let (mut view, told, texts) = (view(), told(), texts());
    let mut marks = |victory: Option<Goal>, loss| {
        view.conditions.victory = victory.map_or(Victory::Standard {}, |goal| Victory::Special {
            goal,
            standard_also: false,
            computers_too: false,
        });
        view.conditions.loss = loss;
        let sources = Sources {
            view: &view,
            told: &told,
            texts: &texts,
            creature: &|handle| handle,
        };
        sources.marks()
    };
    let (count, town) = (1, 0);
    let goals = [
        Goal::Artifact { artifact: 7 },
        Goal::Creatures {
            creature: 13,
            count,
        },
        Goal::Resources {
            resource: 6,
            amount: 9000,
        },
        Goal::Upgrade {
            town,
            hall: 1,
            fort: 1,
        },
        Goal::Grail { town: None },
        Goal::Hero { hero_type: None },
        Goal::Capture { town },
        Goal::Monster {},
        Goal::Dwellings {},
        Goal::Mines {},
        Goal::Transport { artifact: 7, town },
    ];
    for (code, goal) in (0_u8..).zip(goals) {
        assert_eq!(marks(Some(goal), Loss::Standard {}), (Some(code), None));
    }
    let hero_type = None;
    let losses = [
        Loss::Town { town },
        Loss::Hero { hero_type },
        Loss::Time { days: 7 },
    ];
    for (code, loss) in (0_u8..).zip(losses) {
        assert_eq!(marks(None, loss), (None, Some(code)));
    }
    assert_eq!(marks(None, Loss::Standard {}), (None, None));
}

#[test]
fn a_condition_names_a_hero_as_the_map_does() {
    // The map's own name of a hero the viewer never met: by its id, before its type's.
    let (mut view, told, texts) = (view(), told(), texts());
    let own = |hero, name: &str| OwnLook {
        hero,
        look: HeroLook {
            name: Some(name.to_string()),
            portrait: None,
        },
    };
    view.hero_looks.heroes = vec![own(4, "Ada"), own(9, "Eve")];
    let hero_type = Some(20);
    view.conditions.victory = Victory::Special {
        goal: Goal::Hero { hero_type },
        standard_also: false,
        computers_too: false,
    };
    view.conditions.loss = Loss::Hero { hero_type };
    let sources = Sources {
        view: &view,
        told: &told,
        texts: &texts,
        creature: &|handle| handle,
    };
    assert_eq!(sources.victory(), "beat Ada");
    assert_eq!(sources.loss(), "lose Eve");
}

#[test]
fn each_player_has_its_row_as_the_game_was_begun() {
    let (mut view, told, texts) = (view(), told(), texts());
    view.players[0].bonus = Some(StartBonus::Resource);
    view.players[0].handicap = Handicap::Severe;
    view.players[1].human = false;
    let name = |colour: u8| format!("player {colour}");
    let creature = |handle: u16| handle;
    let rows = |view: &GameObservation| {
        let sources = Sources {
            view,
            told: &told,
            texts: &texts,
            creature: &creature,
        };
        sources.rows(&name)
    };
    let shown = rows(&view);
    let red = Row {
        name: Some("player 0".to_string()),
        town: Some(3),
        hero: Some((20, 20, "Orrin".to_string())),
        bonus: Bonus::Resource,
        handicap: 2,
    };
    assert_eq!(shown[0], Some(red.clone()));
    let blue = Row {
        name: None,
        town: None,
        hero: None,
        bonus: Bonus::Random,
        handicap: 0,
    };
    assert_eq!(shown[1], Some(blue));
    assert!(shown[2..].iter().all(Option::is_none));
    // The other bonuses and the mild handicap; a hero the map renames and paints.
    view.players[0].handicap = Handicap::Mild;
    view.hero_looks.types = vec![TypeLook {
        hero_type: 20,
        look: HeroLook {
            name: Some("Ada".to_string()),
            portrait: Some(99),
        },
    }];
    let bonuses = [StartBonus::Artifact, StartBonus::Gold].map(|bonus| {
        view.players[0].bonus = Some(bonus);
        rows(&view)[0].clone().unwrap()
    });
    let own = Some((99, 20, "Ada".to_string()));
    let told: Vec<_> = (bonuses.iter())
        .map(|row| (row.bonus, row.handicap, row.hero.clone()))
        .collect();
    assert_eq!(
        told,
        [(Bonus::Artifact, 1, own.clone()), (Bonus::Gold, 1, own)]
    );
}
