//! `h3_map_view::tavern` (E24 M6 T6c1b, `docs/epics/E24-design-m6.md` §6.34): what the tavern
//! dialog shows of the viewer's tavern heroes, its rumour and Recruit's refusal, the held hero
//! screen's facts and the view-only screen (`h3_map_view::hero::tavern`), on a game the engine
//! builds on a writer's map with the repository's packs and the committed asset tables (no
//! original data, an invented pack). Integration tests, not the module's own: its code is then
//! measured in one build of the library alone.

use std::collections::BTreeMap;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::Sources;
use h3_map_view::engine;
use h3_map_view::hero::{self, HeroLayout, LIST_FRAME, NO_OWNER, Portraits};
use h3_map_view::tavern;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    Artifact, ArtifactPlace, GameManifest, GameObservation, LeaderStatistic, MapIdentity, Rumour,
    SkillLevel,
};
use h3_render::Bugs;
use h3_ui::tavern::{self as ui, Clip, Refusal, TavernLayout};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_view::tables::{self, Tables};

const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 0, map_army = [[0, 12]] }, { at = [30, 30], owner = 1, class = 9 }]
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

/// An invented pack: the families' entries by their numbers, the dialog's keys naming themselves.
fn catalogue() -> Catalogue {
    let mut families = String::new();
    for (family, count) in [
        ("hero", 160),
        ("hero-class", 18),
        ("hero-specialty", 160),
        ("secondary-skill", 28),
        ("skill-level", 3),
        ("hero-screen", 9),
        ("tavern-rumour", 256),
        ("rumour-region", 9),
        ("rumour-terrain", 10),
    ] {
        let mut entries = String::new();
        for n in 0..count {
            let comma = if n == 0 { "" } else { ", " };
            write!(entries, r#"{comma}"{n}": "{family} {n}""#).unwrap();
        }
        write!(families, r#""{family}": {{ {entries} }}, "#).unwrap();
    }
    let json = format!(
        r#"{{ {families} "player-colour": {{ "0": "red", "1": "" }},
        "map": {{ "hero": {{ "level": "level {{{{level}}}} {{{{class}}}}", "number": "{{{{number}}}}",
                           "mana": "{{{{mana}}}}/{{{{most}}}}" }},
                  "tavern": {{ "title": "Tavern", "heroes": "Heroes",
                    "description": "{{{{name}}}} {{{{level}}}} {{{{class}}}} {{{{artifacts}}}} artifacts.",
                    "rumour": "tip: {{{{rumour}}}}", "poor": "poor", "full": "full {{{{heroes}}}}",
                    "visitor": "visitor", "recruit": "recruit {{{{name}}}} the {{{{class}}}}",
                    "select": "select {{{{name}}}}", "thieves": "guild", "gold": "price",
                    "cancel": "exit",
                    "leader_obelisks": "{{{{player}}}} obelisks",
                    "leader_artifacts": "{{{{player}}}} artifacts",
                    "leader_army": "{{{{player}}}} army", "leader_income": "{{{{player}}}} income",
                    "grail-region_surface": "region {{{{region}}}}",
                    "grail-region_underground": "below {{{{region}}}}",
                    "grail-terrain": "terrain {{{{terrain}}}}" }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The engine's game on [`MAP`]: Red's view and the manifest.
fn game() -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = h3_map_view::situation::Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &[])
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

fn large() -> Vec<String> {
    (0..10_000).map(|n| format!("large {n}")).collect()
}

fn small() -> Vec<String> {
    (0..10_000).map(|n| format!("small {n}")).collect()
}

fn adventure_toml() -> toml::Table {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/layouts/adventure.toml"),
    )
    .unwrap();
    toml::from_str(&text).unwrap()
}

fn hero_layout() -> HeroLayout {
    adventure_toml()["hero"].clone().try_into().unwrap()
}

fn tavern_layout() -> TavernLayout {
    adventure_toml()["tavern"].clone().try_into().unwrap()
}

/// `test` given the sources of `manifest`.
fn with_sources<T>(manifest: &GameManifest, test: impl FnOnce(&Sources<'_>) -> T) -> T {
    let catalogue = catalogue();
    let sources = Sources {
        manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    test(&sources)
}

#[test]
fn the_offers_and_the_dialogs_texts() {
    let (view, manifest) = game();
    let offers = &view.tavern;
    let first = offers[0].as_ref().expect("the start's two offers");
    with_sources(&manifest, |sources| {
        assert_eq!(tavern::price(sources), 2500);
        let offer = tavern::offer(sources, &view, first, &large()).unwrap();
        let t = first.hero.hero_type;
        let class = rules()
            .core()
            .hero_type(h3_kernel::Handle::from_raw(t))
            .unwrap()
            .class
            .index();
        assert_eq!(offer.portrait, format!("large {t}"));
        assert_eq!(
            offer.description,
            format!("hero {t} 1 hero-class {class} 0 artifacts.")
        );
        assert_eq!(offer.select, format!("select hero {t}"));
        assert_eq!(
            offer.recruit,
            format!("recruit hero {t} the hero-class {class}")
        );
        assert!(
            tavern::offer(sources, &view, first, &[]).is_none(),
            "no portrait"
        );
        let mut unknown = first.clone();
        unknown.hero.hero_type = 9999;
        assert!(
            tavern::offer(sources, &view, &unknown, &large()).is_none(),
            "no such type"
        );
        // A worn artifact counted (not the spell book nor a war machine) and the carried ones.
        let mut carrying = first.clone();
        carrying.hero.carried = 0;
        carrying.artifacts = vec![
            (
                ArtifactPlace::Worn { position: 0 },
                Artifact {
                    artifact: 19,
                    spell: None,
                },
            ),
            (
                ArtifactPlace::Worn { position: 13 },
                Artifact {
                    artifact: 4,
                    spell: None,
                },
            ),
            // A backpack's place is counted by `carried`, not by its place.
            (
                ArtifactPlace::Backpack { index: 0 },
                Artifact {
                    artifact: 7,
                    spell: None,
                },
            ),
        ];
        let one = tavern::offer(sources, &view, &carrying, &large()).unwrap();
        assert_eq!(
            one.description,
            format!("hero {t} 1 hero-class {class} 1 artifact."),
            "the executable's cut"
        );
        let texts = tavern::texts(sources);
        assert_eq!(texts.title, "Tavern");
        assert_eq!(texts.heroes, "Heroes");
        assert_eq!(texts.price, "2500");
        assert_eq!(
            texts.refusals,
            ["poor", "full 8", "visitor"].map(String::from)
        );
        assert_eq!(texts.thieves, "guild");
        assert_eq!(texts.gold, "price");
        assert_eq!(texts.cancel, "exit");
        let (shown, _) = tavern::of(sources, &view, (Some("a rumour"), false, true), &large());
        assert_eq!(shown.rumour.as_deref(), Some("tip: a rumour"));
        assert!(shown.offers.iter().all(Option::is_some));
        assert_eq!(shown.refusal, None);
        assert!(shown.human);
        let (bare, texts) = tavern::of(sources, &view, (None, true, false), &large());
        assert_eq!(bare.rumour, None);
        assert_eq!(bare.refusal, Some(Refusal::Visitor));
        let open = tavern::open(
            (&bare, &texts),
            (&tavern_layout(), 0),
            (Clip::default(), Bugs::Original),
        );
        assert!(!open.recruits(), "a computer's hidden");
        assert_eq!(open.window.dialog.place, ui::PLACE);
    });
}

#[test]
fn recruits_refusals() {
    let (view, manifest) = game();
    with_sources(&manifest, |sources| {
        assert_eq!(tavern::refusal(sources, &view, false), None);
        assert_eq!(
            tavern::refusal(sources, &view, true),
            Some(Refusal::Visitor)
        );
        let mut full = view.clone();
        full.hero_list = (0..8).collect();
        assert_eq!(tavern::refusal(sources, &full, false), Some(Refusal::Full));
        let mut poor = full;
        poor.treasury[6] = 2499;
        assert_eq!(tavern::refusal(sources, &poor, false), Some(Refusal::Poor));
    });
}

#[test]
fn the_rumours_kinds() {
    let (view, manifest) = game();
    with_sources(&manifest, |sources| {
        let map = [String::from("the map's own")];
        // Red's default name is its colour's; Blue's typed one's first letter is upper-cased.
        let names = [(0, "Player"), (1, "ann")].map(|(c, n)| (c, String::from(n)));
        let names = BTreeMap::from(names);
        let told = |rumour: Rumour| tavern::rumour(sources, &view, &rumour, (&map, &names));
        assert_eq!(
            told(Rumour::Text { row: 12 }).as_deref(),
            Some("tavern-rumour 12")
        );
        assert_eq!(
            told(Rumour::Map { index: 0 }).as_deref(),
            Some("the map's own")
        );
        // One the client has no text of (a server's seat without the map file, R5-3): empty, so
        // its frame shows.
        assert_eq!(told(Rumour::Map { index: 1 }).as_deref(), Some(""));
        for (statistic, text) in [
            (LeaderStatistic::Obelisks, "Red obelisks"),
            (LeaderStatistic::Artifacts, "Red artifacts"),
            (LeaderStatistic::Army, "Red army"),
            (LeaderStatistic::Income, "Red income"),
        ] {
            assert_eq!(
                told(Rumour::Leader {
                    statistic,
                    player: 0
                })
                .as_deref(),
                Some(text)
            );
        }
        // Blue's own name; with none, its colour's empty name stays empty.
        let blue = Rumour::Leader {
            statistic: LeaderStatistic::Army,
            player: 1,
        };
        assert_eq!(told(blue).as_deref(), Some("Ann army"));
        assert_eq!(
            tavern::rumour(sources, &view, &blue, (&map, &BTreeMap::new())).as_deref(),
            Some(" army")
        );
        assert_eq!(
            told(Rumour::Leader {
                statistic: LeaderStatistic::Army,
                player: 9
            }),
            None
        );
        assert_eq!(
            told(Rumour::GrailRegion {
                region: 8,
                underground: false
            })
            .as_deref(),
            Some("region rumour-region 8")
        );
        assert_eq!(
            told(Rumour::GrailRegion {
                region: 2,
                underground: true
            })
            .as_deref(),
            Some("below rumour-region 2")
        );
        let grass = (manifest.keys.terrains.iter())
            .position(|k| k.ends_with(":grass"))
            .unwrap();
        assert_eq!(
            told(Rumour::GrailTerrain {
                terrain: u16::try_from(grass).unwrap()
            })
            .as_deref(),
            Some("terrain rumour-terrain 2")
        );
        assert_eq!(told(Rumour::GrailTerrain { terrain: 999 }), None);
        // A terrain whose key is none of the original's ten, with a prefix and without.
        let mut other = manifest.clone();
        other.keys.terrains.push(String::from("moon"));
        other.keys.terrains.push(String::from("base:moon"));
        let moon = u16::try_from(other.keys.terrains.len()).unwrap();
        with_sources(&other, |sources| {
            for terrain in [moon - 2, moon - 1] {
                let rumour = Rumour::GrailTerrain { terrain };
                assert_eq!(
                    tavern::rumour(sources, &view, &rumour, (&map, &names)),
                    None
                );
            }
        });
        assert_eq!(tavern::framed(sources.catalogue, "x"), "tip: x");
    });
}

#[test]
fn a_tavern_heros_facts_and_view_only_screen() {
    let (view, manifest) = game();
    with_sources(&manifest, |sources| {
        let first = view.tavern[0].clone().unwrap();
        let facts = tavern::facts(sources, &view, 0).unwrap();
        assert_eq!(facts.primary, first.hero.primary);
        assert_eq!(facts.mana_max, first.hero.mana);
        assert!(facts.morale_luck.is_empty());
        let portraits = |large: &[String], small: &[String]| -> Option<hero::Screen> {
            hero::tavern(
                sources,
                &view,
                (0, facts.clone()),
                (&hero_layout(), Portraits { large, small }),
            )
        };
        let screen = portraits(&large(), &small()).unwrap();
        assert!(screen.view_only);
        assert_eq!(screen.owner, NO_OWNER);
        assert!(screen.list.is_empty());
        assert!(!screen.dismiss);
        assert_eq!(screen.experience, first.hero.experience);
        assert_eq!(screen.carried, usize::from(first.hero.carried));
        let window = hero::layout(&hero_layout(), &screen, (0, true), sources.catalogue);
        assert!(window.shown.state(LIST_FRAME).hidden);
        // An empty slot, a position past the hero's, a backpack's artifact.
        let mut other = view.clone();
        other.tavern[1] = None;
        assert!(tavern::facts(sources, &other, 1).is_none());
        assert!(tavern::facts(sources, &other, 2).is_none(), "no third slot");
        let none: Vec<String> = Vec::new();
        let screen_of = |slot: usize, portraits: (&[String], &[String])| {
            hero::tavern(
                sources,
                &view,
                (slot, facts.clone()),
                (
                    &hero_layout(),
                    Portraits {
                        large: portraits.0,
                        small: portraits.1,
                    },
                ),
            )
        };
        assert!(screen_of(0, (&none, &none)).is_none(), "no portraits");
        assert!(
            screen_of(2, (&large(), &small())).is_none(),
            "no third slot"
        );
        assert!(
            hero::tavern(
                sources,
                &other,
                (1, facts.clone()),
                (
                    &hero_layout(),
                    Portraits {
                        large: &large(),
                        small: &small(),
                    }
                )
            )
            .is_none()
        );
        let mut past = view.clone();
        if let Some(h) = past.tavern[0].as_mut() {
            h.artifacts.push((
                ArtifactPlace::Worn { position: 99 },
                Artifact {
                    artifact: 19,
                    spell: None,
                },
            ));
        }
        assert!(tavern::facts(sources, &past, 0).is_none());
        assert!(
            hero::tavern(
                sources,
                &past,
                (0, facts.clone()),
                (
                    &hero_layout(),
                    Portraits {
                        large: &large(),
                        small: &small(),
                    }
                )
            )
            .is_none()
        );
        let mut carried = view.clone();
        if let Some(h) = carried.tavern[0].as_mut() {
            h.artifacts.push((
                ArtifactPlace::Backpack { index: 0 },
                Artifact {
                    artifact: 19,
                    spell: None,
                },
            ));
            h.hero.carried = 6;
        }
        assert!(tavern::facts(sources, &carried, 0).is_some());
        let screen = hero::tavern(
            sources,
            &carried,
            (0, facts.clone()),
            (
                &hero_layout(),
                Portraits {
                    large: &large(),
                    small: &small(),
                },
            ),
        )
        .unwrap();
        assert_eq!(screen.backpack, [19]);
        assert!(screen.more);
        // Details the rules refuse: a skill past the rules'.
        let mut refused = view.clone();
        if let Some(h) = refused.tavern[0].as_mut() {
            h.skills.push(SkillLevel {
                skill: 999,
                level: 1,
            });
        }
        assert!(tavern::facts(sources, &refused, 0).is_none());
    });
}
