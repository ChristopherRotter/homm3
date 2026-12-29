//! `h3_map_view::creature` (E24 M6 T1b1, `docs/epics/E24-design-m6.md` §6.1): the map's creature
//! dialog of an own hero's stack, on a game the engine builds on a writer's map with the
//! repository's packs and the committed asset tables (no original data, an invented pack): its
//! lines from the rules and the hero's facts, its descriptions' sources, its refusals, and its
//! Dismiss's question with the engine's command.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_kernel::Handle;
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::{self, Answer, HERO_SCREEN, Sources};
use h3_map_view::engine;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::game::{
    ArmyCommand, ArmyRef, ArmySlot, ArmyStack, GameCommand, GameManifest, GameObservation,
    GarrisonHero, HeroFacts, Manage, MapIdentity, StackFacts,
};
use h3_protocol::wire::{Affects, MoraleLuck, Source, WireU64};
use h3_render::Bugs;
use h3_ui::message::{self, Key, MessageBox};
use h3_ui::stats::{self, Building, Field, Form, HeroList, Memory, Pair};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Dialog, Item};
use h3_view::tables::{self, Tables};

/// Red's hero on a grass map, Blue's far off.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [10, 10], class = 2 }, { at = [30, 30], owner = 1, class = 9 }]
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

/// An invented pack: each creature's names by its number (`one 13`, `many 13`), its ability, the
/// caps' artifacts and the question.
fn catalogue() -> Catalogue {
    let mut names = String::new();
    let mut abilities = String::new();
    for n in 0..150 {
        let comma = if n == 0 { "" } else { ", " };
        write!(
            names,
            r#"{comma}"{n}_one": "one {n}", "{n}_other": "many {n}""#
        )
        .unwrap();
        write!(abilities, r#"{comma}"{n}": "ability {n}""#).unwrap();
    }
    let json = format!(
        r#"{{ "creature": {{ {names} }}, "creature-ability": {{ {abilities} }},
        "artifact": {{ "84": "Spirit", "85": "Hourglass" }},
        "stats": {{ "dismiss": "Dismiss?", "upgrade": "Upgrade?",
            "hint": {{ "dismiss": "Dismiss hint" }} }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// A game on [`MAP`]: Red's first observation and the game's manifest.
struct Game {
    view: GameObservation,
    manifest: GameManifest,
}

fn game() -> Game {
    game_on(MAP)
}

/// The game on the situation `text`.
fn game_on(text: &str) -> Game {
    let rules = rules();
    let (map, extras) = Situation::parse(text)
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
    Game {
        view: observe(&state, rules, Viewer::Player(PlayerId::new(0))),
        manifest: manifest(rules, identity),
    }
}

/// Red's hero: its id.
fn hero(view: &GameObservation) -> u16 {
    view.hero_list[0]
}

/// The hero's army on the map.
fn army(view: &mut GameObservation) -> &mut Vec<ArmyStack> {
    let id = hero(view);
    let map_hero = view.adventure.heroes.iter_mut().find(|h| h.id == id);
    &mut map_hero.unwrap().own.as_mut().unwrap().army
}

/// The hero's facts.
fn facts(view: &mut GameObservation) -> &mut HeroFacts {
    let id = hero(view);
    let info = view.heroes.iter_mut().find(|h| h.id == id).unwrap();
    info.facts.as_mut().unwrap()
}

/// The packs' creature `key`'s handle.
fn creature(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

/// The handle of `key` among `keys` (the manifest's).
fn handle(keys: &[String], key: &str) -> u16 {
    u16::try_from(keys.iter().position(|k| k == key).unwrap()).unwrap()
}

/// The hero's army made of `keys` in slots 0 on, one creature each, each stack's facts the first
/// stack's at its slot.
fn set_army(view: &mut GameObservation, keys: &[&str]) {
    let first = facts(view).stacks[0];
    *army(view) = (0..)
        .zip(keys)
        .map(|(slot, key)| ArmyStack {
            slot,
            creature: creature(key),
            count: 1,
        })
        .collect();
    facts(view).stacks = (0..)
        .take(keys.len())
        .map(|slot| StackFacts { slot, ..first })
        .collect();
}

/// A font of 8-pixel glyphs 16 high (no original file).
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

/// The centre of button `id` of `dialog`, on the screen.
fn centre(dialog: &Dialog, id: u16) -> [i32; 2] {
    dialog
        .items
        .iter()
        .find_map(|item| match item {
            Item::Button(b) if b.id == id => Some([
                dialog.place[0] + b.at[0] + b.size[0] / 2,
                dialog.place[1] + b.at[1] + b.size[1] / 2,
            ]),
            _ => None,
        })
        .unwrap()
}

/// The buttons of `dialog`.
fn buttons(dialog: &Dialog) -> Vec<u16> {
    dialog
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Button(b) => Some(b.id),
            _ => None,
        })
        .collect()
}

#[test]
fn the_lines_are_the_creature_s_own_and_the_hero_s_facts() {
    let mut g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let stack = army(&mut g.view)[0];
    let now = facts(&mut g.view).stacks[0];
    assert_eq!(now.slot, stack.slot);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let stats = creature::of(
        &sources,
        &g.view,
        (id, stack.slot).into(),
        true,
        (true, None),
        Bugs::Original,
    )
    .unwrap();
    let own = rules()
        .battle()
        .creature(Handle::from_raw(stack.creature))
        .unwrap();
    let info = rules()
        .core()
        .creature(Handle::from_raw(stack.creature))
        .unwrap();
    let key = &g.manifest.keys.creatures[usize::from(stack.creature)];
    let entry = &tables().creatures[key];
    let n = entry.original;
    assert_eq!(
        stats.attack,
        Pair {
            own: i32::from(own.attack),
            now: i32::from(now.attack)
        }
    );
    assert_eq!(
        stats.defense,
        Pair {
            own: i32::from(own.defense),
            now: i32::from(now.defense)
        }
    );
    assert_eq!(stats.damage, now.damage.map(i32::from));
    assert_eq!(
        stats.health,
        Pair {
            own: i32::try_from(own.hit_points).unwrap(),
            now: i32::try_from(now.health).unwrap()
        }
    );
    assert_eq!(stats.health_left, stats.health.now);
    assert_eq!(
        stats.speed,
        Pair {
            own: i32::from(info.speed),
            now: i32::from(now.speed)
        }
    );
    assert_eq!(
        (stats.morale, stats.luck),
        (i32::from(now.morale), i32::from(now.luck))
    );
    assert_eq!(
        stats.town,
        info.faction.map(|f| u8::try_from(f.index()).unwrap())
    );
    assert_eq!(
        (stats.count, stats.def.as_str()),
        (stack.count, entry.def.as_str())
    );
    assert_eq!(stats.name, format!("many {n}"));
    assert_eq!(stats.ability, Some(format!("ability {n}")));
    assert!(stats.effects.is_empty() && !stats.cast && stats.modal);
    assert_eq!(
        stats.form,
        Form::Map {
            dismiss: true,
            upgrade: None
        }
    );
    assert_eq!(stats.account.field, Field::Other);
    // The facts' numbers as they come (the engine's, here changed); the name the plural for a
    // stack of one too (the record's +0x18, 0x5F3D44: MCL-Q200).
    let changed = facts(&mut g.view);
    changed.stacks[0].attack += 3;
    changed.stacks[0].morale = 5;
    army(&mut g.view)[0].count = 1;
    let stats = creature::of(
        &sources,
        &g.view,
        (id, stack.slot).into(),
        false,
        (false, Some(true)),
        Bugs::Original,
    )
    .unwrap();
    assert_eq!(stats.attack.now, i32::from(now.attack) + 3);
    assert_eq!(
        (stats.morale, stats.name.as_str()),
        (5, format!("many {n}").as_str())
    );
    assert_eq!(
        stats.form,
        Form::Map {
            dismiss: false,
            upgrade: Some(true)
        }
    );
    assert!(!stats.modal);
}

#[test]
fn a_shooter_shows_its_own_shots() {
    let mut g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    set_army(&mut g.view, &["base:pikeman", "base:marksman"]);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let shots = |slot| {
        creature::of(
            &sources,
            &g.view,
            (id, slot).into(),
            true,
            (false, None),
            Bugs::Original,
        )
        .unwrap()
        .shots
    };
    let marksman = rules()
        .battle()
        .creature(Handle::from_raw(creature("base:marksman")))
        .unwrap();
    let own = i32::from(marksman.shots);
    assert!(own > 0);
    assert_eq!(shots(0), None);
    assert_eq!(shots(1), Some(Pair { own, now: own }));
}

#[test]
fn a_stack_is_named_by_its_count_in_the_fixed_profile_alone() {
    // MCL-Q200: the original names every stack by the plural (`creature_dialog_create` 0x5F3D44,
    // recorded); play by the count the dialog shows, the singular for one. A creature type's
    // dialog shows no count: the plural in both. A pack without the plural's own form gives its
    // form for a count of many.
    let mut g = game();
    let id = hero(&g.view);
    set_army(&mut g.view, &["base:pikeman"]);
    let plain = Catalogue {
        packs: vec![
            Pack::from_json("en", r#"{ "creature": { "0": "pikes", "0_one": "pike" } }"#).unwrap(),
        ],
    };
    for (catalogue, many, one) in [(catalogue(), "many 0", "one 0"), (plain, "pikes", "pike")] {
        let sources = Sources {
            manifest: &g.manifest,
            rules: rules(),
            tables: tables(),
            catalogue: &catalogue,
        };
        for (count, bugs, name) in [
            (1, Bugs::Original, many),
            (2, Bugs::Original, many),
            (1, Bugs::Fixed, one),
            (2, Bugs::Fixed, many),
        ] {
            let mut view = g.view.clone();
            army(&mut view)[0].count = count;
            let at = (id, 0).into();
            let stats = creature::of(&sources, &view, at, true, (false, None), bugs).unwrap();
            assert_eq!(
                (stats.count, stats.name.as_str()),
                (count, name),
                "{bugs:?}"
            );
        }
        let kind = creature::of_type(&sources, creature("base:pikeman"), true).unwrap();
        assert_eq!((kind.count, kind.name.as_str()), (0, many));
    }
}

#[test]
fn none_without_the_hero_s_facts_its_stack_or_its_creature() {
    let g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let of = |view: &GameObservation, at| {
        creature::of(&sources, view, at, true, (true, None), Bugs::Original)
    };
    assert!(of(&g.view, (id, 0).into()).is_some());
    // No such hero; a hero without facts (another player's); an empty slot.
    assert!(of(&g.view, (id + 100, 0).into()).is_none());
    let mut view = g.view.clone();
    view.heroes.iter_mut().for_each(|h| h.facts = None);
    assert!(of(&view, (id, 0).into()).is_none());
    assert!(of(&g.view, (id, 6).into()).is_none());
    // A hero with facts and no army in the view; a slot in its facts its army lacks.
    let mut view = g.view.clone();
    view.adventure.heroes.clear();
    assert!(of(&view, (id, 0).into()).is_none());
    let mut view = g.view.clone();
    army(&mut view).retain(|s| s.slot != 0);
    assert!(of(&view, (id, 0).into()).is_none());
    // A creature the rules lack; one the tables lack.
    let mut view = g.view.clone();
    army(&mut view)[0].creature = u16::MAX;
    assert!(of(&view, (id, 0).into()).is_none());
    let mut manifest = g.manifest.clone();
    let creature = usize::from(army(&mut g.view.clone())[0].creature);
    manifest.keys.creatures[creature] = "nowhere:none".into();
    let sources = Sources {
        manifest: &manifest,
        ..sources
    };
    assert!(
        creature::of(
            &sources,
            &g.view,
            (id, 0).into(),
            true,
            (true, None),
            Bugs::Original
        )
        .is_none()
    );
}

#[test]
fn a_hero_in_a_town_s_garrison_shows_its_stacks_too() {
    let mut g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let on_map = creature::of(
        &sources,
        &g.view,
        (id, 0).into(),
        true,
        (true, None),
        Bugs::Original,
    )
    .unwrap();
    let map_hero = g.view.adventure.heroes.remove(0);
    g.view.adventure.garrison_heroes.push(GarrisonHero {
        town: 0,
        id,
        own: map_hero.own.unwrap(),
    });
    let held = creature::of(
        &sources,
        &g.view,
        (id, 0).into(),
        true,
        (true, None),
        Bugs::Original,
    )
    .unwrap();
    assert_eq!(held, on_map);
}

#[test]
fn the_descriptions_name_the_army_and_the_hero_s_effects() {
    let mut g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    // Castle's, Rampart's, Dungeon's and Necropolis's creatures and a war machine.
    set_army(
        &mut g.view,
        &[
            "base:archangel",
            "base:dendroid_guard",
            "base:minotaur",
            "base:skeleton",
            "base:ballista",
        ],
    );
    let keys = &g.manifest.keys;
    let artifact = |key| Source::Artifact {
        artifact: handle(&keys.artifacts, key),
    };
    let castle = handle(&keys.factions, "base:castle");
    let colossus = g.manifest.game_keys.buildings[usize::from(castle)]
        .iter()
        .position(|k| k == "colossus")
        .unwrap();
    facts(&mut g.view).morale_luck = vec![
        MoraleLuck::Morale {
            amount: 1,
            affects: Affects::Own,
            source: Source::Skill {
                skill: handle(&keys.skills, "base:leadership"),
                level: 1,
            },
        },
        MoraleLuck::Luck {
            amount: 1,
            affects: Affects::Own,
            source: artifact("base:clover_of_fortune"),
        },
        MoraleLuck::Morale {
            amount: 2,
            affects: Affects::Own,
            source: Source::Building {
                faction: castle,
                index: u8::try_from(colossus).unwrap(),
            },
        },
        MoraleLuck::LuckAtMost {
            value: 0,
            affects: Affects::Both,
            source: artifact("base:hourglass_of_the_evil_hour"),
        },
        MoraleLuck::MoraleAtMost {
            value: 0,
            affects: Affects::Own,
            source: artifact("base:spirit_of_oppression"),
        },
    ];
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let account = |view: &GameObservation, slot| {
        creature::of(
            &sources,
            view,
            (id, slot).into(),
            true,
            (true, None),
            Bugs::Original,
        )
        .unwrap()
        .account
    };
    let minotaurs = account(&g.view, 2);
    // Castle, Rampart, Dungeon and Necropolis; the Ballista, neutral, left out.
    assert_eq!(minotaurs.alignments, 4);
    assert!(minotaurs.undead);
    assert_eq!(minotaurs.angels.as_deref(), Some("many 13"));
    assert_eq!(minotaurs.morale_minimum.as_deref(), Some("many 78"));
    assert_eq!(minotaurs.luck_minimum, None);
    assert_eq!((minotaurs.dragons, minotaurs.devils), (None, None));
    assert_eq!((minotaurs.morale_spells, minotaurs.luck_spells), (0, 0));
    assert!(minotaurs.siege_morale.is_empty() && minotaurs.siege_luck.is_empty());
    assert_eq!(minotaurs.town, Some(5));
    assert!(!minotaurs.no_morale);
    assert_eq!(minotaurs.hourglass.as_deref(), Some("Hourglass"));
    assert_eq!(minotaurs.oppression.as_deref(), Some("Spirit"));
    assert_eq!(
        minotaurs.hero_morale,
        HeroList {
            total: 3,
            artifacts: Vec::new(),
            skill: 1,
            grail: Some(Building::Colossus),
        }
    );
    assert_eq!(
        minotaurs.hero_luck,
        HeroList {
            total: 1,
            artifacts: vec![46],
            skill: 0,
            grail: None,
        }
    );
    // The Angelic Alliance worn by a hero of Red's: Castle and Rampart count as one.
    facts(&mut g.view).alliance = true;
    assert_eq!(account(&g.view, 2).alignments, 3);
    facts(&mut g.view).alliance = false;
    // The Halflings' luck at least 1, with the neutral alignment.
    set_army(&mut g.view, &["base:minotaur", "ab:halfling"]);
    let halflings = account(&g.view, 1);
    assert_eq!(halflings.luck_minimum.as_deref(), Some("many 138"));
    assert_eq!(halflings.morale_minimum, None);
    assert_eq!((halflings.alignments, halflings.angels), (2, None));
    assert!(!halflings.undead);
}

#[test]
fn a_stack_s_morale_joins_its_alignments_by_its_hero_s_facts_alone() {
    // E24 M6 T9 (GAM-HER-005, GAM-TEM-003): the Alliance's flag is the hero's facts' own, of its
    // owner's heroes, an own hero's and an ally's met hero's alike, whatever the numbers: the
    // Minotaurs' morale held to their least tells nothing of it.
    let mut g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let army = ["base:minotaur", "base:dendroid_guard", "base:archangel"];
    set_army(&mut g.view, &army);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    for owner in [0, 1] {
        for (alliance, alignments) in [(false, 3), (true, 2)] {
            let on_map = g.view.adventure.heroes.iter_mut().find(|h| h.id == id);
            on_map.unwrap().owner = owner;
            facts(&mut g.view).alliance = alliance;
            for slot in 0..3 {
                let shown = creature::of(
                    &sources,
                    &g.view,
                    (id, slot).into(),
                    true,
                    (false, None),
                    Bugs::Fixed,
                );
                assert_eq!(shown.unwrap().account.alignments, alignments);
            }
        }
    }
}

#[test]
fn the_dialog_s_dismiss_asks_and_its_yes_dismisses_the_stack() {
    let g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(
        &layout.message,
        (&font, &font),
        &catalogue,
        (3, Bugs::Fixed),
    );
    assert_eq!(question.shown.texts[&message::TEXT], "Dismiss?");
    let mut memory = Memory::new(Bugs::Fixed);
    let open = |(dismiss, enabled): (bool, Option<bool>), modal: bool, memory: &mut Memory| {
        let offered = (dismiss, enabled.map(|enabled| offer(enabled, &question)));
        creature::open(
            &sources,
            &g.view,
            ((id, 0).into(), modal, offered),
            (&layout.stats, HERO_SCREEN, 3, [[82, 93]; 2]),
            question.clone(),
            memory,
        )
    };
    assert!(
        creature::open(
            &sources,
            &g.view,
            ((id, 6).into(), true, (true, None)),
            (&layout.stats, HERO_SCREEN, 3, [[82, 93]; 2]),
            question.clone(),
            &mut memory,
        )
        .is_none()
    );
    // The held one: no buttons.
    let held = open((true, Some(true)), false, &mut memory).unwrap();
    assert!(buttons(&held.modal.open.message.dialog).is_empty());
    let mut dialog = open((true, Some(true)), true, &mut memory).unwrap();
    let window = &dialog.modal.open.message;
    assert_eq!(window.dialog.place, HERO_SCREEN);
    assert_eq!(window.shown.players[&stats::BACKGROUND], 3);
    assert_eq!(
        buttons(&window.dialog),
        [stats::OK, stats::UPGRADE, stats::DISMISS]
    );
    let at = |id| centre(&dialog.modal.open.message.dialog, id);
    let (ok, dismiss) = (at(stats::OK), at(stats::DISMISS));
    // The hint over the Dismiss.
    assert!(dialog.hover(&mut memory, dismiss));
    assert_eq!(dialog.modal.status(), "Dismiss hint");
    // A press off the buttons; the Dismiss pressed, moved off and on, released: the question.
    assert_eq!(dialog.press([0, 0]), Answer::Nothing);
    assert_eq!(dialog.press(dismiss), Answer::Changed);
    assert_eq!(dialog.moved([0, 0]), Answer::Changed);
    assert_eq!(dialog.moved(dismiss), Answer::Changed);
    assert_eq!(dialog.release(), Answer::Changed);
    let asked = dialog.asked.as_ref().unwrap();
    assert_eq!(asked.message, question);
    // Nothing of the dialog's while asked: its hints, its OK.
    assert!(!dialog.hover(&mut memory, ok));
    let no = centre(&question.dialog, message::NO);
    assert_eq!(dialog.press(dismiss), Answer::Nothing);
    // Its no: back to the dialog.
    assert_eq!(dialog.press(no), Answer::Changed);
    assert_eq!(dialog.moved(no), Answer::Nothing);
    assert_eq!(dialog.release(), Answer::Changed);
    assert!(dialog.asked.is_none());
    // Asked again by the right button's release over the held one, its no likewise (§6.63).
    dialog.press(dismiss);
    assert!(dialog.holds_mouse());
    assert_eq!(dialog.right_release(), Answer::Changed);
    assert!(dialog.asked.is_some() && !dialog.holds_mouse());
    assert_eq!(dialog.right_release(), Answer::Nothing);
    dialog.press(no);
    assert_eq!(dialog.right_release(), Answer::Changed);
    assert!(dialog.asked.is_none());
    // Asked again; its yes by Enter: the stack dismissed.
    dialog.press(dismiss);
    dialog.release();
    assert!(dialog.asked.is_some());
    assert_eq!(dialog.key(Key::Ok, "Return"), Answer::Changed);
    let dismissed = GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Dismiss {
                at: ArmySlot {
                    army: ArmyRef::Hero { hero: id },
                    slot: 0,
                },
            },
        },
    };
    assert_eq!(dialog.key_up("Return"), Answer::Command(dismissed));
    assert!(dialog.asked.is_none());
    // The OK by Escape: closed.
    assert_eq!(dialog.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(dialog.key_up("Escape"), Answer::Closed(stats::OK));
    // A disabled Upgrade takes no press.
    let mut disabled = open((false, Some(false)), true, &mut memory).unwrap();
    let upgrade = centre(&disabled.modal.open.message.dialog, stats::UPGRADE);
    assert_eq!(disabled.press(upgrade), Answer::Nothing);
    assert!(disabled.poor());
    // On another player's turn (E24 M8 T5b2c3b, `creature_dialog_run` 0x5F4806): the Upgrade and
    // the Dismiss offered disabled, neither taking a press; the OK as ever.
    let mut waiting = open((true, Some(true)), true, &mut memory).unwrap();
    waiting.wait();
    // Not its price's: no draw of it left at the close (E24 M7 T9, `town_play::remnant`).
    assert!(!waiting.poor());
    let states = &waiting.modal.open.message.shown.states;
    assert!(
        [stats::UPGRADE, stats::DISMISS]
            .iter()
            .all(|id| states[id].disabled)
    );
    assert_eq!(waiting.press(dismiss), Answer::Nothing);
    assert_eq!(waiting.press(upgrade), Answer::Nothing);
    assert_eq!(waiting.press(ok), Answer::Changed);
    // Without them offered: nothing to disable.
    let mut plain = open((false, None), true, &mut memory).unwrap();
    plain.wait();
    let states = &plain.modal.open.message.shown.states;
    assert!(!states.contains_key(&stats::UPGRADE) && !states.contains_key(&stats::DISMISS));
}

/// An Upgrade of 150 gold, `enabled` or not, with its question `asked`: an engine's command of its
/// own.
fn offer(enabled: bool, asked: &MessageBox) -> creature::Offer {
    let upgrade = creature::Upgrade {
        target: 1,
        price: vec![(6, 150)],
        enabled,
        command: GameCommand::EndTurn {},
    };
    (upgrade, asked.clone())
}

/// The Upgrade's question (E24 M7 T6d3, design-m7 §7.53; `creature_dialog_proc` 0x5F4D7F): offered
/// by its host, the Upgrade's click asks it over the dialog (GENRLTXT 208 over the price's
/// pictures), its No takes it away, its Yes closes the dialog with the engine's upgrade (the host's
/// to send); the Dismiss's question as before beside it.
#[test]
fn the_dialog_s_upgrade_asks_and_its_yes_answers_with_the_upgrade() {
    let g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(
        &layout.message,
        (&font, &font),
        &catalogue,
        (3, Bugs::Fixed),
    );
    let gold = message::Picture {
        def: String::from("resour82.def"),
        frame: 6,
        size: [82, 93],
        caption: String::from("150"),
    };
    let asked = creature::upgrade_question(
        &layout.message,
        (&font, &font),
        &catalogue,
        &[gold],
        (3, Bugs::Fixed),
    );
    assert_eq!(asked.shown.texts[&message::TEXT], "Upgrade?");
    assert!(asked.dialog.item(message::YES).is_some());
    let mut memory = Memory::new(Bugs::Fixed);
    let mut dialog = creature::open(
        &sources,
        &g.view,
        ((id, 0).into(), true, (true, Some(offer(true, &asked)))),
        (&layout.stats, HERO_SCREEN, 3, [[82, 93]; 2]),
        question,
        &mut memory,
    )
    .unwrap();
    let at = |dialog: &creature::Open, id| centre(&dialog.modal.open.message.dialog, id);
    let (upgrade, dismiss) = (at(&dialog, stats::UPGRADE), at(&dialog, stats::DISMISS));
    // Its click: the question.
    assert_eq!(dialog.press(upgrade), Answer::Changed);
    assert_eq!(dialog.release(), Answer::Changed);
    assert_eq!(dialog.asked.as_ref().unwrap().message, asked);
    // The right button on its price's picture holds what it is over the question until its release
    // (E24 L12, `choice_frame_popup` 0x4F0B20).
    let [left, top, ..] = asked.frames().next().unwrap().1;
    let gold = h3_map_view::popup::pictures::told(&catalogue, 6, 0).unwrap();
    assert_eq!(dialog.describe([left, top]), Some((gold.text, None)));
    assert_eq!(dialog.describe([0, 0]), None);
    assert_eq!((dialog.describes(), dialog.boxes().count()), (false, 2));
    dialog.hold(asked.clone());
    assert_eq!((dialog.describes(), dialog.boxes().count()), (true, 3));
    assert_eq!(dialog.right_release(), Answer::Changed);
    assert_eq!((dialog.describes(), dialog.boxes().count()), (false, 2));
    // Its No by Escape: the dialog again.
    assert_eq!(dialog.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(dialog.key_up("Escape"), Answer::Changed);
    assert!(dialog.asked.is_none());
    // The Dismiss's question meanwhile its own: its yes dismisses.
    let mut dismissed = dialog.clone();
    dismissed.press(dismiss);
    dismissed.release();
    dismissed.key(Key::Ok, "Return");
    assert!(matches!(
        dismissed.key_up("Return"),
        Answer::Command(GameCommand::Manage { .. })
    ));
    // Asked again; its Yes by Enter: the upgrade.
    dialog.press(upgrade);
    dialog.release();
    assert_eq!(dialog.key(Key::Ok, "Return"), Answer::Changed);
    let upgraded = GameCommand::EndTurn {};
    assert_eq!(dialog.key_up("Return"), Answer::Command(upgraded));
    assert!(dialog.asked.is_none());
}

/// The press samples (E24 M7 T8b, `h3_ui::press`): a button of the dialog's or its question's
/// down its `button.wav` once, taken by the host after each input (the question goes at its
/// button's release); a disabled one none.
#[test]
fn a_button_down_reports_its_press_sample_once_a_disabled_one_none() {
    let g = game();
    let catalogue = catalogue();
    let id = hero(&g.view);
    let sources = Sources {
        manifest: &g.manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(
        &layout.message,
        (&font, &font),
        &catalogue,
        (3, Bugs::Fixed),
    );
    let mut memory = Memory::new(Bugs::Fixed);
    let mut open = |(dismiss, enabled): (bool, Option<bool>)| {
        let offered = (dismiss, enabled.map(|enabled| offer(enabled, &question)));
        creature::open(
            &sources,
            &g.view,
            ((id, 0).into(), true, offered),
            (&layout.stats, HERO_SCREEN, 3, [[82, 93]; 2]),
            question.clone(),
            &mut memory,
        )
        .unwrap()
    };
    let mut dialog = open((true, Some(true)));
    let dismiss = centre(&dialog.modal.open.message.dialog, stats::DISMISS);
    dialog.press([0, 0]);
    assert!(dialog.sounds().is_empty());
    // The Dismiss down: its sample, once; its release asks the question.
    dialog.press(dismiss);
    assert_eq!(dialog.sounds(), ["button.wav"]);
    dialog.release();
    assert!(dialog.sounds().is_empty() && dialog.asked.is_some());
    // The question's No down: its own.
    dialog.press(centre(&question.dialog, message::NO));
    assert_eq!(dialog.sounds(), ["button.wav"]);
    // A disabled Upgrade: none; the OK by its key its own.
    let mut disabled = open((false, Some(false)));
    let upgrade = centre(&disabled.modal.open.message.dialog, stats::UPGRADE);
    disabled.press(upgrade);
    assert!(disabled.sounds().is_empty());
    disabled.key(Key::Ok, "Return");
    assert_eq!(disabled.sounds(), ["button.wav"]);
}

/// Gelu (a Ranger of the campaigns, type 148) with a stack of each creature he raises, of
/// Sharpshooters and of Pikemen; Dracon (a Wizard, 147) likewise; another Ranger with Archers;
/// Blue's far off.
const SPECIALISTS: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2, type = 148, map_army = [[2, 7], [3, 1], [18, 4], [19, 2], [137, 5], [0, 9]] },
    { at = [12, 10], class = 5, type = 147, map_army = [[8, 3], [9, 2], [34, 2], [35, 1], [136, 1], [2, 5]] },
    { at = [14, 10], class = 2, map_army = [[2, 5]] },
    { at = [30, 30], owner = 1, class = 9 },
]
view = [0, 0, 0]
"#;

/// A specialist's own stacks are offered its Upgrade away from a town (E24 M6, design-m6 §6.71;
/// `creature_dialog` 0x4C6D5B to 0x4C6DEB, GAM-MAN-004), exactly as the engine takes it: its
/// creatures and their upgrades, at the cost's difference times the count; nobody else's.
#[test]
fn a_specialist_s_own_stacks_are_offered_its_upgrade_at_the_engine_s_price() {
    let mut g = game_on(SPECIALISTS);
    let of_type = |view: &GameObservation, kind: u16| {
        let own = view.heroes.iter().find(|h| h.hero_type == kind).unwrap();
        own.id
    };
    let creature = |number: &str| rules().core().creature_by_key(number).unwrap().raw();
    let (gelu, dracon) = (of_type(&g.view, 148), of_type(&g.view, 147));
    let gold = |view: &GameObservation, at: creature::At| {
        creature::specialty(rules(), view, at).map(|upgrade| {
            assert!(upgrade.price.iter().all(|&(resource, _)| resource == 6));
            (upgrade.target, upgrade.price[0].1, upgrade.enabled)
        })
    };
    g.view.treasury[6] = 2_100;
    // (The creatures' costs: 100, 150, 200 and 225 against 400; 400, 450, 350 and 450 against 750.)
    let sharpshooter = creature("ab:sharpshooter");
    let raised = |slot: u8, hero: u16, view: &GameObservation| gold(view, (hero, slot).into());
    let told: Vec<_> = (0..7).map(|slot| raised(slot, gelu, &g.view)).collect();
    let offers = |amount, enabled| Some((sharpshooter, amount, enabled));
    assert_eq!(
        told,
        [
            offers(2_100, true),
            offers(250, true),
            offers(800, true),
            offers(350, true),
            None,
            None,
            None
        ]
    );
    // A gold short: offered, disabled.
    g.view.treasury[6] = 2_099;
    assert_eq!(raised(0, gelu, &g.view), offers(2_100, false));
    let enchanter = creature("ab:enchanter");
    for slot in 0..6 {
        let target = raised(slot, dracon, &g.view).map(|told| told.0);
        assert_eq!(target, (slot < 4).then_some(enchanter), "slot {slot}");
    }
    // The command the engine's, of that stack.
    let upgrade = creature::specialty(rules(), &g.view, (gelu, 1).into()).unwrap();
    let manage = Manage::Upgrade {
        hero: gelu,
        slot: 1,
        target: sharpshooter,
    };
    assert_eq!(upgrade.command, GameCommand::Manage { manage });
    // Another hero's Archers, a group's, an unknown hero's: nothing.
    let other = g
        .view
        .hero_list
        .iter()
        .find(|h| ![gelu, dracon].contains(h));
    assert_eq!(raised(0, *other.unwrap(), &g.view), None);
    assert_eq!(raised(0, 999, &g.view), None);
    let group = creature::At {
        whose: creature::Whose::Group,
        slot: 0,
    };
    assert_eq!(gold(&g.view, group), None);
    // An ally's hero, its facts told (a meeting's): the engine takes no change of it.
    let mut allied = g.view.clone();
    let on = (allied.adventure.heroes.iter_mut()).find(|h| h.id == gelu);
    on.unwrap().owner = 1;
    assert_eq!(raised(0, gelu, &allied), None);
    // Its garrison hero's own.
    let mut garrisoned = g.view.clone();
    let at = (garrisoned.adventure.heroes.iter()).position(|h| h.id == gelu);
    let hero = garrisoned.adventure.heroes.remove(at.unwrap());
    let own = hero.own.unwrap();
    let held = GarrisonHero {
        town: 0,
        id: gelu,
        own,
    };
    garrisoned.adventure.garrison_heroes.push(held);
    assert!(raised(0, gelu, &garrisoned).is_some());
}
