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
    build(&[
        ("terrain10", "", moor, None, &[]),
        ("terrain11", "", waste, None, &[]),
        ("casrndname10", "", &[none, "Bay"], None, &[]),
        ("casrndname11", "", &[none, "Mill"], None, &[]),
    ])
}

const GAP: &str = "[[source]]\nid = \"a\"\nkind = \"wiki\"\nref = \"r\"\nurl = \"https://x.org\"\n\
                   retrieved = \"2026-12-29\"\n\
                   [[faction]]\nname = \"Bay\"\nnative_terrain = \"terrain4\"\nsources = [\"a\"]\n\
                   [[faction]]\nname = \"Mill\"\nnative_terrain = \"waste\"\nsources = [\"a\"]\n";

fn run(dat: &[u8], gap: &str) -> Result<Vec<(&'static str, String)>, String> {
    let below = below();
    let inputs = Inputs {
        dat,
        below: &[("base", &below)],
    };
    harvest(inputs, &GapFill::parse(gap)?)
}

#[test]
fn harvests_terrains_factions_and_numbers() {
    let files = run(&dat(), GAP).unwrap();
    let names: Vec<&str> = files.iter().map(|(f, _)| *f).collect();
    assert_eq!(names, ["core.toml", "numbers.toml"]);
    let core = &files[0].1;
    assert!(core.contains("depends = [\"sod\"]"));
    assert!(core.contains(edition::DAT.sha256));
    assert!(
        core.contains("[[terrain]]\nid = \"waste\"  # original id 11\nname = \"Waste\"\n"),
        "{core}"
    );
    assert!(core.contains(
        "[[faction]]\nid = \"bay\"  # original id 9\nname = \"Bay\"\n\
         native_terrain = \"base:terrain4\"\n"
    ));
    assert!(core.contains("name = \"Mill\"\nnative_terrain = \"waste\"\n"));
    let numbers: toml::Table = files[1].1.parse().unwrap();
    let last = |kind: &str| numbers[kind].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last("terrains").as_str(), Some("hota:waste"));
    assert_eq!(last("factions").as_str(), Some("hota:mill"));
}

#[test]
fn refuses_a_file_that_is_not_as_expected() {
    let err = |dat: &[u8], gap: &str| run(dat, gap).unwrap_err();
    assert!(err(b"nonsense", GAP).starts_with("HotA.dat: "));
    assert_eq!(err(&build(&[]), GAP), "HotA.dat: no text 7 of `terrain10`");
    let empty = build(&[("terrain10", "", &[""; 9], None, &[])]);
    assert_eq!(err(&empty, GAP), "HotA.dat: `terrain10` has no name");
    assert_eq!(
        err(&dat(), &GAP.replace("\"Mill\"", "\"Forge\"")),
        "town 10 is `Mill` in HotA.dat, `Forge` in the gap-fill file"
    );
    assert_eq!(
        err(&dat(), &GAP.replace("terrain4", "sea")),
        "`Bay`: unknown native terrain `sea`"
    );
}

#[test]
fn the_step_costs_are_checked() {
    let ours = "[[terrain]]\nterrain = \"moor\"\ncost = 100\npathfinding = [95, 90, 85]\n\
                [[terrain]]\nterrain = \"waste\"\ncost = 125\npathfinding = [100, 90, 85]\n";
    assert_eq!(check_adventure(&dat(), ours), Ok(()));
    let err = check_adventure(&dat(), &ours.replace("125", "150")).unwrap_err();
    assert_eq!(
        err,
        "adventure.toml: `waste` costs [Some(150), Some(100), Some(90), Some(85)], HotA's \
         [Some(125), Some(100), Some(90), Some(85)]"
    );
    let missing = check_adventure(&dat(), "").unwrap_err();
    assert_eq!(missing.lines().count(), 2);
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
/// profiles with 12 towns and 12 terrains, and `numbers.toml` holds every number of the packs'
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
    // The shipped gap-fill file fits the shipped pack.
    assert_eq!(GapFill::parse(GAPFILL).unwrap().faction.len(), 3);
}
