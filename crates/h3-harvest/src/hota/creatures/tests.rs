//! The changed creatures on synthetic packs and tables, neutral names.

use h3_formats::lod;

use super::super::game::Game;
use super::super::gapfill::GapFill;
use super::super::lod::HashedLod;
use super::super::lod::tests::hashed;
use super::super::numbers::Numbers;
use super::super::sources::Lng;
use super::*;

const CORE: &str = r#"
[[resource]]
id = "ore"
[[resource]]
id = "coin"
[[creature]]
id = "newt"  # original id 0
name = "Newt"
plural = "Newts"
level = 2
speed = 4
cost = { coin = 60 }
growth = 14
horde_growth = 0
fight_value = 100
ai_value = 80
adventure_count = [20, 50]
flags = ["alive", "flying"]
[[creature]]
id = "toad"  # original id 1
name = "Toad"
plural = "Toads"
level = 3
speed = 5
cost = { ore = 1, coin = 90 }
growth = 7
horde_growth = 0
fight_value = 70
ai_value = 75
adventure_count = [10, 16]
flags = []
"#;

const BATTLE: &str = r#"
[[creature]]
id = "newt"
attack = 4
defense = 5
damage = [1, 3]
hit_points = 10
shots = 0
casts = 0
[[creature]]
id = "toad"
attack = 6
defense = 6
damage = [2, 3]
hit_points = 15
shots = 12
casts = 1
"#;

/// The pack above: the Toad stronger, and the Newt's speed only for a profile.
const ABOVE: [&str; 3] = [
    "b",
    "[[creature_override]]\ntarget = \"a:toad\"\ncost = { \"a:coin\" = 100 }\n\
     [[creature_override]]\ntarget = \"a:newt\"\nfixes = \"quirk.x\"\nspeed = 9\n",
    "[[creature_override]]\ntarget = \"a:toad\"\nattack = 7\n",
];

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
[[creature_change]]
names = ["Newt"]
level = 3
clear_flags = ["flying"]
abilities = [{ kind = "teleports" }]
sources = ["a"]
[[unbuilt]]
stub = "X-STUB-1"
table = "creature"
names = ["Newt"]
what = "sings"
sources = ["a"]
"#;

/// The rows of the Newt and the Toad as the packs give them.
const ROWS: [&str; 2] = [
    "Newt\tNewts\t0\t60\t0\t0\t0\t0\t0\t100\t80\t14\t0\t10\t4\t4\t5\t1\t3\t0\t0\t20\t50\t\t",
    "Toad\tToads\t0\t100\t0\t0\t0\t0\t0\t70\t75\t7\t0\t15\t5\t7\t6\t2\t3\t12\t1\t10\t16\t\t",
];

/// A `CRTRAITS.TXT` of the two and the unused numbers behind them.
fn table(rows: [&str; 2]) -> String {
    let unused = "None\tNone".to_owned() + &"\t0".repeat(21) + "\t\t";
    let mut lines = vec!["h", "h"];
    lines.extend(rows);
    lines.resize(152, &unused);
    lines.join("\r\n") + "\r\n"
}

fn run_on(below: &[[&str; 3]], gap: &str, table: &str) -> Result<(String, Used), String> {
    let archive = lod::build(200, &[("CRTRAITS.TXT", table.as_bytes(), true)]);
    let cores: Vec<(&str, &str)> = below.iter().map(|[id, core, _]| (*id, *core)).collect();
    let mut used = Used::new();
    let none = hashed(7, &[]);
    let sources = Sources {
        lng: &Lng::read(&archive)?,
        lod: &HashedLod::parse(&none).unwrap(),
        gap: &GapFill::parse(gap)?,
        numbers: &Numbers::of(&cores)?,
        game: &Game::read(below)?,
        short_intervals: [3, 3],
    };
    write(&sources, &mut used).map(|text| (text, used))
}

fn run(gap: &str, rows: [&str; 2]) -> Result<String, String> {
    run_on(&[["a", CORE, BATTLE], ABOVE], gap, &table(rows)).map(|(text, _)| text)
}

#[test]
fn only_what_the_packs_do_not_give_is_written() {
    let (text, used) = run_on(&[["a", CORE, BATTLE], ABOVE], GAP, &table(ROWS)).unwrap();
    // The Toad's row is the packs' with the second one's changes; the Newt's gated speed is not.
    assert_eq!(
        text,
        "\n[[creature_override]]\ntarget = \"a:newt\"\n# not built yet (X-STUB-1): sings\n\
         level = 3\nflags = [\"alive\"]\nabilities = [{ kind = \"teleports\" }]\n"
    );
    let newt = |table| (table, "Newt".to_owned());
    assert_eq!(
        used,
        Used::from([newt("creature"), newt("creature_change")])
    );
    let changed = [
        ROWS[0],
        &ROWS[1].replace("\t100\t0\t0\t0", "\t150\t0\t0\t0"),
    ];
    let text = run(GAP, changed).unwrap();
    assert!(
        text.ends_with(
            "\n[[creature_override]]\ntarget = \"a:toad\"\ncost = { \"base:coin\" = 150 }\n"
        ),
        "{text}"
    );
}

#[test]
fn a_change_that_changes_nothing_is_refused() {
    let err = |from: &str, to: &str| run(&GAP.replace(from, to), ROWS).unwrap_err();
    assert_eq!(
        err("level = 3", "level = 2"),
        "creature 0 `Newt`: its level is 2 without the change"
    );
    assert_eq!(
        err("\"flying\"", "\"undead\""),
        "creature 0 `Newt`: it has no flag `undead`"
    );
}

#[test]
fn refuses_tables_and_packs_that_are_not_as_expected() {
    let err = |core: &str, battle: &str, rows| {
        run_on(&[["a", core, battle], ABOVE], GAP, &table(rows)).unwrap_err()
    };
    let third = table(ROWS).replacen("None", "Newt", 1);
    let third = third.replacen(
        "\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0",
        "\t1\t1\t1\t1\t1\t1\t1\t1\t1\t1\t1\t1",
        1,
    );
    assert!(
        run_on(&[["a", CORE, BATTLE], ABOVE], GAP, &third)
            .unwrap_err()
            .ends_with(": in no pack")
    );
    let core = |from: &str, to: &str| err(&CORE.replacen(from, to, 1), BATTLE, ROWS);
    assert_eq!(
        core("speed = 4", "speed = 400"),
        "creature 0 `Newt`: `speed` is 400"
    );
    assert_eq!(core("speed = 4\n", ""), "creature 0 `Newt`: no `speed`");
    assert_eq!(
        core("plural = \"Newts\"\n", ""),
        "creature 0 `Newt`: no `plural`"
    );
    assert_eq!(
        core("[20, 50]", "[20]"),
        "creature 0 `Newt`: `adventure_count` is [20]"
    );
    assert_eq!(
        core("cost = { coin = 60 }", "cost = 60"),
        "creature 0 `Newt`: `cost` is 60"
    );
    assert_eq!(
        core("coin = 60", "gem = 60"),
        "creature 0 `Newt`: an unknown resource `a:gem`"
    );
    assert!(err(CORE, "x", ROWS).starts_with("a: "));
    assert_eq!(
        err(CORE, "[[creature]]\nattack = 1\n", ROWS),
        "a: a creature without `id`"
    );
    // A number the first list has and the texts have not.
    let archive = lod::build(200, &[("CRTRAITS.TXT", table(ROWS).as_bytes(), true)]);
    let none = hashed(7, &[]);
    let sources = Sources {
        lng: &Lng::read(&archive).unwrap(),
        gap: &GapFill::parse(GAP).unwrap(),
        lod: &HashedLod::parse(&none).unwrap(),
        numbers: &Numbers::of(&[("a", CORE)]).unwrap(),
        game: &Game::read(&[]).unwrap(),
        short_intervals: [3, 3],
    };
    assert_eq!(
        write(&sources, &mut Used::new()).unwrap_err(),
        "creature 0 `Newt`: no creature `a:newt`"
    );
}
