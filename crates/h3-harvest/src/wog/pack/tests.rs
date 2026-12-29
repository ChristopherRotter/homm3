//! The `wog` pack's harvest on synthetic tables and records, and the committed pack (the original
//! data: `super::super::original`).

use std::collections::BTreeSet;

use h3_content::{ArtifactClass, CreatureFlag};
use h3_formats::exe::CreatureRecord;

use super::super::artifacts::{self, COUNT, IN_THE_DRAWS};
use super::super::creatures::{
    COMMANDER_COPIES, COMMANDERS, FACTIONS, FLAG_ABILITIES, PLUGIN_FLAGS, RECORDS_VA,
    SOD_RECORDS_VA, records,
};
use super::super::edition::{PINNED, Pinned, VERSION, check, sha256};
use super::*;

mod objects;
mod wog_toml;

/// The committed pack.
const CORE: &str = include_str!("../../../../../packs/wog/core.toml");
const BATTLE: &str = include_str!("../../../../../packs/wog/battle.toml");
const ADVENTURE: &str = include_str!("../../../../../packs/wog/adventure.toml");
/// The survey's catalogue of the installation.
const CATALOGUE: &str =
    include_str!("../../../../../docs/rules/surveys/E35-wog-era-2.304-files.tsv");

/// A row of the creature table, named and with its shots and casts.
fn row(name: &str, damage: u16, shots: u16, casts: u16) -> Vec<String> {
    let mut row = vec![name.to_owned(), format!("{name}s")];
    row.extend(["0", "0", "0", "0", "0", "2", "100"].map(String::from));
    let numbers = [
        50, 60, 3, 0, 10, 5, 4, 3, damage, damage, shots, casts, 5, 9,
    ];
    row.extend(numbers.map(|n: u16| n.to_string()));
    row.extend(["flavour", "0"].map(String::from));
    row
}

fn table(rows: impl Iterator<Item = Vec<String>>) -> TextTable {
    let heads = [vec!["Name".to_owned()], vec!["Singular".to_owned()]];
    TextTable {
        records: heads.into_iter().chain(rows).collect(),
    }
}

fn record(id: u16, town: i32, flags: u32) -> CreatureRecord {
    CreatureRecord {
        id,
        town,
        level: 6,
        sound: "snd".into(),
        def_name: "C.def".into(),
        flags,
    }
}

/// The first `count` rows of an artifact table with four of the columns: SoD's 141 of one slot, then
/// WoG's (157 a major one for the left hand, 158 a relic for the right).
fn artifact_table(count: usize) -> TextTable {
    let head = [
        "Name",
        "Cost",
        "Misc 1",
        "Left Hand",
        "Right Hand",
        "Class (S,T,N,J,R)",
    ];
    let rows = (0..count).map(|id| {
        let cells = match id {
            0..=140 => ["100", "x", "", "", "SNJT"].map(str::to_owned),
            157 => ["20000", "", "x", "", "J"].map(str::to_owned),
            158 => ["50000", " ", "", "x", "R"].map(str::to_owned),
            159..=160 => ["500", "x", "", "", "R"].map(str::to_owned),
            _ => ["", " ", "", "", "R"].map(str::to_owned),
        };
        let [cost, misc, left, right, class] = cells;
        let class = match id {
            0..=140 => class[id % 4..=id % 4].to_owned(),
            _ => class,
        };
        vec![format!("Thing {id}"), cost, misc, left, right, class]
    });
    let heads = [vec![String::new()], head.map(String::from).to_vec()];
    TextTable {
        records: heads.into_iter().chain(rows).collect(),
    }
}

/// 150 of SoD's creatures and WoG's 47: number 14's shots changed, 159 a Ghost immune to fire
/// before the plugin, 160 without damage, 170 an area shooter, 173 of 1000 casts, 174 to 191 the
/// Commanders and their copies.
fn inputs() -> Inputs {
    let name = |id: u16| match id {
        174..=182 => format!("Leader {}", id - 174),
        183..=191 => format!("Leader {}", id - 183),
        _ => format!("Beast {id}"),
    };
    let sod = (0..150).map(|id| row(&name(id), 1, 0, 0));
    let wog = (0..197).map(|id| match id {
        14 => row(&name(id), 1, 12, 0),
        160 => row(&name(id), 0, 0, 0),
        173 => row(&name(id), 1, 0, 1000),
        _ => row(&name(id), 1, 0, 0),
    });
    let records = (0..197_u16).map(|id| match id {
        150 => record(id, 8, 0x8_0010),
        159 => record(id, -1, 0x4_4000),
        170 => record(id, -1, 0x10_0014),
        174..=182 => record(id, i32::from(id) - 174, 6),
        183..=191 => record(id, i32::from(id) - 183, 6),
        _ => record(id, -1, 0x10),
    });
    Inputs {
        creatures: Tables {
            wog: table(wog),
            sod: table(sod),
            sod_records: (0..150).map(|id| record(id, -1, 0x10)).collect(),
            records: records.collect(),
        },
        artifacts: artifacts::Tables {
            wog: artifact_table(COUNT),
            sod: artifact_table(144),
        },
        commanders: wog_toml::commander_tables(),
        experience: wog_toml::experience_tables(),
        objects: objects::tables(),
        resources: TextTable {
            records: [
                "Wood", "Mercury", "Ore", "Sulfur", "Crystal", "Gems", "Gold",
            ]
            .map(|r| vec![r.to_owned()])
            .to_vec(),
        },
    }
}

#[test]
fn the_pack_holds_wogs_artifacts() {
    let pack = harvest(&inputs()).unwrap();
    let keys: Vec<u16> = numbers(ID, &pack.core, "artifact").into_keys().collect();
    let kept = (141..161).filter(|id| !(144..=145).contains(id));
    assert_eq!(keys, kept.collect::<Vec<_>>());
    let note = "# not built yet (WOG-STUB-2): what it does beyond these lines\n";
    let ours = "# its class or cost is not the table's (E35 decision 24)\n";
    for entry in [
        // A Commander's: a minor one with a cost, worn by no hero.
        format!(
            "id = \"thing_146\"  # original id 146\n{note}{ours}name = \"Thing 146\"\n\
             class = \"minor\"\ncost = {{ \"base:gold\" = 5000 }}\n\n"
        ),
        format!(
            "id = \"thing_157\"  # original id 157\n{note}name = \"Thing 157\"\n\
             class = \"major\"\ncost = {{ \"base:gold\" = 20000 }}\nslot = \"base:left_hand\"\n\
             effects = [{{ kind = \"primary_skills\", defense = 2 }}]\n"
        ),
        format!(
            "id = \"thing_158\"  # original id 158\n{note}name = \"Thing 158\"\n\
             class = \"relic\"\ncost = {{ \"base:gold\" = 50000 }}\nslot = \"base:right_hand\"\n\
             parts = [\"base:ogres_club_of_havoc\", \"base:targ_of_the_rampaging_ogre\", \
             \"base:crown_of_the_supreme_magi\", \"base:tunic_of_the_cyclops_king\"]\n"
        ),
    ] {
        assert!(pack.core.contains(&entry), "{entry}");
    }
    assert!(!pack.battle.contains("[[artifact]]"));
    let report = pack.report.join("\n");
    assert!(report.contains("artifact `thing_141`: its effects, not harvested (WOG-STUB-2)"));
    assert!(report.contains("artifact 170 (Thing 170): a placeholder, not harvested"));
}

#[test]
fn the_pack_holds_wogs_creatures_and_what_it_changes() {
    let pack = harvest(&inputs()).unwrap();
    let keys: Vec<u16> = numbers(ID, &pack.core, "creature").into_keys().collect();
    let kept = (150..197).filter(|id| *id != 160 && !(174..=191).contains(id));
    assert_eq!(keys, kept.collect::<Vec<_>>());
    assert!(pack.core.contains(
        "[[creature]]\nid = \"beast_150\"  # original id 150\nname = \"Beast 150\"\n\
         plural = \"Beast 150s\"\nfaction = \"ab:conflux\"\nlevel = 7\nspeed = 5\n\
         cost = { \"base:gems\" = 2, \"base:gold\" = 100 }\n"
    ));
    // A flag's own ability is written beside it; the area shot waits for its kind.
    assert!(pack.core.contains("flags = [\"alive\", \"multi_headed\"]"));
    assert!(pack.battle.contains(
        "id = \"beast_150\"  # original id 150\nattack = 4\ndefense = 3\ndamage = [1, 1]\n\
         hit_points = 10\nshots = 0\ncasts = 0\nabilities = [{ kind = \"attacks_all_adjacent\" }]\n"
    ));
    assert!(!pack.core.contains("area_attack"));
    // The plugin took the Ghost's immunity to fire.
    let ghost = pack.core.split("[[creature]]").nth(10).unwrap();
    assert!(ghost.contains("beast_159") && ghost.contains("flags = [\"undead\"]"));
    // SoD's creature 14 is the base pack's Centaur, whose row WoG changed.
    assert!(
        pack.battle
            .ends_with("\n[[creature_override]]\ntarget = \"base:centaur\"\nshots = 12\n")
    );
    let report = pack.report.join("\n");
    for line in [
        "creature 160 (Beast 160): no damage, not harvested (WOG-STUB-1)",
        "creature `beast_170`: its shot's area, not harvested (WOG-STUB-1)",
        "creature `beast_173`: 1000 casts, not harvested (WOG-STUB-1)",
        "creatures 182 and 191 (Leader 8): a Commander, in wog.toml",
    ] {
        assert!(report.contains(line), "{line}\n{report}");
    }
}

#[test]
fn tables_and_records_unlike_the_oracles_are_refused() {
    let refused = |change: &dyn Fn(&mut Inputs), why: &str| {
        let mut inputs = inputs();
        change(&mut inputs);
        let err = harvest(&inputs).unwrap_err();
        assert!(err.contains(why), "{err}");
    };
    let creature = |inputs: &mut Inputs, id: usize, name: &str| {
        inputs.creatures.wog.records[id + 2][0] = name.into();
    };
    refused(
        &|i| i.creatures.wog.records.truncate(100),
        "ZCrTrait.txt: CRTRAITS: 98 creature rows, expected 197",
    );
    refused(
        &|i| i.creatures.records.truncate(196),
        "196 creature records",
    );
    refused(
        &|i| i.creatures.records[3].flags = 0x2,
        "creature 3: h3era.exe's record is not Complete's",
    );
    refused(
        &|i| i.creatures.records[185].flags = 0x2,
        "creature 185 is not the Commander 176 `Leader 2` again",
    );
    refused(
        &|i| creature(i, 186, "Impostor"),
        "creature 186 is not the Commander 177",
    );
    refused(
        &|i| i.creatures.records[151].flags = 0x2000,
        "creature 151 `Beast 151`: unexpected flag bits 0x2000",
    );
    refused(
        &|i| i.creatures.records[151].level = -2,
        "creature 151 `Beast 151`: no level",
    );
    refused(
        &|i| creature(i, 152, "Beast 151"),
        "creature 152: the key `beast_151` is another's",
    );
    // Creature 122 is one of SoD's unused numbers, in no pack.
    refused(
        &|i| creature(i, 122, "Risen"),
        "creature 122 `Beast 122` changed, but is in no pack",
    );
    refused(
        &|i| i.creatures.wog.records[152][13] = "0".into(),
        "the wog pack does not compile (base:faithful): creature `wog:beast_150`: hit_points",
    );
}

#[test]
fn artifact_tables_unlike_the_oracles_are_refused() {
    let refused = |change: &dyn Fn(&mut artifacts::Tables), why: &str| {
        let mut inputs = inputs();
        change(&mut inputs.artifacts);
        let err = harvest(&inputs).unwrap_err();
        assert!(err.contains(why), "{err}");
    };
    let set = |t: &mut TextTable, id: usize, column: usize, cell: &str| {
        t.records[id + 2][column] = cell.into();
    };
    refused(
        &|t| t.wog.records.truncate(172),
        "artraits.txt: 170 artifacts, expected 171",
    );
    refused(
        &|t| t.sod.records.truncate(1),
        "ARTRAITS.TXT: no cost or class column",
    );
    refused(
        &|t| set(&mut t.wog, 7, 1, "200"),
        "artifact 7 `Thing 7` is not Complete's",
    );
    refused(
        &|t| set(&mut t.wog, 159, 1, "much"),
        "artifact 159: cost `much`",
    );
    refused(&|t| set(&mut t.wog, 159, 5, "Q"), "artifact 159: class `Q`");
    refused(
        &|t| set(&mut t.wog, 157, 4, "x"),
        "artifact 157: worn at other positions than one kind's",
    );
    refused(
        &|t| set(&mut t.wog, 141, 1, "10"),
        "artifact 141: the table has its cost",
    );
    refused(
        &|t| set(&mut t.wog, 142, 0, "Thing 141"),
        "artifact 142: the key `thing_141` is another's",
    );
    let tables = inputs().artifacts;
    let err = artifacts::harvest(&tables, &BTreeMap::new()).unwrap_err();
    assert_eq!(err, "artifact 158: its part 10 is in no pack");
}

/// A PE image whose one section holds SoD's and WoG's records at their addresses.
fn executable() -> Vec<u8> {
    let (base, start) = (0x40_0000_u32, 0x67_0000_u32);
    let text = RECORDS_VA + 48 * 0x74;
    let end = text + 16;
    let mut exe = vec![0_u8; 0x200 + (end - start) as usize];
    let mut put = |at: usize, value: u32| exe[at..at + 4].copy_from_slice(&value.to_le_bytes());
    put(0, 0x5A4D);
    put(0x3C, 0x40);
    put(0x40, 0x4550);
    put(0x44, 0x1_014C); // one section
    put(0x54, 0xE0); // the optional header's size
    put(0x58, 0x10B);
    put(0x58 + 28, base);
    let section = 0x58 + 0xE0;
    put(section + 12, start - base);
    put(section + 16, end - start);
    put(section + 20, 0x200);
    let at = |va: u32| 0x200 + (va - start) as usize;
    for (first, count) in [(SOD_RECORDS_VA, 150), (RECORDS_VA, 47)] {
        for i in 0..count {
            let record = at(first) + i as usize * 0x74;
            put(record, u32::MAX);
            put(record + 4, i % 7);
            put(record + 8, text);
            put(record + 12, text);
            put(record + 16, 0x10);
        }
    }
    exe[at(text)] = b'x';
    exe
}

#[test]
fn the_records_are_sods_then_wogs() {
    let exe = executable();
    let all = records(&exe).unwrap();
    assert_eq!(all.len(), 197);
    assert!(all.iter().zip(0..).all(|(r, id)| r.id == id));
    assert_eq!((all[149].level, all[150].level, all[151].level), (2, 0, 1));
    assert!(records(b"no image").unwrap_err().starts_with("h3era.exe: "));
    let cut = &exe[..exe.len() - 0x800];
    assert!(records(cut).unwrap_err().starts_with("h3era.exe: "));
}

#[test]
fn a_hash_is_sha_256() {
    let digest = |text: &str| sha256(text.as_bytes());
    assert_eq!(
        digest(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        digest("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // Two blocks: 56 bytes leave no room for the length (FIPS 180-4's second example).
    assert_eq!(
        digest("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn the_edition_is_the_catalogues_and_another_is_refused() {
    let catalogued: BTreeSet<(&str, &str)> = CATALOGUE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some((fields.next()?, fields.nth(1)?))
        })
        .collect();
    for file in PINNED {
        assert!(
            catalogued.contains(&(file.sha256, file.path)),
            "{}",
            file.path
        );
    }
    let dir = std::env::temp_dir().join(format!("h3-harvest-edition-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), "abc").unwrap();
    let pinned = |path, sha256| [Pinned { path, sha256 }];
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(check(&dir, &pinned("a.txt", abc)), Ok(()));
    let err = check(&dir, &pinned("a.txt", "0")).unwrap_err();
    assert!(err.contains("not ERA 2.304 with WoG 3.9.20's"), "{err}");
    let err = check(&dir, &pinned("b.txt", abc)).unwrap_err();
    assert!(err.contains("b.txt: "), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_committed_pack_is_wogs_creatures_on_sod() {
    let head = format!("\n[pack]\nid = \"{ID}\"\nversion = \"{VERSION}\"\ndepends = [\"sod\"]\n");
    assert!(CORE.contains(&head));
    let own = numbers(ID, CORE, "creature");
    assert_eq!(own.len(), 25);
    let left_out = |id: &usize| {
        COMMANDERS.contains(id) || COMMANDER_COPIES.contains(id) || (160..=163).contains(id)
    };
    let kept: Vec<u16> = (150..=196_usize)
        .filter(|id| !left_out(id))
        .map(|id| u16::try_from(id).unwrap())
        .collect();
    assert_eq!(own.keys().copied().collect::<Vec<_>>(), kept);
    // SoD's numbers below them: 150 less the four unused (122, 124, 126 and 128).
    let sod = sod_numbers("creature");
    assert_eq!((sod.len(), sod[&14].as_str()), (146, "base:centaur"));

    let mut packs: Vec<(&str, &str)> = BELOW.iter().map(|(_, p)| *p).collect();
    let plain = h3_pack_battle::compile(&packs, "base:faithful").unwrap();
    packs.push((CORE, BATTLE));
    let rules = h3_pack_battle::compile(&packs, "base:faithful").unwrap();
    let (core, plain) = (rules.core(), plain.core());
    assert_eq!(core.creature_count(), plain.creature_count() + own.len());
    assert_ne!(core.content_hash(), plain.content_hash());
    let info = |key: &str| core.creature(core.creature_by_key(key).unwrap()).unwrap();
    // No creature of WoG's is above level 7, and the plugin's flags are in.
    assert!(own.values().all(|key| info(key).level <= 7));
    for (key, flag) in [
        ("wog:war_zealot", CreatureFlag::StrikesTwice),
        ("wog:gorynych", CreatureFlag::King1),
    ] {
        assert!(info(key).flags.contains(flag), "{key}");
    }
    for key in ["wog:ghost", "wog:fire_messenger", "wog:water_messenger"] {
        assert!(!info(key).flags.contains(CreatureFlag::FireImmune), "{key}");
    }
    assert!(
        info("wog:sacred_phoenix")
            .flags
            .contains(CreatureFlag::FireImmune)
    );
    let castle = core.faction_by_key(FACTIONS[0]);
    assert_eq!(info("wog:supreme_archangel").faction, castle);
}

/// Every artifact of WoG's can come out of the random draws and be sold (E35 decision 24); the four
/// costs WoG names nowhere are the middle ones of SoD's artifacts of the class.
#[test]
fn wogs_artifacts_are_in_the_random_draws() {
    let own = numbers(ID, CORE, "artifact");
    assert_eq!(own.len(), 18);
    assert_eq!(sod_numbers("artifact").len(), 141);
    let packs = BELOW.iter().map(|(_, p)| *p).chain([(CORE, BATTLE)]);
    let rules = h3_pack_battle::compile(&packs.collect::<Vec<_>>(), "base:faithful").unwrap();
    let core = rules.core();
    let (wogs, sods): (Vec<_>, Vec<_>) =
        (core.artifacts().iter()).partition(|a| a.key.pack() == ID);
    assert_eq!(wogs.len(), own.len());
    for a in &wogs {
        assert_ne!(a.class, ArtifactClass::Special, "{}", a.name);
        assert!(matches!(a.cost[..], [(_, 1..)]), "{}", a.name);
    }
    let middle = |class: ArtifactClass| {
        let single = sods
            .iter()
            .filter(|a| a.class == class && !a.is_combination());
        let mut costs: Vec<u32> = single.map(|a| a.cost[0].1).collect();
        costs.sort_unstable();
        costs[costs.len() / 2]
    };
    assert_eq!(IN_THE_DRAWS[0].2, middle(ArtifactClass::Relic));
    assert_eq!(IN_THE_DRAWS[3].2, middle(ArtifactClass::Treasure));
}

/// No creature of the pack is left out of the random monsters and the Refugee Camps (E35 decision
/// 27), and each has what those need: a level, the counts of a group on the map, a week's growth, a
/// price.
#[test]
fn wogs_creatures_are_in_the_random_draws() {
    let adventure: toml::Table = toml::from_str(ADVENTURE).unwrap();
    assert!(!adventure.contains_key("not_random_monsters"));
    let packs = BELOW.iter().map(|(_, p)| *p).chain([(CORE, BATTLE)]);
    let rules = h3_pack_battle::compile(&packs.collect::<Vec<_>>(), "base:faithful").unwrap();
    let core = rules.core();
    let own = numbers(ID, CORE, "creature");
    assert_eq!(own.len(), 25);
    for key in own.values() {
        let c = core.creature(core.creature_by_key(key).unwrap()).unwrap();
        let [low, high] = c.adventure_count;
        assert!((1..=7).contains(&c.level), "{key}");
        assert!(0 < low && low <= high && c.growth > 0, "{key}");
        assert!(c.cost.iter().any(|(_, n)| *n > 0), "{key}");
    }
}

#[test]
fn the_plugin_changes_each_record_once() {
    let creatures: BTreeSet<u16> = PLUGIN_FLAGS.iter().map(|c| c.creature).collect();
    assert_eq!(creatures.len(), PLUGIN_FLAGS.len());
    assert!(creatures.iter().all(|id| (150..197).contains(id)));
    assert!(FLAG_ABILITIES.iter().all(|(bit, _)| bit.count_ones() == 1));
}
