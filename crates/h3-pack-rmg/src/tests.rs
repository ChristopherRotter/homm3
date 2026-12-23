use h3_content::{PackManifest, Ruleset};
use h3_pack::{SYNTHETIC_CORE, SYNTHETIC_EXT_CORE};
use h3_rmg::{
    GeneratorTables, GuardCreature, GuardTables, MAX_TERRAINS, MAX_ZONES, ObjectSettings,
    RmgCompileError, RmgPack, RmgRuleset, Strength, TOWN_TYPES, ZoneKind, guard_creatures,
};

use super::*;

const PROFILE: &str = "synthetic:faithful";

/// A core pack that depends on nothing, with a profile turning 8XM8's flag on and one leaving it
/// off; it loads before `synthetic` (ties by id) and is not of its closure.
const LONE_CORE: &str = r#"
[pack]
id = "lone"
version = "0.1.0"
depends = []

[[profile]]
id = "on"
quirks = { "quirk.content.rmg_8xm8_zone_ids" = true, "quirk.rmg.roe_monster_town_byte" = true, "quirk.rmg.unowned_start_seventh" = true, "quirk.rmg.zone_memory_model" = true, "quirk.rmg.terrain_towns_count" = true, "quirk.rmg.partition_units" = true, "quirk.rmg.cosmetic" = true, "quirk.rmg.least_town_skipped" = true, "quirk.rmg.fill_start_on_border" = true, "quirk.rmg.border_guard_both_sides" = true, "quirk.rmg.underground_wide_walled" = true, "quirk.rmg.roe_guard_walk" = true, "quirk.rmg.shipyard_sites_repeated" = true, "quirk.rmg.monolith_channels_shared" = true, "quirk.rmg.keymaster_colour_unset" = true, "quirk.rmg.neutral_town_value" = true, "quirk.rmg.town_count_by_zone" = true, "quirk.rmg.pile_unguarded" = true, "quirk.rmg.pile_guard_shift" = true, "quirk.rmg.pile_way_in_other_zone" = true, "quirk.rmg.delta_bound" = true, "quirk.rmg.roads_one_way_monoliths" = true, "quirk.rmg.walled_sea_unkept" = true, "quirk.rmg.witch_hut_mask" = true, "quirk.rmg.format_content" = true, "quirk.rmg.edge_walk_chord" = true }

[[profile]]
id = "off"
quirks = { "quirk.content.rmg_8xm8_zone_ids" = false, "quirk.rmg.roe_monster_town_byte" = false, "quirk.rmg.unowned_start_seventh" = false, "quirk.rmg.zone_memory_model" = false, "quirk.rmg.terrain_towns_count" = false, "quirk.rmg.partition_units" = false, "quirk.rmg.cosmetic" = false, "quirk.rmg.least_town_skipped" = false, "quirk.rmg.fill_start_on_border" = false, "quirk.rmg.border_guard_both_sides" = false, "quirk.rmg.underground_wide_walled" = false, "quirk.rmg.roe_guard_walk" = false, "quirk.rmg.shipyard_sites_repeated" = false, "quirk.rmg.monolith_channels_shared" = false, "quirk.rmg.keymaster_colour_unset" = false, "quirk.rmg.neutral_town_value" = false, "quirk.rmg.town_count_by_zone" = false, "quirk.rmg.pile_unguarded" = false, "quirk.rmg.pile_guard_shift" = false, "quirk.rmg.pile_way_in_other_zone" = false, "quirk.rmg.delta_bound" = false, "quirk.rmg.roads_one_way_monoliths" = false, "quirk.rmg.walled_sea_unkept" = false, "quirk.rmg.witch_hut_mask" = false, "quirk.rmg.format_content" = false, "quirk.rmg.edge_walk_chord" = false }
"#;

/// An `objects.txt` line of `picture` with `extra` fields first (`before = 1, `).
fn line(extra: &str, picture: &str) -> String {
    format!(
        "{{ {extra}picture = \"{picture}\", passability = \"{p}\", actions = \"{a}\", \
         editor_terrains = \"000000001\", terrains = \"100000000\", class = 5, subclass = 1, \
         group = 2, overlay = 0, width = 1, height = 1, colour = \"{a}\" }}",
        p = "1".repeat(48),
        a = "0".repeat(48),
    )
}

/// A template with one zone and the connections `connections` (inline tables).
fn template(name: &str, connections: &[&str]) -> String {
    format!(
        "[[template]]\nname = \"{name}\"\nsizes = [1, 32]\nzones = [{{ id = 1, kind = \
         \"treasure\", base_size = 5, humans = [0, 8], players = [0, 8], ownership = 0, \
         player_towns = [0, 0, 0, 0], neutral_towns = [0, 0, 0, 0], same_type = false, \
         town_types = \"000000000\", mines = [0, 0, 0, 0, 0, 0, 0], mine_density = [0, 0, 0, 0, \
         0, 0, 0], terrain_match = false, terrains = \"00000000\", strength = \"average\", \
         monster_match = false, neutral_monsters = false, monster_towns = \"000000000\", treasure \
         = [[0, 0, 0], [0, 0, 0], [0, 0, 0]] }}]\nconnections = [{}]\n",
        connections.join(", ")
    )
}

fn connection(zones: [i32; 2]) -> String {
    format!(
        "{{ zones = [{}, {}], value = 0, wide = false, border_guard = false, humans = [0, 0], \
         players = [0, 0] }}",
        zones[0], zones[1]
    )
}

fn core(packs: &[&str], profile: &str) -> Ruleset {
    let packs: Vec<_> = packs
        .iter()
        .map(|text| h3_pack::parse_pack(text).unwrap())
        .collect();
    Ruleset::compile(&packs, profile).unwrap()
}

fn manifest(text: &str) -> PackManifest {
    h3_pack::parse_pack(text).unwrap().manifest
}

fn compile_err(packs: &[(&str, &str)], profile: &str) -> RmgCompileError {
    match compile(packs, profile) {
        Err(RmgPackError::Compile(e)) => e,
        other => panic!("expected a compile error, got {other:?}"),
    }
}

fn pictures(part: &RmgRuleset) -> Vec<&str> {
    part.object_templates()
        .iter()
        .map(|o| o.picture.as_str())
        .collect()
}

#[test]
fn the_synthetic_tables_compile_as_written() {
    let part = compile(&[(SYNTHETIC_CORE, SYNTHETIC_RMG)], PROFILE).unwrap();
    let core = core(&[SYNTHETIC_CORE], PROFILE);
    assert_eq!(part.core_hash(), core.content_hash());
    let [vales, ring] = part.templates() else {
        panic!("two templates");
    };
    assert_eq!(vales.name, "Twin Vales");
    assert_eq!(ring.name, "Ring\nof Three");
    assert_eq!((vales.sizes, ring.sizes), ([1, 8], [2, 32]));
    assert_eq!(
        vales.zones.iter().map(|z| z.kind).collect::<Vec<_>>(),
        [
            ZoneKind::HumanStart,
            ZoneKind::ComputerStart,
            ZoneKind::Treasure
        ]
    );
    assert_eq!(ring.zones[1].kind, ZoneKind::Junction);
    assert_eq!(
        [
            ZoneKind::HumanStart,
            ZoneKind::ComputerStart,
            ZoneKind::Treasure,
            ZoneKind::Junction
        ]
        .map(ZoneKind::value),
        [0, 1, 2, 3]
    );
    assert_eq!(
        [
            &vales.zones[0],
            &vales.zones[1],
            &vales.zones[2],
            &ring.zones[0]
        ]
        .map(|z| z.strength),
        [
            Strength::Average,
            Strength::Weak,
            Strength::Strong,
            Strength::None
        ]
    );
    assert_eq!(
        [
            Strength::None,
            Strength::Weak,
            Strength::Average,
            Strength::Strong
        ]
        .map(Strength::value),
        [0, 2, 3, 4]
    );
    let treasure = &vales.zones[2];
    assert_eq!(treasure.town_types, 1 << 4);
    assert_eq!(treasure.terrains, 0b110);
    assert_eq!(treasure.neutral_towns, [0, 1, 0, 2]);
    assert_eq!(treasure.mine_density, [0, 1, 0, 1, 1, 1, 2]);
    assert_eq!(treasure.treasure[2], [15000, 25000, 1]);
    assert!(treasure.same_type && treasure.monster_match && !treasure.neutral_monsters);
    assert_eq!(ring.zones[0].town_types, 0xFF);
    assert_eq!(ring.zones[1].monster_towns, 0x1FF);
    assert_eq!(ring.zones[1].terrains, 0x80);
    assert_eq!(vales.connections.len(), 3);
    assert!(vales.connections[1].wide && vales.connections[2].border_guard);
    assert_eq!(vales.connections[2].humans, [2, 2]);
    assert_eq!(ring.connections[1].zones, [1, 1]);
    assert_eq!(
        pictures(&part)[..3],
        ["synth_blank.def", "synth_mine.def", "synth_tree.def"]
    );
    // The nine towns, subclasses 0 to 8 (steps 4 and 5 take them by the town type's index), a
    // shipyard, a gate and the monoliths: a one-way entrance and exit and a two-way one (step
    // 6's).
    let lines: Vec<(u32, u32)> = part.object_templates()[3..]
        .iter()
        .map(|t| (t.class, t.subclass))
        .collect();
    let mut towns: Vec<(u32, u32)> = (0..9).map(|t| (98, t)).collect();
    towns.extend([(87, 0), (103, 0), (43, 0), (44, 0), (45, 0)]);
    assert_eq!(lines, towns);
    let mine = &part.object_templates()[1];
    assert_eq!(mine.passability, (1u64 << 48) - 2);
    // The third column is the editor's terrains, the fourth the ones it stands on.
    assert_eq!(
        (mine.actions, mine.editor_terrains, mine.terrains),
        (1, 0x1FF, 1 << 8)
    );
    assert_eq!((mine.width, mine.height, mine.colour), (3, 2, 0x707));
    assert_eq!((mine.class, mine.subclass, mine.group), (53, 2, 2));
    assert_eq!(part.object_templates()[2].overlay, 1);
    let [tree, crater] = part.obstacles() else {
        panic!("two obstacles");
    };
    assert_eq!((tree.object_type, tree.subtype, tree.terrain), (135, 0, 0));
    assert_eq!(tree.modifiers[1], -5000);
    assert_eq!(
        (crater.adjacent.as_slice(), crater.overlap.as_slice()),
        (&[5, 5][..], &[-5000, 30][..])
    );
    assert_eq!(
        part.generator(),
        Some(&GeneratorTables {
            heroes_roe: vec![true, true, false, true],
            heroes_expansions: vec![true, false, true, true],
            heroes_campaign: vec![false, false, false, true],
            map_limits: vec![(26, 200), (8, 64)],
            zone_limits: vec![(113, 3)],
            layout_cos: COS.to_vec(),
            layout_sin: (0..32).map(|k| COS[(k + 24) % 32]).collect(),
            terrain_towns: vec![
                [1, 4, -1, 0],
                [6, -1, 0, 0],
                [0, 1, 2, -1],
                [2, -1, 0, 0],
                [-1, 7, 4, 0],
                [6, 8, -1, 0],
                [5, 3, 4, -1],
                [3, -1, 0, 0],
                [-1, 0, 0, 0],
            ],
            native_terrains: vec![2, 2, 3, 7, 0, 6, 5, 4, 2],
            picture_sets: synthetic_picture_sets(),
            rock_pictures: synthetic_rock_pictures(),
            object_settings: synthetic_object_settings(),
            guards: GuardTables {
                threshold_low: [50_000, 2_500, 1_500, 1_000, 500, 0],
                threshold_high: [50_000, 7_500, 7_500, 7_500, 5_000, 5_000],
                factor_low: [0, 2, 3, 4, 6, 6],
                factor_high: [0, 2, 3, 4, 4, 6],
            },
            objects: synthetic_object_generators(),
            texts: synthetic_texts(),
        })
    );
    let generator = part.generator().unwrap();
    assert!(generator.object_settings_of(53).unwrap().not_entered);
    assert_eq!(generator.object_settings_of(136).unwrap().class_group, 135);
}

/// The synthetic pack's object generators (E14 T5c): one of each shape, a looped kind's subtype 0.
fn synthetic_object_generators() -> ObjectGeneratorTables {
    use GeneratorKind as K;
    let g = |kind, object_type, subtype, value, density, extra| ObjectGenerator {
        kind,
        object_type,
        subtype,
        value,
        density,
        extra,
    };
    ObjectGeneratorTables {
        generators: vec![
            g(K::Plain, 2, 0, 100, 20, [0; 3]),
            g(K::Creature, 6, 0, -1, 3, [0; 3]),
            g(K::Spells, 6, 0, 5000, 2, [1, 1, 15]),
            g(K::Tent, 10, 0, 5000, 10, [0; 3]),
            g(K::Dwelling, 17, 0, -1, 40, [0; 3]),
            g(K::Prison, 62, 0, 2500, 30, [0; 3]),
            g(K::SeerCreature, 83, 0, -1, 3, [0; 3]),
            g(K::SeerGold, 83, 0, 2000, 10, [5000, 0, 0]),
            g(K::Scroll, 93, 0, 500, 30, [1, 0, 0]),
        ],
        reward_budget: [5000, 7000, 9000, 12_000, 16_000, 21_000, 27_000],
        reward_rounding: [50, 12, 5],
        seer_reward_offset: 4000,
        reward_creatures: [3, 4],
        dwelling_subtypes: [1, 2],
        prison_heroes: [3, 4],
        dwelling_creatures: vec![0, 2],
    }
}

/// The synthetic pack's object settings: class 53 not entered and from above, 5 removable, the
/// decorations 114 to 161 and 165 to 211, 136 among 135.
fn synthetic_object_settings() -> Vec<ObjectSettings> {
    (0..232u8)
        .map(|class| ObjectSettings {
            not_entered: class == 53,
            from_above: class == 53,
            removable: class == 5,
            decoration: (114..=161).contains(&class) || (165..=211).contains(&class),
            class_group: if class == 136 { 135 } else { class },
        })
        .collect()
}

/// The synthetic pack's writer's texts (E14 T7c1).
fn synthetic_texts() -> WriterTexts {
    let names = |v: &[&str]| v.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
    WriterTexts {
        map_name: "Synthetic Map".into(),
        description: "Made by the synthetic generator: %s, seed %i, side %i, levels %i, players \
                      %i, computers %i, water %s, monsters %i"
            .into(),
        versions: [" (base)".into(), " (first)".into(), " (second)".into()],
        separator: "; ".into(),
        human: " plays".into(),
        town_choice: " picks ".into(),
        colours: names(&[
            "one", "two", "three", "four", "five", "six", "seven", "eight",
        ]),
        towns: names(&[
            "keep", "grove", "spire", "pit", "crypt", "warren", "camp", "mire", "nexus",
        ]),
        waters: names(&["dry", "wet", "isles"]),
    }
}

/// The synthetic pack's picture sets, its runs expanded.
fn synthetic_picture_sets() -> Vec<PictureSet> {
    let expand = |runs: &[(u8, bool, usize)]| -> Vec<(u8, bool)> {
        runs.iter()
            .flat_map(|&(shape, flag, n)| std::iter::repeat_n((shape, flag), n))
            .collect()
    };
    let plain = |shapes: &[u8]| shapes.iter().map(|&s| (s, false, 1)).collect::<Vec<_>>();
    let set = |through_dirt, land, share, runs: Vec<(u8, bool, usize)>| PictureSet {
        through_dirt,
        land,
        share,
        pictures: expand(&runs),
    };
    let land = |share| {
        let mut runs = vec![(0, false, 2), (0, true, 2)];
        runs.extend(plain(&(2..=28).collect::<Vec<_>>()));
        set(true, true, share, runs)
    };
    let mut dirt = vec![(0, false, 2), (0, true, 1)];
    dirt.extend(plain(&[8, 9, 10, 11, 12, 13, 16, 24]));
    let mut water = vec![(0, false, 3)];
    water.extend(plain(&[8, 9, 10, 11, 12, 13, 16]));
    vec![
        set(true, true, 40, dirt),
        set(false, true, 60, vec![(0, false, 1), (0, true, 2)]),
        land(40),
        land(70),
        land(70),
        land(70),
        land(50),
        land(70),
        set(false, false, 0, water),
    ]
}

/// The synthetic pack's rock pictures.
fn synthetic_rock_pictures() -> Vec<RockPicture> {
    let mut rock = vec![(0, [false, false]); 2];
    for shape in 8..=13 {
        for a in [false, true] {
            for b in [false, true] {
                rock.push((shape, [a, b]));
            }
        }
    }
    rock
}

/// Step 1's cosines in ten-thousandths (the original's, the synthetic pack's too).
const COS: [i32; 32] = [
    10000, 9807, 9239, 8315, 7071, 5556, 3827, 1951, 0, -1951, -3827, -5556, -7071, -8315, -9239,
    -9807, -10000, -9807, -9239, -8315, -7071, -5556, -3827, -1951, 0, 1951, 3827, 5556, 7071,
    8315, 9239, 9807,
];

/// The generator's tables: one hero byte each per hero, limits of the 232 object types, 32
/// layout points, nine terrains' town types (-1 to 8) and a native terrain (0 to 8) per town
/// type; a later pack's replace an earlier's.
#[test]
fn the_generators_tables_are_checked_and_replaced() {
    for (from, to) in [
        ("heroes_roe = \"1101\"", "heroes_roe = \"110\""),
        ("heroes_campaign = \"0001\"", "heroes_campaign = \"00010\""),
        ("heroes_expansions = \"1011\"", "heroes_expansions = \"\""),
        ("[8, 64]", "[232, 64]"),
        ("[113, 3]", "[255, 3]"),
        ("layout_cos = [10000, ", "layout_cos = ["),
        ("9239, 9807]\nlayout_sin", "9239]\nlayout_sin"),
        ("terrain_towns = [[1, 4, -1, 0], ", "terrain_towns = ["),
        (
            "[3, -1, 0, 0], [-1, 0, 0, 0]]",
            "[3, -1, 0, 0], [-2, 0, 0, 0]]",
        ),
        ("[1, 4, -1, 0], [6", "[1, 9, -1, 0], [6"),
        ("native_terrains = [2, 2, ", "native_terrains = [2, "),
        ("native_terrains = [2, 2, ", "native_terrains = [9, 2, "),
        ("native_terrains = [2, 2, ", "native_terrains = [-1, 2, "),
        // Eight picture sets, a share past 100, a shape past 28, rock's too, too many of rock's.
        (
            "  { through_dirt = false, land = true, share = 60, pictures = [[0, 0, 1], [0, 1, 2]] },\n",
            "",
        ),
        ("share = 60", "share = 101"),
        (
            "[24, 0, 1]] },\n  { through_dirt = false",
            "[29, 0, 1]] },\n  { through_dirt = false",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[29, 0, 0, 2]",
        ),
        // A class group past 231.
        ("[[136, 135]]", "[[136, 232]]"),
        // The object generators' walks past the creatures, dwellings or heroes; a dwelling's
        // creature past the creatures (E14 T5c).
        ("reward_creatures = [3, 4]", "reward_creatures = [3, 146]"),
        ("reward_creatures = [3, 4]", "reward_creatures = [-1, 4]"),
        ("dwelling_subtypes = [1, 2]", "dwelling_subtypes = [1, 3]"),
        ("prison_heroes = [3, 4]", "prison_heroes = [5, 4]"),
        (
            "dwelling_creatures = [0, 2]",
            "dwelling_creatures = [0, 145]",
        ),
        (
            "dwelling_creatures = [0, 2]",
            "dwelling_creatures = [-1, 2]",
        ),
        // An object generator's type past the types (step 10's counts and limits, E14 T5d).
        (
            "{ kind = \"plain\", type = 2,",
            "{ kind = \"plain\", type = 232,",
        ),
        (
            "{ kind = \"plain\", type = 2,",
            "{ kind = \"plain\", type = -1,",
        ),
        // The writer's texts: a conversion missing, a name missing from each list (E14 T7c1).
        ("monsters %i\"", "monsters\""),
        ("\"seven\", \"eight\"]", "\"seven\"]"),
        ("\"mire\", \"nexus\"]", "\"mire\"]"),
        ("\"wet\", \"isles\"]", "\"wet\"]"),
    ] {
        let text = SYNTHETIC_RMG.replacen(from, to, 1);
        assert_eq!(
            compile_err(&[(SYNTHETIC_CORE, &text)], PROFILE),
            RmgCompileError::GeneratorTables("synthetic".into()),
            "{to}"
        );
    }
    let ext = format!(
        "[generator]\nheroes_roe = \"1\"\nheroes_expansions = \"0\"\nheroes_campaign = \"0\"\n\
         map_limits = []\nzone_limits = [[0, 1]]\nlayout_cos = {COS:?}\nlayout_sin = {COS:?}\n\
         terrain_towns = {:?}\nnative_terrains = {:?}\npicture_sets = [{}]\n\
         rock_pictures = []\nobject_not_entered = \"{none}\"\nobject_from_above = \"{none}\"\n\
         object_removable = \"{none}\"\nobject_decoration = \"{none}\"\n\
         object_class_groups = []\n\
         guard_threshold_low = {six:?}\nguard_threshold_high = {six:?}\n\
         guard_factor_low = {six:?}\nguard_factor_high = {six:?}\nobject_generators = []\n\
         reward_budget = [1, 2, 3, 4, 5, 6, 7]\nreward_rounding = [0, 0, 0]\n\
         seer_reward_offset = 0\nreward_creatures = [0, 0]\ndwelling_subtypes = [0, 0]\n\
         prison_heroes = [1, 1]\ndwelling_creatures = []\nmap_name = \"M\"\n\
         description = \"%s%i%i%i%i%i%s%i\"\ndescription_versions = [\"\", \"\", \"\"]\n\
         description_separator = \"\"\ndescription_human = \"\"\ndescription_town_choice = \"\"\n\
         colour_names = {eight:?}\ntown_names = {nine:?}\nwater_names = [\"\", \"\", \"\"]\n",
        [[8, -1, 0, 0]; 9],
        [8; 9],
        "{ through_dirt = false, land = false, share = 0, pictures = [] }, ".repeat(9),
        none = "0".repeat(232),
        six = [7; 6],
        eight = ["c"; 8],
        nine = ["t"; 9],
    );
    let part = compile(
        &[(SYNTHETIC_CORE, SYNTHETIC_RMG), (SYNTHETIC_EXT_CORE, &ext)],
        PROFILE,
    )
    .unwrap();
    assert_eq!(part.generator().unwrap().zone_limits, [(0, 1)]);
    assert_eq!(part.generator().unwrap().native_terrains, [8; 9]);
    assert!(part.generator().unwrap().rock_pictures.is_empty());
    assert_eq!(part.generator().unwrap().guards.factor_high, [7; 6]);
    assert!(part.generator().unwrap().objects.generators.is_empty());
    assert_eq!(
        part.generator().unwrap().object_settings_of(136).unwrap(),
        &ObjectSettings {
            not_entered: false,
            from_above: false,
            removable: false,
            decoration: false,
            class_group: 136,
        }
    );
    assert_eq!(part.generator().unwrap().texts.map_name, "M");
    // The compiler checks the settings' number too (a table built without the parser).
    let core = core(&[SYNTHETIC_CORE], PROFILE);
    let mut pack = parse_rmg(&manifest(SYNTHETIC_CORE), SYNTHETIC_RMG).unwrap();
    pack.generator.as_mut().unwrap().object_settings.pop();
    assert_eq!(
        RmgRuleset::compile(&core, &[pack]).unwrap_err(),
        RmgCompileError::GeneratorTables("synthetic".into())
    );
    assert!(
        compile(&[(SYNTHETIC_CORE, "")], PROFILE)
            .unwrap()
            .generator()
            .is_none()
    );
}

#[test]
fn packs_without_tables_compile_to_the_empty_part() {
    let part = compile(&[(SYNTHETIC_CORE, ""), (SYNTHETIC_EXT_CORE, "")], PROFILE).unwrap();
    let empty = RmgRuleset::empty(&core(&[SYNTHETIC_CORE, SYNTHETIC_EXT_CORE], PROFILE));
    assert_eq!(part, empty);
    assert!(part.templates().is_empty() && part.obstacles().is_empty());
    assert!(part.object_templates().is_empty());
    let manifest = manifest(SYNTHETIC_CORE);
    assert_eq!(parse_rmg(&manifest, "").unwrap(), RmgPack::empty(manifest));
}

#[test]
fn the_hash_covers_every_table() {
    let hash = |rmg: &str| {
        compile(&[(SYNTHETIC_CORE, rmg)], PROFILE)
            .unwrap()
            .content_hash()
    };
    let base = hash(SYNTHETIC_RMG);
    assert_eq!(base, hash(SYNTHETIC_RMG));
    for (from, to) in [
        ("base_size = 10", "base_size = 11"),
        ("value = 5000", "value = 5001"),
        ("class = 53", "class = 54"),
        ("overlap = [5, 0]", "overlap = [5, 1]"),
        ("name = \"Twin Vales\"", "name = \"Twin Vale\""),
        ("strength = \"weak\"", "strength = \"none\""),
        ("heroes_campaign = \"0001\"", "heroes_campaign = \"0011\""),
        ("zone_limits = [[113, 3]]", "zone_limits = [[113, 4]]"),
        (
            "map_limits = [[26, 200], [8, 64]]",
            "map_limits = [[8, 64], [26, 200]]",
        ),
        ("layout_cos = [10000, 9807", "layout_cos = [10000, 9808"),
        ("layout_sin = [0, 1951", "layout_sin = [0, 1952"),
        ("terrain_towns = [[1, 4", "terrain_towns = [[1, 5"),
        ("native_terrains = [2, 2", "native_terrains = [2, 3"),
        (
            "through_dirt = true, land = true, share = 40",
            "through_dirt = false, land = true, share = 40",
        ),
        ("land = true, share = 60", "land = false, share = 60"),
        ("share = 60", "share = 61"),
        (
            "pictures = [[0, 0, 1], [0, 1, 2]]",
            "pictures = [[0, 0, 1], [0, 1, 1]]",
        ),
        (
            "pictures = [[0, 0, 1], [0, 1, 2]]",
            "pictures = [[0, 0, 1], [1, 1, 2]]",
        ),
        (
            "pictures = [[0, 0, 1], [0, 1, 2]]",
            "pictures = [[0, 0, 1], [0, 0, 2]]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[0, 0, 0, 3]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[1, 0, 0, 2]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[0, 1, 0, 2]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[0, 0, 1, 2]",
        ),
        // The two terrain columns, the footprint, the colour mask, the object settings.
        (
            "editor_terrains = \"111111111\", terrains = \"000000001\"",
            "editor_terrains = \"000000001\", terrains = \"111111111\"",
        ),
        ("width = 3", "width = 4"),
        ("height = 2", "height = 3"),
        ("colour = \"111", "colour = \"011"),
        ("object_not_entered = \"0", "object_not_entered = \"1"),
        ("object_from_above = \"0", "object_from_above = \"1"),
        ("object_removable = \"0", "object_removable = \"1"),
        ("object_decoration = \"0", "object_decoration = \"1"),
        ("[[136, 135]]", "[[136, 134]]"),
        // The writer's texts (E14 T7c1).
        ("\"Synthetic Map\"", "\"Synthetic map\""),
        ("generator: %s", "generator %s"),
        ("\" (base)\"", "\" (Base)\""),
        (
            "description_separator = \"; \"",
            "description_separator = \", \"",
        ),
        ("\" plays\"", "\" is human\""),
        ("\" picks \"", "\" takes \""),
        ("\"one\"", "\"One\""),
        ("\"keep\"", "\"Keep\""),
        ("\"dry\"", "\"Dry\""),
        // The guard tables (E14 T4d2).
        (
            "guard_threshold_low = [50000",
            "guard_threshold_low = [50001",
        ),
        (
            "guard_threshold_high = [50000",
            "guard_threshold_high = [50001",
        ),
        ("guard_factor_low = [0", "guard_factor_low = [1"),
        ("guard_factor_high = [0", "guard_factor_high = [1"),
        // The object generators and their constants (E14 T5c).
        ("kind = \"plain\"", "kind = \"scholar\""),
        ("type = 2, subtype = 0", "type = 3, subtype = 0"),
        ("type = 2, subtype = 0", "type = 2, subtype = 1"),
        ("value = 100, density = 20", "value = 101, density = 20"),
        ("value = 100, density = 20", "value = 100, density = 21"),
        ("levels = [1, 1]", "levels = [1, 2]"),
        ("schools = 15", "schools = 14"),
        ("amount = 5000", "amount = 5001"),
        ("level = 1 }", "level = 2 }"),
        ("reward_budget = [5000", "reward_budget = [5001"),
        ("reward_rounding = [50", "reward_rounding = [51"),
        ("seer_reward_offset = 4000", "seer_reward_offset = 4001"),
        ("reward_creatures = [3", "reward_creatures = [2"),
        ("dwelling_subtypes = [1", "dwelling_subtypes = [0"),
        ("prison_heroes = [3", "prison_heroes = [2"),
        ("dwelling_creatures = [0", "dwelling_creatures = [1"),
        (
            "dwelling_creatures = [0, 2]",
            "dwelling_creatures = [0, 2, 1]",
        ),
        (
            "  { kind = \"plain\", type = 2, subtype = 0, value = 100, density = 20 },\n",
            "",
        ),
    ] {
        assert!(SYNTHETIC_RMG.contains(from), "{from}");
        assert_ne!(base, hash(&SYNTHETIC_RMG.replacen(from, to, 1)), "{from}");
    }
    assert_ne!(base, hash(""));
}

#[test]
fn a_later_pack_inserts_replaces_appends_and_overrides() {
    let ext = format!(
        "object_templates = [{}, {}, {}, {}]\nobject_template_overrides = [{}]\n{}\n\
         [[connection_override]]\ntemplate = 0\nconnection = 2\nzones = [2, 1]\n\n\
         [[connection_override]]\ntemplate = 2\nconnection = 0\nzones = [1, 7]\n\n\
         [[obstacle]]\ntype = 1\nsubtype = 2\nterrain = 3\nmodifiers = [0, 0, 0, 0, 0, 0, 0, 0, \
         0]\nadjacent = [9]\noverlap = [8]\n",
        line("before = 1, ", "ext_a.def"),
        line("before = 0, ", "ext_b.def"),
        line("", "ext_c.def"),
        line("before = 3, ", "ext_d.def"),
        line("line = 2, ", "ext_tree.def"),
        template("Ext", &[&connection([1, 1])]),
    );
    let part = compile(
        &[(SYNTHETIC_CORE, SYNTHETIC_RMG), (SYNTHETIC_EXT_CORE, &ext)],
        PROFILE,
    )
    .unwrap();
    assert_eq!(
        pictures(&part),
        [
            "ext_b.def",
            "synth_blank.def",
            "ext_a.def",
            "synth_mine.def",
            "ext_tree.def",
            "ext_d.def",
            "synth_town0.def",
            "synth_town1.def",
            "synth_town2.def",
            "synth_town3.def",
            "synth_town4.def",
            "synth_town5.def",
            "synth_town6.def",
            "synth_town7.def",
            "synth_town8.def",
            "synth_shipyard.def",
            "synth_gate.def",
            "synth_monolith_in.def",
            "synth_monolith_out.def",
            "synth_monolith_two.def",
            "ext_c.def"
        ]
    );
    let names: Vec<_> = part.templates().iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Twin Vales", "Ring\nof Three", "Ext"]);
    assert_eq!(part.templates()[0].connections[2].zones, [2, 1]);
    assert_eq!(part.templates()[2].connections[0].zones, [1, 7]);
    assert_eq!(part.obstacles().len(), 1);
    assert_eq!(part.obstacles()[0].adjacent, [9]);
}

#[test]
fn a_gated_override_applies_only_with_its_flag_off() {
    let rmg = format!(
        "{}\n[[connection_override]]\ntemplate = 0\nconnection = 1\nfixes = \
         \"quirk.content.rmg_8xm8_zone_ids\"\nzones = [8, 9]\n",
        template("Gated", &[&connection([1, 2]), &connection([5, 6])])
    );
    let zones = |profile| {
        compile(&[(LONE_CORE, rmg.as_str())], profile)
            .unwrap()
            .templates()[0]
            .connections
            .iter()
            .map(|c| c.zones)
            .collect::<Vec<_>>()
    };
    assert_eq!(zones("lone:on"), [[1, 2], [5, 6]]);
    assert_eq!(zones("lone:off"), [[1, 2], [8, 9]]);
    let on = compile(&[(LONE_CORE, rmg.as_str())], "lone:on").unwrap();
    let off = compile(&[(LONE_CORE, rmg.as_str())], "lone:off").unwrap();
    assert_ne!(on.content_hash(), off.content_hash());
}

#[test]
fn malformed_files_are_refused() {
    let manifest = manifest(SYNTHETIC_CORE);
    let parse = |text: &str| parse_rmg(&manifest, text);
    assert!(matches!(parse("bogus = 1"), Err(RmgPackError::Syntax(_))));
    assert!(matches!(
        parse(&SYNTHETIC_RMG.replacen("kind = \"treasure\"", "kind = \"castle\"", 1)),
        Err(RmgPackError::Syntax(_))
    ));
    // A guard table of five strengths.
    assert!(matches!(
        parse(&SYNTHETIC_RMG.replacen("[0, 2, 3, 4, 4, 6]", "[0, 2, 3, 4, 4]", 1)),
        Err(RmgPackError::Syntax(_))
    ));
    for (from, to) in [
        ("terrains = \"01100000\"", "terrains = \"0110000\""),
        ("town_types = \"000010000\"", "town_types = \"00001000x\""),
        (
            "monster_towns = \"111111111\"",
            "monster_towns = \"1111111111\"",
        ),
        (
            "editor_terrains = \"111111111\"",
            "editor_terrains = \"11111111\"",
        ),
        ("terrains = \"000000001\"", "terrains = \"00000001\""),
        // A colour mask of 47 marks or with another character; a footprint of no or too many
        // columns or rows.
        ("colour = \"111", "colour = \"11"),
        ("colour = \"111", "colour = \"x11"),
        ("width = 3", "width = 0"),
        ("width = 3", "width = 9"),
        ("height = 2", "height = 0"),
        ("height = 2", "height = 7"),
        // Object settings of 231 or 233 marks, or with another character; a class past 231.
        ("object_not_entered = \"0", "object_not_entered = \""),
        ("object_from_above = \"0", "object_from_above = \"00"),
        ("object_removable = \"0", "object_removable = \"x"),
        ("object_decoration = \"0", "object_decoration = \"x"),
        ("[[136, 135]]", "[[232, 135]]"),
        ("heroes_roe = \"1101\"", "heroes_roe = \"11x1\""),
        // A flag or a variant of 2, more than 127 pictures in a set or in rock's.
        (
            "pictures = [[0, 0, 1], [0, 1, 2]]",
            "pictures = [[0, 0, 1], [0, 2, 2]]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[0, 2, 0, 2]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[0, 0, 2, 2]",
        ),
        (
            "pictures = [[0, 0, 1], [0, 1, 2]]",
            "pictures = [[0, 0, 100], [0, 1, 28]]",
        ),
        (
            "rock_pictures = [[0, 0, 0, 2]",
            "rock_pictures = [[0, 0, 0, 127]",
        ),
        (
            "actions = \"100000000000000000000000000000000000000000000000\"",
            "actions = \"10000000000000000000000000000000000000000000000\"",
        ),
        // A zone of a size step 2's borders would never end with.
        ("base_size = 10", "base_size = -10"),
        ("base_size = 10", "base_size = 1000001"),
        // An object generator without its subtype, with one per prototype, with another kind's
        // field or without its own (E14 T5c).
        ("type = 2, subtype = 0, ", "type = 2, "),
        ("type = 10, value", "type = 10, subtype = 0, value"),
        ("density = 20 }", "density = 20, amount = 1 }"),
        ("amount = 0 }", "level = 0 }"),
        ("level = 1 }", "amount = 1 }"),
        ("levels = [1, 1], schools = 15", "levels = [1, 1]"),
        (
            "value = -1, density = 40 }",
            "value = -1, density = 40, schools = 1 }",
        ),
    ] {
        assert!(SYNTHETIC_RMG.contains(from), "{from}");
        assert!(
            matches!(
                parse(&SYNTHETIC_RMG.replacen(from, to, 1)),
                Err(RmgPackError::Invalid(_))
            ),
            "{to}"
        );
    }
    for text in [
        format!("object_templates = [{}]", line("line = 0, ", "a.def")),
        format!("object_template_overrides = [{}]", line("", "a.def")),
        format!(
            "object_template_overrides = [{}]",
            line("line = 0, before = 0, ", "a.def")
        ),
        format!(
            "object_template_overrides = [{}]",
            line("line = 0, ", "a.def").replace("\"000000001\"", "\"00000000x\"")
        ),
    ] {
        assert!(
            matches!(parse(&text), Err(RmgPackError::Invalid(_))),
            "{text}"
        );
    }
    assert!(matches!(
        compile(&[("[pack]\nid = \"Bad Id\"", "")], PROFILE),
        Err(RmgPackError::Core(_))
    ));
}

#[test]
fn the_packs_must_be_the_cores() {
    let core = core(&[SYNTHETIC_CORE, SYNTHETIC_EXT_CORE], PROFILE);
    let base = RmgPack::empty(manifest(SYNTHETIC_CORE));
    let ext = RmgPack::empty(manifest(SYNTHETIC_EXT_CORE));
    let mut stranger = base.clone();
    stranger.manifest.version = String::from("9.9.9");
    let mut orphan = ext.clone();
    orphan.manifest.depends = vec![String::from("elsewhere")];
    for (packs, error) in [
        (
            vec![base.clone(), stranger],
            RmgCompileError::UnknownPack(String::from("synthetic@9.9.9")),
        ),
        (
            vec![base.clone(), base.clone()],
            RmgCompileError::DuplicatePack(String::from("synthetic")),
        ),
        (
            vec![base.clone()],
            RmgCompileError::MissingPack(String::from("synthetic-ext")),
        ),
        (
            vec![base.clone(), orphan],
            RmgCompileError::UnknownDependency {
                pack: String::from("synthetic-ext"),
                dependency: String::from("elsewhere"),
            },
        ),
    ] {
        assert_eq!(RmgRuleset::compile(&core, &packs), Err(error));
    }
    assert!(RmgRuleset::compile(&core, &[ext, base]).is_ok());
}

#[test]
fn references_must_be_of_the_table_and_the_closure() {
    let two = |ext: &str| {
        compile_err(
            &[(SYNTHETIC_CORE, SYNTHETIC_RMG), (SYNTHETIC_EXT_CORE, ext)],
            PROFILE,
        )
    };
    let pack = || String::from("synthetic-ext");
    assert_eq!(
        two(&format!(
            "object_template_overrides = [{}]",
            line("line = 17, ", "a.def")
        )),
        RmgCompileError::ObjectLine {
            pack: pack(),
            line: 17
        }
    );
    assert_eq!(
        two(&format!(
            "object_templates = [{}]",
            line("before = 18, ", "a.def")
        )),
        RmgCompileError::ObjectLine {
            pack: pack(),
            line: 18
        }
    );
    assert_eq!(
        two(&format!(
            "object_template_overrides = [{}, {}]",
            line("line = 1, ", "a.def"),
            line("line = 1, ", "b.def")
        )),
        RmgCompileError::DuplicateObjectOverride {
            pack: pack(),
            line: 1
        }
    );
    assert_eq!(
        two("[[connection_override]]\ntemplate = 2\nconnection = 0\nzones = [1, 1]\n"),
        RmgCompileError::Template {
            pack: pack(),
            template: 2
        }
    );
    assert_eq!(
        two("[[connection_override]]\ntemplate = 1\nconnection = 2\nzones = [1, 1]\n"),
        RmgCompileError::Connection {
            pack: pack(),
            template: 1,
            connection: 2
        }
    );
    for flag in ["quirk.battle.no_luck_without_hero", "quirk.content.unknown"] {
        assert_eq!(
            two(&format!(
                "[[connection_override]]\ntemplate = 1\nconnection = 0\nfixes = \"{flag}\"\nzones \
                 = [1, 1]\n"
            )),
            RmgCompileError::NotADataQuirk(String::from(flag))
        );
    }
    assert_eq!(
        two(&SYNTHETIC_RMG.replacen("adjacent = [5, 5]", "adjacent = [5]", 1)),
        RmgCompileError::ObstacleScores {
            pack: pack(),
            obstacle: 1
        }
    );
    assert_eq!(
        two(&SYNTHETIC_RMG.replacen("overlap = [5, 0]", "overlap = [5, 0, 1]", 1)),
        RmgCompileError::ObstacleScores {
            pack: pack(),
            obstacle: 0
        }
    );
    // `lone` loads first and `synthetic` does not depend on it: its lines and templates are not
    // of `synthetic`'s closure.
    let lone = format!(
        "object_templates = [{}]\n{}",
        line("", "lone.def"),
        template("Lone", &[&connection([1, 1])])
    );
    let after_lone = |rmg: &str| compile_err(&[(LONE_CORE, &lone), (SYNTHETIC_CORE, rmg)], PROFILE);
    let synthetic = || String::from("synthetic");
    assert_eq!(
        after_lone(&format!(
            "object_template_overrides = [{}]",
            line("line = 0, ", "a.def")
        )),
        RmgCompileError::ObjectLine {
            pack: synthetic(),
            line: 0
        }
    );
    assert_eq!(
        after_lone(&format!(
            "object_templates = [{}]",
            line("before = 0, ", "a.def")
        )),
        RmgCompileError::ObjectLine {
            pack: synthetic(),
            line: 0
        }
    );
    assert_eq!(
        after_lone("[[connection_override]]\ntemplate = 0\nconnection = 0\nzones = [1, 1]\n"),
        RmgCompileError::Template {
            pack: synthetic(),
            template: 0
        }
    );
}

/// A core pack after `synthetic` of `factions` factions and `terrains` terrains, without
/// creatures.
fn wide_core(factions: usize, terrains: usize) -> String {
    let mut text = String::from("[pack]\nid = \"wide\"\nversion = \"0.1.0\"\ndepends = []\n");
    for t in 0..terrains {
        text += &format!("\n[[terrain]]\nid = \"t{t}\"\nname = \"T{t}\"\n");
    }
    for f in 0..factions {
        text += &format!("\n[[faction]]\nid = \"f{f}\"\nname = \"F{f}\"\n");
    }
    text
}

/// E18's CT-86, CT-87 (factions) and CT-91, CT-92 (terrains): the generator's town masks, draws
/// `% 9`, terrain marks and tables are SoD's (ADR-0031 O1), so a core of more than its nine town
/// types or ten terrains (rock among them) is refused before the packs, not resized; SoD's counts
/// compile (`synthetic` has one faction and two terrains).
#[test]
fn a_core_past_sods_factions_or_terrains_is_refused() {
    let with = |factions, terrains| {
        let wide = wide_core(factions, terrains);
        compile(&[(SYNTHETIC_CORE, SYNTHETIC_RMG), (&wide, "")], PROFILE)
    };
    assert!(with(8, 8).is_ok());
    assert_eq!(
        with(9, 8),
        Err(RmgPackError::Compile(RmgCompileError::Factions(10)))
    );
    assert_eq!(
        with(8, 9),
        Err(RmgPackError::Compile(RmgCompileError::Terrains(11)))
    );
    assert_eq!((usize::from(TOWN_TYPES), MAX_TERRAINS), (9, 10));
    let (core, _) = compile_with_core(&ORIGINAL_PACKS, "base:faithful").unwrap();
    assert_eq!((core.factions().len(), core.terrains().len()), (9, 10));
}

/// E18's CT-96 and CT-89: an `objects.txt` line of a class past the generator's 232, or among the
/// monsters (class group 54) past the 145 creatures the guards read, is refused, naming the pack
/// that gave it (the original files no line past 232 and faults on such a monster); the last of
/// each compiles.
#[test]
fn object_lines_past_sods_classes_are_refused() {
    let ext = |class: u32, subclass: u32| {
        let line = line("", "x.def").replace(
            "class = 5, subclass = 1",
            &format!("class = {class}, subclass = {subclass}"),
        );
        compile(
            &[
                (SYNTHETIC_CORE, SYNTHETIC_RMG),
                (
                    SYNTHETIC_EXT_CORE,
                    format!("object_templates = [{line}]").as_str(),
                ),
            ],
            PROFILE,
        )
        .map(|_| ())
    };
    let refused = |e| Err(RmgPackError::Compile(e));
    assert_eq!(ext(231, 9), Ok(()));
    assert_eq!(ext(54, 144), Ok(()));
    assert_eq!(
        ext(232, 0),
        refused(RmgCompileError::ObjectClass {
            pack: String::from("synthetic-ext"),
            picture: String::from("x.def"),
            class: 232,
        })
    );
    assert_eq!(
        ext(54, 145),
        refused(RmgCompileError::Monster {
            pack: String::from("synthetic-ext"),
            picture: String::from("x.def"),
            subclass: 145,
        })
    );
    // A monster past the creatures in the class's own group, without the generator's settings.
    assert_eq!(
        compile(
            &[(
                LONE_CORE,
                format!(
                    "object_templates = [{}]",
                    line("", "m.def")
                        .replace("class = 5, subclass = 1", "class = 54, subclass = 200")
                )
                .as_str()
            )],
            "lone:on"
        )
        .map(|_| ()),
        refused(RmgCompileError::Monster {
            pack: String::from("lone"),
            picture: String::from("m.def"),
            subclass: 200,
        })
    );
}

/// E18's CT-95: a cell keeps its zone's index in a signed byte, so a template of more than 127
/// zones is refused; one of 127 compiles.
#[test]
fn a_template_past_127_zones_is_refused() {
    let zones = |n: usize| {
        let one = template("Many", &[]);
        let (head, rest) = one.split_once("zones = [").unwrap();
        let (zone, tail) = rest.split_once("}]\n").unwrap();
        let list: Vec<String> = (1..=n)
            .map(|id| format!("{}}}", zone.replacen("id = 1,", &format!("id = {id},"), 1)))
            .collect();
        let text = format!("{head}zones = [{}]\n{tail}", list.join(", "));
        compile(&[(LONE_CORE, text.as_str())], "lone:on")
            .map(|part| part.templates()[0].zones.len())
    };
    assert_eq!(zones(MAX_ZONES), Ok(127));
    assert_eq!(
        zones(128),
        Err(RmgPackError::Compile(RmgCompileError::Zones {
            pack: String::from("lone"),
            template: String::from("Many"),
        }))
    );
}

// covers: RMG-CON-021
/// E18's CT-90: the guards take a creature's town by its faction's key (Castle 0 to Conflux 8),
/// not by the faction's handle; a faction without one is past Conflux (9), which no zone allows.
#[test]
fn the_guards_take_a_creatures_town_by_its_factions_key() {
    let creature = |id: &str, faction: &str| {
        format!(
            "\n[[creature]]\nid = \"{id}\"\nname = \"C\"\nplural = \"Cs\"\nfaction = \"{faction}\"\n\
             level = 1\nspeed = 4\ncost = {{ gold = 10 }}\ngrowth = 1\nfight_value = 1\nai_value = \
             1\nadventure_count = [1, 2]\nflags = []\n"
        )
    };
    let text = format!(
        "[pack]\nid = \"base\"\nversion = \"0.1.0\"\ndepends = []\n\n[[resource]]\nid = \
         \"gold\"\nname = \"Gold\"\n\n[[faction]]\nid = \"vale\"\nname = \"Vale\"\n\n[[faction]]\nid \
         = \"rampart\"\nname = \"Rampart\"\n\n[[faction]]\nid = \"castle\"\nname = \
         \"Castle\"\n{}{}{}\n[[profile]]\nid = \"p\"\nquirks = {{}}\n",
        creature("pikeman", "castle"),
        creature("halberdier", "vale"),
        creature("archer", "rampart"),
    );
    let table = guard_creatures(&core(&[&text], "base:p"));
    let towns: Vec<i32> = table[..4].iter().map(|c| c.faction).collect();
    assert_eq!(towns, [0, 9, 1, GuardCreature::UNUSED.faction]);
}

#[test]
fn every_error_has_a_message() {
    let pack = || String::from("p");
    let compile_errors = [
        RmgCompileError::UnknownPack(pack()),
        RmgCompileError::DuplicatePack(pack()),
        RmgCompileError::MissingPack(pack()),
        RmgCompileError::UnknownDependency {
            pack: pack(),
            dependency: pack(),
        },
        RmgCompileError::ObjectLine {
            pack: pack(),
            line: 1,
        },
        RmgCompileError::DuplicateObjectOverride {
            pack: pack(),
            line: 1,
        },
        RmgCompileError::Template {
            pack: pack(),
            template: 1,
        },
        RmgCompileError::Connection {
            pack: pack(),
            template: 1,
            connection: 2,
        },
        RmgCompileError::NotADataQuirk(pack()),
        RmgCompileError::ObstacleScores {
            pack: pack(),
            obstacle: 1,
        },
        RmgCompileError::GeneratorTables(pack()),
        RmgCompileError::Factions(10),
        RmgCompileError::Terrains(11),
        RmgCompileError::ObjectClass {
            pack: pack(),
            picture: pack(),
            class: 232,
        },
        RmgCompileError::Monster {
            pack: pack(),
            picture: pack(),
            subclass: 145,
        },
        RmgCompileError::Zones {
            pack: pack(),
            template: pack(),
        },
    ];
    for e in compile_errors.iter().cloned() {
        assert!(!e.to_string().is_empty());
        assert!(!RmgPackError::from(e).to_string().is_empty());
    }
    for e in [
        RmgPackError::Syntax(pack()),
        RmgPackError::Invalid(pack()),
        RmgPackError::Core(PackError::Syntax(pack())),
    ] {
        assert!(!e.to_string().is_empty());
    }
}

/// The original tables' counts (survey `E14-generator.md` §3.1's sanity table): templates, zones
/// by kind, connections and the never-kept ones (columns 81 to 84 empty), `objects.txt`'s lines,
/// the obstacles.
#[test]
fn the_original_tables_are_the_surveys() {
    let counts = |packs: &[PackTexts<'_>]| {
        let part = compile(packs, "base:faithful").unwrap();
        let zones = part.templates().iter().flat_map(|t| &t.zones);
        let mut kinds = [0; 4];
        zones.for_each(|z| kinds[usize::try_from(z.kind.value()).unwrap()] += 1);
        let connections: Vec<_> = part
            .templates()
            .iter()
            .flat_map(|t| &t.connections)
            .collect();
        let never = connections.iter().filter(|c| c.humans[1] == 0).count();
        assert!(part.obstacles().iter().all(|o| o.adjacent.len() == 109));
        (
            part.templates().len(),
            kinds,
            connections.len(),
            never,
            part.object_templates().len(),
            part.obstacles().len(),
        )
    };
    assert_eq!(
        counts(&ORIGINAL_PACKS[..2]),
        (50, [222, 30, 308, 56], 833, 6, 1221, 109)
    );
    assert_eq!(
        counts(&ORIGINAL_PACKS),
        (53, [236, 30, 323, 57], 869, 7, 1326, 109)
    );
    let part = compile(&ORIGINAL_PACKS, "base:faithful").unwrap();
    let names: Vec<_> = part.templates()[50..]
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(
        names,
        ["Golems Aplenty", "Monk's Retreat", "Rise of Phoenix"]
    );
    assert!(
        part.templates()
            .iter()
            .any(|t| t.name == "Meeting \nin Muzgob")
    );
    assert_eq!(
        part.templates()
            .iter()
            .filter(|t| t.name == "6LM10")
            .count(),
        2
    );
}

/// RMG-QUIRK-22: 8XM8's six decimal first zones as `c_atoi` reads them in `faithful`, the series
/// continued in `strict-fixed` (the gated override of the AB pack), in AB's table and SoD's.
#[test]
fn eight_xm8s_zone_ids_follow_the_flag() {
    let first_zones = |packs: &[PackTexts<'_>], profile| {
        let part = compile(packs, profile).unwrap();
        let [t] = part
            .templates()
            .iter()
            .filter(|t| t.name == "8XM8")
            .collect::<Vec<_>>()[..]
        else {
            panic!("one 8XM8");
        };
        t.connections[10..16]
            .iter()
            .map(|c| c.zones)
            .collect::<Vec<_>>()
    };
    for packs in [&ORIGINAL_PACKS[..2], &ORIGINAL_PACKS[..]] {
        assert_eq!(
            first_zones(packs, "base:faithful"),
            [[5, 37], [6, 38], [6, 41], [7, 42], [7, 47], [7, 48]]
        );
        assert_eq!(
            first_zones(packs, "base:strict-fixed"),
            [[6, 37], [6, 38], [7, 41], [7, 42], [8, 47], [8, 48]]
        );
    }
}

mod attempts;
mod digest;
mod fairest;
mod game;
mod generate;
mod look;
mod objective;
mod repair;
mod thicket;
