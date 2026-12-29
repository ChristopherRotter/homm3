//! The `hota` pack's harvest on synthetic files, and the committed pack against the committed
//! packs below it (CI has no installation; the comparison with one is [`super::check`]).

use std::path::PathBuf;

use h3_content_battle::BattleRuleset;

use super::super::dat::tests::build;
use super::super::gapfill::GAPFILL;
use super::super::numbers::KINDS;
use super::*;

/// The game's terrains and factions as the packs below define them, neutral names.
fn below() -> String {
    let mut out = String::new();
    for (table, count) in [("terrain", GAME_TERRAINS), ("faction", GAME_TOWNS)] {
        for i in 0..count {
            let _ = writeln!(out, "[[{table}]]\nid = \"{table}{i}\"");
        }
    }
    out
}

/// A `HotA.dat` with the entries the harvest reads.
fn dat() -> Vec<u8> {
    let none = "";
    let moor: &[&str] = &[
        none,
        none,
        none,
        none,
        none,
        none,
        none,
        "Moor\r\n&Moor\t9\r\n",
        "# Step costs\r\n100 95 90 85\r\n",
    ];
    let waste: &[&str] = &[
        none,
        none,
        none,
        none,
        none,
        none,
        none,
        "Waste\r\n",
        "# Step costs\r\n125 100 90 85",
    ];
    let sizes: &[&str] = &[none, none, none, none, none, none, none, "A\r\nB\r\n"];
    build(&[
        ("terrain10", "", moor, None, &[]),
        ("terrain11", "", waste, None, &[]),
        ("mapsize0", "", sizes, None, &[]),
        ("casrndname10", "", &[none, "Bay"], None, &[]),
        ("casrndname11", "", &[none, "Mill"], None, &[]),
    ])
}

const GAP: &str = "[[source]]\nid = \"a\"\nkind = \"wiki\"\nref = \"r\"\nurl = \"https://x.org\"\n\
                   retrieved = \"2026-12-29\"\n\
                   [[faction]]\nname = \"Bay\"\nnative_terrain = \"terrain4\"\nsources = [\"a\"]\n\
                   [[faction]]\nname = \"Mill\"\nnative_terrain = \"waste\"\nsources = [\"a\"]\n";

fn run(dat: &[u8], gap: &str) -> Result<String, String> {
    let below = below();
    frame(&Dat::read(dat)?, &GapFill::parse(gap)?, &[("base", &below)])
}

#[test]
fn the_frame_has_the_terrains_and_the_factions() {
    let core = run(&dat(), GAP).unwrap();
    assert!(core.contains("depends = [\"sod\"]"));
    assert!(
        core.contains("[[terrain]]\nid = \"waste\"  # original id 11\nname = \"Waste\"\n"),
        "{core}"
    );
    assert!(core.contains(
        "[[faction]]\nid = \"bay\"  # original id 9\nname = \"Bay\"\n\
         native_terrain = \"base:terrain4\"\n"
    ));
    assert!(core.contains("name = \"Mill\"\nnative_terrain = \"waste\"\n"));
    let header = header("What.");
    for file in edition::FILES {
        assert!(header.contains(file.sha256), "{}", file.path);
    }
}

#[test]
fn refuses_a_file_that_is_not_as_expected() {
    let err = |dat: &[u8], gap: &str| run(dat, gap).unwrap_err();
    assert!(err(b"nonsense", GAP).starts_with("HotA.dat: "));
    assert_eq!(err(&build(&[]), GAP), "HotA.dat: no entry `terrain10`");
    assert_eq!(
        err(&dat(), &GAP.replace("\"Mill\"", "\"Forge\"")),
        "town 10 is `Mill` in HotA.dat, `Forge` in the gap-fill file"
    );
    assert_eq!(
        err(&dat(), &GAP.replace("terrain4", "sea")),
        "`Bay`: unknown native terrain `sea`"
    );
    let base = below();
    let below = [("base", base.as_str())];
    let inputs = |lng| Inputs {
        dat: b"HDAT\x02\0\0\0\0\0\0\0",
        lng,
        lod: b"",
        towns: &[],
        adventure: &[],
        below: &below,
        battle: &[],
    };
    let gap = GapFill::parse(GAP).unwrap();
    let err = |lng| harvest(inputs(lng), &gap).unwrap_err();
    assert!(err(b"nonsense").starts_with("Data/HotA_lng.lod: "));
    let lod = h3_formats::lod::build(200, &[]);
    assert_eq!(err(&lod), "HotA.dat: no entry `terrain10`");
}

#[test]
fn the_step_costs_and_the_largest_map_are_checked() {
    let ours = "largest_map = 216\n[[terrain]]\nterrain = \"moor\"\ncost = 100\npathfinding = [95, 90, 85]\n\
                [[terrain]]\nterrain = \"waste\"\ncost = 125\npathfinding = [100, 90, 85]\n";
    assert_eq!(check_adventure(&dat(), ours), Ok(()));
    let err = check_adventure(&dat(), &ours.replace("125", "150")).unwrap_err();
    assert_eq!(
        err,
        "adventure.toml: `waste` costs [Some(150), Some(100), Some(90), Some(85)], HotA's \
         [Some(125), Some(100), Some(90), Some(85)]"
    );
    assert_eq!(
        check_adventure(&dat(), &ours.replace("216", "252")).unwrap_err(),
        "adventure.toml: the largest map is Some(252), HotA's 216"
    );
    let missing = check_adventure(&dat(), "").unwrap_err();
    assert_eq!(missing.lines().count(), 3);
    assert!(
        check_adventure(&dat(), "x")
            .unwrap_err()
            .starts_with("adventure.toml: ")
    );
}

fn packs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

/// The committed pack on the committed packs below: its core and battle parts compile under both
/// profiles with HotA's counts (survey `E34-hota.md` §6), and `numbers.toml` holds every number of the packs'
/// texts, each key resolved by the core ruleset (ADR-0031 points 7 and 9).
#[test]
fn the_committed_pack_compiles_and_its_numbers_resolve() {
    let ids: Vec<&str> = BELOW.into_iter().chain([ID]).collect();
    let file = |id: &str, name: &str| read_text(&packs().join(id).join(name)).unwrap_or_default();
    let texts: Vec<(String, String)> = ids
        .iter()
        .map(|id| (file(id, "core.toml"), file(id, "battle.toml")))
        .collect();
    let pairs: Vec<(&str, &str)> = texts
        .iter()
        .map(|(c, b)| (c.as_str(), b.as_str()))
        .collect();
    let cores: Vec<(&str, &str)> = ids
        .iter()
        .zip(&texts)
        .map(|(id, (core, _))| (*id, core.as_str()))
        .collect();
    let numbers: toml::Table = file(ID, "numbers.toml").parse().unwrap();
    let ours = Numbers::of(&cores).unwrap();
    for profile in ["base:faithful", "base:strict-fixed"] {
        let battle: BattleRuleset = h3_pack_battle::compile(&pairs, profile).unwrap();
        let core = battle.core();
        assert_eq!(core.factions().len(), 12);
        assert_eq!(core.terrains().len(), 12);
        // Without the game's four unused creatures and its three unused artifacts' places.
        assert_eq!(core.creature_count(), 196);
        assert_eq!(core.hero_classes().len(), 24);
        assert_eq!(core.hero_types().len(), 215);
        assert_eq!(core.skills().len(), 30);
        assert_eq!(core.spells().len(), 82);
        assert_eq!(core.artifacts().len(), 164);
        for (name, table) in KINDS {
            let keys: Vec<&str> = numbers[name]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect();
            let expected: Vec<&str> = ours
                .list(table)
                .iter()
                .map(|k| k.as_deref().unwrap_or_default())
                .collect();
            assert_eq!(keys, expected, "{name}");
            for key in keys.into_iter().filter(|k| !k.is_empty()) {
                let known = match table {
                    "resource" => core.resources().iter().any(|r| r.key.as_str() == key),
                    "terrain" => core.terrain_by_key(key).is_some(),
                    "faction" => core.faction_by_key(key).is_some(),
                    "creature" => core.creature_by_key(key).is_some(),
                    "hero_class" => core.hero_classes().iter().any(|c| c.key.as_str() == key),
                    "hero" => core.hero_type_by_key(key).is_some(),
                    "secondary_skill" => core.skill_by_key(key).is_some(),
                    "spell" => core.spell_by_key(key).is_some(),
                    _ => core.artifact_by_key(key).is_some(),
                };
                assert!(known, "{name}: `{key}`");
            }
        }
    }
}

/// SoD's creatures under the committed pack (T2d1): those HotA changes, each only in the fields its
/// table and code change; the abilities of the two whose abilities do.
#[test]
fn the_committed_pack_changes_the_game_s_creatures() {
    let read = |id: &str, name: &str| read_text(&packs().join(id).join(name)).unwrap();
    let texts: Vec<(String, String)> = BELOW
        .into_iter()
        .chain([ID])
        .map(|id| (read(id, "core.toml"), read(id, "battle.toml")))
        .collect();
    let pairs: Vec<(&str, &str)> = texts
        .iter()
        .map(|(c, b)| (c.as_str(), b.as_str()))
        .collect();
    let compile = |packs: &[(&str, &str)]| -> BattleRuleset {
        h3_pack_battle::compile(packs, "base:faithful").unwrap()
    };
    let (sod, hota) = (compile(&pairs[..3]), compile(&pairs));
    let mut changed = Vec::new();
    for index in 0..sod.core().creature_count() {
        let id = h3_content::CreatureTypeId::from_index(index).unwrap();
        let key = sod.core().creature_key(id).unwrap().as_str();
        let other = hota.core().creature_by_key(key).unwrap();
        let (old, new) = (sod.core().creature(id), hota.core().creature(other));
        let (old, new) = (old.unwrap(), new.unwrap());
        // HotA changes no number of the battle's.
        let numbers = |b: &BattleRuleset, id| {
            let c = b.creature(id).unwrap();
            let damage = (c.damage_min, c.damage_max);
            (c.attack, c.defense, damage, c.hit_points, c.shots, c.casts)
        };
        assert_eq!(numbers(&sod, id), numbers(&hota, other), "{key}");
        assert_eq!(old.speed, new.speed, "{key}");
        let abilities = (sod.abilities(id).len(), hota.abilities(other).len());
        if key == "base:arch_devil" {
            assert_eq!(abilities, (4, 4));
            let luck = |b: &BattleRuleset, id| {
                let mut list = b.abilities(id).iter();
                list.find_map(|a| match a {
                    h3_content_battle::CompiledAbility::LuckAura { amount, .. } => Some(*amount),
                    _ => None,
                })
            };
            assert_eq!((luck(&sod, id), luck(&hota, other)), (Some(-1), Some(-2)));
        } else if key == "ab:firebird" {
            assert_eq!(abilities, (1, 0));
            assert_eq!((old.growth, new.growth), (2, 1));
            assert_eq!(
                new.flags.bits().count_ones() + 1,
                old.flags.bits().count_ones()
            );
        } else {
            assert_eq!(abilities.0, abilities.1, "{key}");
            assert_eq!(old.flags, new.flags, "{key}");
        }
        let core = |c: &h3_content::CreatureInfo| {
            let values = (c.fight_value, c.ai_value, c.adventure_count);
            (c.level, c.cost.clone(), c.growth, values)
        };
        if core(old) != core(new) {
            changed.push(key.to_owned());
        }
    }
    assert_eq!(changed.len(), 26, "{changed:?}");
}

/// SoD's spells, classes, heroes and artifacts under the committed pack (T2d2), counted against
/// the ruleset without it.
#[test]
fn the_committed_pack_changes_the_game_s_heroes_spells_and_artifacts() {
    let read = |id: &str, name: &str| read_text(&packs().join(id).join(name)).unwrap();
    let texts: Vec<(String, String)> = BELOW
        .into_iter()
        .chain([ID])
        .map(|id| (read(id, "core.toml"), read(id, "battle.toml")))
        .collect();
    let pairs: Vec<(&str, &str)> = texts
        .iter()
        .map(|(c, b)| (c.as_str(), b.as_str()))
        .collect();
    let compile = |packs: &[(&str, &str)]| {
        let battle = h3_pack_battle::compile(packs, "base:faithful").unwrap();
        battle.core().clone()
    };
    let (sod, hota) = (compile(&pairs[..3]), compile(&pairs));
    let keys = |changed: Vec<&h3_content::ContentKey>| -> Vec<String> {
        changed.iter().map(|k| k.name().to_owned()).collect()
    };
    let spells = sod.spells().iter().zip(hota.spells());
    let numbers = |s: &h3_content::Spell| (s.cost, s.power, s.effect);
    let spells = spells.filter(|(a, b)| numbers(a) != numbers(b));
    assert_eq!(
        keys(spells.map(|(a, _)| &a.key).collect()),
        [
            "fire_wall",
            "armageddon",
            "protection_from_air",
            "protection_from_fire",
            "prot_from_water",
            "prot_from_earth",
            "fire_elemental",
            "earth_elemental"
        ]
    );
    let artifacts = sod.artifacts().iter().zip(hota.artifacts());
    let artifacts = artifacts.filter(|(a, b)| (&a.name, &a.cost) != (&b.name, &b.cost));
    assert_eq!(
        keys(artifacts.map(|(a, _)| &a.key).collect()),
        ["ballista", "centaurs_axe"]
    );
    let points = |r: &h3_content::Ruleset, key: &str| {
        let id = r.artifact_by_key(key).unwrap();
        match r.artifact(id).unwrap().effects.as_slice() {
            [h3_content::HeroEffect::LandMovementPoints { points }] => *points,
            effects => panic!("{key}: {effects:?}"),
        }
    };
    for (key, old, new) in [
        ("base:equestrians_gloves", 300, 200),
        ("base:boots_of_speed", 600, 400),
    ] {
        assert_eq!((points(&sod, key), points(&hota, key)), (old, new));
    }
    // Interference has a weight in ten of the game's classes: the Might ones and the Battle Mage.
    let interference = hota.skill_by_key("hota:interference").unwrap();
    let resistance = hota.skill_by_key("base:resistance").unwrap();
    let classes = &hota.hero_classes()[..sod.hero_classes().len()];
    let weigh = |c: &&h3_content::HeroClass| c.skill_weights.iter().any(|w| w.0 == interference);
    assert_eq!(classes.iter().filter(weigh).count(), 10);
    let elementalist = classes.iter().find(|c| c.name == "Elementalist").unwrap();
    assert_eq!(elementalist.offer_intervals, [3, 3]);

    let heroes = || sod.hero_types().iter().zip(hota.hero_types());
    let counts = |h: &h3_content::HeroType| h.army.iter().map(|s| s.count).collect::<Vec<_>>();
    let armies = heroes().filter(|(a, b)| counts(a) != counts(b));
    assert_eq!(armies.count(), 147);
    let resisting = heroes().filter(|(_, b)| b.skills.iter().any(|s| s.0 == resistance));
    assert_eq!(keys(resisting.map(|(a, _)| &a.key).collect()), ["thorgrim"]);
    let levels = |name: &str| {
        let (_, hero) = heroes().find(|(a, _)| a.name == name).unwrap();
        hero.skills.iter().map(|s| s.1).collect::<Vec<_>>()
    };
    assert_eq!(
        (levels("Uland"), levels("Deemer")),
        (vec![1, 1], vec![1, 1])
    );
    assert!(hota.hero_types().iter().any(|h| h.name == "Haart Lich"));
}

/// The committed towns compile on the packs below, each new faction's record whole, and Conflux has
/// the Vault of Ashes after the game's buildings.
#[test]
fn the_committed_towns_compile() {
    let texts: Vec<(String, String)> = BELOW
        .into_iter()
        .chain([ID])
        .map(|id| {
            let file = |name: &str| read_text(&packs().join(id).join(name)).unwrap();
            (file("core.toml"), file("towns.toml"))
        })
        .collect();
    let pairs: Vec<(&str, &str)> = texts
        .iter()
        .map(|(c, t)| (c.as_str(), t.as_str()))
        .collect();
    for profile in ["base:faithful", "base:strict-fixed"] {
        h3_pack_towns::compile(&pairs, profile).unwrap();
    }
    let towns: toml::Table = texts[3].1.parse().unwrap();
    let records = towns["town"].as_array().unwrap();
    let of = |i: usize, field: &str| records[i][field].as_array().unwrap().len();
    // Creature lines and buildings: Factory has eight lines and the guild's fifth level.
    let counts: Vec<(usize, usize)> = (0..records.len())
        .map(|i| (of(i, "creatures"), of(i, "building")))
        .collect();
    assert_eq!(counts, [(7, 38), (8, 38), (7, 36)]);
    // The Taverns of the game's nine towns, then what HotA changes of seven's buildings (T2d3).
    let overrides = towns["town_override"].as_array().unwrap();
    assert_eq!(overrides.len(), GAME_TOWNS + 7);
    let changes = overrides[GAME_TOWNS..].iter();
    let changes = changes.flat_map(|o| o["building_change"].as_array().unwrap());
    let of = |field: &str| changes.clone().filter(|c| c.get(field).is_some()).count();
    assert_eq!((of("cost"), of("name"), of("requires")), (14, 2, 8));
    let vault = overrides[8]["building"].as_array().unwrap();
    assert_eq!(vault[0]["key"].as_str(), Some("vault_of_ashes"));
}

#[test]
fn the_check_names_every_difference() {
    let dir = std::env::temp_dir().join(format!("h3-harvest-hota-pack-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // No installation there: nothing is harvested.
    assert!(check(&dir, &packs()).unwrap_err().starts_with("HotA.dat: "));
    std::fs::write(dir.join("HotA.dat"), dat()).unwrap();
    let err = check(&dir, &packs()).unwrap_err();
    assert!(err.contains("bytes, 1.8.1's has 394985"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What the pack leaves out is registered (`docs/stubs.toml`), and each comment is in the pack.
#[test]
fn what_is_not_built_is_a_stub_and_named_in_the_pack() {
    let gap = GapFill::parse(GAPFILL).unwrap();
    let stubs = read_text(&packs().join("../docs/stubs.toml")).unwrap();
    let file = |name: &str| read_text(&packs().join(ID).join(name)).unwrap();
    let pack: String = ["core.toml", "battle.toml", "towns.toml", "adventure.toml"]
        .map(file)
        .concat();
    for u in &gap.unbuilt {
        assert!(stubs.contains(&format!("\"{}\"", u.stub)), "{}", u.stub);
        assert!(
            pack.contains(&format!("({}): {}\n", u.stub, u.what)),
            "{}",
            u.what
        );
    }
}
