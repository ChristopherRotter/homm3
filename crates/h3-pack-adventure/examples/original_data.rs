//! `h3-pack-adventure`'s check against the original data (`cargo xtask verify
//! --with-original-data`; E08 T93a): compiles the original packs (RoE to SoD) and checks their
//! dwellings against the installation's text tables and executable. Each dwelling type is matched
//! to its original class and subclass by name (class 17 subclass `s` is `CrGen1.txt`'s row `s`,
//! class 20 `CrGen4.txt`'s; the duplicate name in pack order), and each row must have its type and
//! each type its row. Their footprints must be the class and subclass's last template in
//! `Objects.txt`, converted as the map import converts them (blocked: the passability's `0`s;
//! visitable: the visitability's `1`s; bit = character index); their creatures the executable's
//! (`dwelling_creatures` for class 17, `dwelling4_creatures` for class 20, through the core packs'
//! original creature ids). And the random dwellings' tables must equal the original's derivation
//! (design note `docs/epics/E08-design.md` §2; survey `docs/rules/surveys/E08-dwellings.md` §3.2
//! steps 3–4): a faction's level is the dwelling of its town's unupgraded creature of that level,
//! the Golem Factory for the Stone Golem and otherwise the last class-17 subclass that offers it.
//! Since E08 T103a the teleporters (design note §3; survey `docs/rules/surveys/E08-teleporters.md`
//! §1, §2): each monolith subclass of classes 43 to 45 that SoD's `Objects.txt` lists has exactly
//! one monolith type of its way with the subclass as its channel, in `base` when AB's
//! `Objects.txt` lists it too and in `sod` otherwise, named `ObjNames.txt`'s row with the
//! channel; classes 103 and 111 their one base type each, named by their rows; each teleporter
//! type entered and visited from above as the executable's class lists say
//! (`object_classes_not_entered`, `object_classes_from_above`). Since E08 T113a the garrisons and
//! the bonus visitables (increment 12's design note §1 to §3; survey
//! `docs/rules/surveys/E08-garrisons-bonuses.md` §1, §2, §10.2): each subclass of classes 33 and
//! 219 and of the fifteen bonus classes that SoD's `Objects.txt` lists, listed by AB's too, has
//! exactly one type of its kind (a garrison anti-magic for subclass 1; 33's and the fifteen's in
//! `base`, 219's in `ab`), named `ObjNames.txt`'s row, entered and visited from above as the class
//! lists say; the Stables' points `movement.txt`'s Stables row; and the types with a kind mark
//! exactly the twelve bonus classes' and increment 7's fourteen that the original's
//! `kinds_visited` holds. Since E08 T123a the creature banks (increment 13's design note §2;
//! survey `docs/rules/surveys/E08-banks.md` §1, §2, §4, §5): each of the original's eleven kinds
//! (class 16's subclasses 0 to 6, then 85, 24, 84 and 25) has exactly one bank type in `base`,
//! named its first `CrBanks.txt` record's column 0, and no other bank type exists; its levels equal
//! the kind's four records (the chance, the guards by the four count columns with the creatures of
//! `bank_guard_creatures` by position, a count of 0 no stack; the upgrade chance; the seven
//! resources; the reward's count with `bank_reward_creatures`' creature, 0 none; the four artifact
//! counts); it is entered and visited from above as the class lists say; a search exactly for 24,
//! 84 and 85 (with a looted bonus exactly then), on the deck exactly for 24 and 85, from the coast
//! exactly for 85. Since E08 T132a2 the trades and services (increment 14's design note §6; survey
//! `docs/rules/surveys/E08-trades.md` §1, §4, §13): the seven classes (2, 7, 35, 99, 106, 213 and
//! 221) have their types of their kinds, and no other type has one of the four kinds, each
//! entered and visited from above as the class lists say; the market's values and factors equal
//! the executable's tables (`resource_values`, `resource_values_artifacts` and the three factor
//! tables' binary32 bit patterns at counts 1 to 10); the Hill Fort's percents its gold factors;
//! every creature with an upgrade in the packs is a town's unupgraded creature and its first
//! upgrade the town table's upgraded one (`creature_is_unupgraded`, `creature_upgrade`); the Altar
//! and the Hill Fort set the kind mark (check 6). Since E12 T9 the scenery (E12's increment 1
//! design note §8; ADV-OBJ-012): the original packs' `scenery` classes equal the executable's
//! decoration classes (`object_classes_decoration`, 95 `i32`s), none named twice there. Since E12
//! T34a the flat types (E12 decision 74; ADV-INF-010): every typed class and subclass with a flat
//! template in SoD's `Objects.txt` (its last column) outside the decorations is one of
//! [`FLAT_TYPES`], each of whose templates is flat unless its class is a decoration (the hole), and
//! the original packs' flat types are exactly [`FLAT_TYPES`]' types. Since E31 T7d the hero
//! classes' aggression (CPU-SIM-014): each class of the original packs has `HCTRAITS.TXT`'s
//! column Aggression of the row of its name, in hundredths, and each row its class. Fails with the
//! mismatches of the first check that has any.
//!
//! `cargo run -p h3-pack-adventure --example original_data -- original-data/install`
//!
//! The text tables are read from `<install>/../extracted/H3ab_bmp` (AB's; `CrBanks.txt` is the same
//! file in both) and, for the teleporters and the hero classes, `<install>/../extracted/H3bitmap` (SoD's). The installation copy is only read.
//! Without its files the check is skipped with a note.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_adventure::{
    AdventureRuleset, BankLevel, BankQuestion, MonolithWay, ObjectKind, ObjectType, ObjectTypeId,
    Visit,
};
use h3_content::{CreatureTypeId, HeroClassId, ResourceId, Ruleset};
use h3_pack_adventure::{ORIGINAL_PACKS, compile};

/// The executable's table of class 17's creatures, by subclass (its virtual address).
const DWELLING_CREATURES: u32 = 0x0063_D570;
/// The executable's table of class 20's four creatures, by subclass.
const DWELLING4_CREATURES: u32 = 0x0067_7938;
/// The executable's table of the towns' creatures, `faction × 14 + level` (0 to 6 unupgraded).
const TOWN_CREATURES: u32 = 0x0067_47B4;
/// The executable's factions in order, as core keys.
const FACTIONS: [&str; 9] = [
    "base:castle",
    "base:rampart",
    "base:tower",
    "base:inferno",
    "base:necropolis",
    "base:dungeon",
    "base:stronghold",
    "base:fortress",
    "ab:conflux",
];
/// The original Stone Golem, whose dwelling is class 20 subclass 1.
const STONE_GOLEM: i32 = 32;
/// The class-17 subclasses the derivation never yields.
const NEVER: [u32; 5] = [7, 13, 16, 47, 51];
/// The executable's 42 classes (u32) a hero visits from the neighbouring tile without entering.
const OBJECT_CLASSES_NOT_ENTERED: u32 = 0x0063_AA58;
/// The executable's 42 classes (u32) whose objects may be entered from above.
const OBJECT_CLASSES_FROM_ABOVE: u32 = 0x0063_AB00;
/// The typed classes and subclasses whose pictures lie flat (E12 T34a, decision 74) with their
/// types, the map import's (`h3_map`'s `codes::object_type`): the special grounds, the Ore Pit and
/// the Gem Pond, the Whirlpool and the hole.
const FLAT_TYPES: [(u32, u32, &str); 16] = [
    (21, 0, "base:cursed_ground"),
    (46, 0, "base:magic_plains"),
    (53, 2, "base:ore_pit"),
    (53, 5, "base:gem_pond"),
    (111, 0, "base:whirlpool"),
    (124, 0, "base:hole"),
    (222, 0, "sod:clover_field"),
    (223, 0, "sod:cursed_ground"),
    (224, 0, "sod:evil_fog"),
    (225, 0, "sod:favorable_winds"),
    (226, 0, "sod:fiery_fields"),
    (227, 0, "sod:holy_ground"),
    (228, 0, "sod:lucid_pools"),
    (229, 0, "sod:magic_clouds"),
    (230, 0, "sod:magic_plains"),
    (231, 0, "sod:rocklands"),
];

/// The executable's 95 classes (u32) whose settings get the decoration flag +0xC
/// (`object_classes_decoration`, set by `object_settings_init` 0x41B500; E12 T9).
const OBJECT_CLASSES_DECORATION: u32 = 0x0063_A854;
/// The number of classes in [`OBJECT_CLASSES_DECORATION`].
const DECORATION_CLASSES: usize = 95;
/// The monoliths' classes, their ways and their types' key prefixes (E08 T103a).
const MONOLITHS: [(u32, MonolithWay, &str); 3] = [
    (43, MonolithWay::Entrance, "monolith_entrance"),
    (44, MonolithWay::Exit, "monolith_exit"),
    (45, MonolithWay::TwoWay, "monolith_two_way"),
];

/// The fifteen bonus visitables' classes, their base types' keys and whether a visit sets the
/// team's kind mark (E08 T113a; survey `E08-garrisons-bonuses.md` §10.2's k).
const BONUS_CLASSES: [(u32, &str, bool); 15] = [
    (11, "buoy", true),
    (14, "swan_pond", true),
    (28, "faerie_ring", true),
    (30, "fountain_of_fortune", false),
    (31, "fountain_of_youth", true),
    (38, "idol_of_fortune", true),
    (48, "magic_spring", true),
    (49, "magic_well", true),
    (52, "mermaids", true),
    (56, "oasis", true),
    (64, "rally_flag", true),
    (92, "sirens", false),
    (94, "stables", false),
    (96, "temple", true),
    (110, "watering_hole", true),
];
/// Increment 7's base types whose visit sets the team's kind mark, by class (E08 T113a, increment
/// 12's design note §3: `kinds_visited` game +0x4E344 + k, `docs/exe/structs.toml`).
const KIND_MARKED: [(u32, &str); 14] = [
    (23, "marletto_tower"),
    (32, "garden_of_revelation"),
    (41, "library_of_enlightenment"),
    (47, "school_of_magic"),
    (51, "mercenary_camp"),
    (61, "star_axis"),
    (88, "shrine_of_magic_incantation"),
    (89, "shrine_of_magic_gesture"),
    (90, "shrine_of_magic_thought"),
    (100, "learning_stone"),
    (102, "tree_of_knowledge"),
    (104, "university"),
    (107, "school_of_war"),
    (113, "witch_hut"),
];

/// The executable's creature bank guards, five `i32`s a kind, −1 ending (E08 T123a).
const BANK_GUARD_CREATURES: u32 = 0x0067_02A0;
/// The executable's creature bank reward creatures, one `i32` a kind, −1 none.
const BANK_REWARD_CREATURES: u32 = 0x0067_037C;
/// The original's eleven bank kinds by class and subclass, in its kinds' order k 0 to 10
/// (`creature_bank_kinds` 0x695038; `setup_map_objects`' cases: 16 by subclass, 85 as 7, 24 as 8,
/// 84 as 9, 25 as 10).
const BANK_KINDS: [Class; 11] = [
    (16, 0),
    (16, 1),
    (16, 2),
    (16, 3),
    (16, 4),
    (16, 5),
    (16, 6),
    (85, 0),
    (24, 0),
    (84, 0),
    (25, 0),
];
/// `CrBanks.txt`'s guard count columns, one per guard slot.
const BANK_GUARD_COLUMNS: [usize; 4] = [3, 6, 8, 10];
/// The executable's market values, seven `u16`s in the original's resource order (E08 T132a2).
const RESOURCE_VALUES: u32 = 0x0068_C482;
/// The executable's artifact purchase values, seven `u16`s.
const RESOURCE_VALUES_ARTIFACTS: u32 = 0x0068_C492;
/// The executable's market factor tables (binary32 by count, index 0 unused): the resources',
/// the artifacts', the creatures'.
const MARKET_RATES: [u32; 3] = [0x0067_8344, 0x0067_8370, 0x0067_839C];
/// The executable's Hill Fort gold factors (binary32 by zero-based creature level).
const HILL_FORT_GOLD_FACTORS: u32 = 0x0063_EB4C;
/// The seven trade classes, their types and kinds (increment 14's design note §1, §3 to §5; 221
/// the snow Trading Post, typed as 99).
const TRADE_CLASSES: [(u32, &str, &str); 7] = [
    (2, "base:altar_of_sacrifice", "altar"),
    (7, "base:black_market", "market"),
    (35, "base:hill_fort", "hill fort"),
    (99, "base:trading_post", "market"),
    (106, "base:war_machine_factory", "factory"),
    (213, "ab:freelancers_guild", "market"),
    (221, "base:trading_post", "market"),
];
/// Increment 14's types whose visit sets the team's kind mark (the original's k 28 and k 14).
const TRADE_KIND_MARKED: [&str; 2] = ["altar_of_sacrifice", "hill_fort"];

/// The resources in the original's order (the record's +0x38, `CrBanks.txt`'s columns 13 to 19).
const RESOURCES: [&str; 7] = [
    "base:wood",
    "base:mercury",
    "base:ore",
    "base:sulfur",
    "base:crystal",
    "base:gems",
    "base:gold",
];

/// An original object class and subclass.
type Class = (u32, u32);

/// Whether a type's kind is the one its class wants (check 6).
type KindTest = Box<dyn Fn(&ObjectKind) -> bool>;

fn main() -> ExitCode {
    let Some(install) = std::env::args().nth(1) else {
        eprintln!("usage: original_data <installation copy>");
        return ExitCode::FAILURE;
    };
    let install = Path::new(&install);
    let texts = install.join("..").join("extracted").join("H3ab_bmp");
    let sod_texts = install.join("..").join("extracted").join("H3bitmap");
    let files = [
        install.join("Heroes3.exe"),
        texts.join("Objects.txt"),
        texts.join("CrGen1.txt"),
        texts.join("CrGen4.txt"),
        sod_texts.join("Objects.txt"),
        sod_texts.join("ObjNames.txt"),
        sod_texts.join("movement.txt"),
        texts.join("CrBanks.txt"),
        sod_texts.join("HCTRAITS.TXT"),
    ];
    if let Some(missing) = files.iter().find(|f| !f.is_file()) {
        println!(
            "h3-pack-adventure: skipped ({} is not there)",
            missing.display()
        );
        return ExitCode::SUCCESS;
    }
    match check(&files) {
        Ok(summary) => {
            println!("h3-pack-adventure: {summary}");
            ExitCode::SUCCESS
        }
        Err(mismatches) => {
            for m in &mismatches {
                eprintln!("h3-pack-adventure: {m}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Runs the checks; the summary, or the first check's mismatches.
fn check(files: &[PathBuf; 9]) -> Result<String, Vec<String>> {
    let read = |path: &PathBuf| {
        std::fs::read(path).map_err(|e| vec![format!("{} does not read: {e}", path.display())])
    };
    let exe = Exe::parse(read(&files[0])?)
        .ok_or_else(|| vec![format!("{} is not a PE32 image", files[0].display())])?;
    let lines = |path: &PathBuf| -> Result<Vec<String>, Vec<String>> {
        let text = String::from_utf8(read(path)?)
            .map_err(|_| vec![format!("{} is not text", path.display())])?;
        Ok(text
            .split('\n')
            .map(|l| l.trim_end_matches('\r').to_owned())
            .collect())
    };
    let objects = lines(&files[1])?;
    let rows = [(17, lines(&files[2])?), (20, lines(&files[3])?)].map(|(class, mut rows)| {
        while rows.last().is_some_and(String::is_empty) {
            rows.pop();
        }
        (class, rows)
    });
    let table = |va: u32, n: usize, what: &str| {
        exe.i32s(va, n)
            .ok_or_else(|| vec![format!("{what} ({va:#x}) is not in the executable's image")])
    };
    let dwelling_creatures = table(DWELLING_CREATURES, rows[0].1.len(), "dwelling_creatures")?;
    let dwelling4_creatures = table(DWELLING4_CREATURES, 4 * rows[1].1.len(), "dwelling4")?;
    let town_creatures = table(TOWN_CREATURES, 14 * FACTIONS.len(), "town_creatures")?;

    let (core, part) = compile(&ORIGINAL_PACKS, "base:faithful")
        .map_err(|e| vec![format!("the original packs do not compile: {e:?}")])?;
    let creatures = original_creatures(&core)?;

    // 1. The types by name.
    let types = part
        .object_types()
        .iter()
        .filter(|t| matches!(t.kind, ObjectKind::Dwelling { .. }))
        .collect::<Vec<_>>();
    let mut by_name = BTreeMap::<&str, Vec<Class>>::new();
    for (class, rows) in &rows {
        for (row, name) in (0..).zip(rows) {
            by_name.entry(name).or_default().push((*class, row));
        }
    }
    let mut mismatches = Vec::new();
    let mut matched = BTreeMap::<Class, &ObjectType>::new();
    for ty in &types {
        match by_name.get_mut(ty.name.as_str()) {
            Some(left) if !left.is_empty() => {
                matched.insert(left.remove(0), ty);
            }
            _ => mismatches.push(format!(
                "the dwelling type {} ({:?}) has no row in CrGen1.txt or CrGen4.txt left",
                ty.key.as_str(),
                ty.name
            )),
        }
    }
    for (name, left) in &by_name {
        for (class, sub) in left {
            mismatches.push(format!(
                "class {class} subclass {sub} ({name:?}) has no dwelling type"
            ));
        }
    }
    done(mismatches)?;

    // 2. The footprints.
    let mut templates = BTreeMap::<Class, (&str, &str)>::new();
    for line in &objects {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        if let [_, passable, visitable, _, _, class, sub, ..] = fields[..]
            && let (Ok(class), Ok(sub)) = (class.parse(), sub.parse())
        {
            templates.insert((class, sub), (passable, visitable));
        }
    }
    let mask = |chars: &str, set: u8| {
        (0..)
            .zip(chars.bytes())
            .filter(|&(_, c)| c == set)
            .fold(0u64, |acc, (i, _)| acc | 1 << i)
    };
    let mut mismatches = Vec::new();
    for (&(class, sub), ty) in &matched {
        let ObjectKind::Dwelling {
            blocked, visitable, ..
        } = &ty.kind
        else {
            unreachable!("only dwellings are matched");
        };
        let Some(&(passable, visits)) = templates.get(&(class, sub)) else {
            mismatches.push(format!(
                "class {class} subclass {sub} ({}) has no template in Objects.txt",
                ty.key.as_str()
            ));
            continue;
        };
        let original = (mask(passable, b'0'), mask(visits, b'1'));
        let pack = (blocked.bits(), visitable.bits());
        if pack != original {
            mismatches.push(format!(
                "class {class} subclass {sub} ({}): blocked, visitable {:#x}, {:#x} in the pack, \
                 {:#x}, {:#x} in Objects.txt",
                ty.key.as_str(),
                pack.0,
                pack.1,
                original.0,
                original.1
            ));
        }
    }
    done(mismatches)?;

    // 3. The creatures.
    let key = |id: i32| match creatures.get(&id) {
        Some(&c) => creature_key(&core, c),
        None => format!("original id {id}"),
    };
    let mut mismatches = Vec::new();
    for (&(class, sub), ty) in &matched {
        let ObjectKind::Dwelling {
            creatures: offered, ..
        } = &ty.kind
        else {
            unreachable!("only dwellings are matched");
        };
        let s = usize::try_from(sub).expect("a row index fits");
        let original = if class == 17 {
            &dwelling_creatures[s..=s]
        } else {
            &dwelling4_creatures[4 * s..4 * s + 4]
        };
        let expected = original
            .iter()
            .map(|id| creatures.get(id).copied())
            .collect::<Option<Vec<_>>>();
        if expected.as_ref() != Some(offered) {
            mismatches.push(format!(
                "class {class} subclass {sub} ({}): creatures {:?} in the pack, {:?} in the \
                 executable",
                ty.key.as_str(),
                offered
                    .iter()
                    .map(|&c| creature_key(&core, c))
                    .collect::<Vec<_>>(),
                original.iter().map(|&id| key(id)).collect::<Vec<_>>()
            ));
        }
    }
    done(mismatches)?;

    // 4. The tables against the original's derivation.
    let mut mismatches = Vec::new();
    let mut outcomes = BTreeSet::<Class>::new();
    for (f, faction) in FACTIONS.iter().enumerate() {
        let Some(id) = core.faction_by_key(faction) else {
            mismatches.push(format!("the core has no faction {faction}"));
            continue;
        };
        let Some(row) = part.random_dwelling(id) else {
            mismatches.push(format!("{faction} has no random dwelling table"));
            continue;
        };
        for (level0, &actual) in row.iter().enumerate() {
            let c = town_creatures[f * 14 + level0];
            let expected = if c == STONE_GOLEM {
                Some((20, 1))
            } else {
                (0..)
                    .zip(&dwelling_creatures)
                    .filter(|&(_, &d)| d == c)
                    .last()
                    .map(|(s, _)| (17, s))
            };
            let Some(expected) = expected else {
                mismatches.push(format!(
                    "{faction} level {}: no dwelling offers {}",
                    level0 + 1,
                    key(c)
                ));
                continue;
            };
            outcomes.insert(expected);
            let actual = type_key(&part, actual);
            let wanted = matched.get(&expected).map(|t| t.key.as_str());
            if wanted != Some(actual.as_str()) {
                mismatches.push(format!(
                    "{faction} level {}: {actual} in the table, class {} subclass {} ({}) by \
                     the derivation",
                    level0 + 1,
                    expected.0,
                    expected.1,
                    wanted.unwrap_or("no type")
                ));
            }
        }
    }
    if outcomes.len() != 63 {
        mismatches.push(format!(
            "the derivation has {} distinct outcomes, not 63",
            outcomes.len()
        ));
    }
    for sub in NEVER {
        if outcomes.contains(&(17, sub)) {
            mismatches.push(format!(
                "class 17 subclass {sub} is an outcome of the derivation"
            ));
        }
    }
    done(mismatches)?;

    // 5. The teleporters (E08 T103a).
    let not_entered = table(OBJECT_CLASSES_NOT_ENTERED, 42, "object_classes_not_entered")?;
    let from_above = table(OBJECT_CLASSES_FROM_ABOVE, 42, "object_classes_from_above")?;
    let names = lines(&files[5])?;
    let sod_objects = lines(&files[4])?;
    let teleporters = teleporters(
        &part,
        [&objects, &sod_objects],
        &names,
        [&not_entered, &from_above],
    )?;

    // 6. The garrisons and the bonus visitables (E08 T113a).
    let stables = stables_points(&lines(&files[6])?)?;
    let bonuses = garrisons_and_bonuses(
        &core,
        &part,
        [&objects, &sod_objects],
        &names,
        [&not_entered, &from_above],
        stables,
    )?;

    // 7. The creature banks (E08 T123a).
    let guards = table(
        BANK_GUARD_CREATURES,
        5 * BANK_KINDS.len(),
        "bank_guard_creatures",
    )?;
    let rewards = table(
        BANK_REWARD_CREATURES,
        BANK_KINDS.len(),
        "bank_reward_creatures",
    )?;
    let banks = banks(
        &core,
        &part,
        &lines(&files[7])?,
        [&guards, &rewards],
        &creatures,
        [&not_entered, &from_above],
    )?;

    // 8. The trades and services (E08 T132a2).
    let words = |va: u32, what: &str| {
        exe.u16s(va, 7)
            .ok_or_else(|| vec![format!("{what} ({va:#x}) is not in the executable's image")])
    };
    let values = [
        words(RESOURCE_VALUES, "resource_values")?,
        words(RESOURCE_VALUES_ARTIFACTS, "resource_values_artifacts")?,
    ];
    let rates = MARKET_RATES
        .iter()
        .map(|&va| table(va, 11, "a market factor table"))
        .collect::<Result<Vec<_>, _>>()?;
    let hill = table(HILL_FORT_GOLD_FACTORS, 7, "hill_fort_gold_factors")?;
    let trades = trades(
        &core,
        &part,
        Tables {
            values,
            rates,
            hill,
            town_creatures: &town_creatures,
        },
        &creatures,
        [&not_entered, &from_above],
    )?;

    // 9. The scenery (E12 T9).
    let decoration = table(
        OBJECT_CLASSES_DECORATION,
        DECORATION_CLASSES,
        "object_classes_decoration",
    )?;
    let scenery = scenery(&part, &decoration)?;

    // 10. The flat types (E12 T34a).
    let flat = flat(&part, &sod_objects, &decoration)?;

    // 11. The hero classes' aggression (E31 T7d).
    let aggression = aggression(&core, &part, &lines(&files[8])?)?;

    Ok(format!(
        "{} dwelling types match {} CrGen1 + {} CrGen4 rows, their Objects.txt footprints and \
         the executable's creatures; the {} factions' random dwelling tables match the \
         original's derivation ({} outcomes); {teleporters}; {bonuses}; {banks}; {trades}; \
         {scenery}; {flat}; {aggression}",
        types.len(),
        rows[0].1.len(),
        rows[1].1.len(),
        FACTIONS.len(),
        outcomes.len()
    ))
}

/// Check 10 (E12 T34a, decision 74; ADV-INF-010): the flat types against SoD's `Objects.txt`
/// (`objects`: a template's class, subclass and flat flag, fields 5, 6 and 8) and the executable's
/// decoration classes (`decoration`), which Expert View Earth draws anyway.
fn flat(
    part: &AdventureRuleset,
    objects: &[String],
    decoration: &[i32],
) -> Result<String, Vec<String>> {
    let decoration = |class: u32| decoration.iter().any(|&d| u32::try_from(d) == Ok(class));
    let mut templates: BTreeMap<Class, (usize, usize)> = BTreeMap::new();
    for line in objects {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        let field = |i: usize| fields.get(i).and_then(|f| f.parse::<u32>().ok());
        if let (Some(class), Some(sub), Some(flat)) = (field(5), field(6), field(8)) {
            let entry = templates.entry((class, sub)).or_default();
            entry.0 += 1;
            entry.1 += usize::from(flat == 1);
        }
    }
    let mut mismatches = Vec::new();
    let listed = |class, sub| FLAT_TYPES.iter().any(|&(c, s, _)| (c, s) == (class, sub));
    for (&(class, sub), &(_, flat)) in &templates {
        if flat > 0 && !decoration(class) && !listed(class, sub) {
            mismatches.push(format!(
                "class {class} subclass {sub} has a flat template but no flat type"
            ));
        }
    }
    for &(class, sub, key) in &FLAT_TYPES {
        let (all, flat) = templates.get(&(class, sub)).copied().unwrap_or_default();
        if all == 0 || (flat < all && !decoration(class)) {
            mismatches.push(format!(
                "class {class} subclass {sub} ({key}): {flat} of its {all} templates flat"
            ));
        }
    }
    let marked: BTreeSet<&str> = (part.object_types().iter().enumerate())
        .filter(|&(index, _)| ObjectTypeId::from_index(index).is_some_and(|id| part.is_flat(id)))
        .map(|(_, ty)| ty.key.as_str())
        .collect();
    let expected: BTreeSet<&str> = FLAT_TYPES.iter().map(|&(_, _, key)| key).collect();
    for key in expected.difference(&marked) {
        mismatches.push(format!("{key} lies flat but the packs do not mark it"));
    }
    for key in marked.difference(&expected) {
        mismatches.push(format!("{key} is marked flat but does not lie flat"));
    }
    done(mismatches)?;
    Ok(format!(
        "the {} flat types are SoD's flat templates outside the decorations",
        marked.len()
    ))
}

/// Check 9 (E12 T9, ADV-OBJ-012): the part's scenery classes against the executable's decoration
/// classes (`decoration`), each named once there.
fn scenery(part: &AdventureRuleset, decoration: &[i32]) -> Result<String, Vec<String>> {
    let mut mismatches = Vec::new();
    let mut flagged = BTreeSet::new();
    for &class in decoration {
        match u32::try_from(class) {
            Ok(class) if flagged.insert(class) => {}
            _ => mismatches.push(format!(
                "object_classes_decoration names class {class} twice or below 0"
            )),
        }
    }
    let named: BTreeSet<u32> = part
        .scenery_ranges()
        .iter()
        .flat_map(|&[first, last]| first..=last)
        .collect();
    for class in flagged.difference(&named) {
        mismatches.push(format!("class {class} is a decoration but not scenery"));
    }
    for class in named.difference(&flagged) {
        mismatches.push(format!("class {class} is scenery but no decoration"));
    }
    done(mismatches)?;
    Ok(format!(
        "the {} scenery classes ({:?}) are the executable's decorations",
        named.len(),
        part.scenery_ranges()
    ))
}

/// Check 5 (E08 T103a): the teleporter types against AB's and SoD's `Objects.txt` (`objects`),
/// SoD's `ObjNames.txt` and the executable's class lists (`lists`: not entered, from above).
fn teleporters(
    part: &AdventureRuleset,
    objects: [&[String]; 2],
    names: &[String],
    lists: [&[i32]; 2],
) -> Result<String, Vec<String>> {
    let listed = |lines: &[String]| {
        lines
            .iter()
            .filter_map(|line| {
                let fields = line.split_whitespace().collect::<Vec<_>>();
                let (class, sub) = (fields.get(5)?.parse().ok()?, fields.get(6)?.parse().ok()?);
                [43, 44, 45, 103, 111]
                    .contains(&class)
                    .then_some((class, sub))
            })
            .collect::<BTreeSet<Class>>()
    };
    let [ab, sod] = objects.map(listed);
    let mut mismatches = Vec::new();
    let mut checked = Vec::new();
    let row = |class: u32| names.get(class as usize).map_or("", String::as_str);
    for &(class, sub) in &sod {
        let (pack, key, kind, name) = match MONOLITHS.iter().find(|m| m.0 == class) {
            Some(&(_, way, prefix)) => (
                if ab.contains(&(class, sub)) {
                    "base"
                } else {
                    "sod"
                },
                format!("{prefix}_{sub}"),
                ObjectKind::Monolith {
                    channel: u8::try_from(sub).unwrap_or(u8::MAX),
                    way,
                },
                format!("{} {sub}", row(class)),
            ),
            // The gate and the Whirlpool: one type whatever the subclass (subclass 0 only).
            None if class == 103 => (
                "base",
                "subterranean_gate".to_owned(),
                ObjectKind::SubterraneanGate,
                row(class).to_owned(),
            ),
            None => (
                "base",
                "whirlpool".to_owned(),
                ObjectKind::Whirlpool { divisor: 2 },
                row(class).to_owned(),
            ),
        };
        let key = format!("{pack}:{key}");
        let Some(ty) = part
            .object_type_by_key(&key)
            .and_then(|id| part.object_type(id))
        else {
            mismatches.push(format!("class {class} subclass {sub} has no type {key}"));
            continue;
        };
        let class = i32::try_from(class).expect("a class fits");
        let visit = if lists[0].contains(&class) {
            Visit::Neighbour
        } else {
            Visit::Enter
        };
        let expected = (&kind, name.as_str(), visit, lists[1].contains(&class));
        if (&ty.kind, ty.name.as_str(), ty.visit, ty.from_above) != expected {
            mismatches.push(format!(
                "{key}: {:?} {:?} {:?} from above {} in the pack, {expected:?} in the original",
                ty.kind, ty.name, ty.visit, ty.from_above
            ));
        }
        checked.push(ty.key.as_str().to_owned());
    }
    // No other teleporter type, and AB's subclasses a subset of SoD's.
    for ty in part.object_types() {
        let teleporter = matches!(
            ty.kind,
            ObjectKind::Monolith { .. }
                | ObjectKind::SubterraneanGate
                | ObjectKind::Whirlpool { .. }
        );
        if teleporter && !checked.iter().any(|k| k == ty.key.as_str()) {
            mismatches.push(format!(
                "{} is a teleporter type of no listed class and subclass",
                ty.key.as_str()
            ));
        }
    }
    for (class, sub) in ab.difference(&sod) {
        mismatches.push(format!(
            "class {class} subclass {sub} is in AB's Objects.txt, not SoD's"
        ));
    }
    done(mismatches)?;
    Ok(format!(
        "{} teleporter types match SoD's {} listed teleporter classes and subclasses ({} in AB's), \
         ObjNames.txt and the executable's class lists",
        checked.len(),
        sod.len(),
        ab.len()
    ))
}

/// The Stables' points: `movement.txt`'s item bonus named "Stables" (E08 T113a; the original
/// copies it into `movement_bonus_stables` 0x698A94).
fn stables_points(lines: &[String]) -> Result<u32, Vec<String>> {
    lines
        .iter()
        .find_map(|line| {
            let fields = line.split('\t').map(str::trim).collect::<Vec<_>>();
            (fields.get(4) == Some(&"Stables"))
                .then(|| fields.get(5)?.parse().ok())
                .flatten()
        })
        .ok_or_else(|| vec!["movement.txt has no Stables row with its points".to_owned()])
}

/// Check 6 (E08 T113a): the garrison and bonus types against AB's and SoD's `Objects.txt`
/// (`objects`), SoD's `ObjNames.txt`, the executable's class lists (`lists`: not entered, from
/// above) and the Stables' points; then the kind marks.
fn garrisons_and_bonuses(
    core: &Ruleset,
    part: &AdventureRuleset,
    objects: [&[String]; 2],
    names: &[String],
    lists: [&[i32]; 2],
    stables: u32,
) -> Result<String, Vec<String>> {
    let classes = [33, 219]
        .into_iter()
        .chain(BONUS_CLASSES.iter().map(|b| b.0))
        .collect::<BTreeSet<u32>>();
    let listed = |lines: &[String]| {
        lines
            .iter()
            .filter_map(|line| {
                let fields = line.split_whitespace().collect::<Vec<_>>();
                let (class, sub) = (fields.get(5)?.parse().ok()?, fields.get(6)?.parse().ok()?);
                classes.contains(&class).then_some((class, sub))
            })
            .collect::<BTreeSet<Class>>()
    };
    let [ab, sod] = objects.map(listed);
    let creature = |k: &str| core.creature_by_key(k);
    let mut mismatches = Vec::new();
    let mut checked = Vec::new();
    for &(class, sub) in &sod {
        if !ab.contains(&(class, sub)) {
            mismatches.push(format!(
                "class {class} subclass {sub} is in SoD's Objects.txt, not AB's"
            ));
        }
        // The kind by class: a garrison's flag by subclass, a bonus class's own kind.
        let (key, kind_ok): (String, KindTest) = match class {
            33 | 219 => {
                let anti_magic = sub == 1;
                let (pack, suffix) = if class == 33 {
                    ("base", "")
                } else {
                    ("ab", "_vertical")
                };
                let prefix = if anti_magic { "anti_magic_" } else { "" };
                (
                    format!("{pack}:{prefix}garrison{suffix}"),
                    Box::new(move |k| *k == ObjectKind::Garrison { anti_magic }),
                )
            }
            _ => {
                let &(_, key, _) = BONUS_CLASSES.iter().find(|b| b.0 == class).expect("listed");
                let (from, to) = (creature("base:cavalier"), creature("base:champion"));
                (
                    format!("base:{key}"),
                    Box::new(move |k| match class {
                        30 => matches!(k, ObjectKind::FountainOfFortune { .. }),
                        48 => *k == ObjectKind::MagicSpring,
                        49 => *k == ObjectKind::MagicWell,
                        92 => matches!(k, ObjectKind::Sirens { .. }),
                        94 => {
                            matches!(k, ObjectKind::Stables { points, from: f, to: t }
                                if *points == stables && Some(*f) == from && Some(*t) == to)
                        }
                        _ => matches!(k, ObjectKind::Bonus { .. }),
                    }),
                )
            }
        };
        let Some(ty) = part
            .object_type_by_key(&key)
            .and_then(|id| part.object_type(id))
        else {
            mismatches.push(format!("class {class} subclass {sub} has no type {key}"));
            continue;
        };
        let name = names.get(class as usize).map_or("", |n| n.trim());
        let class = i32::try_from(class).expect("a class fits");
        let visit = if lists[0].contains(&class) {
            Visit::Neighbour
        } else {
            Visit::Enter
        };
        let expected = (name, visit, lists[1].contains(&class));
        if !kind_ok(&ty.kind) || (ty.name.as_str(), ty.visit, ty.from_above) != expected {
            mismatches.push(format!(
                "{key}: {:?} {:?} {:?} from above {} in the pack, {expected:?} in the original \
                 (its kind as class {class}'s, the Stables' points {stables})",
                ty.kind, ty.name, ty.visit, ty.from_above
            ));
        }
        checked.push(ty.key.as_str().to_owned());
    }
    // No other type of these kinds.
    for ty in part.object_types() {
        let new = matches!(
            ty.kind,
            ObjectKind::Garrison { .. }
                | ObjectKind::Bonus { .. }
                | ObjectKind::FountainOfFortune { .. }
                | ObjectKind::MagicWell
                | ObjectKind::MagicSpring
                | ObjectKind::Stables { .. }
                | ObjectKind::Sirens { .. }
        );
        if new && !checked.iter().any(|k| k == ty.key.as_str()) {
            mismatches.push(format!(
                "{} is a garrison or bonus type of no listed class and subclass",
                ty.key.as_str()
            ));
        }
    }
    // The kind marks: exactly the listed bonus classes' and increment 7's.
    let wanted = BONUS_CLASSES
        .iter()
        .filter(|b| b.2)
        .map(|b| b.1)
        .chain(KIND_MARKED.iter().map(|k| k.1))
        .chain(TRADE_KIND_MARKED)
        .map(|key| format!("base:{key}"))
        .collect::<BTreeSet<_>>();
    let marked = part
        .object_types()
        .iter()
        .filter(|t| t.kind_mark)
        .map(|t| t.key.as_str().to_owned())
        .collect::<BTreeSet<_>>();
    for key in wanted.symmetric_difference(&marked) {
        mismatches.push(format!(
            "{key}: its kind mark is {} in the pack, not the original's",
            marked.contains(key)
        ));
    }
    done(mismatches)?;
    Ok(format!(
        "{} garrison and bonus types match SoD's {} listed classes and subclasses (all in AB's), \
         ObjNames.txt, the executable's class lists and movement.txt's Stables; {} types set a \
         kind mark",
        checked.len(),
        sod.len(),
        marked.len()
    ))
}

/// Check 7 (E08 T123a): the bank types against `CrBanks.txt` (`records`), the executable's guard
/// and reward creatures (`tables`, through the core's original ids `creatures`) and its class
/// lists (`lists`: not entered, from above).
fn banks(
    core: &Ruleset,
    part: &AdventureRuleset,
    records: &[String],
    tables: [&[i32]; 2],
    creatures: &BTreeMap<i32, CreatureTypeId>,
    lists: [&[i32]; 2],
) -> Result<String, Vec<String>> {
    let fields = |r: usize| -> Vec<&str> {
        records
            .get(r)
            .map_or_else(Vec::new, |line| line.split('\t').collect())
    };
    // The original's `atoi`: the leading digits ("30%" is 30), 0 for none.
    let number = |field: Option<&&str>| -> u32 {
        let text = field.map_or("", |f| f.trim());
        let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        text[..digits].parse().unwrap_or(0)
    };
    let byte = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
    let resources = RESOURCES
        .iter()
        .map(|key| {
            core.resources()
                .iter()
                .position(|r| r.key.as_str() == *key)
                .and_then(ResourceId::from_index)
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| vec!["the core lacks a resource of the original's seven".to_owned()])?;
    let creature = |code: i32| creatures.get(&code).copied();
    let mut mismatches = Vec::new();
    let mut checked = Vec::new();
    for (k, &(class, sub)) in BANK_KINDS.iter().enumerate() {
        let first = fields(2 + 4 * k);
        let name = first.first().map_or("", |n| n.trim());
        let found = part
            .object_types()
            .iter()
            .filter(|t| matches!(t.kind, ObjectKind::Bank(_)) && t.name == name)
            .filter(|t| t.key.pack() == "base")
            .collect::<Vec<_>>();
        let [ty] = found.as_slice() else {
            mismatches.push(format!(
                "class {class} subclass {sub} ({name:?}) has {} bank types in base, not one",
                found.len()
            ));
            continue;
        };
        checked.push(ty.key.as_str().to_owned());
        let ObjectKind::Bank(bank) = &ty.kind else {
            unreachable!("filtered");
        };
        // The levels as the original's load builds them (crbanks_load 0x47AB30).
        let mut levels = Vec::new();
        for l in 0..4 {
            let f = fields(2 + 4 * k + l);
            let mut guards = Vec::new();
            for (slot, column) in BANK_GUARD_COLUMNS.into_iter().enumerate() {
                let count = number(f.get(column));
                let code = tables[0].get(5 * k + slot).copied().unwrap_or(-1);
                if count > 0 {
                    match creature(code) {
                        Some(c) => guards.push((c, count)),
                        None => mismatches.push(format!(
                            "{name} level {}: guard slot {slot}'s creature {code} does not map",
                            l + 1
                        )),
                    }
                }
            }
            let reward = number(f.get(20));
            let code = tables[1].get(k).copied().unwrap_or(-1);
            let reward = match (reward, creature(code)) {
                (0, _) => None,
                (n, Some(c)) => Some((c, byte(n))),
                (_, None) => {
                    mismatches.push(format!(
                        "{name} level {}: the reward's creature {code} does not map",
                        l + 1
                    ));
                    None
                }
            };
            levels.push(BankLevel {
                chance: byte(number(f.get(2))),
                guards,
                upgrade: byte(number(f.get(5))),
                resources: (0..7)
                    .filter_map(|i| {
                        let amount = number(f.get(13 + i));
                        (amount > 0).then(|| (resources[i], amount))
                    })
                    .collect(),
                creature: reward,
                artifacts: [22, 23, 24, 25].map(|c| byte(number(f.get(c)))),
            });
        }
        let code = i32::try_from(class).expect("a class fits");
        let search = matches!(class, 24 | 84 | 85);
        let expected = (
            if lists[0].contains(&code) {
                Visit::Neighbour
            } else {
                Visit::Enter
            },
            lists[1].contains(&code),
            if search {
                BankQuestion::Search
            } else {
                BankQuestion::Attack
            },
            search,
            matches!(class, 24 | 85),
            class == 85,
        );
        let found = (
            ty.visit,
            ty.from_above,
            bank.question,
            bank.looted.is_some(),
            bank.deck,
            bank.coast,
        );
        if found != expected {
            mismatches.push(format!(
                "{}: (visit, from above, question, looted, deck, coast) {found:?} in the pack, \
                 {expected:?} in the original",
                ty.key.as_str()
            ));
        }
        for (l, (pack, original)) in bank.levels.iter().zip(&levels).enumerate() {
            if pack != original {
                mismatches.push(format!(
                    "{} level {}: {} in the pack, {} in CrBanks.txt",
                    ty.key.as_str(),
                    l + 1,
                    level_text(core, pack),
                    level_text(core, original)
                ));
            }
        }
        if bank.levels.len() != levels.len() {
            mismatches.push(format!(
                "{}: {} levels in the pack, {} in CrBanks.txt",
                ty.key.as_str(),
                bank.levels.len(),
                levels.len()
            ));
        }
    }
    // No other bank type.
    for ty in part.object_types() {
        if matches!(ty.kind, ObjectKind::Bank(_)) && !checked.iter().any(|k| k == ty.key.as_str()) {
            mismatches.push(format!(
                "{} is a bank type of no original kind",
                ty.key.as_str()
            ));
        }
    }
    done(mismatches)?;
    Ok(format!(
        "{} bank types match CrBanks.txt's {} kinds' four levels, the executable's guard and \
         reward creatures and its class lists",
        checked.len(),
        BANK_KINDS.len()
    ))
}

/// A bank level, for messages: the chance, the guards by key, the upgrade, the resources, the
/// creature and the artifacts.
fn level_text(core: &Ruleset, level: &BankLevel) -> String {
    let guards = level
        .guards
        .iter()
        .map(|&(c, n)| format!("{} {n}", creature_key(core, c)))
        .collect::<Vec<_>>();
    let resources = level
        .resources
        .iter()
        .map(|&(r, n)| {
            let key = core
                .resources()
                .get(r.index())
                .map_or("?", |r| r.key.as_str());
            format!("{key} {n}")
        })
        .collect::<Vec<_>>();
    format!(
        "{}% {guards:?} upgrade {}% {resources:?} creature {:?} artifacts {:?}",
        level.chance,
        level.upgrade,
        level.creature.map(|(c, n)| (creature_key(core, c), n)),
        level.artifacts
    )
}

/// The executable's tables check 8 reads.
struct Tables<'a> {
    /// The market values and the artifact purchase values, by resource.
    values: [Vec<u16>; 2],
    /// The three factor tables' bit patterns, by count from 0.
    rates: Vec<Vec<i32>>,
    /// The Hill Fort's gold factors' bit patterns, by zero-based level.
    hill: Vec<i32>,
    /// `town_creatures`, `faction × 14 + level` (0 to 6 unupgraded, 7 to 13 their upgrades).
    town_creatures: &'a [i32],
}

/// Check 8 (E08 T132a2): the trades and services against the executable (the class lists
/// `lists`: not entered, from above; the tables; `creatures` by original id).
fn trades(
    core: &Ruleset,
    part: &AdventureRuleset,
    tables: Tables<'_>,
    creatures: &BTreeMap<i32, CreatureTypeId>,
    lists: [&[i32]; 2],
) -> Result<String, Vec<String>> {
    let mut mismatches = Vec::new();
    // The types by class, their kinds and visits; no other type of the four kinds.
    let kind_name = |kind: &ObjectKind| match kind {
        ObjectKind::Market(_) => Some("market"),
        ObjectKind::Altar(_) => Some("altar"),
        ObjectKind::HillFort(_) => Some("hill fort"),
        ObjectKind::WarMachineFactory(_) => Some("factory"),
        _ => None,
    };
    for (class, key, kind) in TRADE_CLASSES {
        let Some(ty) = part
            .object_type_by_key(key)
            .and_then(|id| part.object_type(id))
        else {
            mismatches.push(format!("class {class} has no type {key}"));
            continue;
        };
        let class = i32::try_from(class).unwrap_or(-1);
        let visit = if lists[0].contains(&class) {
            Visit::Neighbour
        } else {
            Visit::Enter
        };
        let above = lists[1].contains(&class);
        if kind_name(&ty.kind) != Some(kind) || ty.visit != visit || ty.from_above != above {
            mismatches.push(format!(
                "class {class} ({key}): {:?}, {:?}, from above {}; the original's a {kind}, \
                 {visit:?}, from above {above}",
                kind_name(&ty.kind),
                ty.visit,
                ty.from_above
            ));
        }
    }
    for ty in part.object_types() {
        if kind_name(&ty.kind).is_some() && !TRADE_CLASSES.iter().any(|c| c.1 == ty.key.as_str()) {
            mismatches.push(format!(
                "{} is a trade or service type of no listed class",
                ty.key.as_str()
            ));
        }
    }
    // The market's values and factors.
    match part.params().market() {
        None => mismatches.push("the packs give no [params.market]".to_owned()),
        Some(market) => {
            let resource = |key: &str| {
                core.resources()
                    .iter()
                    .position(|r| r.key.as_str() == key)
                    .and_then(ResourceId::from_index)
            };
            for (i, key) in RESOURCES.iter().enumerate() {
                let ours = resource(key).map(|r| (market.value(r), market.artifact_value(r)));
                let theirs = (
                    tables.values[0].get(i).copied(),
                    tables.values[1].get(i).copied(),
                );
                if ours != Some(theirs) {
                    mismatches.push(format!(
                        "{key}'s market values are {ours:?} in the pack, {theirs:?} in the \
                         executable"
                    ));
                }
            }
            // E08 T133b (ADV-Q60 (a)): the executable values a creature and an artifact at
            // their gold cost (the creature record's +0x38, the artifact's cost).
            if resource("base:gold") != Some(market.cost()) {
                mismatches.push(format!(
                    "the market's cost resource is {:?}, not the executable's gold",
                    market.cost()
                ));
            }
            if market.counts() != 10 {
                mismatches.push(format!(
                    "the market has {} counts, not the executable's 10",
                    market.counts()
                ));
            }
            for count in 1..=10u8 {
                let theirs = tables
                    .rates
                    .iter()
                    .map(|t| t.get(usize::from(count)).map(|&b| b.cast_unsigned()))
                    .collect::<Option<Vec<_>>>();
                let ours = market.factor_bits(count).map(Vec::from);
                if ours != theirs {
                    mismatches.push(format!(
                        "the market's factors at {count} are {ours:x?} in the pack, {theirs:x?} \
                         in the executable"
                    ));
                }
            }
        }
    }
    // The Hill Fort's percents.
    for ty in part.object_types() {
        if let ObjectKind::HillFort(fort) = &ty.kind {
            let theirs = tables
                .hill
                .iter()
                .map(|&bits| f32::from_bits(bits.cast_unsigned()) * 100.0)
                .collect::<Vec<_>>();
            let ours = fort.gold.iter().map(|&p| f32::from(p)).collect::<Vec<_>>();
            if ours != theirs {
                mismatches.push(format!(
                    "{}'s gold percents are {ours:?} in the pack, {theirs:?} in the executable",
                    ty.key.as_str()
                ));
            }
        }
    }
    // Every creature with an upgrade is a town's unupgraded one, its upgrade the town's.
    let original = creatures
        .iter()
        .map(|(&id, &c)| (c, id))
        .collect::<BTreeMap<_, _>>();
    let mut upgraded = 0;
    for id in (0..core.creature_count()).filter_map(CreatureTypeId::from_index) {
        let Some(info) = core.creature(id) else {
            continue;
        };
        let Some(&first) = info.upgrades.first() else {
            continue;
        };
        upgraded += 1;
        let faction = info.faction.and_then(|f| {
            let key = core.factions().get(f.index())?.key.as_str();
            FACTIONS.iter().position(|&k| k == key)
        });
        let at = |offset: usize| {
            faction.and_then(|f| {
                let level = usize::from(info.level).checked_sub(1)?;
                tables.town_creatures.get(f * 14 + level + offset).copied()
            })
        };
        let (base, upgrade) = (at(0), at(7));
        let (ours, our_upgrade) = (original.get(&id).copied(), original.get(&first).copied());
        if base.is_none() || base != ours || upgrade != our_upgrade {
            mismatches.push(format!(
                "{} (original {ours:?}) upgrades to {} (original {our_upgrade:?}); the town \
                 table has {base:?} upgrading to {upgrade:?}",
                creature_key(core, id),
                creature_key(core, first)
            ));
        }
    }
    done(mismatches)?;
    Ok(format!(
        "the seven trade classes match their types, kinds and the executable's class lists, the \
         market's values and factors and the Hill Fort's percents the executable's tables, and the \
         {upgraded} creatures with an upgrade the towns' unupgraded ones"
    ))
}

/// The hero classes' aggression against `HCTRAITS.TXT`'s lines (its title rows to the one that
/// begins `Name`, then a class a row: the name, then the aggression with two decimals): every core
/// class's hundredths the row's of its name, every row a class's (E31 T7d, CPU-SIM-014).
fn aggression(
    core: &Ruleset,
    part: &AdventureRuleset,
    lines: &[String],
) -> Result<String, Vec<String>> {
    let mut rows = lines
        .iter()
        .skip_while(|line| !line.starts_with("Name\t"))
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let name = fields.next().filter(|name| !name.is_empty())?;
            Some((name, fields.next()?.replace('.', "").parse::<u16>().ok()))
        })
        .collect::<BTreeMap<_, _>>();
    let classes = (0..).map(HeroClassId::from_raw).zip(core.hero_classes());
    let mut mismatches = Vec::new();
    for (id, class) in classes {
        let (pack, file) = (part.class_aggression(id), rows.remove(class.name.as_str()));
        if pack.is_none() || file != Some(pack) {
            mismatches.push(format!(
                "the hero class {}: aggression {pack:?} in the pack, {file:?} in HCTRAITS.TXT",
                class.key.as_str()
            ));
        }
    }
    mismatches.extend(
        rows.keys()
            .map(|name| format!("HCTRAITS.TXT's row {name:?} is no hero class's")),
    );
    done(mismatches)?;
    Ok(format!(
        "the {} hero classes' aggression is HCTRAITS.TXT's",
        core.hero_classes().len()
    ))
}

/// `Err` with the mismatches if there are any.
fn done(mismatches: Vec<String>) -> Result<(), Vec<String>> {
    if mismatches.is_empty() {
        Ok(())
    } else {
        Err(mismatches)
    }
}

/// The creatures by original id: the core packs' `id = "…"  # original id N` lines in their
/// `[[creature]]` tables, as keys of the pack's namespace.
fn original_creatures(core: &Ruleset) -> Result<BTreeMap<i32, CreatureTypeId>, Vec<String>> {
    let mut map = BTreeMap::new();
    let mut mismatches = Vec::new();
    for (text, _) in ORIGINAL_PACKS {
        let mut section = "";
        let mut namespace = "";
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                section = line;
                continue;
            }
            let Some(rest) = line.strip_prefix("id = \"") else {
                continue;
            };
            let Some((id, comment)) = rest.split_once('"') else {
                continue;
            };
            if section == "[pack]" {
                namespace = id;
            } else if section == "[[creature]]"
                && let Some(original) = comment.trim().strip_prefix("# original id ")
            {
                let key = format!("{namespace}:{id}");
                match (original.trim().parse(), core.creature_by_key(&key)) {
                    (Ok(original), Some(c)) => {
                        map.insert(original, c);
                    }
                    _ => mismatches.push(format!("the creature {key} ({original}) does not map")),
                }
            }
        }
    }
    done(mismatches).map(|()| map)
}

/// A creature's key, for messages.
fn creature_key(core: &Ruleset, c: CreatureTypeId) -> String {
    core.creature_key(c)
        .map_or_else(|| format!("{c:?}"), |key| key.as_str().to_owned())
}

/// An object type's key, for messages.
fn type_key(part: &AdventureRuleset, id: ObjectTypeId) -> String {
    part.object_type(id)
        .map_or_else(|| format!("{id:?}"), |t| t.key.as_str().to_owned())
}

/// A PE32 image, read only as far as its sections' places.
struct Exe {
    bytes: Vec<u8>,
    /// The image base.
    base: u32,
    /// Each section's virtual address, raw size and raw offset.
    sections: Vec<(u32, u32, u32)>,
}

impl Exe {
    fn parse(bytes: Vec<u8>) -> Option<Self> {
        let u16_at = |at: usize| {
            bytes
                .get(at..at + 2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
        };
        let u32_at = |at: usize| {
            bytes
                .get(at..at + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let pe = usize::try_from(u32_at(0x3C)?).ok()?;
        if bytes.get(pe..pe + 4)? != b"PE\0\0" {
            return None;
        }
        let coff = pe + 4;
        let count = usize::from(u16_at(coff + 2)?);
        let optional = coff + 20;
        if u16_at(optional)? != 0x10B {
            return None;
        }
        let base = u32_at(optional + 28)?;
        let table = optional + usize::from(u16_at(coff + 16)?);
        let sections = (0..count)
            .map(|i| {
                let at = table + 40 * i;
                Some((u32_at(at + 12)?, u32_at(at + 16)?, u32_at(at + 20)?))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            bytes,
            base,
            sections,
        })
    }

    /// `n` little-endian `u16`s from the virtual address `va`, if a section's raw data holds them.
    fn u16s(&self, va: u32, n: usize) -> Option<Vec<u16>> {
        let words = self.i32s(
            va & !3,
            (va % 4 + 2 * u32::try_from(n).ok()?).div_ceil(4) as usize,
        )?;
        let bytes = words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .skip((va % 4) as usize)
            .take(2 * n)
            .collect::<Vec<_>>();
        Some(
            bytes
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect(),
        )
    }

    /// `n` little-endian `i32`s from the virtual address `va`, if a section's raw data holds them.
    fn i32s(&self, va: u32, n: usize) -> Option<Vec<i32>> {
        let rva = va.checked_sub(self.base)?;
        let len = u32::try_from(4 * n).ok()?;
        let &(start, _, raw) = self
            .sections
            .iter()
            .find(|&&(start, size, _)| start <= rva && rva - start + len <= size)?;
        let at = usize::try_from(raw + (rva - start)).ok()?;
        let bytes = self.bytes.get(at..at + 4 * n)?;
        Some(
            bytes
                .chunks_exact(4)
                .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect(),
        )
    }
}
