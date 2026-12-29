//! `wog.toml`, the Commanders and the stack experience, on synthetic tables, and the committed file.

use std::collections::BTreeSet;

use h3_formats::exe::build_test_image;

use super::super::super::commanders::{
    self, ARTIFACTS, CHOICES_VA, COMBINED, GRADES_VA, HERO_CLASSES, LEVELS_VA, Numbers, SKILLS,
};
use super::super::super::experience::{self, RANKS, STEPS_VA};
use super::*;

/// The committed file.
const WOG: &str = include_str!("../../../../../../packs/wog/wog.toml");
/// The names of the spells the nine classes cast, in their order.
const SPELLS: [&str; 9] = [
    "Cure",
    "Shield",
    "Precision",
    "Fire Shield",
    "Animate Dead",
    "Bloodlust",
    "Stone Skin",
    "Haste",
    "Counterstrike",
];

fn rows(records: Vec<Vec<String>>) -> TextTable {
    TextTable { records }
}

fn cells(row: &str) -> Vec<String> {
    row.split_whitespace().map(str::to_owned).collect()
}

/// The six skills A to F, their combined ones, nine leaders and as many names as SoD has heroes.
pub(super) fn commander_tables() -> commanders::Tables {
    let skill = |i: usize| char::from(b'A' + u8::try_from(i).unwrap());
    let texts = (0..225).map(|row| {
        let text = match row {
            1..=9 => SPELLS[row - 1].to_owned(),
            28..=63 => {
                let (i, j) = ((row - 28) / SKILLS, (row - 28) % SKILLS);
                format!("Both {i}{j} ({} + {})", skill(i), skill(j))
            }
            100..=135 => format!("No {} Skill [more]", skill((row - 100) / SKILLS)),
            216..=224 => format!("Leader {}", row - 216),
            _ => String::new(),
        };
        vec![String::new(), text]
    });
    commanders::Tables {
        texts: rows(texts.collect()),
        names: rows((0..156).map(|i| vec![format!("Name {i}")]).collect()),
        numbers: Numbers {
            grades: [[1, 2, 3, 4, 5]; SKILLS + 1],
            levels: vec![0, 10, 20],
            choices: [[10, 10, 20, 20, 20, 20]; HERO_CLASSES.len()],
        },
    }
}

/// Two bonuses' tables: the header, then `bonuses` and `scales`, one row a line.
fn experience_of(bonuses: &[&str], scales: &[&str]) -> experience::Tables {
    let table = |lines: &[&str]| {
        let head = std::iter::once(vec!["Mon".to_owned()]);
        rows(head.chain(lines.iter().map(|l| cells(l))).collect())
    };
    let texts = (0..=RANKS).map(|i| vec![String::new(), format!("Rank {i}")]);
    experience::Tables {
        bonuses: table(bonuses),
        scales: table(scales),
        texts: rows(texts.collect()),
        steps: vec![20, 1, 1, 1, 1, 1, 1, 1, 1, 1, 11],
    }
}

pub(super) fn experience_tables() -> experience::Tables {
    let growing = "0 1 2 3 4 5 6 7 8 9 10";
    let late = "2 2 2 2 2 1 1 1 1 1 1";
    let bonuses = [
        format!("-8 H % {growing}"),
        format!("-7 A + {growing}"),
        format!("150 e = {growing}"),
        format!("14 f D {late}"),
        format!("14 f f {late}"),
        format!("14 F + {late}"),
        "14 w P 0 0 0 0 0 0 0 1 1 0 0".to_owned(),
        format!("14 w p {late}"),
        format!("14 w 3 {late}"),
        format!("14 w 0 {late}"),
        format!("14 w F {late}"),
        format!("14 G = {late}"),
        format!("14 s #53 {growing}"),
        format!("14 h #150 {growing}"),
        format!("14 r #50 {growing}"),
        format!("14 L #64 {growing}"),
        format!("14 L #125 {growing}"),
        format!("14 K #54 {growing}"),
        format!("14 c #71 {growing}"),
        format!("14 u #0 {growing}"),
        format!("174 S + {growing}"),
        format!("174 e + {growing}"),
    ];
    let scales = [
        "-1 1.0 0.75 17500 50 12250 Low",
        "14 0.5 1 7 8 9 One",
        "",
        "160 1.0 0.75 1 2 3 Nobody",
    ];
    let bonuses: Vec<&str> = bonuses.iter().map(String::as_str).collect();
    experience_of(&bonuses, &scales)
}

#[test]
fn the_file_holds_the_commanders() {
    let pack = harvest(&inputs()).unwrap();
    let file: toml::Table = pack.wog.parse().unwrap();
    let start = file["commander"].as_table().unwrap();
    assert_eq!(start["hit_points"].as_integer(), Some(40));
    assert_eq!(start["fight_value"].as_integer(), Some(50));
    assert_eq!(start["levels"].as_array().unwrap().len(), 3);
    for text in [
        "\n[[commander_skill]]\nid = \"c\"\nname = \"C\"\npercent = [1, 2, 3, 4, 5]\n",
        "\n[[commander_skill]]\nid = \"e\"\nname = \"E\"\nadd = [1, 2, 3, 4, 5]\n\
         magic_resistance = [1, 2, 3, 4, 5]\n",
        "\n[[commander_combined_skill]]\nid = \"both_45\"\nname = \"Both 45\"\n\
         skills = [\"e\", \"f\"]\neffect = { kind = \"flag\", flag = \"flying\" }  # 0x76C2DE\n",
        // Its own flags without flying and shooting, which its skills give.
        "\n[[commander_class]]\nid = \"leader_0\"  # original ids 174 and 183\n\
         name = \"Leader 0\"\nfaction = \"base:castle\"\nflags = []\nspell = \"base:cure\"\n",
        "\n[[commander_artifact]]\nartifact = \"wog:thing_146\"  # original id 146\n",
        "\n[[commander_choice]]\nhero_class = \"base:knight\"\nweights = [10, 10, 20, 20, 20, 20]\n",
        "\n[commander_names]\n\"base:orrin\" = \"Name 0\"\n",
    ] {
        assert!(pack.wog.contains(text), "{text}");
    }
    let names: Vec<&str> = pack.files().iter().map(|(name, _)| *name).collect();
    let all = ["core.toml", "battle.toml", "adventure.toml", "wog.toml"];
    assert_eq!(names, all);
}

#[test]
fn commanders_unlike_the_oracles_are_refused() {
    let refused = |change: &dyn Fn(&mut Inputs), why: &str| {
        let mut inputs = inputs();
        change(&mut inputs);
        let err = harvest(&inputs).unwrap_err();
        assert!(err.contains(why), "{err}");
    };
    let text = |i: &mut Inputs, row: usize, text: &str| {
        i.commanders.texts.records[row][1] = text.into();
    };
    refused(
        &|i| i.commanders.texts.records.truncate(200),
        "znpc00.txt: no text in record 216",
    );
    refused(
        &|i| text(i, 100, "Some A Skill"),
        "record 100 is not a skill's lowest level",
    );
    refused(
        &|i| text(i, 30, "Both (A + B)"),
        "record 30 is not the skill of (A + C)",
    );
    refused(
        &|i| text(i, 217, "Leader 0"),
        "creature 175 is not the Commander `Leader 0`",
    );
    refused(
        &|i| text(i, 2, "Slow"),
        "the Commander `Leader 1` casts `Slow`, not `base:shield`",
    );
    refused(
        &|i| {
            for id in [176, 185] {
                i.creatures.records[id].town = 0;
            }
        },
        "the Commander `Leader 2` is of another town than its place",
    );
    refused(
        &|i| {
            for id in [176, 185] {
                i.creatures.records[id].flags = 0x2000;
            }
        },
        "creature 176: unexpected flag bits 0x2000",
    );
    refused(
        &|i| i.creatures.wog.records[177 + 2][9] = "1".into(),
        "creature 177 `Leader 3` has other values than the Commanders before it",
    );
    refused(
        &|i| i.commanders.names.records.truncate(155),
        "znpc01.txt: 155 names for 156 heroes",
    );
    refused(
        &|i| i.commanders.names.records[3].clear(),
        "znpc01.txt: no name for the hero 3",
    );
    let inputs = inputs();
    let none = BTreeMap::new();
    let keys = commanders::Keys {
        heroes: &none,
        spells: &none,
        artifacts: &none,
    };
    let err = commanders::harvest(&inputs.commanders, &inputs.creatures, keys).unwrap_err();
    assert_eq!(err, "the Commanders' spell 37 is in no pack");
    let mut short = inputs.creatures;
    short.wog.records.truncate(9);
    let err = commanders::harvest(&inputs.commanders, &short, keys).unwrap_err();
    assert!(err.starts_with("ZCrTrait.txt: "), "{err}");
}

#[test]
fn the_file_holds_the_stack_experience() {
    let pack = harvest(&inputs()).unwrap();
    let text = pack.wog.split_once("\n[stack_experience]\n").unwrap().1;
    let (text, _) = text.split_once("\n[[map_object]]\n").unwrap();
    let growing = "[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]";
    let expected = format!(
        r#"ranks = ["Rank 1", "Rank 2", "Rank 3", "Rank 4", "Rank 5", "Rank 6", "Rank 7", "Rank 8", "Rank 9", "Rank 10", "Rank 11"]
steps = [1, 1, 1, 1, 1, 1, 1, 1, 1, 11]

[[experience_scale]]
levels = [1, 1]
gain = 100
upgrade_keeps = 75
rank_10 = 17500
most_per_battle = 50
past_rank_10 = 12250

[[experience_scale]]
creature = "base:centaur"  # original id 14
gain = 50
upgrade_keeps = 100
rank_10 = 7
most_per_battle = 8
past_rank_10 = 9

[[rank_bonuses]]
levels = [1, 7]
bonuses = [
    {{ kind = "hit_points", percent = {growing} }},
]

[[rank_bonuses]]
levels = [7, 7]
bonuses = [
    {{ kind = "attack", add = {growing} }},
]

[[rank_bonuses]]
creature = "base:centaur"  # original id 14
bonuses = [
    {{ kind = "flag", flag = "strikes_twice", from_rank = 5 }},
    {{ kind = "fearless", from_rank = 5 }},
    {{ kind = "fear", from_rank = 5 }},
    {{ kind = "spell_immunity", spells = ["base:dispel"], from_rank = 7, to_rank = 8 }},
    {{ kind = "spell_immunity", spells = ["base:dispel"], hostile_caster = true, from_rank = 5 }},
    {{ kind = "spell_immunity", levels = [1, 3], from_rank = 5 }},
    {{ kind = "receptive", from_rank = 5 }},
    {{ kind = "spell_immunity", school = "base:fire", from_rank = 5 }},
    {{ kind = "guards_upgraded", from_rank = 5 }},
    {{ kind = "enchanted", spell = "base:haste", grade = {growing} }},
    {{ kind = "hatred", creature = "wog:beast_150", percent = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100] }},
    {{ kind = "regeneration", chance = 50, hit_points = {growing} }},
    {{ kind = "deflect", percent = 65, chance = {growing} }},
    {{ kind = "deflect", chance = 25, percent = {growing} }},
    {{ kind = "cast_after_attack", mastery = "advanced", spell = "base:slow", chance = {growing} }},
    {{ kind = "cast_on_attack", spell = "base:poison", chance = {growing} }},
    {{ kind = "summon_once", creature = "base:pikeman", percent = {growing} }},
]

[[rank_bonuses]]
creature = "wog:beast_150"  # original id 150
bonuses = [
    {{ kind = "death_blow", set = {growing} }},
]
"#
    );
    assert_eq!(text, expected);
    let report = pack.report.join("\n");
    for line in [
        "stack experience of the creature 160 (Nobody): in no pack, not harvested",
        "2 bonuses of the creature 174's ranks: in no pack, not harvested",
    ] {
        assert!(report.contains(line), "{line}\n{report}");
    }
}

#[test]
fn experience_unlike_the_oracles_is_refused() {
    let growing = "0 1 2 3 4 5 6 7 8 9 10";
    let harvested = |tables: &experience::Tables| {
        let mut inputs = inputs();
        inputs.experience = tables.clone();
        harvest(&inputs).unwrap_err()
    };
    let unknown = |row: &str| format!("record 1: no bonus {row} is known");
    for (row, why) in [
        (format!("x A + {growing}"), "`x` is no creature".to_owned()),
        (format!("-9 A + {growing}"), "`-9` is no creature".into()),
        ("0 A + 1 2 3".into(), "`` is no rank's value".into()),
        ("0 A + 0 1 2 3 4 5 6 7 8 9 256".into(), "`256` is no".into()),
        (format!("0 AB + {growing}"), unknown("`AB` `+`")),
        (format!("0 A #x {growing}"), unknown("`A` `#x`")),
        (format!("0 A #7 {growing}"), unknown("`A` `#7`")),
        (format!("0 A ? {growing}"), unknown("`A` `?`")),
        // `140` for `#140`: the game reads its first digit's character.
        (format!("0 L 140 {growing}"), unknown("`L` `140`")),
        (format!("0 X + {growing}"), unknown("`X` `+`")),
        (format!("0 f X {growing}"), unknown("`f` `X`")),
        (format!("0 w X {growing}"), unknown("`w` `X`")),
        (format!("0 s #99 {growing}"), "the spell 99 is in no".into()),
        (format!("0 c #99 {growing}"), "the spell 99 is in no".into()),
        (
            "0 h #99 0 0 0 0 0 0 0 0 0 0 201".into(),
            unknown("`h` `#99`"),
        ),
        (
            format!("0 h #160 {growing}"),
            "creature 160 is in no".into(),
        ),
        (
            format!("0 U #160 {growing}"),
            "creature 160 is in no".into(),
        ),
        ("0 F + 0 0 0 0 0 0 0 0 0 0 2".into(), "at no rank".into()),
        (
            "0 F + 0 1 0 1 0 0 0 0 0 0 0".into(),
            "ranks [0, 1, 0".into(),
        ),
        (
            "0 i = 0 0 0 0 0 0 0 0 0 1 3".into(),
            "ranks [0, 0, 0".into(),
        ),
    ] {
        let err = harvested(&experience_of(&[row.as_str()], &[]));
        assert!(err.contains(&why), "{row}: {err}");
        assert!(err.starts_with("crexpbon.txt: record 1: "), "{err}");
    }
    for (row, why) in [
        ("x 1 1 1 1 1", "`x` is no creature"),
        ("-9 1 1 1 1 1", "`-9` is no creature"),
        ("0 0.755 1 1 1 1", "`0.755` is no share"),
        ("0 1 1 many 1 1", "`many` is no number"),
    ] {
        let err = harvested(&experience_of(&[], &[row]));
        assert_eq!(err, format!("crexpmod.txt: record 1: {why}"));
    }
    let mut nameless = experience_of(&[], &[]);
    nameless.texts.records.truncate(3);
    assert_eq!(harvested(&nameless), "zcrexp.txt: 2 ranks' names");
}

#[test]
fn the_executables_tables_are_read() {
    // One section, from the first address of the test image to past the last table.
    let end = CHOICES_VA + 4 * 108;
    let mut payload = vec![0_u8; (end - 0x40_1000) as usize];
    let mut put = |va: u32, values: &[u32]| {
        for (i, value) in values.iter().enumerate() {
            let at = (va - 0x40_1000) as usize + 4 * i;
            payload[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
    };
    put(GRADES_VA, &(0..35).collect::<Vec<_>>());
    put(LEVELS_VA, &[0, 100]);
    put(CHOICES_VA, &(0..108).collect::<Vec<_>>());
    put(STEPS_VA, &[20, 1, 1, 1, 1, 1, 1, 1, 1, 1, 11]);
    let exe = build_test_image(0, &payload);
    let numbers = commanders::numbers(&exe).unwrap();
    assert_eq!(numbers.grades[6], [30, 31, 32, 33, 34]);
    assert_eq!((numbers.levels.len(), numbers.levels[1]), (75, 100));
    assert_eq!(numbers.choices[17], [102, 103, 104, 105, 106, 107]);
    assert_eq!(experience::steps(&exe).unwrap()[10], 11);

    let cut = &exe[..exe.len() - 4];
    let err = commanders::numbers(cut).unwrap_err();
    assert_eq!(err, "h3era.exe: no Commanders' table at 0x7a1e38");
    let err = experience::steps(&build_test_image(0, &payload[..0x100])).unwrap_err();
    assert_eq!(err, "h3era.exe: no ranks' experience at 0x791e94");
    for err in [
        commanders::numbers(b"no image").unwrap_err(),
        experience::steps(b"no image").unwrap_err(),
    ] {
        assert!(err.starts_with("h3era.exe: "), "{err}");
    }
}

/// Every key of the committed file is one of the packs' below it or of its own, and its lists have
/// their lengths.
#[test]
fn the_committed_file_names_what_the_packs_have() {
    let file: toml::Table = WOG.parse().unwrap();
    let entries = |table: &str| -> Vec<&toml::Table> {
        let all = file[table].as_array().unwrap();
        all.iter().map(|e| e.as_table().unwrap()).collect()
    };
    let packs = BELOW.iter().map(|(_, p)| *p).chain([(CORE, BATTLE)]);
    let rules = h3_pack_battle::compile(&packs.collect::<Vec<_>>(), "base:faithful").unwrap();
    let core = rules.core();
    let text = |e: &toml::Table, key: &str| e[key].as_str().unwrap().to_owned();
    let creature = |key: &str| assert!(core.creature_by_key(key).is_some(), "{key}");
    let spells: BTreeSet<String> = sod_numbers("spell").into_values().collect();

    let classes = entries("commander_class");
    assert_eq!(classes.len(), 9);
    for (class, faction) in classes.iter().zip(FACTIONS) {
        assert_eq!(text(class, "faction"), faction);
        assert!(core.faction_by_key(faction).is_some());
        assert!(spells.contains(&text(class, "spell")));
    }
    let skills: Vec<String> = (entries("commander_skill").iter())
        .map(|s| text(s, "id"))
        .collect();
    let all = [
        "attack",
        "defense",
        "hit_points",
        "damage",
        "magic_power",
        "speed",
    ];
    assert_eq!(skills, all);
    let combined = entries("commander_combined_skill");
    let pairs: BTreeSet<String> = combined.iter().map(|c| c["skills"].to_string()).collect();
    assert_eq!((combined.len(), pairs.len()), (COMBINED.len(), 15));
    let own: BTreeSet<String> = numbers(ID, CORE, "artifact").into_values().collect();
    let artifacts = entries("commander_artifact");
    assert_eq!(artifacts.len(), ARTIFACTS.len());
    for artifact in artifacts {
        assert!(own.contains(&text(artifact, "artifact")));
    }
    let sum = |list: &toml::Value| -> i64 {
        let list = list.as_array().unwrap();
        list.iter().map(|v| v.as_integer().unwrap()).sum()
    };
    let choices = entries("commander_choice");
    assert_eq!(choices.len(), HERO_CLASSES.len());
    for choice in choices {
        let (pack, class) = choice["hero_class"]
            .as_str()
            .unwrap()
            .split_once(':')
            .unwrap();
        let text = (BELOW.iter()).find(|(id, _)| *id == pack).unwrap().1.0;
        assert!(text.contains(&format!("\n[[hero_class]]\nid = \"{class}\"\n")));
        assert_eq!(sum(&choice["weights"]), 100, "{class}");
    }
    let named: BTreeSet<String> = (file["commander_names"].as_table().unwrap().keys())
        .cloned()
        .collect();
    let heroes: BTreeSet<String> = sod_numbers("hero").into_values().collect();
    assert_eq!((named.len(), &named), (156, &heroes));

    let experience = file["stack_experience"].as_table().unwrap();
    assert_eq!(experience["ranks"].as_array().unwrap().len(), RANKS);
    assert_eq!(sum(&experience["steps"]), 17_500);
    assert_eq!(entries("experience_scale").len(), 23);
    let bonuses = entries("rank_bonuses");
    // Every creature of the packs but three war machines, and the eight defaults.
    let of: BTreeSet<String> = bonuses
        .iter()
        .filter_map(|b| b.get("creature"))
        .map(|key| key.as_str().unwrap().to_owned())
        .collect();
    of.iter().for_each(|key| creature(key));
    let all = sod_numbers("creature")
        .into_values()
        .chain(numbers(ID, CORE, "creature").into_values());
    let without: Vec<String> = all.filter(|key| !of.contains(key)).collect();
    assert_eq!(
        without,
        ["base:catapult", "base:ballista", "base:arrow_tower"]
    );
    assert_eq!(bonuses.len(), of.len() + 8);
    let rows = bonuses
        .iter()
        .flat_map(|b| b["bonuses"].as_array().unwrap());
    for row in rows {
        let row = row.as_table().unwrap();
        for (key, value) in row {
            match (key.as_str(), value) {
                ("creature", key) => creature(key.as_str().unwrap()),
                ("spell", key) => assert!(spells.contains(key.as_str().unwrap()), "{row}"),
                ("spells", _) => {}
                ("levels", list) => assert_eq!(list.as_array().unwrap().len(), 2),
                (_, toml::Value::Array(list)) => assert_eq!(list.len(), RANKS, "{row}"),
                _ => {}
            }
        }
    }
}
