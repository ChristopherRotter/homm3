//! The game's changed buildings and objects on synthetic packs and tables, neutral names.

use super::super::lod::tests::hashed;
use super::*;

const CORE: &str = "[[resource]]\nid = \"r0\"\n[[resource]]\nid = \"r1\"\n[[resource]]\nid = \"r2\"\n\
    [[resource]]\nid = \"r3\"\n[[resource]]\nid = \"r4\"\n[[resource]]\nid = \"r5\"\n\
    [[resource]]\nid = \"r6\"\n[[faction]]\nid = \"moor\"\n[[faction]]\nid = \"vale\"\n";

/// The second faction's record: a hall, a special building and two dwellings.
const TOWNS: &str = r#"
[[town]]
faction = "vale"
  [[town.building]]
  key = "hall"
  original_id = 10
  cost = { r6 = 1 }
  [[town.building]]
  key = "tower"
  original_id = 17
  requires = ["hall"]
  cost = { r6 = 500 }
  [[town.building]]
  key = "wonder"
  original_id = 26
  requires = ["den"]
  [[town.building]]
  key = "den"
  name = "Den"
  original_id = 30
  requires = ["tower"]
  cost = { r0 = 5, r6 = 100 }
  [[town.building]]
  key = "upg_den"
  name = "Upg. Den"
  original_id = 37
  requires = ["den"]
  cost = { r6 = 200 }
"#;

const ADVENTURE: &str = r#"
# original class 17 subclass 0 (a list's row 0)
[[object_type]]
id = "hut"
name = "Hut"
# original class 17 subclass 1
[[object_type]]
id = "cave"
name = "Cave"
[[object_type]]
id = "stables"
name = "Stables"
stables = { points = 400, from = "horse", to = "steed" }
[[object_type]]
id = "vault"
name = "Vault"
[object_type.bank]
question = "attack"
levels = [
    { chance = 30, guards = [{ creature = "newt", count = 10 }], upgrade = 50, resources = { r3 = 8, r6 = 4000 } },
    { chance = 30, guards = [{ creature = "newt", count = 15 }, { creature = "toad", count = 2 }] },
    { chance = 30, guards = [{ creature = "newt", count = 20 }], creature = { creature = "toad", count = 4 } },
    { chance = 10, guards = [{ creature = "newt", count = 30 }], artifacts = { minor = 1 } },
]
"#;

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
"#;

/// The tables: `building.txt`'s rows by number, `Dwelling.txt`'s of the second faction, the
/// dwellings', the banks' and the movement's.
struct Files {
    costs: Vec<[u32; RESOURCES]>,
    names: Vec<String>,
    dwellings: String,
    banks: Vec<String>,
    movement: String,
}

fn files() -> Files {
    let mut costs = vec![[0; RESOURCES]; 160];
    costs[104 + 10][6] = 1;
    costs[4 + 11][6] = 500;
    (costs[125 + 16][0], costs[125 + 16][6]) = (5, 100);
    costs[125 + 16 + 7][6] = 200;
    let mut names = vec!["-".to_owned(); 2 * DWELLING_ROWS];
    names[DWELLING_ROWS] = "Den".to_owned();
    names[DWELLING_ROWS + 7] = "Upg. Den".to_owned();
    let row = |name: &str, chance, guards: [u32; 4], upgrade, won: &str, last: &str| {
        let [a, b, c, d] = guards;
        format!(
            "{name}\t1\t{chance}%\t{a}\tN\t{upgrade}%\t{b}\tN\t{c}\tN\t{d}\tN\t9\t{won}\t{last}"
        )
    };
    let none = "0\t0\t0\t0\t0\t0\t0";
    let banks = vec![
        row(
            "Vault",
            30,
            [10, 0, 0, 0],
            50,
            "0\t0\t0\t8\t0\t0\t4000",
            "0\tN\t0\t0\t0\t0",
        ),
        row(" ", 30, [15, 2, 0, 0], 0, none, "0\tN\t0\t0\t0\t0"),
        row(" ", 30, [20, 0, 0, 0], 0, none, "4\tT\t0\t0\t0\t0"),
        row(" ", 10, [30, 0, 0, 0], 0, none, "0\tN\t0\t1\t0\t0"),
    ];
    Files {
        costs,
        names,
        dwellings: "Hut\r\nCave\r\n".to_owned(),
        banks,
        movement: "\t\t\t\tStables\t400\r\n".to_owned(),
    }
}

fn run(f: &Files, gap: &str, towns: &str, adventure: &str) -> Result<[String; 2], String> {
    let costs = f
        .costs
        .iter()
        .map(|row| row.map(|n| n.to_string()).join("\t"));
    let costs = costs.collect::<Vec<_>>().join("\r\n");
    let banks = format!("h\r\nh\r\n{}\r\n", f.banks.join("\r\n"));
    let lng = h3_formats::lod::build(
        200,
        &[
            ("Dwelling.txt", f.names.join("\r\n").as_bytes(), true),
            ("CrGen1.txt", f.dwellings.as_bytes(), true),
            ("CrBanks.txt", banks.as_bytes(), true),
        ],
    );
    let lod = hashed(
        7,
        &[
            ("building.txt", costs.as_bytes(), true),
            ("movement.txt", f.movement.as_bytes(), true),
        ],
    );
    let sources = Sources {
        lng: &Lng::read(&lng)?,
        lod: &HashedLod::parse(&lod).unwrap(),
        gap: &GapFill::parse(gap)?,
        numbers: &Numbers::of(&[("base", CORE)])?,
        towns: &[("base", towns)],
        adventure: &[("base", adventure)],
    };
    Ok([super::towns(&sources)?, objects(&sources)?])
}

fn requirement(faction: &str, building: u8, fields: &str) -> String {
    format!(
        "[[requirement]]\nfaction = \"{faction}\"\nbuildings = [{building}]\n{fields}\n\
         sources = [\"a\"]\n"
    )
}

#[test]
fn only_what_the_packs_do_not_give_is_written() {
    let mut f = files();
    let none = [String::new(), String::new()];
    assert_eq!(run(&f, GAP, TOWNS, ADVENTURE), Ok(none));
    f.costs[4 + 11][6] = 400;
    f.costs[125 + 16 + 7][2] = 3;
    f.names[DWELLING_ROWS] = "Lair".to_owned();
    f.dwellings = "Hut\r\nHollow\r\n".to_owned();
    f.banks[0] = f.banks[0].replace("0\t0\t0\t8\t0\t0", "0\t0\t0\t0\t0\t8");
    f.banks[1] = f.banks[1].replace("\t0%", "\t50%");
    f.movement = f.movement.replace("400", "300");
    // The den needs the hall and no tower; its upgrade, told so too, has it from the den.
    let gap = GAP.to_owned()
        + &requirement("base:vale", 30, "without = [17]")
        + &requirement("base:vale", 37, "without = [17]");
    let [towns, objects] = run(&f, &gap, TOWNS, ADVENTURE).unwrap();
    assert_eq!(
        towns,
        "\n[[town_override]]\nfaction = \"base:vale\"\n\
         \n  [[town_override.building_change]]\n  key = \"tower\"\n  cost = { \"base:r6\" = 400 }\n\
         \n  [[town_override.building_change]]\n  key = \"den\"\n  name = \"Lair\"\n  \
         requires = [\"hall\"]\n\
         \n  [[town_override.building_change]]\n  key = \"upg_den\"\n  \
         cost = { \"base:r2\" = 3, \"base:r6\" = 200 }\n"
    );
    assert_eq!(
        objects,
        "\n[[object_type_override]]\ntarget = \"base:cave\"\nname = \"Hollow\"\n\
         \n[[object_type_override]]\ntarget = \"base:vault\"\n\n[object_type_override.bank]\n\
         question = \"attack\"\nlevels = [\n    \
         { chance = 30, guards = [{ count = 10, creature = \"base:newt\" }], \
         resources = { \"base:r5\" = 8, \"base:r6\" = 4000 }, upgrade = 50 },\n    \
         { chance = 30, guards = [{ count = 15, creature = \"base:newt\" }, \
         { count = 2, creature = \"base:toad\" }], upgrade = 50 },\n    \
         { chance = 30, creature = { count = 4, creature = \"base:toad\" }, \
         guards = [{ count = 20, creature = \"base:newt\" }] },\n    \
         { artifacts = { minor = 1 }, chance = 10, \
         guards = [{ count = 30, creature = \"base:newt\" }] },\n]\n\
         \n[[object_type_override]]\ntarget = \"base:stables\"\n\
         stables = { from = \"base:horse\", points = 300, to = \"base:steed\" }\n"
    );
}

#[test]
fn a_requirement_that_changes_nothing_is_refused() {
    let err = |r: String| run(&files(), &(GAP.to_owned() + &r), TOWNS, ADVENTURE).unwrap_err();
    assert_eq!(
        err(requirement("base:vale", 17, "without = [30]")),
        "base:vale: building 17 requires {10}"
    );
    assert_eq!(
        err(requirement("base:vale", 17, "with = [10]")),
        "base:vale: building 17 requires {10}"
    );
    assert_eq!(
        err(requirement("base:vale", 18, "with = [10]")),
        "base:vale: no building 18"
    );
    assert_eq!(
        err(requirement("base:moor", 17, "with = [10]")),
        "hota gapfill: a requirement of a faction without a record"
    );
}

#[test]
fn tables_and_packs_that_are_not_as_expected_are_refused() {
    let err = |change: fn(&mut Files)| {
        let mut f = files();
        change(&mut f);
        run(&f, GAP, TOWNS, ADVENTURE).unwrap_err()
    };
    assert!(err(|f| f.costs.truncate(120)).starts_with("Building.txt row 142"));
    assert_eq!(
        err(|f| f.dwellings = "Hut\r\n".to_owned()),
        "CrGen1.txt: no name 1"
    );
    assert_eq!(err(|f| f.movement.clear()), "movement.txt: no `Stables`");
    assert!(
        err(|f| f.banks[0] = f.banks[0].replace("30%\t10", "30%\t11"))
            .starts_with("base:vault: a level is [\"Vault\"")
    );
    assert_eq!(
        err(|f| f.banks[0] = f.banks[0].replace("30%", "x")),
        "base:vault: column 2: `x`"
    );
    assert_eq!(
        err(|f| f.banks[0] = f.banks[0].replace("Vault", "Attic")),
        "no object `base:attic`"
    );
    assert_eq!(
        err(|f| f.banks[0] = f.banks[0].replace("Vault", "Cave")),
        "`base:cave` is no bank"
    );

    let towns = |from: &str, to: &str| {
        run(&files(), GAP, &TOWNS.replacen(from, to, 1), ADVENTURE).unwrap_err()
    };
    assert_eq!(towns("\"vale\"", "\"fen\""), "base: no faction `base:fen`");
    assert_eq!(
        towns("  original_id = 26\n", ""),
        "base: building `wonder` has no original id"
    );
    assert_eq!(
        towns("[\"hall\"]", "[\"keep\"]"),
        "base: no building `keep`"
    );
    assert_eq!(
        towns("r6 = 500", "r6 = -5"),
        "base: `tower`: no number of `r6`"
    );
    assert!(towns("[[town]]", "[[town").starts_with("base: "));

    let objects = |from: &str, to: &str| {
        run(&files(), GAP, TOWNS, &ADVENTURE.replacen(from, to, 1)).unwrap_err()
    };
    let row = "    { chance = 10, guards = [{ creature = \"newt\", count = 30 }], \
               artifacts = { minor = 1 } },\n";
    assert_eq!(objects(row, ""), "base:vault: 3 levels");
    assert_eq!(
        objects(
            "stables = { points = 400, from = \"horse\", to = \"steed\" }",
            ""
        ),
        "`base:stables` is no stables"
    );
    assert_eq!(
        objects("id = \"stables\"", "id = \"barn\""),
        "no object `base:stables`"
    );
}
