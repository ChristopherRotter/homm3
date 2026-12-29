//! The content's harvest on synthetic records in the game's layouts, neutral names.

use super::super::dat::tests::build;
use super::*;

/// An entry of our own: key, strings, record, numbers.
struct Entry {
    key: String,
    strings: Vec<String>,
    record: Vec<u8>,
    ints: Vec<i32>,
}

fn entry(key: String, strings: &[(usize, String)], record: &[i32], ints: &[i32]) -> Entry {
    let mut texts = vec![String::new(); 9];
    for (i, text) in strings {
        texts[*i].clone_from(text);
    }
    Entry {
        key,
        strings: texts,
        record: record.iter().flat_map(|v| v.to_le_bytes()).collect(),
        ints: ints.to_vec(),
    }
}

/// Every entry the content's harvest reads: creatures `C150` on, the first a machine with the
/// Catapult's bit, the second upgraded into the third; a hero per specialty kind.
fn entries() -> Vec<Entry> {
    let mut out = Vec::new();
    for n in 150..200 {
        let mut r = [0i32; 29];
        (r[0], r[1], r[4]) = if n == 150 {
            (-1, 5, 0x60)
        } else {
            (0, 0, 0x10)
        };
        (r[8], r[14]) = (2, 50);
        let upgrade = if n == 151 { 152 } else { -1 };
        let names = [(3, format!("C{n}")), (4, format!("C{n}s"))];
        out.push(entry(format!("monst{n}"), &names, &r, &[0, 0, 0, upgrade]));
    }
    for n in 28..30 {
        out.push(entry(
            format!("secskill{n}"),
            &[(1, format!("K{n}"))],
            &[],
            &[],
        ));
    }
    let spell = "-1 # polarity\r\n-1\r\n4\r\n0 0 0 0\r\n0\r\n1 2 3 4\r\n1 1 1 1\r\n";
    let texts = [(1, "S81".to_owned()), (8, spell.to_owned())];
    out.push(entry("spell081".to_owned(), &texts, &[], &[]));
    for n in 18..24 {
        out.push(entry(
            format!("class{n}"),
            &[(1, format!("L{n}"))],
            &[0; 16],
            &[],
        ));
    }
    for n in 156..215 {
        let mut r = [0i32; 23];
        r[2] = 18;
        (r[3], r[4], r[5], r[6]) = (0, 1, -1, 0);
        (r[7], r[8]) = if n == 156 { (1, 0) } else { (0, -1) };
        (r[9], r[10], r[11]) = (151, 150, 151);
        (r[17], r[18], r[19], r[20], r[21], r[22]) = (1, 2, 1, 1, 3, 4);
        let specialty = match n {
            156 => [0, 0, 0, 0, 0, 0, 0, 0],
            157 => [0, 1, 151, 0, 0, 0, 0, 0],
            158 => [0, 1, 150, 0, 0, 0, 0, 0],
            159 => [0, 2, 0, 0, 0, 0, 0, 0],
            160 => [0, 2, 6, 0, 0, 0, 0, 0],
            161 => [0, 3, 0, 0, 0, 0, 0, 0],
            162 => [0, 6, 151, 0, 0, 0, 152, 153],
            _ => [0, 8, 0, 0, 0, 0, 0, 0],
        };
        out.push(entry(
            format!("hero{n}"),
            &[(6, format!("H{n}"))],
            &r,
            &specialty,
        ));
    }
    for n in (141..144).chain(146..166) {
        let (cost, slot, class, attack) = match n {
            146 => (300, 10, 1, 0),
            147 => (700, 4, 8, 7),
            _ => (0, 9, 16, 0),
        };
        let numbers =
            format!("{cost} # cost\r\n{slot}\r\n{class}\r\n0\r\n0\r\n{attack}\r\n0\r\n0\r\n0\r\n");
        let texts = [(1, format!("A{n}")), (8, numbers)];
        out.push(entry(format!("art{n}"), &texts, &[], &[]));
    }
    let parts = "# parts\r\n12 141 2 142 143\r\n".to_owned();
    out.push(entry("artsinfo0".to_owned(), &[(8, parts)], &[], &[]));
    out
}

/// `HCTRAITS.TXT`: two header rows, then a row per class number.
fn classes() -> String {
    let mut out = "h\r\nh\r\n".to_owned();
    for n in 0..24 {
        let gains = "\t45\t25\t20\t10\t30\t30\t20\t20";
        let weights: String = (0..30).map(|k| format!("\t{}", k % 3)).collect();
        let _ = write!(out, "L{n}\t1.00\t3\t0\t2\t1{gains}{weights}\r\n");
    }
    out
}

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
[[creature_abilities]]
names = ["C152"]
abilities = [{ kind = "hate", creature = "base:imp", percent = 50 }, { kind = "teleports" }]
sources = ["a"]
[[artifact_effects]]
names = ["A141"]
effects = [{ kind = "mind_immunity" }]
sources = ["a"]
[magic_classes]
names = ["L19"]
sources = ["a"]
[[unbuilt]]
stub = "X-STUB-1"
table = "creature"
names = ["C151"]
what = "sings"
sources = ["a"]
"#;

fn below() -> String {
    let mut out = String::new();
    for (table, count) in [
        ("resource", 7),
        ("faction", 1),
        ("secondary_skill", 28),
        ("spell", 81),
    ] {
        for i in 0..count {
            let _ = writeln!(out, "[[{table}]]\nid = \"{table}{i}\"");
        }
    }
    out
}

fn run(entries: &[Entry], classes: &str, gap: &str) -> Result<String, String> {
    let texts: Vec<Vec<&str>> = entries
        .iter()
        .map(|e| e.strings.iter().map(String::as_str).collect())
        .collect();
    let specs: Vec<_> = entries
        .iter()
        .zip(&texts)
        .map(|(e, t)| (e.key.as_str(), "", t.as_slice(), Some(&*e.record), &*e.ints))
        .collect();
    let bytes = build(&specs);
    let lod = h3_formats::lod::build(200, &[("HCTRAITS.TXT", classes.as_bytes(), true)]);
    let (dat, lng) = (Dat::read(&bytes)?, Lng::read(&lod)?);
    let gap = GapFill::parse(gap)?;
    let game = crate::gapfill::GapFill::parse(crate::gapfill::GAPFILL)?;
    let numbers = Numbers::of(&[("base", &below())])?;
    let Written {
        text,
        numbers,
        used,
        ..
    } = Build::new(&dat, &lng, &gap, &game, numbers).write()?;
    gap.check_used(&used)?;
    assert_eq!(numbers.list("hero").len(), 215);
    Ok(text)
}

/// The table of the entry with this id, up to the next one.
fn block<'a>(text: &'a str, id: &str) -> &'a str {
    let at = text.find(&format!("\nid = \"{id}\"")).unwrap();
    let rest = &text[at + 1..];
    rest.split("\n\n").next().unwrap()
}

#[test]
fn writes_every_kind_from_its_record() {
    let text = run(&entries(), &classes(), GAP).unwrap();
    let cannon = block(&text, "c150");
    assert!(cannon.contains("flags = [\"war_machine\"]"), "{cannon}");
    assert!(cannon.contains("level = 6\n") && !cannon.contains("faction"));
    let upgraded = block(&text, "c151");
    assert!(upgraded.starts_with(
        "id = \"c151\"  # original id 151\n# not built yet (X-STUB-1): sings\nname = \"C151\"\n\
         plural = \"C151s\"\nfaction = \"base:faction0\"\nlevel = 1\n"
    ));
    assert!(upgraded.contains("cost = { \"base:resource0\" = 2, \"base:resource6\" = 50 }"));
    assert!(upgraded.ends_with("upgrades = [\"c152\"]"));
    assert!(block(&text, "c152").contains(
        "abilities = [{ kind = \"hate\", creature = \"base:imp\", percent = 50 }, \
         { kind = \"teleports\" }]"
    ));
    assert!(block(&text, "s81").contains("effect = [1, 2, 3, 4]\npolarity = \"negative\""));
    assert!(block(&text, "l18").contains("offer_intervals = [6, 4]"));
    let magic = block(&text, "l19");
    assert!(magic.contains("offer_intervals = [3, 3]"));
    assert!(
        magic.contains(
            "primary = [3, 0, 2, 1]\nprimary_gain = [[45, 25, 20, 10], [30, 30, 20, 20]]"
        )
    );
    assert!(magic.contains("\"k28\" = 1, \"k29\" = 2 }"));
    let sword = block(&text, "a147");
    assert!(sword.contains("cost = { \"base:gold\" = 700 }\nslot = \"base:right_hand\"\n"));
    assert!(sword.contains("effects = [{ kind = \"primary_skills\", attack = 7 }]"));
    assert!(block(&text, "a146").contains("war_machine = \"c150\""));
    assert!(
        block(&text, "a141")
            .ends_with("effects = [{ kind = \"mind_immunity\" }]\nparts = [\"a142\", \"a143\"]")
    );
}

#[test]
fn writes_a_hero_s_specialty_by_its_kind() {
    let text = run(&entries(), &classes(), GAP).unwrap();
    let hero = block(&text, "h156");
    assert!(hero.contains(
        "class = \"l18\"\nskills = [{ skill = \"base:secondary_skill0\", level = 1 }]\n\
         spell_book = true\nspells = [\"base:spell0\"]\n\
         army = [{ creature = \"c151\", count = [1, 2] }, { creature = \"c151\", count = [3, 4] }]\n\
         war_machines = [\"c150\"]\n"
    ));
    let specialty = |id: &str| {
        let line = block(&text, id)
            .lines()
            .find(|l| l.starts_with("specialty"));
        line.unwrap_or_default().to_owned()
    };
    for (id, wanted) in [
        (
            "h156",
            "kind = \"skill_specialty\", skill = \"base:secondary_skill0\", bp_per_level = 500",
        ),
        (
            "h157",
            "kind = \"creature_specialty\", creature = \"c151\", bp_per_step = 500, speed = 1",
        ),
        ("h158", "creature = \"c150\", bp_per_step = 500, speed = 0"),
        ("h159", "resource = \"base:resource0\", amount = 1"),
        ("h160", "resource = \"base:resource6\", amount = 350"),
        (
            "h161",
            "kind = \"spell_specialty\", spell = \"base:spell0\", bp_per_level = 300",
        ),
        (
            "h162",
            "kind = \"creature_upgrade\", from = [\"c151\", \"c152\"], to = \"c153\"",
        ),
    ] {
        assert!(specialty(id).contains(wanted), "{id}: {}", specialty(id));
    }
    assert_eq!(specialty("h163"), "");
}

#[test]
fn refuses_what_it_has_not_seen() {
    let err = |change: &dyn Fn(&mut Entry)| {
        let mut all = entries();
        all.iter_mut().for_each(change);
        run(&all, &classes(), GAP).unwrap_err()
    };
    let text = |key: &'static str, i: usize, from: &'static str, to: &'static str| {
        err(&move |e: &mut Entry| {
            if e.key == key {
                e.strings[i] = e.strings[i].replacen(from, to, 1);
            }
        })
    };
    let ints = |key: &'static str, i: usize, v: i32| {
        err(&move |e: &mut Entry| {
            if e.key == key {
                e.ints[i] = v;
            }
        })
    };
    let record = |key: &'static str, i: usize, v: i32| {
        err(&move |e: &mut Entry| {
            if e.key == key {
                e.record[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
            }
        })
    };
    assert_eq!(
        text("monst151", 3, "C151", "C150"),
        "hota gapfill: no creature `C151`"
    );
    assert_eq!(
        text("spell081", 8, "-1", "3"),
        "spell 81 `S81`: polarity [3]"
    );
    assert_eq!(
        text("spell081", 8, "4\r\n", ""),
        "spell 81 `S81`: 6 numbers' rows"
    );
    assert_eq!(
        text("art147", 8, "\r\n4\r\n", "\r\n0\r\n"),
        "artifact 147 `A147`: its slot"
    );
    assert_eq!(
        text("art147", 8, "\r\n8\r\n", "\r\n3\r\n"),
        "artifact 147 `A147`: its class"
    );
    assert!(text("art147", 8, "\r\n0\r\n", "\r\n1\r\n").contains("not seen before"));
    assert_eq!(
        text(
            "art147",
            8,
            "\r\n4\r\n8\r\n0\r\n0\r\n7\r\n0\r\n0\r\n0\r\n",
            ""
        ),
        "artifact 147 `A147`: 1 numbers"
    );
    assert_eq!(
        text("artsinfo0", 8, " 143", ""),
        "artsinfo0: combination [12, 141, 2, 142]"
    );
    assert_eq!(ints("hero170", 1, 5), "hero 170 `H170`: specialty kind 5");
    assert_eq!(ints("hero159", 2, 7), "resource 7 is in no pack");
    assert_eq!(ints("monst151", 3, 999), "creature 999 is in no pack");
    assert_eq!(
        record("monst151", 4, 0x2000),
        "creature 151 `C151`: unexpected flag bits 0x2000"
    );
    assert_eq!(
        record("monst151", 19, -1),
        "creature 151 `C151`: -1 is out of range"
    );
    assert_eq!(
        record("hero170", 20, 2),
        "hero 170 `H170`: a war machine with count [1, 2]"
    );
}

#[test]
fn the_classes_rows_and_the_gap_fill_names_must_fit() {
    let all = entries();
    let err = |classes: &str, gap: &str| run(&all, classes, gap).unwrap_err();
    assert_eq!(
        err(&classes().replace("L20\t", "L99\t"), GAP),
        "hero class 20 `L20`: not in its row of HCTRAITS.TXT"
    );
    assert_eq!(
        err(&classes().replace("L18\t1.00\t3", "L18\t1.00\tx"), GAP),
        "hero class 18 `L18`: column 2 `x` is not a number"
    );
    for (from, to, wanted) in [
        ("\"L19\"", "\"L99\"", "no hero_class `L99`"),
        ("\"A141\"", "\"A99\"", "no artifact `A99`"),
        ("\"C151\"", "\"C99\"", "no creature `C99`"),
    ] {
        assert_eq!(
            err(&classes(), &GAP.replace(from, to)),
            format!("hota gapfill: {wanted}")
        );
    }
}
