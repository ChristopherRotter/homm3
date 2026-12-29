//! The game's changed spells, classes, heroes and artifacts on synthetic packs and tables in the
//! game's sizes, neutral names.

use super::super::lod::tests::hashed;
use super::*;

/// The packs: the game's numbers of everything, each entry the same but for its id.
fn core() -> String {
    let mut out = String::new();
    let mut add = |table: &str, count: usize, letter: char, fields: &str| {
        for i in 0..count {
            let _ = writeln!(
                out,
                "[[{table}]]\nid = \"{letter}{i}\"\nname = \"{letter}{i}\"\n{fields}"
            );
        }
    };
    add("resource", 7, 'r', "");
    add("creature", 2, 'c', "");
    add("secondary_skill", 2, 'k', "");
    add(
        "spell",
        SPELLS,
        's',
        "category = \"ability\"\nlevel = 2\ncost = [8, 6, 6, 6]\npower = 10\neffect = [1, 2, 3, 4]",
    );
    add(
        "hero_class",
        CLASSES,
        'l',
        "primary = [1, 0, 2, 2]\nprimary_gain = [[20, 15, 30, 35], [20, 20, 30, 30]]\n\
         skill_weights = { k0 = 5, k1 = 4 }\noffer_intervals = [6, 4]",
    );
    add(
        "hero",
        HEROES,
        'h',
        "skills = [{ skill = \"k0\", level = 2 }, { skill = \"k1\", level = 1 }]\n\
         army = [{ creature = \"c0\", count = [1, 2] }, { creature = \"c1\", count = [3, 4] }]\n\
         war_machines = [\"c1\"]",
    );
    add(
        "artifact",
        ARTIFACTS - 1,
        'a',
        "cost = { r6 = 500 }\neffects = [{ kind = \"land_movement_points\", points = 300 }]",
    );
    out
}

/// The pack of the extension, with the skill the heroes get.
const OWN: &str = "[[secondary_skill]]\nid = \"new\"\n";

const GAP: &str = r#"
[[source]]
id = "a"
kind = "wiki"
ref = "r"
url = "https://x.org"
retrieved = "2026-12-29"
[[faction]]
name = "Bay"
native_terrain = "dirt"
sources = ["a"]
[magic_classes]
names = ["l17"]
sources = ["a"]
[skill_change]
from = "b:k1"
to = "new"
except = ["h2"]
sources = ["a"]
[[hero_change]]
names = ["h1"]
skill_levels = { "b:k0" = 1 }
specialty = [{ kind = "luck", amount = 1 }]
sources = ["a"]
[[artifact_movement]]
item = "Gloves"
artifact = "b:a3"
sources = ["a"]
[[unbuilt]]
stub = "X-STUB-1"
table = "spell"
names = ["s4"]
what = "rhymes"
sources = ["a"]
"#;

/// The tables, each row the packs' own numbers but for a change a test makes.
struct Files {
    spells: Vec<String>,
    classes: Vec<String>,
    heroes: Vec<String>,
    artifacts: Vec<String>,
    movement: String,
}

fn files() -> Files {
    let rows = |count: usize, letter: char, cells: &str| -> Vec<String> {
        (0..count)
            .map(|i| format!("{letter}{i}\t{cells}"))
            .collect()
    };
    let mut spells = rows(SPELLS, 's', "short\t2\t\t\t\t\t8\t6\t6\t6\t10\t1\t2\t3\t4");
    spells.insert(0, "Combat Spells".to_owned());
    let mut classes = rows(
        CLASSES + 1,
        'l',
        "1.00\t1\t0\t2\t2\t20\t15\t30\t35\t20\t20\t30\t30\t5\t4\t0",
    );
    classes[CLASSES] = "Another".to_owned();
    Files {
        spells,
        classes,
        heroes: rows(HEROES, 'h', "1\t2\tC\t1\t1\tM\t3\t4\tC"),
        artifacts: rows(ARTIFACTS, 'a', "500"),
        movement: "\t\t\t\tGloves\t300\r\n".to_owned(),
    }
}

fn run(files: &Files, core: &str, gap: &str) -> Result<(String, Used), String> {
    let text = |rows: &[String]| format!("h\r\nh\r\n{}\r\n", rows.join("\r\n"));
    let creatures = "None\tNone".to_owned() + &"\t0".repeat(21) + "\t\t";
    let tables = [
        ("CRTRAITS.TXT", text(&vec![creatures; 150])),
        ("SPTRAITS.TXT", text(&files.spells)),
        ("HCTRAITS.TXT", text(&files.classes)),
        ("HOTRAITS.TXT", text(&files.heroes)),
        ("artraits.txt", text(&files.artifacts)),
    ];
    let items: Vec<(&str, &[u8], bool)> = tables
        .iter()
        .map(|(name, text)| (*name, text.as_bytes(), true))
        .collect();
    let lng = h3_formats::lod::build(200, &items);
    let lod = hashed(7, &[("movement.txt", files.movement.as_bytes(), true)]);
    let mut used = Used::new();
    let sources = Sources {
        lng: &Lng::read(&lng)?,
        lod: &HashedLod::parse(&lod).unwrap(),
        gap: &GapFill::parse(gap)?,
        numbers: &Numbers::of(&[("b", core), (ID, OWN)])?,
        game: &Game::read(&[["b", core, ""]])?,
        short_intervals: [3, 3],
    };
    let mut out = String::new();
    spells(&sources, &mut used, &mut out)?;
    classes(&sources, &mut used, &mut out)?;
    heroes(&sources, &mut used, &mut out)?;
    artifacts(&sources, &mut out)?;
    Ok((out, used))
}

/// The one override of the target `key`.
fn of(text: &str, key: &str) -> String {
    let target = format!("target = \"{key}\"\n");
    let blocks: Vec<&str> = text.split("\n[[").filter(|b| b.contains(&target)).collect();
    assert!(blocks.len() < 2, "{blocks:?}");
    let block = blocks
        .first()
        .map_or("", |b| b.split(&target).nth(1).unwrap());
    block.trim_end().to_owned()
}

#[test]
fn only_differences_and_what_code_changes_are_written() {
    let mut f = files();
    let (text, used) = run(&f, &core(), GAP).unwrap();
    // Without a changed number: the unbuilt spell's line, the magic class's intervals, the heroes'
    // new skill but one's, a hero's level and specialty. The tables' movement is the packs'.
    assert_eq!(of(&text, "b:s4"), "# not built yet (X-STUB-1): rhymes");
    assert_eq!(of(&text, "b:l17"), "offer_intervals = [3, 3]");
    let skills = |level: u8| {
        format!(
            "skills = [{{ skill = \"b:k0\", level = {level} }}, {{ skill = \"new\", level = 1 }}]"
        )
    };
    assert_eq!(of(&text, "b:h0"), skills(2));
    assert_eq!(
        of(&text, "b:h1"),
        skills(1) + "\nspecialty = [{ kind = \"luck\", amount = 1 }]"
    );
    assert_eq!(of(&text, "b:h2"), "");
    assert_eq!(
        of(&text, "b:a3"),
        "effects = [{ kind = \"land_movement_points\", points = 300 }]"
    );
    assert_eq!(text.matches("target = ").count(), 2 + HEROES - 1 + 1);
    let expected = [
        ("hero_change", "h1"),
        ("hero_class", "l17"),
        ("skill_change", "h2"),
        ("spell", "s4"),
    ];
    assert_eq!(used, Used::from(expected.map(|(t, n)| (t, n.to_owned()))));

    // A changed cell of each kind.
    f.spells[1] = "s0\tshort\t2\t\t\t\t\t9\t6\t6\t6\t15\t1\t2\t2\t3".to_owned();
    // An ability without an effect in the table keeps the packs'.
    f.spells[2] = "s1\tshort\t2\t\t\t\t\t8\t6\t6\t6\t10\t0\t0\t0\t0".to_owned();
    f.classes[0] = f.classes[0].replace("\t5\t4\t0", "\t5\t0\t3");
    f.heroes[2] = "Haart\t1\t2\tC\t1\t1\tM\t5\t7\tC".to_owned();
    f.artifacts[5] = "a5\t700".to_owned();
    f.artifacts[6] = "A6\t".to_owned();
    f.movement = f.movement.replace("300", "200");
    let gap = GAP.replace("\"h2\"", "\"Haart\"");
    let (text, _) = run(&f, &core(), &gap).unwrap();
    assert_eq!(
        of(&text, "b:s0"),
        "cost = [9, 6, 6, 6]\npower = 15\neffect = [1, 2, 2, 3]"
    );
    assert_eq!(of(&text, "b:s1"), "");
    assert_eq!(
        of(&text, "b:l0"),
        "skill_weights = { \"b:k0\" = 5, \"new\" = 3 }"
    );
    assert_eq!(
        of(&text, "b:h2"),
        "name = \"Haart\"\narmy = [{ creature = \"b:c0\", count = [1, 2] }, \
         { creature = \"b:c1\", count = [5, 7] }]"
    );
    assert_eq!(of(&text, "b:a5"), "cost = { \"b:r6\" = 700 }");
    assert_eq!(of(&text, "b:a6"), "name = \"A6\"");
    assert_eq!(
        of(&text, "b:a3"),
        "effects = [{ kind = \"land_movement_points\", points = 200 }]"
    );
}

#[test]
fn a_hero_without_a_machine_has_three_stacks() {
    let core = core().replacen(
        "war_machines = [\"c1\"]",
        "army = [{ creature = \"c0\", count = [1, 2] }, { creature = \"c0\", count = [1, 1] }, \
         { creature = \"c1\", count = [3, 4] }]",
        1,
    );
    let core = core.replacen(
        "army = [{ creature = \"c0\", count = [1, 2] }, { creature = \"c1\", count = [3, 4] }]\n",
        "",
        1,
    );
    let mut f = files();
    let (text, _) = run(&f, &core, GAP).unwrap();
    assert!(!of(&text, "b:h0").contains("army"));
    f.heroes[0] = "h0\t1\t2\tC\t2\t3\tC\t3\t4\tC".to_owned();
    let (text, _) = run(&f, &core, GAP).unwrap();
    assert!(of(&text, "b:h0").ends_with(
        "army = [{ creature = \"b:c0\", count = [1, 2] }, { creature = \"b:c0\", count = [2, 3] }, \
         { creature = \"b:c1\", count = [3, 4] }]"
    ));
}

#[test]
fn what_no_override_can_express_is_refused() {
    let err = |change: fn(&mut Files)| {
        let mut f = files();
        change(&mut f);
        run(&f, &core(), GAP).unwrap_err()
    };
    assert_eq!(
        err(|f| f.spells[1] = f.spells[1].replace("short\t2", "short\t3")),
        "spell 0 `s0`: level 3: no override has it"
    );
    assert_eq!(err(|f| f.spells.truncate(9)), "SPTRAITS.TXT: 8 spells");
    assert!(
        err(|f| f.classes[1] = f.classes[1].replace("1.00\t1", "1.00\t2"))
            .starts_with("hero class 1 `l1`: primary skills [[2, 0, 2, 2], ")
    );
    assert_eq!(err(|f| f.heroes.truncate(9)), "HOTRAITS.TXT: 9 heroes");
    assert_eq!(
        err(|f| f.heroes[3] = f.heroes[3].replace("\t1\t1\tM", "\t1\t2\tM")),
        "hero 3 `h3`: [1, 2] war machines"
    );
    assert_eq!(
        err(|f| f.movement.clear()),
        "artifact 3 `a3`: movement.txt has no `Gloves`"
    );

    let err = |from: &str, to: &str| run(&files(), &core().replacen(from, to, 1), GAP).unwrap_err();
    assert_eq!(
        err("war_machines = [\"c1\"]", "war_machines = []"),
        "hero 0 `h0`: 2 stacks"
    );
    assert_eq!(
        err("war_machines = [\"c1\"]", "war_machines = [\"c1\", \"c1\"]"),
        "hero 0 `h0`: 2 war machines"
    );
    assert_eq!(
        err("count = [1, 2]", "size = 1"),
        "hero 0 `h0`: a stack without `count`"
    );
    assert_eq!(
        err("{ skill = \"k0\", level = 2 }", "{ skill = \"k0\" }"),
        "hero 0 `h0`: a skill without `level`"
    );
    let effect = "effects = [{ kind = \"land_movement_points\", points = 300 }]";
    let third = |to: &str| {
        let core = core();
        let at = core.find("id = \"a3\"").unwrap();
        let (head, tail) = core.split_at(at);
        run(
            &files(),
            &(head.to_owned() + &tail.replacen(effect, to, 1)),
            GAP,
        )
        .unwrap_err()
    };
    assert_eq!(third(""), "artifact 3 `a3`: more than its movement");
    assert!(
        third("effects = [{ kind = \"luck\" }]").starts_with("artifact 3 `a3`: its effect is ")
    );

    let err = |from: &str, to: &str| run(&files(), &core(), &GAP.replace(from, to)).unwrap_err();
    assert_eq!(
        err("\"b:k0\" = 1", "\"b:k0\" = 2"),
        "hero 1 `h1`: no `b:k0` of another level"
    );
    assert_eq!(
        err("b:a3", "b:a900"),
        "hota gapfill: an artifact_movement for no artifact"
    );
    let core = core().replace("offer_intervals = [6, 4]", "offer_intervals = [3, 3]");
    assert_eq!(
        run(&files(), &core, GAP).unwrap_err(),
        "hero class 17 `l17`: its intervals are [3, 3] without HotA"
    );
}

#[test]
fn a_kind_the_packs_lack_is_named() {
    let core = core();
    let archive = h3_formats::lod::build(200, &[]);
    let none = hashed(7, &[]);
    let sources = Sources {
        lng: &Lng::read(&archive).unwrap(),
        lod: &HashedLod::parse(&none).unwrap(),
        gap: &GapFill::parse(GAP).unwrap(),
        numbers: &Numbers::of(&[("b", &core)]).unwrap(),
        game: &Game::read(&[]).unwrap(),
        short_intervals: [3, 3],
    };
    assert_eq!(key_of(&sources, "spell", 3), Ok("b:s3"));
    assert_eq!(
        key_of(&sources, "spell", 900),
        Err("spell 900 is in no pack".to_owned())
    );
    let err = write(&sources, &mut Used::new()).unwrap_err();
    assert_eq!(err, "Data/HotA_lng.lod/CRTRAITS.TXT: not there");
}
