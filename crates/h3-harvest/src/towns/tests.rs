//! The town harvest on synthetic inputs (E09 T5b2b2): the crate's fixture with three factions'
//! town tables, Alpha and Beta in `base`, Gamma in `ab`, each with seven levels of two creatures
//! (Alpha ids 100 to 113, Beta 114 to 127, Gamma 128 to 141, Gamma's in `ab`).

use h3_formats::exe::towns::{
    BuildingEntry, FactionPuzzle, FactionTowns, GarrisonLevel, HordeRecord, TRANSFORMER_CREATURES,
    TownData,
};

use super::*;
use crate::gapfill::GapFill;
use crate::harvest;
use crate::tests::{GAP, inputs};

const FACTIONS: [&str; 3] = ["Alpha", "Beta", "Gamma"];

/// The first creature id of a faction's fourteen.
fn first(f: usize) -> usize {
    100 + 14 * f
}

/// The gap-fill's `[towns]` for the fixture, and Gamma's creatures in `ab`.
const TOWNS: &str = r#"
[towns]
role = [
  { building = 10, roles = { hall = 1 }, sources = ["s"] },
  { building = 11, roles = { hall = 2 }, sources = ["s"] },
  { building = 12, roles = { hall = 3 }, sources = ["s"] },
  { building = 13, roles = { hall = 4 }, sources = ["s"] },
  { building = 7, roles = { fort = 1 }, sources = ["s"] },
  { building = 8, roles = { fort = 2 }, sources = ["s"] },
  { building = 9, roles = { fort = 3 }, sources = ["s"] },
  { building = 5, roles = { tavern = true, morale = 1 }, sources = ["s"] },
  { building = 15, roles = { silo = true }, sources = ["s"] },
  { building = 26, roles = { grail = true }, sources = ["s"] },
  { faction = "Alpha", building = 21, roles = { luck = 2 }, sources = ["s"] },
  { faction = "Beta", building = 26, roles = { reveal = "all", defender = { attack = 20, mana = 5 } }, sources = ["s"] },
  { faction = "Beta", building = 21, roles = { portal = true }, sources = ["s"] },
  { faction = "Gamma", building = 26, roles = { week_of = 1 }, sources = ["s"] },
  { building = 0, roles = { guild = 1 }, sources = ["s"] },
  { building = 1, roles = { guild = 2 }, sources = ["s"] },
  { building = 19, roles = { library = true }, sources = ["s"] },
  { faction = "Gamma", building = 21, roles = { mana_vortex = true }, sources = ["s"] },
  { faction = "Gamma", building = 26, roles = { aurora = true }, sources = ["s"] },
  { building = 15, roles = { marketplace = true }, sources = ["s"] },
  { faction = "Alpha", building = 21, roles = { artifact_merchants = true, transformer = true }, sources = ["s"] },
  { faction = "Beta", building = 21, roles = { freelancers = true }, sources = ["s"] },
  { faction = "Gamma", building = 21, roles = { university = true }, sources = ["s"] },
  { faction = "Alpha", building = 26, roles = { visit_primary = { skill = "attack", amount = 1 }, stables = true, lighthouse = true }, sources = ["s"] },
  { faction = "Beta", building = 21, roles = { treasury = 10, pond = true }, sources = ["s"] },
  { faction = "Gamma", building = 21, roles = { cover = 20, necromancy = 1000 }, sources = ["s"] },
  { faction = "Gamma", building = 26, roles = { visit_experience = 1000, necromancy = 2000 }, sources = ["s"] },
  { faction = "Alpha", building = 21, roles = { castle_gate = true }, sources = ["s"] },
  { faction = "Alpha", building = 26, roles = { owner_morale = 2 }, sources = ["s"] },
  { faction = "Beta", building = 26, roles = { owner_luck = 2 }, sources = ["s"] },
]

[towns.puzzle]
sources = ["s"]
tile = 32
view = [592, 544]
origin = [8, 8]
grail = [9, 8]

[towns.castle_gate]
sources = ["s"]
computer_points = 100

[towns.pond]
sources = ["s"]
resources = ["Gems", "Mercury"]
amount = [1, 4]

[towns.trades]
sources = ["s"]
blacksmith = 16
machine_of = [{ faction = "Beta", building = 21, machine_of = "Alpha" }]
merchants_stock = ["treasure", "major"]
boat_price = { Gold = 1000, Wood = 10 }
boat_type = 1
university_skills = [14, 2]
university_price = 2000

[towns.mage_guild]
sources = ["s"]
guild_slots = [5, 4, 3, 2, 1]
spell_book_price = 500
vortex_factor = 2

[towns.growth]
sources = ["s"]
week_creature_chance = [1, 4]
week_creature_bonus = 5
garrison_week = { odds = [40, 80], out_of = 101, weights = [2, 3, 4, 5, 4, 3], weeks = 8, upgrade = 5 }

[towns.rows]
sources = ["s"]
most_heroes = 8

[towns.tavern]
sources = ["s"]
hire_price = 2500

[towns.guild]
sources = ["s"]
resources = [[6], [0, 2], [1, 3, 4, 5]]

[towns.params]
sources = ["s"]
gold = "Gold"
hall_gold = [500, 1000, 2000, 4000]
grail_gold = 5000
reveal_radius = 5
capitol_demoted_to = 12

[towns.moat]
sources = ["s"]
roe_ab = { moat = "harmless" }
sod = { moat = "damaging" }
faction = [
  { faction = "Beta", roe_ab = { moat = "absent", siege_obstacles = true }, sod = { moat = "damaging" } },
]
"#;

fn town_gap(towns: &str) -> String {
    let ab: Vec<String> = (first(2)..first(3))
        .map(|id| format!("\"Unit {id}\""))
        .collect();
    let gap = GAP.replace(
        "creatures = [\"Unit 20\", \"Unit 21\", \"Unit 22\", \"Unit 30\"]",
        &format!(
            "creatures = [\"Unit 20\", \"Unit 21\", \"Unit 22\", \"Unit 30\", {}]",
            ab.join(", ")
        ),
    );
    format!("{gap}{towns}")
}

fn entry(building: u8, listed: &[u8]) -> BuildingEntry {
    BuildingEntry {
        building,
        listed: listed.to_vec(),
    }
}

/// A faction's tables: guild levels 1 and 2, the Tavern, the forts, the halls, the silo, the
/// Blacksmith, the horde 18 of level 2 and (Alpha and Gamma) its upgrade 19, the special 21, the
/// Grail, the fourteen dwellings, (Alpha) the Shipyard; a few requirements (E09 T16b).
fn faction(f: usize) -> FactionTowns {
    let mut ids: Vec<u8> = vec![0, 1, 5, 7, 8, 9, 11, 12, 13, 15, 16, 18, 21, 26];
    if f != 1 {
        ids.push(19);
    }
    if f == 0 {
        ids.push(6);
    }
    ids.extend(30..44);
    let requires = |id: u8| -> &'static [u8] {
        match id {
            1 => &[0],
            6 => &[5],
            12 => &[11, 16],
            19 => &[38],
            31 => &[30],
            _ => &[],
        }
    };
    let mut map: Vec<Option<u8>> = vec![None; 41];
    for (slot, id) in [
        (0, 11),
        (1, 12),
        (2, 13),
        (3, 7),
        (4, 8),
        (5, 9),
        (6, 5),
        (7, 16),
        (9, 15),
        (11, 0),
        (12, 1),
        (13, 2), // a guild level the faction lacks: no slot
        (17, 26),
        (18, 21),
        (21, 18),
    ] {
        map[slot] = Some(id);
    }
    for k in 0..14 {
        map[22 + k] = Some(30 + u8::try_from(k).unwrap());
    }
    let base = |l: usize| u16::try_from(first(f) + 2 * l).unwrap();
    let mut creatures: Vec<u16> = (0..7).map(base).collect();
    creatures.extend((0..7).map(|l| base(l) + 1));
    FactionTowns {
        buildings: ids.into_iter().map(|id| entry(id, requires(id))).collect(),
        supersedes: if f == 1 {
            vec![entry(18, &[31])]
        } else {
            vec![entry(18, &[31]), entry(19, &[38, 18])]
        },
        map_building_ids: map,
        creatures,
        hordes: vec![
            HordeRecord {
                creature: Some(base(1)),
                growth: 3,
            },
            HordeRecord {
                creature: None,
                growth: 0,
            },
            HordeRecord {
                creature: None,
                growth: 0,
            },
            HordeRecord {
                creature: None,
                growth: 0,
            },
        ],
        silo: vec![1, 0, 1, 0, 0, 0, 0],
        // The puzzle (E09 T77a): eight columns of 74 by six rows of 90 from the screen's (8, 8),
        // uncovered in steps of 5 (Beta's reversed); Gamma's code in capitals, as the Conflux's.
        puzzle: FactionPuzzle {
            code: String::from(["Al", "Be", "Ga"][f]),
            order: (0..48)
                .map(|i: u8| {
                    if f == 1 {
                        47 - (5 * i) % 48
                    } else {
                        (5 * i) % 48
                    }
                })
                .collect(),
            positions: (0..48)
                .map(|p: u16| [8 + 74 * (p % 8), 8 + 90 * (p / 8)])
                .collect(),
        },
    }
}

fn names(rows: Vec<String>) -> TextTable {
    TextTable {
        records: rows.into_iter().map(|r| vec![r]).collect(),
    }
}

fn town_tables() -> Tables {
    let mut neutral: Vec<String> = [
        "Guild 1",
        "Guild 2",
        "Guild 3",
        "Guild 4",
        "Guild 5",
        "Tavern",
        "Shipyard",
        "Fort",
        "Citadel",
        "Castle",
        "Village Hall",
        "Town Hall",
        "City Hall",
        "Capitol",
        "Marketplace",
        "",
        "Blacksmith",
    ]
    .map(String::from)
    .to_vec();
    neutral.push("Moat".into());
    let mut special = Vec::new();
    let mut dwellings = Vec::new();
    for name in FACTIONS {
        for id in SPECIAL_ORDER {
            special.push(match id {
                15 => "Resource Silo".to_owned(),
                18 | 19 => format!("{name} Horde"),
                26 => format!("{name} Grail"),
                _ => format!("{name} Special {id}"),
            });
        }
        for upgraded in [false, true] {
            for l in 1..=7 {
                let up = if upgraded { "Upg. " } else { "" };
                dwellings.push(format!("{up}{name} Den {l}"));
            }
        }
    }
    // `TownName.txt` (E09 T88): sixteen rows a faction, one text in two records (T-43, the
    // original's "Strongglen" of Rampart and Stronghold).
    let mut town_names: Vec<String> = FACTIONS
        .iter()
        .flat_map(|name| (0..16).map(move |i| format!("{name}ton {i}")))
        .collect();
    town_names[10] = "Strongglen".into();
    town_names[16 + 13] = "Strongglen".into();
    Tables {
        neutral: names(neutral),
        special: names(special),
        dwellings: names(dwellings),
        costs: costs(),
        names: names(town_names),
    }
}

/// `Building.txt` in the original's layout (survey `E09-construction.md` §5), the columns wood,
/// mercury, ore, sulfur, crystal, gems, gold, a name: a neutral building `n` costs `n` wood and
/// 1 000 + `n` gold (the Village Hall 1 gold); a faction `f`'s special `17 + k` costs `f + 1` ore
/// and 2 000 + 100 `f` + `k` gold (the ship 20 blank); its dwelling `30 + k` 3 000 + 100 `f` + `k`
/// gold; every other row blank.
fn costs() -> TextTable {
    let row = |wood: usize, ore: usize, gold: usize| -> Vec<String> {
        [wood, 0, ore, 0, 0, 0, gold]
            .iter()
            .map(ToString::to_string)
            .chain(std::iter::once("name".to_owned()))
            .collect()
    };
    let mut records = vec![vec![String::new()]; 125 + 16 * 3];
    for n in 0..17 {
        records[104 + n] = if n == 10 {
            row(0, 0, 1)
        } else {
            row(n, 0, 1000 + n)
        };
    }
    for f in 0..3 {
        for k in 0..9 {
            records[4 + 11 * f + k] = if k == 3 {
                row(0, 0, 0)
            } else {
                row(0, f + 1, 2000 + 100 * f + k)
            };
        }
        for k in 0..14 {
            records[125 + 16 * f + k] = row(0, 0, 3000 + 100 * f + k);
        }
    }
    TextTable { records }
}

fn town_inputs() -> Inputs {
    let mut i = inputs();
    for f in 0..3 {
        for k in 0..14 {
            let rec = &mut i.exe[first(f) + k];
            rec.town = i32::try_from(f).unwrap();
            rec.level = i32::try_from(k / 2).unwrap();
        }
        // The horde's creature's horde growth, as its record's (E09 T25a), in both tables.
        let name = format!("Unit {}", first(f) + 2);
        for table in [&mut i.sod_creatures, &mut i.ab_creatures] {
            let row = table
                .records
                .iter_mut()
                .find(|r| r.first() == Some(&name))
                .unwrap();
            row[12] = "3".into();
        }
    }
    i.town_tables = TownData {
        factions: (0..3).map(faction).collect(),
        common_supersedes: vec![
            entry(1, &[0]),
            entry(2, &[1]),
            entry(8, &[7]),
            entry(9, &[8]),
            entry(11, &[10]),
            entry(12, &[11]),
            entry(13, &[12]),
            entry(19, &[18]),
            entry(25, &[24]),
            entry(37, &[30]),
            entry(38, &[31]),
            entry(39, &[32]),
            entry(40, &[33]),
            entry(41, &[34]),
            entry(42, &[35]),
            entry(43, &[36]),
        ],
        horde_buildings: vec![18, 19, 24, 25],
        garrison: [(33, 8, 15), (33, 5, 7), (20, 3, 5), (13, 1, 3)]
            .map(|(chance, least, most)| GarrisonLevel {
                chance,
                least,
                most,
            })
            .to_vec(),
        dwelling_2_chance: 30,
        // The Blacksmith's machine (E09 T56): the fixture's war machine creature; the
        // Transformer: 100 and 128 become 113, every other 101, 101 its own.
        blacksmith_machines: vec![148; 3],
        transformer_targets: (0..TRANSFORMER_CREATURES)
            .map(|c| if c == 100 || c == 128 { 113 } else { 101 })
            .collect(),
    };
    i.town_names = town_tables();
    i
}

/// Runs both harvests; the town files by pack.
fn run(i: &Inputs, gap: &str) -> Result<BTreeMap<&'static str, String>, String> {
    let gap = GapFill::parse(gap)?;
    let mut h = harvest(i, &gap)?;
    let files = harvest_towns(i, &gap, &h.packs, &mut h.report)?;
    assert!(
        h.report
            .iter()
            .any(|l| l.contains("towns: the hordes' growth checked"))
    );
    Ok(files.into_iter().collect())
}

fn files() -> BTreeMap<&'static str, String> {
    run(&town_inputs(), &town_gap(TOWNS)).unwrap()
}

#[test]
fn harvests_the_town_files_that_compile() {
    let f = files();
    assert_eq!(f, files());
    let (base, ab, sod) = (&f["base"], &f["ab"], &f["sod"]);
    // The parameters in base, from the gap-fill and the executable's tables.
    assert!(base.contains(
        "[town_params]\ngold = \"gold\"\nhall_gold = [500, 1000, 2000, 4000]\n\
         grail_gold = 5000\nreveal_radius = 5\nlevel_2_dwelling_chance = 30\n\
         neutral_garrison = [\n  { chance = 33, count = [8, 15] },\n"
    ));
    assert!(base.contains(
        "capitol_demoted_to = \"city_hall\"\nweek_creature_chance = [1, 4]\nweek_creature_bonus = 5\n\
         garrison_week = { odds = [40, 80], out_of = 101, weights = [2, 3, 4, 5, 4, 3], weeks = 8, \
         upgrade = 5 }\nmost_heroes = 8\nhire_price = { gold = 2500 }\n\
         guild_resources = [[\"gold\"], [\"wood\", \"ore\"], [\"mercury\", \"sulfur\", \
         \"crystal\", \"gems\"]]\nguild_slots = [5, 4, 3, 2, 1]\n\
         spell_book_price = { gold = 500 }\nvortex_factor = 2\n\
         merchants_stock = [\"treasure\", \"major\"]\nboat_price = { wood = 10, gold = 1000 }\n\
         boat_type = 1\nuniversity_skills = [\"skill_14\", \"skill_2\"]\n\
         university_price = { gold = 2000 }\ntransformer_into = \"unit_101\"\n\
         transformer_dragons_into = \"unit_113\"\n\
         pond_resources = [\"gems\", \"mercury\"]\npond_amount = [1, 4]\n\
         puzzle = { pieces = 48, tile = 32, view = [592, 544], grail = [9, 8] }\n\
         castle_gate_computer_points = 100\n\n"
    ));
    // Each record's names (E09 T88): its sixteen rows of `TownName.txt`, four a line, after its
    // creatures (and Gamma's `roe`); one text in two records kept.
    assert!(base.contains(
        "]\nnames = [\n  \"Alphaton 0\", \"Alphaton 1\", \"Alphaton 2\", \"Alphaton 3\",\n"
    ));
    assert!(base.contains("\"Alphaton 9\", \"Strongglen\", \"Alphaton 11\",\n"));
    assert!(base.contains("\"Betaton 12\", \"Strongglen\", \"Betaton 14\", \"Betaton 15\",\n]\n"));
    assert!(ab.contains("roe = false\nnames = [\n  \"Gammaton 0\", "));
    assert_eq!(
        (
            base.matches("\nnames = [").count(),
            ab.matches("\nnames = [").count()
        ),
        (2, 1)
    );
    // The Transformer's dragons (E09 T56), each in its own pack's file; since E12 T29b no
    // `[town_visions]` (the adventure part's `[adventure_visions]`, hand-written).
    assert!(base.contains("\n[town_transformer]\ndragons = [\"unit_100\"]\n"));
    assert!(
        ![&base, &ab, &sod]
            .iter()
            .any(|t| t.contains("[town_visions]") || t.contains("visions_"))
    );
    assert!(ab.contains("\n[town_transformer]\ndragons = [\"unit_128\"]\n"));
    assert!(!sod.contains("[town_transformer]"));
    // The trade roles, and the war machines: each Blacksmith's, Beta's 21 Alpha's (E09 T56).
    assert_eq!(base.matches("  marketplace = true\n").count(), 2);
    assert!(base.contains("  luck = 2\n  artifact_merchants = true\n  transformer = true\n"));
    assert!(base.contains("  portal = true\n  freelancers = true\n"));
    assert!(ab.contains("  mana_vortex = true\n  university = true\n"));
    assert!(base.contains(
        "key = \"blacksmith\"\n  name = \"Blacksmith\"\n  slot = 7\n  original_id = 16\n  \
         cost = { wood = 16, gold = 1016 }\n  war_machine = \"kit\"\n"
    ));
    assert_eq!(base.matches("  war_machine = \"kit\"\n").count(), 3);
    assert_eq!(ab.matches("  war_machine = \"base:kit\"\n").count(), 1);
    // Increment 7's roles (E09 T66), in the format's order after the earlier ones; every
    // building's original id.
    assert!(base.contains(
        "  grail = true\n  visit_primary = { amount = 1, skill = \"attack\" }\n  stables = true\n  \
         lighthouse = true\n"
    ));
    assert!(base.contains("  freelancers = true\n  treasury = 10\n  pond = true\n"));
    assert!(ab.contains("  university = true\n  cover = 20\n  necromancy = 1000\n"));
    assert!(ab.contains("  visit_experience = 1000\n  necromancy = 2000\n"));
    assert_eq!(
        base.matches("  original_id = ").count(),
        base.matches("[[town.building]]").count()
    );
    // Increment 8's roles (E09 T77a), last in the format's order.
    assert!(base.contains("  transformer = true\n  castle_gate = true\n"));
    assert!(base.contains("  lighthouse = true\n  owner_morale = 2\n"));
    assert!(base.contains("  owner_luck = 2\n"));
    // Each record's puzzle (E09 T77a): the executable's order, the positions less the view's
    // origin with the pictures' sizes (Gamma's by its code in lower case), four a line.
    assert!(base.contains(
        "\n  [town.puzzle]\n  order = [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 2, 7, 12, "
    ));
    assert!(base.contains("\n  [town.puzzle]\n  order = [47, 42, 37, "));
    assert!(ab.contains(
        "  pieces = [\n    [0, 0, 74, 90], [74, 0, 74, 90], [148, 0, 74, 90], [222, 0, 74, 90],\n"
    ));
    // Each piece's covered tiles (E31 T5h): the view's 19 x 17 tiles whose centre lies on a drawn
    // pixel of its picture at its place (the pictures' top-left corners not drawn), a mask a row,
    // the rows past its last left out: piece 0 at (0, 0) the columns 0 and 1 (centres 16 and 48)
    // of the rows 0 to 2 but its corner's tile, piece 1 the columns 2 to 4, piece 47 at
    // (518, 450) the columns 16 and 17 of the rows 14 to 16 (592 is past its right).
    let covers = "  ]\n  covers = [\n    [0x2, 0x3, 0x3],\n    [0x18, 0x1C, 0x1C],\n";
    assert_eq!(base.matches(covers).count(), 2);
    assert!(ab.contains(covers));
    assert!(ab.contains(
        "    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x20000, 0x30000, 0x30000],\n  ]\n  \
         touches = [\n"
    ));
    // Its touched tiles after them (E24 L8), those with any drawn pixel of its picture as they are
    // drawn, the columns from 8 pixels left of the view: piece 0 the columns 0 to 2 (its pixels to
    // 73) of the rows 0 to 2, its corner's tile by the pixels past the corner, piece 1 the columns 2
    // (from 56) to 4, piece 47 the columns 16 to 18 (from 568), the last cut at 592.
    let touches = "  touches = [\n    [0x7, 0x7, 0x7],\n    [0x1C, 0x1C, 0x1C],\n";
    assert_eq!(base.matches(touches).count(), 2);
    assert!(ab.contains(touches));
    assert!(ab.contains(
        "    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x70000, 0x70000, 0x70000],\n  ]\n\n  \
         [[town.building]]"
    ));
    assert_eq!(base.matches("[town.puzzle]").count(), 2);
    // The guild weights (E09 T46): each record's column of the hero spells in `SPTRAITS.TXT`'s
    // order, a 0 left out (Zap's in Beta's, Bolt's, SoD's own, in every one), Gamma's by prefix.
    assert!(base.contains("\n  [town.guild]\n  look = 16\n  zap = 16\n  mine = 16\n\n"));
    assert!(base.contains("\n  [town.guild]\n  look = 17\n  mine = 17\n\n"));
    assert!(ab.contains(
        "\n  [town.guild]\n  \"base:look\" = 18\n  \"base:zap\" = 18\n  \"base:mine\" = 18\n\n"
    ));
    assert!(!sod.contains("[town.guild]") && !base.contains("bolt"));
    // The guild's roles: the levels of every faction, the upgraded horde's Library only where the
    // list holds it (Alpha's and Gamma's), Gamma's Vortex and Aurora (with its week).
    assert_eq!(
        (
            base.matches("  guild = 1\n").count(),
            ab.matches("  guild = 2\n").count()
        ),
        (2, 1)
    );
    assert!(
        base.contains("key = \"guild_2\"\n  name = \"Guild 2\"\n  slot = 12\n  original_id = 1\n")
    );
    assert_eq!(
        (
            base.matches("  library = true\n").count(),
            ab.matches("  library = true\n").count()
        ),
        (1, 1)
    );
    assert!(ab.contains("grail = true\n  week_of = 1\n  aurora = true\n"));
    assert!(
        ab.contains("  mana_vortex = true\n")
            && !base.contains("mana_vortex")
            && !base.contains("aurora")
    );
    // The tavern weights (E09 T36): each record's faction column over its pack's closure, a 0
    // left out; the ab pack's two classes in the base records by its overrides.
    assert!(base.contains("\n  [town.tavern]\n  class_0 = 4\n  class_1 = 5\n  class_2 = 6\n\n"));
    assert!(base.contains(
        "\n  [town.tavern]\n  class_0 = 5\n  class_1 = 6\n  class_2 = 4\n  class_3 = 5\n\n"
    ));
    assert!(ab.contains(
        "\n  [town.tavern]\n  \"base:class_0\" = 6\n  \"base:class_1\" = 4\n  \"base:class_2\" = 5\n  \
         \"base:class_3\" = 6\n  class_4 = 4\n  class_5 = 5\n\n"
    ));
    assert!(ab.contains(
        "\n[[town_override]]\nfaction = \"base:alpha\"\ntavern = { class_4 = 5, class_5 = 6 }\n"
    ));
    assert!(ab.contains(
        "\n[[town_override]]\nfaction = \"base:beta\"\ntavern = { class_4 = 6, class_5 = 4 }\n"
    ));
    assert!(!sod.contains("tavern"));
    assert!(!ab.contains("[town_params]") && !sod.contains("[town_params]"));
    // Alpha and Beta in base, Gamma in ab with its creatures' pack.
    assert!(
        base.contains("faction = \"alpha\"\nmoat = \"harmless\"\nsilo = { wood = 1, ore = 1 }\n")
    );
    assert!(base.contains("faction = \"beta\"\nmoat = \"absent\"\nsiege_obstacles = true\n"));
    assert!(ab.contains("faction = \"gamma\"\nmoat = \"harmless\"\nsilo = { \"base:wood\" = 1"));
    assert!(base.contains(
        "creatures = [\n  [\"unit_100\", \"unit_101\"],\n  [\"unit_102\", \"unit_103\"],"
    ));
    assert!(ab.contains("[\"unit_128\", \"unit_129\"]"));
    // The Village Hall, the slots (none for a building the faction lacks), the names and keys.
    // The costs (E09 T16b): the Village Hall's 1 gold kept, the zero columns dropped.
    assert!(base.contains(
        "key = \"village_hall\"\n  name = \"Village Hall\"\n  original_id = 10\n  cost = { gold = 1 }\n  hall = 1\n"
    ));
    // The requirements as listed (direct), after the supersedes.
    assert!(base.contains(
        "key = \"guild_2\"\n  name = \"Guild 2\"\n  slot = 12\n  original_id = 1\n  supersedes = [\"guild_1\"]\n  \
         requires = [\"guild_1\"]\n  cost = { wood = 1, gold = 1001 }\n"
    ));
    assert!(base.contains(
        "key = \"city_hall\"\n  name = \"City Hall\"\n  slot = 1\n  original_id = 12\n  supersedes = [\"town_hall\"]\n  \
         requires = [\"town_hall\", \"blacksmith\"]\n  cost = { wood = 12, gold = 1012 }\n  hall = 3\n"
    ));
    assert!(!base.contains("guild_3"));
    assert!(base.contains("key = \"upg_alpha_den_2\"\n  name = \"Upg. Alpha Den 2\"\n  slot = 30\n  original_id = 38\n  supersedes = [\"alpha_den_2\"]\n  cost = { gold = 3008 }\n  dwelling = [2, 1]\n"));
    // Each faction's rows: Beta's special and Gamma's dwelling, Gamma's in ab with base's
    // resources by their prefix.
    assert!(base.contains(
        "key = \"beta_special_21\"\n  name = \"Beta Special 21\"\n  slot = 18\n  original_id = 21\n  cost = { ore = 2, gold = 2104 }\n"
    ));
    assert!(ab.contains(
        "key = \"gamma_den_1\"\n  name = \"Gamma Den 1\"\n  slot = 22\n  original_id = 30\n  cost = { \"base:gold\" = 3200 }\n"
    ));
    assert!(ab.contains(
        "key = \"town_hall\"\n  name = \"Town Hall\"\n  slot = 0\n  original_id = 11\n  supersedes = [\"village_hall\"]\n  \
         cost = { \"base:wood\" = 11, \"base:gold\" = 1011 }\n  hall = 2\n"
    ));
    // The Grail has no cost row; the Shipyard, Alpha's alone, has the role `shipyard`.
    assert!(base.contains(
        "key = \"alpha_grail\"\n  name = \"Alpha Grail\"\n  slot = 17\n  original_id = 26\n  grail = true\n"
    ));
    assert!(base.contains(
        "key = \"shipyard\"\n  name = \"Shipyard\"\n  original_id = 6\n  requires = [\"tavern\"]\n  \
         cost = { wood = 6, gold = 1006 }\n  shipyard = true\n"
    ));
    assert_eq!(base.matches("shipyard = true").count(), 1);
    assert!(!ab.contains("shipyard"));
    // The horde supersedes its level's dwelling; its upgrade is forbidden with it and built with
    // it and the level's upgraded dwelling.
    assert!(base.contains("key = \"alpha_horde\"\n  name = \"Alpha Horde\"\n  slot = 21\n  original_id = 18\n  supersedes = [\"alpha_den_2\"]\n"));
    assert!(base.contains(
        "key = \"upg_alpha_horde\"\n  name = \"Alpha Horde\"\n  original_id = 19\n  supersedes = [\"alpha_horde\", \"upg_alpha_den_2\"]\n  \
         forbidden_with = \"alpha_horde\"\n  auto_with = [\"alpha_horde\", \"upg_alpha_den_2\"]\n  \
         requires = [\"upg_alpha_den_2\"]\n  cost = { ore = 1, gold = 2002 }\n"
    ));
    assert!(!base.contains("upg_beta_horde"));
    // Each horde's role from the horde table (E09 T25a): its level, the upgrade's upgraded.
    assert!(base.contains("cost = { ore = 1, gold = 2002 }\n  horde = [2, 1]\n"));
    assert_eq!(base.matches("  horde = [2, 0]\n").count(), 2);
    assert_eq!(base.matches("  horde = [2, 1]\n").count(), 1);
    assert_eq!(ab.matches("  horde = [2, 1]\n").count(), 1);
    // The gap-fill's Portal and week's building; `roe = false` on ab's records alone.
    assert!(
        base.contains(
            "cost = { ore = 2, gold = 2104 }\n  war_machine = \"kit\"\n  portal = true\n"
        )
    );
    assert!(ab.contains("grail = true\n  week_of = 1\n"));
    assert!(ab.contains("[\"unit_140\", \"unit_141\"],\n]\nroe = false\n"));
    assert!(!base.contains("roe = "));
    // The roles, merged and in the format's order.
    assert!(base.contains(
        "key = \"tavern\"\n  name = \"Tavern\"\n  slot = 6\n  original_id = 5\n  cost = { wood = 5, gold = 1005 }\n  \
         tavern = true\n  morale = 1\n"
    ));
    assert!(base.contains(
        "key = \"alpha_special_21\"\n  name = \"Alpha Special 21\"\n  slot = 18\n  original_id = 21\n  \
         cost = { ore = 1, gold = 2004 }\n  luck = 2\n"
    ));
    assert!(
        base.contains("grail = true\n  defender = { attack = 20, mana = 5 }\n  reveal = \"all\"\n")
    );
    // SoD's overrides: the moat everywhere, Beta's obstacles too.
    assert!(sod.contains("[[town_override]]\nfaction = \"base:alpha\"\nmoat = \"damaging\"\n"));
    assert!(
        sod.contains("faction = \"base:beta\"\nmoat = \"damaging\"\nsiege_obstacles = false\n")
    );
    assert!(sod.contains("faction = \"ab:gamma\"\nmoat = \"damaging\"\n"));
    assert!(base.starts_with("# GENERATED by h3-harvest (E09 T5b2b2)"));
}

/// The harvest's error for a fixture changed by `change`, with `towns` as the gap-fill's
/// `[towns]`.
fn error_with(change: impl FnOnce(&mut Inputs), towns: &str) -> String {
    let mut i = town_inputs();
    change(&mut i);
    run(&i, &town_gap(towns)).unwrap_err()
}

fn error(change: impl FnOnce(&mut Inputs)) -> String {
    error_with(change, TOWNS)
}

#[test]
fn inconsistent_tables_are_errors() {
    let e = run(&town_inputs(), &town_gap("")).unwrap_err();
    assert!(e.contains("no [towns]"), "{e}");
    let e = error(|i| {
        i.town_tables.factions.pop();
    });
    assert!(e.contains("2 factions' tables, TownType.txt 3 rows"), "{e}");
    let e = error(|i| {
        i.town_tables.horde_buildings.pop();
    });
    assert!(e.contains("not four"), "{e}");
    // `TownName.txt` (E09 T88): sixteen rows a faction, none empty, none twice in a record.
    let e = error(|i| drop(i.town_names.names.records.pop()));
    assert!(
        e.contains("TownName.txt has 47 rows, not 16 for each of 3 factions"),
        "{e}"
    );
    let e = error(|i| i.town_names.names.records[19][0] = " ".into());
    assert!(
        e.contains("towns: Beta: TownName.txt: no name in row 20"),
        "{e}"
    );
    let e = error(|i| i.town_names.names.records[20][0] = "Betaton 5".into());
    assert!(e.contains("towns: Beta: TownName.txt: a name twice"), "{e}");
    let e = error(|i| i.town_tables.factions[0].buildings.push(entry(20, &[])));
    assert!(e.contains("Alpha: its list holds building 20"), "{e}");
    let e = error(|i| i.town_tables.factions[0].buildings.push(entry(10, &[])));
    assert!(e.contains("holds building 10"), "{e}");
    let e = error(|i| i.town_names.neutral.records[5][0].clear());
    assert!(e.contains("BldgNeut.txt: no name in row 6"), "{e}");
    let e = error(|i| i.town_names.neutral.records[1][0] = "Guild 1".into());
    assert!(e.contains("the key `guild_1` twice"), "{e}");
    let e = error(|i| i.town_tables.factions[0].buildings.push(entry(44, &[])));
    assert!(e.contains("building id 44 has no name table"), "{e}");
    let e = error(|i| i.town_tables.factions[0].map_building_ids[40] = Some(11));
    assert!(e.contains("building town_hall in two slots"), "{e}");
    let e = error(|i| i.town_tables.factions[1].supersedes.push(entry(25, &[24])));
    assert!(
        e.contains("Beta: its supersede list names building 25"),
        "{e}"
    );
    let e = error(|i| i.town_tables.factions[1].supersedes.push(entry(18, &[2])));
    assert!(
        e.contains("building 18 supersedes building 2, not its"),
        "{e}"
    );
    let e = error(|i| {
        i.town_tables.factions[0].creatures.pop();
    });
    assert!(e.contains("the creatures or hordes do not fit"), "{e}");
    let e = error(|i| {
        i.town_tables.common_supersedes.retain(|e| e.building != 25);
        i.town_tables.factions[1].buildings.push(entry(25, &[]));
    });
    assert!(e.contains("building 25 without its horde 24"), "{e}");
    let e = error(|i| i.town_tables.factions[0].hordes[0].creature = None);
    assert!(e.contains("horde 18 without a creature"), "{e}");
    let e = error(|i| i.town_tables.factions[0].hordes[0].creature = Some(1));
    assert!(e.contains("horde 18's creature is no level's"), "{e}");
    let e = error(|i| i.town_tables.factions[0].hordes[0].growth = 4);
    assert!(
        e.contains("Alpha: horde 18's growth is not its creature's horde growth"),
        "{e}"
    );
    let e = error(|i| i.town_tables.factions[0].supersedes[0] = entry(18, &[32]));
    assert!(
        e.contains("does not supersede its level's dwelling 31"),
        "{e}"
    );
    let e = error(|i| i.town_tables.factions[0].creatures[0] = 3);
    assert!(e.contains("creature 3 is not harvested"), "{e}");
    // A base faction's creature in ab: outside base's closure.
    let e = error(|i| i.town_tables.factions[0].creatures[0] = 20);
    assert!(e.contains("`ab:unit_20` is outside base's closure"), "{e}");
    let e = error(|i| {
        i.town_tables.garrison.pop();
    });
    assert!(e.contains("not four levels"), "{e}");
    let e = error(|i| i.town_tables.garrison[0].least = 70_000);
    assert!(e.contains("does not fit the format"), "{e}");
    // The requirements and costs (E09 T16b).
    let e = error(|i| i.town_tables.factions[0].buildings[0].listed.push(2));
    assert!(
        e.contains("Alpha: building 0 requires building 2, not its"),
        "{e}"
    );
    let e = error(|i| i.town_names.costs.records[104 + 11] = vec!["0".into(); 7]);
    assert!(e.contains("Alpha: building 11's cost row is blank"), "{e}");
    let e = error(|i| i.town_names.costs.records[104][2] = " x ".into());
    assert!(
        e.contains("Building.txt row 105, column 3: `x` is not a number"),
        "{e}"
    );
    let e = error(|i| {
        i.town_names.costs.records.truncate(125 + 16 * 2 + 13);
    });
    assert!(e.contains("row 171, column 1: `` is not a number"), "{e}");
    // The guild weights (E09 T46): a spell of SoD's own weighing, a weight not a number.
    let e = error(|i| i.hero_tables.sod_spells.records[7][16] = "5".into());
    assert!(
        e.contains("towns: spell `bolt` of the `sod` pack weighs in Alpha's guild"),
        "{e}"
    );
    let e = error(|i| {
        i.hero_tables.sod_spells.records[3][17] = "x".into();
        i.hero_tables.ab_spells.records[3][17] = "x".into();
    });
    assert!(
        e.contains("spell `Look`: column 17 `x` is not a number"),
        "{e}"
    );
    // The main harvest refuses these first; the reader on its own.
    let mut tables = town_inputs().hero_tables;
    tables.ab_spells.records.pop();
    let e = heroes::spell_guilds(&tables, 3).unwrap_err();
    assert!(
        e.contains("SPTRAITS.TXT: 4 hero spells, H3ab_bmp's 3"),
        "{e}"
    );
    tables.sod_spells.records.insert(2, vec!["Early".into()]);
    let e = heroes::spell_guilds(&tables, 3).unwrap_err();
    assert!(
        e.contains("SPTRAITS.TXT: spell `Early` before a group row"),
        "{e}"
    );
    // The trades (E09 T56): a faction without its Blacksmith's machine, a machine no war machine
    // artifact's; the Transformer's targets not two, its dragons' target not harvested.
    let e = error(|i| {
        i.town_tables.blacksmith_machines.pop();
    });
    assert!(e.contains("Gamma: no Blacksmith machine of town 2"), "{e}");
    let e = error(|i| i.town_tables.blacksmith_machines[0] = 100);
    assert!(
        e.contains("Alpha: creature 100 is no war machine artifact's"),
        "{e}"
    );
    let e = error(|i| i.town_tables.transformer_targets[5] = 7);
    assert!(e.contains("are not one fixed point and one other"), "{e}");
    let e = error(|i| {
        let t = &mut i.town_tables.transformer_targets;
        t[100] = 200;
        t[128] = 200;
    });
    assert!(
        e.contains("the Transformer's target 200 is not harvested"),
        "{e}"
    );
    // The town compiler's checks: no level-1 dwelling.
    let e = error(|i| {
        let buildings = &mut i.town_tables.factions[0].buildings;
        buildings.retain(|b| !matches!(b.building, 30 | 37));
        for b in buildings {
            b.listed.retain(|&r| r != 30);
        }
    });
    assert!(
        e.contains("generated town files do not compile (base"),
        "{e}"
    );
}

#[test]
fn gapfill_town_errors() {
    let bad = |from: &str, to: &str| {
        assert!(TOWNS.contains(from), "{from}");
        error_with(|_| {}, &TOWNS.replace(from, to))
    };
    let e = bad("faction = \"Alpha\"", "faction = \"Delta\"");
    assert!(e.contains("unknown town `Delta`"), "{e}");
    let e = bad(
        "{ faction = \"Beta\", roe_ab",
        "{ faction = \"Omega\", roe_ab",
    );
    assert!(e.contains("unknown town `Omega`"), "{e}");
    let e = bad("roles = { luck = 2 }", "roles = { dwelling = [1, 0] }");
    assert!(e.contains("`dwelling` is not a role it may give"), "{e}");
    let e = bad("roles = { luck = 2 }", "roles = { shipyard = true }");
    assert!(e.contains("`shipyard` is not a role it may give"), "{e}");
    let e = bad("roles = { luck = 2 }", "roles = { horde = [1, 0] }");
    assert!(e.contains("`horde` is not a role it may give"), "{e}");
    let e = bad("roles = { luck = 2 }", "roles = { speed = 2 }");
    assert!(e.contains("`speed` is not a role it may give"), "{e}");
    // A puzzle's picture missing, a piece left of or above the view (E09 T77a).
    let e = error(|i| i.puzzle_pictures.retain(|name, _| name != "puzbe07.pcx"));
    assert!(e.contains("Beta: no picture puzbe07.pcx"), "{e}");
    let e = error(|i| i.town_tables.factions[2].puzzle.positions[3][0] = 7);
    assert!(
        e.contains("Gamma: piece 3 lies above or left of the view"),
        "{e}"
    );
    let e = error(|i| i.town_tables.factions[0].puzzle.positions[0][1] = 0);
    assert!(
        e.contains("Alpha: piece 0 lies above or left of the view"),
        "{e}"
    );
    let e = bad(
        "building = 21, roles = { luck = 2 }",
        "building = 26, roles = { grail = true }",
    );
    assert!(e.contains("Alpha building 26: `grail` twice"), "{e}");
    let e = bad(
        "building = 21, roles = { luck = 2 }",
        "building = 2, roles = { luck = 2 }",
    );
    assert!(
        e.contains("Alpha: the gap-fill gives roles to building 2, not its"),
        "{e}"
    );
    // E09 T46: a role of every faction on a building no faction's list holds.
    let e = bad(
        "{ building = 19, roles = { library = true }",
        "{ building = 2, roles = { library = true }",
    );
    assert!(
        e.contains("gapfill: towns: building 2: no faction's list holds it"),
        "{e}"
    );
    let e = bad("vortex_factor = 2", "vortex_factor = 0");
    assert!(e.contains("do not compile"), "{e}");
    let e = bad("gold = \"Gold\"", "gold = \"Mithril\"");
    assert!(e.contains("unknown resource `Mithril`"), "{e}");
    // E09 T39b1: a guild row's index past `RESTYPES.TXT`'s seven, and a resource in two rows.
    let e = bad("resources = [[6], [0, 2]", "resources = [[7], [0, 2]");
    assert!(e.contains("the guild's resource 7 is unknown"), "{e}");
    let e = bad("resources = [[6], [0, 2]", "resources = [[6], [0, 6]");
    assert!(e.contains("do not compile"), "{e}");
    let e = bad("roles = { luck = 2 }", "roles = { luck = 9 }");
    assert!(e.contains("do not compile"), "{e}");
    // E09 T56: the war machines' buildings and towns, the boat's resources, the skills.
    let e = bad(
        "{ faction = \"Beta\", building = 21, machine_of",
        "{ faction = \"Zeta\", building = 21, machine_of",
    );
    assert!(e.contains("unknown town `Zeta`"), "{e}");
    let e = bad("machine_of = \"Alpha\"", "machine_of = \"Eta\"");
    assert!(e.contains("unknown town `Eta`"), "{e}");
    let e = bad("building = 21, machine_of", "building = 2, machine_of");
    assert!(
        e.contains("Beta: the gap-fill gives a war machine to building 2, not its"),
        "{e}"
    );
    let e = bad("building = 21, machine_of", "building = 16, machine_of");
    assert!(
        e.contains("Beta: building 16 sells two war machines"),
        "{e}"
    );
    let e = bad("Gold = 1000, Wood = 10", "Gold = 1000, Mithril = 10");
    assert!(
        e.contains("the boat's resource `Mithril` is unknown"),
        "{e}"
    );
    let e = bad(
        "university_skills = [14, 2]",
        "university_skills = [14, 99]",
    );
    assert!(e.contains("the University's skill 99 is unknown"), "{e}");
    let e = bad("[\"treasure\", \"major\"]", "[\"special\"]");
    assert!(e.contains("do not compile"), "{e}");
    // E09 T66: the Pond's resources by name, and the roles' values checked by the compile.
    let e = bad(
        "resources = [\"Gems\", \"Mercury\"]",
        "resources = [\"Gems\", \"Mithril\"]",
    );
    assert!(
        e.contains("the Mystic Pond's resource `Mithril` is unknown"),
        "{e}"
    );
    let e = bad("amount = [1, 4]", "amount = [0, 4]");
    assert!(e.contains("do not compile"), "{e}");
    let e = bad("treasury = 10", "treasury = 0");
    assert!(e.contains("do not compile"), "{e}");
}

#[test]
fn helpers() {
    assert_eq!(toml_key("wood"), "wood");
    assert_eq!(toml_key("base:wood"), "\"base:wood\"");
    assert_eq!(toml_key(""), "\"\"");
    assert_eq!(reference("base", "x", "base").unwrap(), "x");
    assert_eq!(reference("base", "x", "ab").unwrap(), "base:x");
    let v: toml::Value = toml::from_str("a = { b = [1, \"c\"] }").unwrap();
    assert_eq!(inline(&v["a"]), "{ b = [1, \"c\"] }");
    assert!(check(&[], &[]).unwrap_err().contains("no core pack `base`"));
    assert_eq!(crate::gapfill::TownMoat::Absent.word(), "absent");
    // A picture's header (E09 T77a): its size, width and height; a palette's byte or three
    // bytes a pixel.
    let header = |size: u32, w: u32, h: u32| {
        [size, w, h, 0]
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    assert_eq!(picture_size(&header(6, 2, 3)), Ok([2, 3]));
    assert_eq!(picture_size(&header(18, 2, 3)), Ok([2, 3]));
    assert!(picture_size(&header(7, 2, 3)).is_err());
    assert!(picture_size(&header(0, 0, 3)).is_err());
    assert!(picture_size(&header(0, 2, 0)).is_err());
    assert!(picture_size(&header(65_536, 65_536, 1)).is_err());
    assert!(picture_size(&header(65_536, 1, 65_536)).is_err());
    assert_eq!(
        picture_size(&[0; 11]),
        Err("a picture's header is short".into())
    );
    // A puzzle piece's picture (E31 T5h): a palette's, with its pixels after the header.
    let mut bytes = header(6, 2, 3)[..12].to_vec();
    bytes.extend([0, 1, 2, 3, 4, 5]);
    let picture = PuzzlePicture {
        size: [2, 3],
        pixels: vec![0, 1, 2, 3, 4, 5],
    };
    assert_eq!(puzzle_picture(&bytes), Ok(picture));
    let refused = "a puzzle piece's picture of 2 x 3 has no palette or too few pixels";
    assert_eq!(puzzle_picture(&bytes[..17]), Err(refused.into()));
    assert_eq!(puzzle_picture(&header(18, 2, 3)), Err(refused.into()));
    assert!(puzzle_picture(&header(7, 2, 3)).is_err());
}
