//! The towns' harvest on synthetic tables in the game's layouts, neutral names: the game's one town
//! `keep` and HotA's `Bay` (town 1, `HotA.dat`'s `cas…2`).

use super::super::dat::tests::build;
use super::super::lod::tests::hashed;
use super::*;

/// The strings and the record of an entry, by key.
type Entries = BTreeMap<String, (Vec<String>, Vec<u8>, Vec<i32>)>;

/// The town's buildings: a guild, the Tavern, 6 (no Shipyard), the Fort, the halls, the Market, the
/// Blacksmith, a horde with its upgrade, a third dwelling step, the Grail's and the dwellings.
const DRAWN: [u8; 12] = [0, 5, 6, 7, 11, 14, 16, 18, 19, 21, 22, 26];

struct Case {
    entries: Entries,
    gap: String,
    base: String,
    classes: String,
    pictures: usize,
}

fn texts(pairs: &[(usize, &str)]) -> Vec<String> {
    let mut out = vec![String::new(); 9];
    for (i, text) in pairs {
        out[*i] = (*text).to_owned();
    }
    out
}

fn words(values: &[i32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A table of masks: each row the buildings behind one.
fn masks(rows: &[(usize, &[u8])]) -> Vec<u8> {
    let mut table = [0u64; BUILDINGS];
    for (id, behind) in rows {
        table[*id] = behind.iter().map(|b| 1u64 << b).sum();
    }
    table.iter().flat_map(|m| m.to_le_bytes()).collect()
}

fn case() -> Case {
    let mut entries = Entries::new();
    let mut add =
        |key: &str, texts, record| entries.insert(key.to_owned(), (texts, record, vec![]));
    let mut drawn: Vec<u8> = DRAWN.into_iter().chain(30..44).chain([20, 27]).collect();
    drawn.resize(BUILDINGS, 255);
    add("casrorder2", texts(&[]), drawn);
    let needs = masks(&[
        (6, &[7]),
        (11, &[5]),
        (18, &[7, 30]),
        (19, &[7, 30, 37]),
        (21, &[7, 30, 37]),
        (22, &[10, 11, 14]),
        (30, &[7]),
        (37, &[7, 30]),
    ]);
    add("casdep2", texts(&[]), needs);
    // 43 replaces a building the town lacks, which is left out.
    let replaces = masks(&[
        (11, &[10]),
        (18, &[30]),
        (19, &[18, 30, 37]),
        (21, &[30, 37]),
        (37, &[30]),
        (43, &[36, 28]),
    ]);
    add("casdrp2", texts(&[]), replaces);
    let own = "Unused\r\nCrow's Nest\r\nCrow's Nest\r\nMill\r\nYard\r\nLoft\r\n-\r\n-\r\n-\r\nObelisk\r\nSilo\r\n";
    let costs: Vec<i32> = (0..63).map(|i| i32::from(i % 7 == 6) * 100).collect();
    add("casspcost2", texts(&[(7, own)]), words(&costs));
    let own: String = (0..14).map(|i| format!("Den {i}\r\n")).collect();
    let costs: Vec<i32> = (0..98).map(|i| i32::from(i % 7 == 0) * 5).collect();
    add("casdwcost2", texts(&[(7, &own)]), words(&costs));
    // The horde of creature 0's upgrade line: its first creature is the game's, so the horde is of 3.
    add(
        "cashordes2",
        texts(&[]),
        words(&[3, 1 | 5 << 16, 4, 1, 0, 0, 0, 0]),
    );
    let mut guild = vec![0u8; GUILD_SPELLS];
    guild[1] = 9;
    add("casspells2", texts(&[]), guild);
    let places: Vec<u8> = (0..48u16)
        .map(|p| 16 + 32 * (p % 18))
        .chain((0..48).map(|p| 16 + 32 * (p / 18)))
        .flat_map(u16::to_le_bytes)
        .collect();
    add("caspuzzle2", texts(&[]), places);
    let order = (0..48u16).rev().flat_map(u16::to_le_bytes).collect();
    add("caspuzind2", texts(&[]), order);
    let names: String = (0..16).map(|i| format!("Quay {i}\r\n")).collect();
    add("casrndname2", texts(&[(1, "Bay"), (7, &names)]), vec![]);
    let mut siege = [0i32; SIEGE_PARTS * 9];
    for part in 0..WALL_PARTS {
        siege[part * 9 + 8] = 2;
    }
    add("casbattle2", texts(&[]), words(&siege));
    add("vault0", texts(&[(5, "Ash Pit")]), vec![]);
    for n in 2..15 {
        let mut r = [0i32; 29];
        (r[0], r[1], r[18]) = (1, (n - 1) / 2, 1);
        let upgrade = if n > 2 && n % 2 == 1 { n + 1 } else { -1 };
        let entry = (texts(&[]), words(&r), vec![0, 0, 0, upgrade]);
        entries.insert(format!("monst{n}"), entry);
    }
    let gap = r#"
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
        [towns.castle_slots]
        row = [11, 4, 0, 5, 18, 26, -1]
        sources = ["a"]
        [[towns.town]]
        name = "Bay"
        silo = { "base:r5" = 1, "base:r0" = 2 }
        moat_damage = 70
        wall_bonus = 1
        war_machine = "base:cart"
        puzzle = "bay"
        slots = [[4, 21], [6, 18]]
        special_6 = { "base:r2" = 5 }
        dwellings = [{ building = 21, line = 1, step = 2 }]
        roles = [{ building = 26, role = { grail = true, defender = { mana = 20 } } }]
        first_creature = 0
        sources = ["a"]
        [towns.transformer]
        dragons = ["C 14"]
        sources = ["a"]
        [towns.vault]
        faction = "base:keep"
        entry = "vault0"
        line = 7
        creatures = ["base:c0", "base:c1"]
        growth = 1
        buildings = [24, 25]
        requires = ["pyre", "upg_pyre"]
        slot = 19
        cost = { "base:r1" = 5 }
        sources = ["a"]
        [[unbuilt]]
        stub = "X-STUB-1"
        table = "building"
        names = ["Loft"]
        what = "sings"
        sources = ["a"]
    "#;
    let mut base = "[[town]]\nfaction = \"keep\"\n".to_owned();
    for id in 0..17 {
        let slot = [(11, 0), (0, 2), (5, 3)].iter().find(|(b, _)| *b == id);
        let slot = slot.map_or_else(String::new, |(_, slot)| format!("slot = {slot}\n"));
        let _ = write!(
            base,
            "[[town.building]]\nkey = \"b{id}\"\nname = \"B{id}\"\n{slot}original_id = {id}\n\
             requires = [\"b9\"]\ncost = {{ r0 = 1 }}\nhall = {id}\n"
        );
    }
    let cells = "\t0".repeat(43);
    Case {
        entries,
        gap: gap.to_owned(),
        base,
        classes: format!("h\r\nh\r\nL0{cells}\t6\t0\r\nL1{cells}\t5\t7\r\n"),
        pictures: PIECES,
    }
}

impl Case {
    fn run(&self) -> Result<(Texts, Used), String> {
        let strings: Vec<Vec<&str>> = (self.entries.values())
            .map(|(t, _, _)| t.iter().map(String::as_str).collect())
            .collect();
        let specs: Vec<_> = (self.entries.iter().zip(&strings))
            .map(|((k, (_, r, i)), t)| (k.as_str(), "", t.as_slice(), Some(&**r), &**i))
            .collect();
        let bytes = build(&specs);
        let classes = [("HCTRAITS.TXT", self.classes.as_bytes(), true)];
        let lng = h3_formats::lod::build(200, &classes);
        // Each piece is one pixel.
        let picture = [words(&[1, 1, 1]), vec![7]].concat();
        let names: Vec<String> = (0..self.pictures)
            .map(|p| format!("puzbay{p:02}.pcx"))
            .collect();
        let items: Vec<_> = names
            .iter()
            .map(|n| (n.as_str(), &*picture, false))
            .collect();
        let lod = hashed(0x1234, &items);
        let mut below = "[[faction]]\nid = \"keep\"\n[[hero_class]]\nid = \"l0\"\n".to_owned();
        for r in 0..7 {
            let _ = writeln!(below, "[[resource]]\nid = \"r{r}\"");
        }
        below += "[[spell]]\nid = \"s0\"\n[[spell]]\nid = \"s1\"\n";
        below += "[[creature]]\nid = \"c0\"\n[[creature]]\nid = \"c1\"\n";
        let mut own = "[[faction]]\nid = \"bay\"\n[[hero_class]]\nid = \"l1\"\n".to_owned();
        for n in 2..15 {
            let _ = writeln!(own, "[[creature]]\nid = \"c_{n}\"");
        }
        let game = crate::gapfill::GapFill::parse(crate::gapfill::GAPFILL)?;
        let numbers = Numbers::of(&[("base", &below), (ID, &own)])?;
        let lod = HashedLod::parse(&lod).map_err(|e| e.to_string())?;
        let mut used = Used::new();
        let sources = Sources {
            dat: &Dat::read(&bytes)?,
            lng: &Lng::read(&lng)?,
            lod: &lod,
            gap: &GapFill::parse(&self.gap)?,
            puzzle: &game.towns.ok_or("no towns")?.puzzle,
            numbers: &numbers,
            base: &self.base,
            classes: &BTreeMap::from([(1, "L1".to_owned())]),
        };
        let texts = write(&sources, &mut used)?;
        Ok((texts, used))
    }

    /// The error of the case with `change` made.
    fn error(change: impl FnOnce(&mut Case)) -> String {
        let mut case = case();
        change(&mut case);
        case.run().err().unwrap_or_default()
    }

    /// The record of an entry.
    fn record(&mut self, key: &str) -> &mut Vec<u8> {
        &mut self.entries.get_mut(key).unwrap().1
    }
}

fn building<'a>(town: &'a toml::Value, key: &str) -> &'a toml::Value {
    let list = town["building"].as_array().unwrap();
    list.iter()
        .find(|b| b["key"].as_str() == Some(key))
        .unwrap()
}

#[test]
fn a_town_s_record_is_made_of_its_tables() {
    let (texts, used) = case().run().unwrap();
    let file: toml::Table = texts.towns.parse().unwrap();
    let town = &file["town"][0];
    let line = |i: usize| town["creatures"][i].to_string();
    assert_eq!(line(0), "[\"base:c0\", \"c_2\"]");
    assert_eq!(line(1), "[\"c_3\", \"c_4\"]");
    assert_eq!(
        town["silo"].to_string(),
        "{ \"base:r0\" = 2, \"base:r5\" = 1 }"
    );
    assert_eq!(town["tavern"].to_string(), "{ l1 = 7 }");
    assert_eq!(town["guild"].to_string(), "{ \"base:s1\" = 9 }");
    assert_eq!(town["names"].as_array().unwrap().len(), 16);
    let puzzle = &town["puzzle"];
    assert_eq!(puzzle["order"][0].as_integer(), Some(47));
    assert_eq!(puzzle["pieces"][19].to_string(), "[48, 48, 1, 1]");
    assert_eq!(puzzle["covers"][19].to_string(), "[0, 2]");
    let row = |key: &str| building(town, key).to_string();
    // A neutral building is the game's: its requirements are the town's own.
    assert_eq!(
        row("b11"),
        "{ cost = { \"base:r0\" = 1 }, hall = 11, key = \"b11\", name = \"B11\", original_id = 11, \
         requires = [\"b5\"], slot = 0, supersedes = [\"b10\"] }"
    );
    assert_eq!(
        building(town, "b16")["war_machine"].as_str(),
        Some("base:cart")
    );
    // Building 6 is no Shipyard.
    let mill = building(town, "mill");
    assert_eq!(mill["cost"].to_string(), "{ \"base:r2\" = 5 }");
    assert!(mill.get("hall").is_none());
    // The horde of line 2, its upgrade, the line's third dwelling step.
    let horde = building(town, "crows_nest");
    assert_eq!(horde["horde"].to_string(), "[2, 0]");
    assert_eq!(horde["slot"].as_integer(), Some(6));
    let upgrade = building(town, "upg_crows_nest");
    assert_eq!(upgrade["horde"].to_string(), "[2, 1]");
    assert_eq!(upgrade["forbidden_with"].as_str(), Some("crows_nest"));
    assert_eq!(
        upgrade["auto_with"].to_string(),
        "[\"crows_nest\", \"den_8\"]"
    );
    assert_eq!(
        upgrade["supersedes"].to_string(),
        "[\"crows_nest\", \"den_7\"]"
    );
    assert_eq!(upgrade["requires"].to_string(), "[\"den_7\"]");
    assert_eq!(building(town, "yard")["dwelling"].to_string(), "[1, 2]");
    assert_eq!(
        building(town, "den_13")["supersedes"].to_string(),
        "[\"den_6\"]"
    );
    // The Town Hall replaces the Village Hall, which is not asked for again.
    assert_eq!(
        building(town, "loft")["requires"].to_string(),
        "[\"b11\", \"b14\"]"
    );
    assert_eq!(
        building(town, "obelisk")["defender"].to_string(),
        "{ mana = 20 }"
    );
    assert!(
        texts
            .towns
            .contains("  # not built yet (X-STUB-1): sings\n  key = \"loft\"\n")
    );
    assert!(used.contains(&("building", "Loft".to_owned())));
}

#[test]
fn the_game_s_towns_get_the_classes_and_the_vault() {
    let (texts, _) = case().run().unwrap();
    let file: toml::Table = texts.towns.parse().unwrap();
    let keep = &file["town_override"][0];
    assert_eq!(keep["faction"].as_str(), Some("base:keep"));
    assert_eq!(keep["tavern"].to_string(), "{ l1 = 5 }");
    assert_eq!(building(keep, "ash_pit")["slot"].as_integer(), Some(19));
    let upgrade = building(keep, "upg_ash_pit");
    assert_eq!(
        upgrade["auto_with"].to_string(),
        "[\"ash_pit\", \"upg_pyre\"]"
    );
    assert_eq!(upgrade["horde"].to_string(), "[7, 1]");
    assert_eq!(
        file["town_transformer"]["dragons"].to_string(),
        "[\"c_14\"]"
    );
    let content: toml::Table = texts.content.parse().unwrap();
    let changed = content["creature_override"].as_array().unwrap();
    assert_eq!(
        changed[1].to_string(),
        "{ horde_growth = 1, target = \"base:c1\" }"
    );
    assert_eq!(
        changed[2].to_string(),
        "{ faction = \"bay\", target = \"base:c0\", upgrades = [\"c_2\"] }"
    );
    let siege = &content["siege"][0];
    assert_eq!(siege["hit_points"].to_string(), "[3, 3, 3, 3, 3, 3, 3, 3]");
}

/// A change of a case and the error it gives.
type Wrong<'a> = (&'a str, &'a dyn Fn(&mut Case), &'a str);

#[test]
fn tables_that_disagree_are_refused() {
    let gap = |from: &'static str, to: &'static str| {
        move |c: &mut Case| {
            assert!(c.gap.contains(from), "{from}");
            c.gap = c.gap.replace(from, to);
        }
    };
    let set =
        |key: &'static str, at: usize, value: u8| move |c: &mut Case| c.record(key)[at] = value;
    let wrong: &[Wrong<'_>] = &[
        (
            "a slot off the row",
            &gap("[4, 21]", "[9, 21]"),
            "no slot 9",
        ),
        (
            "a slot of no building",
            &gap("[4, 21]", "[4, 24]"),
            "slot 4 names building 24",
        ),
        (
            "a building twice",
            &gap("[4, 21]", "[4, 18]"),
            "building 18 in two slots",
        ),
        (
            "Castle's row",
            &gap("[11, 4, 0,", "[12, 4, 0,"),
            "slot 0 holds building 11",
        ),
        (
            "a role of no building",
            &gap("building = 26", "building = 24"),
            "building 24, not its",
        ),
        (
            "an unknown role",
            &gap("grail = true", "gale = true"),
            "no role `gale`",
        ),
        (
            "a role twice",
            &gap("building = 21", "building = 30"),
            "building 30 has the role",
        ),
        (
            "an unknown resource",
            &gap("base:r5", "base:r9"),
            "an unknown resource",
        ),
        (
            "an unknown dragon",
            &gap("C 14", "C 15"),
            "no creature `C 15`",
        ),
        (
            "a building with no cost",
            &set("casspcost2", 4 * 34, 0),
            "building 21 costs nothing",
        ),
        (
            "a requirement not its",
            &set("casdep2", 8 * 6, 2),
            "building 6 requires 1, not its",
        ),
        (
            "a horde of no line",
            &set("cashordes2", 0, 1),
            "creature 1's growth is not 1",
        ),
        (
            "a horde's growth",
            &set("cashordes2", 4, 2),
            "creature 3's growth is not 2",
        ),
        (
            "a horde without its building",
            &set("cashordes2", 20, 2),
            "without its building 24",
        ),
        (
            "a puzzle piece twice",
            &set("caspuzind2", 0, 1),
            "no order of its pieces",
        ),
        (
            "a piece off the view",
            &set("caspuzzle2", 1, 9),
            "is not inside the view",
        ),
        (
            "a part without hit points",
            &set("casbattle2", 32, 0),
            "7 parts to hit",
        ),
        (
            "an upgrade to itself",
            &|c| c.entries.get_mut("monst4").unwrap().2[3] = 4,
            "to itself",
        ),
        (
            "a picture less",
            &|c| c.pictures = 47,
            "no picture puzbay47.pcx",
        ),
        (
            "a class less",
            &|c| c.classes = "h\r\nh\r\nL0\r\n".to_owned(),
            "column 44",
        ),
        (
            "no base town",
            &|c| c.base.clear(),
            "base/towns.toml: no building 0",
        ),
        (
            "a neutral building's name",
            &|c| c.base = c.base.replace("\"B16\"", "7"),
            "no name",
        ),
    ];
    for (what, change, expected) in wrong {
        let error = Case::error(change);
        assert!(error.contains(expected), "{what}: {error}");
    }
    let no_town = |c: &mut Case| {
        c.gap = c.gap.replace(
            "[[towns.town]]\n        name = \"Bay\"",
            "[[towns.town]]\n        name = \"Cay\"",
        );
    };
    assert_eq!(Case::error(no_town), "hota gapfill: no faction `Cay`");
}
