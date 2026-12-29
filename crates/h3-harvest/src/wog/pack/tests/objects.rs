//! The map's part of the `wog` pack on synthetic tables, and the committed `adventure.toml`.

use std::collections::{BTreeMap, BTreeSet};

use h3_formats::exe::build_test_image;

use super::super::super::objects::{
    self, BANK_CODE_VA, BANK_COUNT, BANK_GUARDS_VA, BANK_REWARDS_VA, Bank, CHEST, DWELLING_COUNT,
    DWELLING_TARGET, DWELLINGS_VA, EIGHTH_VA, FIRST_DWELLING, GUARD_STACKS, Numbers, OWN,
    SOD_BANK_COUNT, SOD_BANK_GUARDS_VA, SOD_BANK_REWARDS_VA, SPECIALTIES_VA, SPECIALTY_KIND,
    SPECIALTY_WORDS, Tables,
};
use super::*;

/// The committed file of the context `wog`.
const WOG: &str = include_str!("../../../../../../packs/wog/wog.toml");
/// SoD's own map, as the `base` pack has it.
const BASE: &str = include_str!("../../../../../../packs/base/adventure.toml");
/// The creatures of the 21 dwellings: the 8th level's, then the others.
const DWELLERS: [u16; DWELLING_COUNT] = [
    150, 151, 152, 153, 154, 155, 156, 157, 158, 171, 170, 168, 172, 164, 169, 173, 192, 193, 194,
    195, 196,
];
const NONE: u32 = u32::MAX;

/// A mask of 48 cells, `bit` in the given ones and the other bit elsewhere.
fn mask(bit: char, cells: &[usize]) -> String {
    let other = if bit == '0' { '1' } else { '0' };
    let cell = |i| if cells.contains(&i) { bit } else { other };
    (0..48).map(cell).collect()
}

/// A template of `class` and `subclass`: two cells blocked, or `more` of them, the second visited.
fn template(class: u32, subclass: usize, more: &[usize]) -> Vec<String> {
    let (passable, visitable) = (mask('0', &[&[0, 1], more].concat()), mask('1', &[1]));
    vec![format!(
        "a.def {passable} {visitable} 111111111 011111111 {class} {subclass} 0 0"
    )]
}

/// A row of a banks' table: chance, a count of guards, the upgrade, the counts of the other three
/// stacks, gold, the reward's creatures, treasures.
fn bank_row(name: &str, numbers: [&str; 9]) -> Vec<String> {
    let [chance, first, upgrade, a, b, c, gold, creatures, treasures] = numbers;
    let mut row = vec![String::new(); 26];
    for (column, cell) in [
        (0, name),
        (2, chance),
        (3, first),
        (4, "Guards"),
        (5, upgrade),
        (6, a),
        (8, b),
        (10, c),
        (12, "9999"),
        (14, "2"),
        (19, gold),
        (20, creatures),
        (22, treasures),
    ] {
        cell.clone_into(&mut row[column]);
    }
    row
}

/// `count` banks of four levels under two rows of heads: 20 of a guard, half of them upgraded, for
/// 2 mercury and 500 gold, but for the banks `odd` changes.
fn bank_table(count: usize, odd: impl Fn(usize) -> Option<[&'static str; 9]>) -> TextTable {
    let usual = ["25%", "20", "50%", "0", "", "0", "500", "0", "0"];
    let rows = (0..count).flat_map(|bank| {
        let row = odd(bank).unwrap_or(usual);
        (0..4).map(move |level| match level {
            0 => bank_row(&format!("Bank {bank}"), row),
            _ => bank_row(" ", row),
        })
    });
    TextTable {
        records: [vec![String::new()], vec!["Adventure Object".to_owned()]]
            .into_iter()
            .chain(rows)
            .collect(),
    }
}

/// The banks 5 (of SoD's, changed), 13 (four stacks for an Emissary) and 17 (a creature given).
pub(super) fn tables() -> Tables {
    let banks = bank_table(BANK_COUNT, |bank| match bank {
        5 => Some(["25%", "10", "0", "0", "0", "0", "4000", "0", "1"]),
        13 => Some(["25%", "10", "", "11", "12", "13", "0", "1", "0"]),
        17 => Some(["25%", "10", "0%", "0", "0", "0", "0", "3", "0"]),
        _ => None,
    });
    let lairs = (0..=100).map(|n| vec![format!("Lair {n}")]);
    let guards = (150..159).flat_map(|top| {
        let row = |cells: [String; 4]| {
            let [head, none, some, last] = cells;
            let mut row = vec![head, none.clone(), some, none];
            row.extend([last, "-1".into(), "-1".into(), " -1 ".into()]);
            row
        };
        let creatures = row(["Type".into(), "-1".into(), format!("{top}"), "13".into()]);
        let mut counts = row(["Num".into(), "0".into(), "1".into(), "2".into()]);
        for cell in &mut counts[5..] {
            "0".clone_into(cell);
        }
        [creatures, counts]
    });
    let own = OWN.iter().flat_map(|o| {
        let subclasses = o.subclasses.iter();
        subclasses.map(|subclass| template(o.class, *subclass, &[]))
    });
    let templates = (80..=100)
        .map(|n| template(17, n, &[9]))
        .chain((8..=15).map(|n| template(45, n, &[])))
        .chain(own)
        // The last template of a subclass counts; a line of another shape does not.
        .chain([template(17, 80, &[10]), vec!["1592".into()], vec![]])
        .chain([vec!["a.def 1 0 1 1 many 80 0 0".into()]]);
    let bank = |guards: &[u16], reward| Bank {
        guards: guards.to_vec(),
        reward,
    };
    Tables {
        banks,
        sod_banks: bank_table(SOD_BANK_COUNT, |_| None),
        dwellings: TextTable {
            records: lairs.collect(),
        },
        guards: TextTable {
            records: std::iter::once(vec![String::new()]).chain(guards).collect(),
        },
        templates: TextTable {
            records: templates.collect(),
        },
        numbers: Numbers {
            dwellings: DWELLERS.to_vec(),
            banks: (0..BANK_COUNT)
                .map(|n| match n {
                    13 => bank(&[164; 4], Some(160)),
                    17 => bank(&[62], Some(63)),
                    _ => bank(&[38], None),
                })
                .collect(),
            eighth: (150..159).zip([13, 27]).map(|(a, b)| [a, b]).collect(),
            specialties: vec![(79, "darkness"), (91, "any_town")],
        },
    }
}

#[test]
fn the_pack_holds_wogs_map() {
    let pack = harvest(&inputs()).unwrap();
    let head = "# GENERATED by h3-harvest";
    assert!(pack.adventure.starts_with(head));
    assert!(pack.adventure.contains("\nnot_random_monsters = ["));
    let level = "{ chance = 25, guards = [{ creature = \"base:naga\", count = 20 }], upgrade = 50, \
                 resources = { \"base:mercury\" = 2, \"base:gold\" = 500 } },\n";
    for entry in [
        // A dwelling with its subclass's last template, and one that is more than SoD's.
        "\n# original class 17 subclass 80\n[[object_type]]\n\
         # not built yet (WOG-STUB-5): its guards and its creature a week for the town (wog.toml)\n\
         id = \"lair_80\"\nname = \"Lair 80\"\nvisit = \"enter\"\nfrom_above = false\n\
         dwelling = { creatures = [\"wog:beast_150\"], blocked = [[0, 0], [1, 0], [2, 1]], \
         visitable = [[1, 0]] }\n",
        "\n# original class 17 subclass 96\n[[object_type]]\nid = \"lair_96\"\n",
        // SoD's bank that WoG changes, whole.
        "[[object_type_override]]\ntarget = \"base:naga_bank\"\n\n[object_type_override.bank]\n\
         question = \"attack\"\nlevels = [\n    { chance = 25, guards = [{ creature = \
         \"base:naga\", count = 10 }], resources = { \"base:mercury\" = 2, \"base:gold\" = 4000 }, \
         artifacts = { treasure = 1 } },\n",
        // WoG's own: a plain one, an Emissary's without the reward, one with a creature.
        &format!(
            "\n# original class 16 subclass 11\n[[object_type]]\nid = \"bank_11\"\nname = \"Bank 11\"\n\
             visit = \"enter\"\nfrom_above = false\n\n[object_type.bank]\nquestion = \"attack\"\n\
             levels = [\n    {level}    {level}    {level}    {level}]\n"
        ),
        "id = \"bank_13\"\n",
        "{ creature = \"wog:beast_164\", count = 12 }, { creature = \"wog:beast_164\", count = 13 }], \
         resources = { \"base:mercury\" = 2 } },\n",
        "resources = { \"base:mercury\" = 2 }, creature = { creature = \"base:vampire_lord\", \
         count = 3 } },\n",
        "\n# original class 45 subclass 15\n[[object_type]]\nid = \"monolith_two_way_15\"\n\
         name = \"Monolith Two Way 15\"\nvisit = \"enter\"\nfrom_above = false\n\
         monolith = { channel = 15, way = \"two_way\" }\n",
        "\n# original class 63 subclasses 10 to 13; WoGify option 141\n[[object_type]]\n\
         id = \"sphinx\"\nname = \"Sphinx\"\nvisit = \"enter\"\nfrom_above = false\nempty = {}\n",
        "id = \"opal_of_magic\"\nname = \"Opal of Magic\"\nvisit = \"neighbour\"\nfrom_above = true\n",
    ] {
        assert!(
            pack.adventure.contains(entry),
            "{entry}\n{}",
            pack.adventure
        );
    }
    for entry in [
        "\n[[map_object]]\nobject = \"venus_blessing\"  # original class 63 subclass 2\noption = 17\n\
         blocked = [[0, 0], [1, 0]]\nvisitable = [[1, 0]]\n",
        "\n[[eighth_level]]\ncreature = \"wog:beast_151\"  # original id 151\ndwelling = \"lair_81\"\n\
         offered_with = \"base:gold_dragon\"\nguards = [\n    { place = 2, creature = \
         \"wog:beast_151\", count = 1 },\n    { place = 4, creature = \"base:archangel\", count = 2 },\n]\n",
        "\n[[specialty]]\nhero = \"base:nagash\"  # original id 79\nkind = \"darkness\"\n",
    ] {
        assert!(pack.wog.contains(entry), "{entry}");
    }
    let report = pack.report.join("\n");
    for line in [
        "dwelling `lair_93`: its creature goes round the four Messengers",
        "dwelling `lair_95`: it grows every day",
        "creature bank `bank_13`: the Emissary it gives, not harvested (WOG-STUB-5)",
        "object `sphinx`: what its option makes of it, not harvested (WOG-STUB-6)",
        "hero `base:jeddite`: the specialty `any_town`, not played (WOG-STUB-7)",
    ] {
        assert!(report.contains(line), "{line}\n{report}");
    }
    assert!(!report.contains("bank_17"));
}

#[test]
fn map_tables_unlike_the_oracles_are_refused() {
    let refused = |change: &dyn Fn(&mut Tables), why: &str| {
        let mut inputs = inputs();
        change(&mut inputs.objects);
        assert_eq!(harvest(&inputs).unwrap_err(), why);
    };
    let set = |table: &mut TextTable, row: usize, column: usize, cell: &str| {
        table.records[row][column] = cell.into();
    };
    refused(
        &|t| t.dwellings.records.truncate(90),
        "zcrgn1.txt: no dwelling 90",
    );
    refused(
        &|t| set(&mut t.dwellings, 90, 0, " "),
        "zcrgn1.txt: no dwelling 90",
    );
    refused(
        &|t| t.templates.records.truncate(3),
        "the dwelling 83 `Lair 83`: zobjcts.txt: no template of class 17, 83",
    );
    refused(
        &|t| t.numbers.dwellings[4] = 160,
        "the dwelling 84 `Lair 84`: the creature 160 is in no pack",
    );
    refused(
        &|t| t.templates.records.retain(|r| r != &template(45, 9, &[])),
        "zobjcts.txt: no template of class 45, 9",
    );
    refused(
        &|t| t.templates.records.push(template(63, 12, &[2])),
        "zobjcts.txt: `Sphinx`: 10 and 12 have two footprints",
    );
    refused(
        &|t| t.banks.records.truncate(2 + 4 * 12),
        "zcrbank.txt: no creature bank 12",
    );
    refused(
        &|t| t.sod_banks.records.truncate(9),
        "CRBANKS.TXT: no creature bank 1",
    );
    refused(
        &|t| set(&mut t.banks, 3, 19, "much"),
        "zcrbank.txt: creature bank 0 `Bank 0`: column 19 is `much`",
    );
    // Row 30 is a level of SoD's Shipwreck, 47 one of WoG's bank 11.
    refused(
        &|t| set(&mut t.banks, 30, 19, "1"),
        "zcrbank.txt: SoD's creature bank 7 `Bank 7`: changed, but of a class of its own",
    );
    refused(
        &|t| set(&mut t.banks, 47, 6, "5"),
        "zcrbank.txt: creature bank 11 `Bank 11`: 5 guards of no creature",
    );
    refused(
        &|t| set(&mut t.banks, 47, 20, "5"),
        "zcrbank.txt: creature bank 11 `Bank 11`: 5 of no creature to give",
    );
    refused(
        &|t| t.numbers.banks[5].guards = vec![160],
        "zcrbank.txt: SoD's creature bank 5 `Bank 5`: the creature 160 is in no pack",
    );
    refused(
        &|t| t.numbers.eighth[1][0] = 14,
        "h3era.exe: no dwelling of the creature 14",
    );
    refused(
        &|t| set(&mut t.guards, 1, 2, "one"),
        "zdwell8.txt: town 0: [\"-1\", \"one\", \"-1\", \"13\", \"-1\", \"-1\", \" -1 \"]",
    );
    refused(&|t| t.guards.records.truncate(3), "zdwell8.txt: town 1: []");
    refused(
        &|t| set(&mut t.guards, 2, 2, "0"),
        "zdwell8.txt: town 0: (150, 0)",
    );
    refused(
        &|t| t.numbers.specialties[0].0 = 200,
        "the hero 200 is in no pack",
    );
}

/// An image of one section, from the test image's first address to past WoG's last table, with the
/// words at their addresses.
fn image(words: &BTreeMap<u32, Vec<u32>>, code: &[u8]) -> Vec<u8> {
    let last = SPECIALTIES_VA + 4 * u32::try_from(2 * SPECIALTY_WORDS).unwrap();
    let mut payload = vec![0_u8; (last - 0x40_1000) as usize];
    let mut put = |va: u32, bytes: &[u8]| {
        let at = (va - 0x40_1000) as usize;
        payload[at..at + bytes.len()].copy_from_slice(bytes);
    };
    for (va, words) in words {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        put(*va, &bytes);
    }
    put(BANK_CODE_VA, code);
    build_test_image(0, &payload)
}

/// `mov dword ptr [va], word`.
fn store(va: u32, word: u32) -> Vec<u8> {
    [&[0xC7, 0x05][..], &va.to_le_bytes(), &word.to_le_bytes()].concat()
}

#[test]
fn the_maps_numbers_are_read_from_the_executable() {
    let mut words = BTreeMap::new();
    let patches = (DWELLING_TARGET..).step_by(4).zip(DWELLERS);
    let patches = patches.flat_map(|(target, creature)| [target, u32::from(creature), 4]);
    words.insert(DWELLINGS_VA, patches.collect());
    let guards = (0..11).flat_map(|n| [n, NONE, 0, 0, 0]);
    words.insert(SOD_BANK_GUARDS_VA, guards.collect());
    words.insert(SOD_BANK_REWARDS_VA, [vec![NONE; 10], vec![12]].concat());
    let pairs = (150..159).flat_map(|top| [top, top - 137]);
    words.insert(EIGHTH_VA, pairs.chain([NONE]).collect());
    let mut specialties = vec![0; 2 * SPECIALTY_WORDS];
    for (record, hero, number) in [(0, 79, 1), (SPECIALTY_WORDS, 91, 2)] {
        specialties[record] = hero;
        specialties[record + SPECIALTY_KIND] = 8;
        specialties[record + SPECIALTY_KIND + 1] = number;
    }
    words.insert(SPECIALTIES_VA, specialties);
    let stacks = u32::try_from(GUARD_STACKS).unwrap();
    let code = |banks: std::ops::Range<u32>| -> Vec<u8> {
        let mut code = Vec::new();
        for bank in banks {
            let at = BANK_GUARDS_VA + 4 * stacks * bank;
            code.extend(store(at, 100 + bank));
            code.extend(store(at + 4, NONE));
            if bank == 13 {
                code.extend(store(BANK_REWARDS_VA + 4 * bank, 160));
            }
        }
        code
    };
    let numbers = objects::numbers(&image(&words, &code(11..21))).unwrap();
    assert_eq!(numbers.dwellings, DWELLERS);
    let bank = |guard, reward| Bank {
        guards: vec![guard],
        reward,
    };
    assert_eq!(numbers.banks.len(), BANK_COUNT);
    assert_eq!(numbers.banks[3], bank(3, None));
    assert_eq!(numbers.banks[10], bank(10, Some(12)));
    assert_eq!(numbers.banks[13], bank(113, Some(160)));
    assert_eq!(numbers.banks[20], bank(120, None));
    assert_eq!(numbers.eighth[8], [158, 21]);
    assert_eq!(numbers.specialties, [(79, "darkness"), (91, "any_town")]);

    let refused = |va: u32, at: usize, word: u32, why: &str| {
        let mut words = words.clone();
        words.get_mut(&va).unwrap()[at] = word;
        let err = objects::numbers(&image(&words, &code(11..21))).unwrap_err();
        assert_eq!(err, format!("h3era.exe: {why}"));
    };
    refused(DWELLINGS_VA, 3, 7, "no dwelling is written at 0x8031cc");
    refused(DWELLINGS_VA, 5, 1, "no dwelling is written at 0x8031cc");
    refused(DWELLINGS_VA, 4, NONE, "a dwelling's creature is 0xffffffff");
    refused(SOD_BANK_GUARDS_VA, 5, 0x1_0000, "a bank's guard is 0x10000");
    refused(
        SOD_BANK_REWARDS_VA,
        5,
        0x1_0000,
        "a bank's reward is 0x10000",
    );
    refused(EIGHTH_VA, 18, 1, "more than 9 creatures of the 8th level");
    refused(
        EIGHTH_VA,
        2,
        NONE,
        "a creature of the 8th level is 0xffffffff",
    );
    refused(SPECIALTIES_VA, SPECIALTY_KIND, 5, "a specialty 5, 1");
    refused(SPECIALTIES_VA, SPECIALTY_KIND + 1, 3, "a specialty 8, 3");
    refused(SPECIALTIES_VA, 0, 0x1_0000, "a specialty's hero is 0x10000");
    let err = objects::numbers(&image(&words, &code(11..20))).unwrap_err();
    assert_eq!(
        err,
        "h3era.exe: no guards of a bank are written at 0x7013e7"
    );
    let whole = image(&words, &code(11..21));
    let cut = &whole[..whole.len() - 4];
    let err = objects::numbers(cut).unwrap_err();
    assert_eq!(err, "h3era.exe: the specialties are not there");
    let err = objects::numbers(b"no image").unwrap_err();
    assert!(err.starts_with("h3era.exe: "), "{err}");
}

/// The committed map: every number of WoG's own once, each object with the footprint and the
/// dwelling `wog.toml` has for it.
#[test]
fn the_committed_map_has_wogs_objects() {
    // A chest of WoG's is SoD's until its option is built.
    let sod: toml::Table = toml::from_str(BASE).unwrap();
    let types = sod["object_type"].as_array().unwrap().iter();
    let mut chest = types
        .filter(|t| t["id"].as_str() == Some("treasure_chest"))
        .map(|t| t.as_table().unwrap().clone())
        .next()
        .unwrap();
    chest.retain(|key, _| !["id", "name"].contains(&key));
    chest["chest"]["resource"] = "base:gold".into();
    assert_eq!(toml::from_str::<toml::Table>(CHEST).unwrap(), chest);

    let numbers = |class: u32| -> Vec<String> {
        let head = format!("# original class {class} ");
        let lines = ADVENTURE.lines().filter_map(|l| l.strip_prefix(&head));
        lines.map(str::to_owned).collect()
    };
    let dwellings = (FIRST_DWELLING..).take(DWELLING_COUNT);
    let subclasses = |range: std::ops::Range<usize>| -> Vec<String> {
        range.map(|n| format!("subclass {n}")).collect()
    };
    let dwellings: Vec<String> = dwellings.map(|n| format!("subclass {n}")).collect();
    assert_eq!(numbers(17), dwellings);
    assert_eq!(numbers(16), subclasses(SOD_BANK_COUNT..BANK_COUNT));
    assert_eq!(numbers(45), subclasses(8..16));
    assert_eq!(numbers(63).len() + numbers(101).len(), OWN.len());

    let adventure: toml::Table = toml::from_str(ADVENTURE).unwrap();
    let wog: toml::Table = toml::from_str(WOG).unwrap();
    let texts = |file: &toml::Table, table: &str, key: &str| -> Vec<String> {
        let entries = file[table].as_array().unwrap().iter();
        entries
            .map(|e| e[key].as_str().unwrap().to_owned())
            .collect()
    };
    let ids = texts(&adventure, "object_type", "id");
    let distinct: BTreeSet<&String> = ids.iter().collect();
    assert_eq!(distinct.len(), ids.len());
    assert_eq!(ids.len(), DWELLING_COUNT + 10 + 8 + OWN.len());
    let own = texts(&wog, "map_object", "object");
    assert_eq!(own, ids[ids.len() - OWN.len()..]);
    let eighth = texts(&wog, "eighth_level", "dwelling");
    assert_eq!(eighth, ids[..9]);
    assert_eq!(
        texts(&wog, "specialty", "hero"),
        ["base:nagash", "base:jeddite"]
    );
    let changed = texts(&adventure, "object_type_override", "target");
    assert_eq!(changed, ["base:naga_bank"]);
}
