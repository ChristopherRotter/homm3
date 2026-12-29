//! Tests of the town pack format (E09 T5a1), on the synthetic packs' files (E09 T5b2a).

use h3_content::FactionId;
use h3_towns::{
    Building, BuildingId, BuildingSet, Counts, Dwelling, GrowthInputs, Horde, MAX_LINES,
    PrimarySkill, RecruitSource, Town, TownRecord, VisitPrimary, WeekKind,
};

use super::*;

const PROFILE: &str = "synthetic:faithful";

/// The synthetic pack's file: the parameters and a record of `vale` (its two levels).
const VALE: &str = SYNTHETIC_TOWNS;

/// The synthetic expansion's file: an override of `vale` (since E09 T91f appending its third line
/// and that line's dwelling).
const VALE_OVERRIDE: &str = SYNTHETIC_EXT_TOWNS;

fn compiled() -> TownRuleset {
    compile(
        &[
            (h3_pack::SYNTHETIC_CORE, VALE),
            (h3_pack::SYNTHETIC_EXT_CORE, VALE_OVERRIDE),
        ],
        PROFILE,
    )
    .unwrap()
}

fn core(texts: &[&str]) -> Ruleset {
    let packs: Vec<_> = texts
        .iter()
        .map(|t| h3_pack::parse_pack(t).unwrap())
        .collect();
    Ruleset::compile(&packs, PROFILE).unwrap()
}

fn vale(part: &TownRuleset) -> &TownRecord {
    &part.towns()[0]
}

fn building<'a>(record: &'a TownRecord, key: &str) -> &'a Building {
    record
        .building(record.building_by_key(key).unwrap())
        .unwrap()
}

#[test]
fn an_override_s_building_changes_parse() {
    // E34 M2 T2d3: each field optional, the resources' keys resolved.
    let read = |text: &str| parse(&format!("[[town_override]]\nfaction = \"vale\"\n{text}"));
    let change = "[[town_override.building_change]]\nkey = \"tavern\"\n";
    let pack = read(&format!(
        "{change}name = \"Inn\"\ncost = {{ coin = 5, \"q:gem\" = 1 }}\nrequires = [\"fort\"]\n{change}"
    ))
    .unwrap();
    let [whole, empty] = pack.overrides[0].patch.building_changes.as_slice() else {
        panic!("{:?}", pack.overrides)
    };
    assert_eq!(
        (whole.key.as_str(), whole.name.as_deref()),
        ("tavern", Some("Inn"))
    );
    let cost: Vec<(&str, u32)> = (whole.cost.iter().flatten())
        .map(|(k, n)| (k.name(), *n))
        .collect();
    assert_eq!(cost, [("coin", 5), ("gem", 1)]);
    assert_eq!(whole.requires.as_deref(), Some(&["fort".to_owned()][..]));
    let nothing = BuildingChange {
        key: "tavern".to_owned(),
        ..BuildingChange::default()
    };
    assert_eq!(*empty, nothing);
    assert!(read(&format!("{change}slot = 1\n")).is_err());
    assert!(read(&format!("{change}cost = {{ \"a:b:c\" = 1 }}\n")).is_err());
}

#[test]
fn the_synthetic_record_compiles_with_its_override() {
    let core = core(&[h3_pack::SYNTHETIC_CORE, h3_pack::SYNTHETIC_EXT_CORE]);
    let part = compiled();
    assert_eq!(part.core_hash(), core.content_hash());
    assert_eq!(part.towns().len(), 1);
    let record = vale(&part);
    assert_eq!(Some(record.faction), core.faction_by_key("synthetic:vale"));
    assert_eq!(part.town(record.faction), Some(record));
    assert_eq!(
        (record.moat, record.siege_obstacles),
        (Moat::Damaging, true)
    );
    let shard = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "synthetic:shard")
        .unwrap();
    assert_eq!(record.silo.len(), 1);
    assert_eq!((record.silo[0].0.index(), record.silo[0].1), (shard, 3));
    let levels: Vec<_> = record
        .creatures
        .iter()
        .map(|l| (l.level, l.steps.clone()))
        .collect();
    assert_eq!(
        levels,
        [
            (1, vec![core.creature_by_key("synthetic:spearman").unwrap()]),
            (2, vec![core.creature_by_key("synthetic:brute").unwrap()]),
            (
                8,
                vec![core.creature_by_key("synthetic-ext:colossus").unwrap()]
            ),
        ]
    );
    // The part's tree (E09 T91b): lines of one step, line n's index n − 1 (T91d1); since T91f the
    // expansion's third line of level 8 (the record's two, levels 1 and 2), so three indexes.
    assert_eq!((part.lines(), part.steps(), part.levels()), (3, 1, 8));
    assert_eq!(part.indexes(), 3);
    assert_eq!((part.index_of(3, 0), part.index_of(1, 1)), (Some(2), None));
    assert_eq!((part.line_step(2), part.line_step(3)), (Some((3, 0)), None));
    assert_eq!(part.params().unwrap().capitol_demoted_to, "city_hall");
    assert_eq!(part.params().unwrap().neutral_garrison[1].count, [5, 7]);
    let params = part.params().unwrap();
    // E09 T25a: the growth's parameters.
    assert_eq!(
        params.week,
        WeekParams {
            creature_chance: [1, 3],
            creature_bonus: 4,
        }
    );
    assert_eq!(
        params.garrison_week,
        GarrisonWeekParams {
            odds: [30, 70],
            out_of: 100,
            weights: vec![2, 3, 4],
            weeks: 6,
            upgrade: 10,
        }
    );
    // A record's `roe` as written.
    let text = VALE.replace(
        r#"creatures = [["spearman"], ["synthetic:brute"]]"#,
        "creatures = [[\"spearman\"], [\"synthetic:brute\"]]\nroe = false",
    );
    assert!(!parse(&text).unwrap().towns[0].roe);
    // E09 T36: the hire's price and the tavern weights by the core's class index (the expansion's
    // override changes the Sage's 3 to 4).
    let coin = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "synthetic:coin")
        .unwrap();
    let price: Vec<_> = params
        .hire_price
        .iter()
        .map(|&(r, a)| (r.index(), a))
        .collect();
    assert_eq!(price, [(coin, 2000)]);
    // E09 T39b1: the Thieves' Guild's resource rows, the coin's, the shard's and none.
    let shard = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "synthetic:shard")
        .unwrap();
    let rows = params
        .guild_resources
        .clone()
        .map(|row| row.iter().map(|r| r.index()).collect::<Vec<_>>());
    assert_eq!(rows, [vec![coin], vec![shard], vec![]]);
    let class = |k: &str| {
        core.hero_classes()
            .iter()
            .position(|c| c.key.as_str() == k)
            .unwrap()
    };
    let mut weights = vec![0; core.hero_classes().len()];
    weights[class("synthetic:warden")] = 7;
    weights[class("synthetic:sage")] = 4;
    assert_eq!(record.tavern, weights);
    // E09 T46: the guild's parameters and the record's guild weights by the core's spell index.
    assert_eq!(params.guild_slots, [4, 3, 3, 2, 1]);
    let book: Vec<_> = params
        .spell_book_price
        .iter()
        .map(|&(r, a)| (r.index(), a))
        .collect();
    assert_eq!((book, params.vortex_factor), (vec![(coin, 400)], 3));
    let spell = |k: &str| core.spell_by_key(k).unwrap();
    let mut guild = vec![0; core.spells().len()];
    for (k, w) in [
        ("synthetic:spark", 60),
        ("synthetic:hasten", 40),
        ("synthetic:farsight", 100),
        ("synthetic:ward", 70),
        ("synthetic:fury", 30),
    ] {
        guild[spell(k).index()] = w;
        assert_eq!(record.guild_weight(spell(k)), w);
    }
    assert_eq!(record.guild, guild);
}

#[test]
fn the_expansion_s_appended_line_plays_through_the_part() {
    // covers: TWN-GRO-001, TWN-GRO-003, TWN-REC-001, TWN-EVT-004
    // E09 T91f (E18's CT-75, survey §3 (c); design §169's criterion 3): the expansion's override
    // appends `vale`'s third line, the level-8 colossus, and its dwelling, as WoG's 8th level
    // onto SoD's records; the record's buildings keep their ids, the den after them.
    let core = core(&[h3_pack::SYNTHETIC_CORE, h3_pack::SYNTHETIC_EXT_CORE]);
    let part = compiled();
    let record = vale(&part);
    let colossus = core.creature_by_key("synthetic-ext:colossus").unwrap();
    let own = compile(&[(h3_pack::SYNTHETIC_CORE, VALE)], PROFILE).unwrap();
    let count = vale(&own).buildings.len();
    let id = |k: &str| record.building_by_key(k).unwrap();
    let den = id("colossus_den");
    assert_eq!(den.index(), count);
    assert_eq!(
        vale(&own).building_by_key("dwelling_2"),
        Some(id("dwelling_2"))
    );
    let roles = building(record, "colossus_den").roles;
    assert_eq!(roles.dwelling, Some(Dwelling { line: 3, step: 0 }));
    let index = part.index_of(3, 0).unwrap();
    assert_eq!(part.index_creature(record, index), Some(colossus));
    // The build: the den once the level-2 dwelling stands (its requirements closed: the first
    // dwelling and the fort).
    let set = |keys: &[&str]| keys.iter().fold(BuildingSet::EMPTY, |s, &k| s.with(id(k)));
    let below = set(&["fort", "dwelling_1"]);
    let town = |built: BuildingSet| Town::new(record.faction, built, BuildingSet::EMPTY);
    assert!(!h3_towns::buildable(&town(below), &part, false, false).contains(den));
    let standing = set(&["fort", "dwelling_1", "dwelling_2"]);
    assert!(h3_towns::buildable(&town(standing), &part, false, false).contains(den));
    // The growth: none without the den; with it the colossus's, the Legion by the line's level
    // (8, the capacity's last) and nothing by level 7.
    let built = town(standing.with(den));
    let owned = |level: usize| {
        let mut inputs = GrowthInputs::NEUTRAL;
        inputs.owned = true;
        if let Some(legion) = inputs.legion.get_mut(level.wrapping_sub(1)) {
            *legion = 3;
        }
        inputs
    };
    let grows =
        |town: &Town, inputs: &GrowthInputs| h3_towns::growth(town, &part, &core, index, inputs);
    assert_eq!(grows(&town(standing), &owned(8)), 0);
    let base = grows(&built, &owned(0));
    assert_eq!(base, core.creature_info(colossus).unwrap().growth);
    assert_eq!(
        (grows(&built, &owned(8)), grows(&built, &owned(7))),
        (base + 3, base)
    );
    // The week of the line (its base's growth more), the hire from the one count, an event's
    // creatures by line (lost without the den).
    let week = WeekKind::of([colossus], 4);
    let grown = h3_towns::week_growth(&built, &part, &core, &week, &owned(0));
    assert_eq!(grown.available(index), base + week.bonus(&part));
    let source = RecruitSource::Index(u8::try_from(index).unwrap());
    let stock = h3_towns::recruit_stock(&grown, &part, source);
    assert_eq!(stock, [(colossus, grown.available(index))]);
    assert_eq!(
        h3_towns::check_recruit(&grown, &part, source, (colossus, 1)),
        Ok(())
    );
    let event = h3_towns::event_creatures(&built, &part, &[0, 0, 4]);
    assert_eq!(event.available(index), 4);
    let lost = h3_towns::event_creatures(&town(standing), &part, &[0, 0, 4]);
    assert_eq!(lost.available(index), 0);
    // The view's counts: the part's three indexes.
    let counts = Counts::from_fn(part.indexes(), |at| event.available(at));
    assert_eq!(counts.as_slice(), [0, 0, 4]);
}

#[test]
fn the_roles_parse() {
    let part = compiled();
    let record = vale(&part);
    let village = building(record, "village_hall");
    assert_eq!(
        (village.name.as_str(), village.slot, village.roles.hall),
        ("Village Hall", Some(10), Some(1))
    );
    let capitol = building(record, "capitol");
    assert_eq!(capitol.supersedes.bits(), 0b111);
    assert_eq!(building(record, "castle").roles.fort, Some(3));
    let tavern = building(record, "tavern").roles;
    assert!(tavern.tavern && tavern.morale == 1);
    assert!(building(record, "silo").roles.silo);
    let grail = building(record, "grail").roles;
    assert!(grail.grail && grail.escape_tunnel && grail.luck == 2);
    assert_eq!(
        grail.defender,
        DefenderBonus {
            attack: 2,
            defense: 0,
            power: 0,
            mana: 150,
        }
    );
    assert_eq!(grail.reveal, Some(Reveal::All));
    assert_eq!(
        building(record, "lookout").roles.reveal,
        Some(Reveal::Radius(20))
    );
    assert_eq!(
        building(record, "dwelling_2").roles.dwelling,
        Some(Dwelling { line: 2, step: 0 })
    );
    let horde_up = building(record, "horde_up");
    let horde = record.building_by_key("horde").unwrap();
    assert_eq!(horde_up.forbidden_with, Some(horde));
    let dwelling_2 = record.building_by_key("dwelling_2").unwrap();
    assert_eq!(
        horde_up.auto_with,
        BuildingSet::EMPTY.with(horde).with(dwelling_2)
    );
    assert!(horde_up.supersedes.contains(horde) && horde_up.supersedes.contains(dwelling_2));
    assert_eq!(building(record, "horde").auto_with, BuildingSet::EMPTY);
    assert_eq!(
        record.building(record.capitol_demoted_to).unwrap().key,
        "city_hall"
    );
    // Increment 3's (E09 T25a): the horde of level 2 (its upgrade has no role: `vale` has no
    // upgrades), the Lookout the Portal of Summoning, the Grail every week level 1's, `roe`.
    assert_eq!(
        building(record, "horde").roles.horde,
        Some(Horde { line: 2, step: 0 })
    );
    assert_eq!(horde_up.roles.horde, None);
    assert!(building(record, "lookout").roles.portal);
    assert_eq!(
        record.buildings.iter().filter(|b| b.roles.portal).count(),
        1
    );
    assert_eq!(grail.week_of, Some(1));
    assert!(record.roe);
    // Increment 5's (E09 T46): two guild levels, the Library, the Mana Vortex, the Grail's Aurora.
    let guild_1 = record.building_by_key("mage_guild_1").unwrap();
    let guild_2 = building(record, "mage_guild_2");
    assert_eq!(
        (
            building(record, "mage_guild_1").roles.guild,
            guild_2.roles.guild
        ),
        (Some(1), Some(2))
    );
    assert!(guild_2.supersedes.contains(guild_1));
    assert!(building(record, "library").roles.library);
    assert!(building(record, "mana_vortex").roles.mana_vortex);
    assert!(grail.aurora && !grail.library && !grail.mana_vortex && grail.guild.is_none());
    assert!(
        record
            .building(BuildingId::from_index(63).unwrap())
            .is_none()
    );
}

#[test]
fn the_requirements_costs_and_the_shipyard_parse() {
    // E09 T16a: the direct requirements closed, the costs in the core's resource order.
    let part = compiled();
    let record = vale(&part);
    let id = |k: &str| record.building_by_key(k).unwrap();
    let set = |keys: &[&str]| {
        keys.iter()
            .fold(BuildingSet::EMPTY, |set, &k| set.with(id(k)))
    };
    assert_eq!(
        building(record, "capitol").requires,
        set(&[
            "city_hall",
            "town_hall",
            "tavern",
            "castle",
            "citadel",
            "fort"
        ])
    );
    assert_eq!(
        building(record, "horde_up").requires,
        set(&["horde", "dwelling_2", "dwelling_1", "fort"])
    );
    assert_eq!(
        building(record, "village_hall").requires,
        BuildingSet::EMPTY
    );
    let core = core(&[h3_pack::SYNTHETIC_CORE, h3_pack::SYNTHETIC_EXT_CORE]);
    let resource = |k: &str| {
        let index = core.resources().iter().position(|r| r.key.as_str() == k);
        index.and_then(h3_content::ResourceId::from_index).unwrap()
    };
    let (coin, shard) = (resource("synthetic:coin"), resource("synthetic:shard"));
    assert_eq!(
        building(record, "capitol").cost,
        [(coin, 10_000), (shard, 10)]
    );
    assert_eq!(building(record, "horde_up").cost, [(coin, 1000)]);
    assert!(building(record, "grail").cost.is_empty());
    let shipyard = building(record, "shipyard");
    assert!(shipyard.roles.shipyard);
    assert_eq!(
        (shipyard.requires, shipyard.cost.as_slice()),
        (set(&["tavern"]), [(coin, 2000), (shard, 20)].as_slice())
    );
    assert_eq!(
        record.buildings.iter().filter(|b| b.roles.shipyard).count(),
        1
    );
    // A cost's key of another pack, as a silo's.
    let text = VALE.replace(
        "cost = { coin = 2500 }",
        r#"cost = { "synthetic:shard" = 7 }"#,
    );
    let pack = parse(&text).unwrap();
    let town_hall = pack.towns[0]
        .buildings
        .iter()
        .find(|b| b.key == "town_hall")
        .unwrap();
    assert_eq!(town_hall.requires, ["tavern"]);
    assert_eq!(
        town_hall
            .cost
            .iter()
            .map(|(k, a)| (k.as_str(), *a))
            .collect::<Vec<_>>(),
        [("synthetic:shard", 7)]
    );
}

// covers: TWN-TRD-001
#[test]
fn the_trades_parse() {
    // E09 T56: the trades' parameters, the packs' Transformer dragons, the roles, the war machines.
    let part = compiled();
    let core = core(&[h3_pack::SYNTHETIC_CORE, h3_pack::SYNTHETIC_EXT_CORE]);
    let params = part.params().unwrap();
    use h3_content::ArtifactClass as C;
    assert_eq!(
        params.merchants_stock,
        [C::Treasure, C::Minor, C::Minor, C::Relic]
    );
    let resource = |k: &str| {
        let index = core.resources().iter().position(|r| r.key.as_str() == k);
        index.and_then(h3_content::ResourceId::from_index).unwrap()
    };
    let (coin, shard) = (resource("synthetic:coin"), resource("synthetic:shard"));
    assert_eq!(params.boat_price, [(coin, 800), (shard, 5)]);
    assert_eq!(params.boat_type, 2);
    let skills = ["warding", "stormcraft", "parley"]
        .map(|k| core.skill_by_key(&format!("synthetic:{k}")).unwrap());
    assert_eq!(params.university_skills, skills);
    assert_eq!(params.university_price, [(coin, 1500), (shard, 1)]);
    let creature = |k: &str| core.creature_by_key(k).unwrap();
    assert_eq!(params.transformer_into, creature("synthetic:shade"));
    assert_eq!(params.transformer_dragons_into, creature("synthetic:wisp"));
    let mut dragons = [
        creature("synthetic:drake"),
        creature("synthetic:brute"),
        creature("synthetic-ext:lurker"),
    ];
    dragons.sort_unstable();
    assert_eq!(params.transformer_dragons, dragons);
    let record = vale(&part);
    let roles = |k: &str| building(record, k).roles;
    assert!(roles("marketplace").marketplace && roles("merchants").artifact_merchants);
    assert!(roles("freelancers").freelancers && roles("university").university);
    assert!(roles("transformer").transformer);
    let only = |role: fn(&BuildingRoles) -> bool| {
        record.buildings.iter().filter(|b| role(&b.roles)).count()
    };
    let counts = [
        only(|r| r.marketplace),
        only(|r| r.artifact_merchants),
        only(|r| r.freelancers),
        only(|r| r.university),
        only(|r| r.transformer),
    ];
    assert_eq!(counts, [1; 5]);
    let kit = core.artifact_by_key("synthetic:bolt_thrower_kit");
    let machines: Vec<_> = record
        .buildings
        .iter()
        .filter(|b| b.war_machine.is_some())
        .map(|b| (b.key.as_str(), b.war_machine))
        .collect();
    assert_eq!(machines, [("blacksmith", kit), ("transformer", kit)]);
    // A war machine's key of another pack, as a cost's.
    let text = VALE.replace(
        "war_machine = \"bolt_thrower_kit\"\n",
        "war_machine = \"synthetic:bolt_thrower_kit\"\n",
    );
    let pack = parse(&text).unwrap();
    let smith = pack.towns[0]
        .buildings
        .iter()
        .find(|b| b.key == "blacksmith");
    let machine = smith
        .and_then(|b| b.war_machine.as_ref())
        .map(ContentKey::as_str);
    assert_eq!(machine, Some("synthetic:bolt_thrower_kit"));
}

#[test]
fn the_hero_buildings_parse() {
    // covers: TWN-HBL-001
    // E09 T66: the Pond's parameters, increment 7's roles, the original ids.
    let part = compiled();
    let core = core(&[h3_pack::SYNTHETIC_CORE, h3_pack::SYNTHETIC_EXT_CORE]);
    let params = part.params().unwrap();
    let resource = |k: &str| {
        let index = core.resources().iter().position(|r| r.key.as_str() == k);
        index.and_then(h3_content::ResourceId::from_index).unwrap()
    };
    let (coin, shard) = (resource("synthetic:coin"), resource("synthetic:shard"));
    assert_eq!(params.pond_resources, [shard, coin]);
    assert_eq!(params.pond_amount, [2, 3]);
    let record = vale(&part);
    let roles = |k: &str| building(record, k).roles;
    assert_eq!(
        roles("wall_of_lore").visit_primary,
        Some(VisitPrimary {
            skill: PrimarySkill::Power,
            amount: 2
        })
    );
    assert!(roles("stables").stables && roles("lighthouse").lighthouse && roles("pond").pond);
    assert_eq!(
        (roles("treasury").treasury, roles("cover").cover),
        (Some(20), Some(12))
    );
    assert_eq!(
        (roles("amplifier").necromancy, roles("grail").necromancy),
        (Some(1500), Some(500))
    );
    let only = |role: fn(&BuildingRoles) -> bool| {
        record.buildings.iter().filter(|b| role(&b.roles)).count()
    };
    let counts = [
        only(BuildingRoles::visited_once),
        only(|r| r.stables),
        only(|r| r.lighthouse),
        only(|r| r.treasury.is_some()),
        only(|r| r.pond),
        only(|r| r.cover.is_some()),
        only(|r| r.necromancy.is_some()),
    ];
    assert_eq!(counts, [1, 1, 1, 1, 1, 1, 2]);
    // The original ids: the 23 that mirror the original's, the others none.
    let ids = record.buildings.iter().filter_map(|b| b.original_id);
    assert_eq!(ids.count(), 23);
    assert_eq!(building(record, "village_hall").original_id, Some(10));
    assert_eq!(building(record, "stables").original_id, None);
    assert_eq!(
        record.building_by_original_id(23),
        record.building_by_key("wall_of_lore")
    );
    // Every skill's word, and the experience.
    for (word, skill) in [
        ("attack", PrimarySkill::Attack),
        ("defense", PrimarySkill::Defense),
        ("knowledge", PrimarySkill::Knowledge),
    ] {
        let text = VALE.replace("skill = \"power\"", &format!("skill = \"{word}\""));
        let pack = parse(&text).unwrap();
        let wall = pack.towns[0]
            .buildings
            .iter()
            .find(|b| b.key == "wall_of_lore");
        let visit = wall.and_then(|b| b.roles.visit_primary).map(|v| v.skill);
        assert_eq!(visit, Some(skill));
    }
    let text = VALE.replace(
        "visit_primary = { skill = \"power\", amount = 2 }",
        "visit_experience = 500",
    );
    let pack = parse(&text).unwrap();
    let wall = pack.towns[0]
        .buildings
        .iter()
        .find(|b| b.key == "wall_of_lore");
    let roles = wall.map(|b| (b.roles.visit_primary, b.roles.visit_experience));
    assert_eq!(roles, Some((None, Some(500))));
}

#[test]
fn the_travel_and_grail_parts_parse() {
    // covers: TWN-HBL-002
    // E09 T77a: the puzzle's parameters, the record's puzzle, increment 8's roles.
    let part = compiled();
    assert_eq!(
        part.params().unwrap().puzzle,
        PuzzleParams {
            pieces: 48,
            tile: 32,
            view: [592, 544],
            grail: [9, 8],
        }
    );
    let record = vale(&part);
    assert_eq!(record.puzzle.order.len(), 48);
    assert_eq!(record.puzzle.order[..3], [0, 5, 10]);
    assert_eq!(
        record.puzzle.pieces[9],
        PuzzlePiece {
            x: 74,
            y: 90,
            width: 74,
            height: 90,
        }
    );
    let roles = |k: &str| building(record, k).roles;
    assert!(roles("lookout").castle_gate && !roles("grail").castle_gate);
    assert_eq!(
        (roles("grail").owner_morale, roles("grail").owner_luck),
        (Some(2), None)
    );
    assert_eq!(
        (roles("pond").owner_morale, roles("pond").owner_luck),
        (None, Some(1))
    );
}

#[test]
fn the_names_parse() {
    // covers: TWN-NAM-001
    // E09 T88: a record's list in its order, none by default; the Castle Gate's computer points.
    let part = compiled();
    assert!(vale(&part).names.is_empty());
    assert_eq!(part.params().unwrap().castle_gate_computer_points, 100);
    let named = |list: &str| {
        let text = VALE.replacen(
            "[[town]]\nfaction = \"vale\"\n",
            &format!("[[town]]\nfaction = \"vale\"\nnames = [{list}]\n"),
            1,
        );
        compile(
            &[
                (h3_pack::SYNTHETIC_CORE, text.as_str()),
                (h3_pack::SYNTHETIC_EXT_CORE, VALE_OVERRIDE),
            ],
            PROFILE,
        )
    };
    let part = named("\"Dale\", \"Wise Oak\"").unwrap();
    assert_eq!(vale(&part).names, ["Dale", "Wise Oak"]);
    // The compiler's refusals, typed: an empty name, a name twice in a record, more than 256.
    let refused = |list: &str| match named(list).unwrap_err() {
        TownPackError::Compile(TownCompileError::InvalidTown { reason, .. }) => reason,
        other => panic!("{other}"),
    };
    assert_eq!(refused("\"Dale\", \"\""), "a name is empty");
    assert_eq!(refused("\"Dale\", \"Dale\""), "a name twice");
    let many: Vec<String> = (0..257).map(|i| format!("\"T{i}\"")).collect();
    assert_eq!(refused(&many.join(", ")), "its names are more than 256");
    // Not a list of texts: the parser's.
    assert!(matches!(named("1"), Err(TownPackError::Syntax(_))));
}

#[test]
fn the_pieces_covered_tiles_parse() {
    // covers: TWN-HBL-002
    // E31 T5h: none given, each rectangle's own tiles: piece 9 (74, 90, 74 × 90) the columns 2
    // to 4 (centres 80 to 144) of the rows 3 to 5 (112 to 176), the view's 17 rows.
    let part = compiled();
    let covers = &vale(&part).puzzle.covers;
    assert_eq!(covers.len(), 48);
    assert!(covers.iter().all(|masks| masks.len() == 17));
    assert_eq!(covers[9][..7], [0, 0, 0, 0x1C, 0x1C, 0x1C, 0]);
    // The touched tiles (E24 L8) alike: the tiles the rectangle meets as they are
    // drawn (the columns from −8), columns 2 to 4, rows 2 to 5.
    let touches = &vale(&part).puzzle.touches;
    assert_eq!(touches[9][..7], [0, 0, 0x1C, 0x1C, 0x1C, 0x1C, 0]);
    // Given, hexadecimal or not, each piece's masks from the view's top, the rows past the last
    // left out: piece p over the column bits of p in row 1.
    let given: Vec<String> = (0..48).map(|p| format!("[0, {p:#x}]")).collect();
    let text = VALE.replace(
        "  pieces = [\n",
        &format!(
            "  covers = [{0}]\n  touches = [{0}]\n  pieces = [\n",
            given.join(", ")
        ),
    );
    let part = compile(
        &[
            (h3_pack::SYNTHETIC_CORE, text.as_str()),
            (h3_pack::SYNTHETIC_EXT_CORE, VALE_OVERRIDE),
        ],
        PROFILE,
    )
    .unwrap();
    let covers = &vale(&part).puzzle.covers;
    assert!((0..48).all(|p| covers[p][..3] == [0, p as u64, 0]));
    assert_eq!(&vale(&part).puzzle.touches, covers);
    // A mask is a number of 64 bits at least 0.
    let syntax = |text: &str| matches!(parse(text), Err(TownPackError::Syntax(_)));
    assert!(syntax(&text.replace("[0, 0x1]", "[0, -1]")));
    assert!(syntax(&text.replace("[0, 0x1]", "[0, \"0x1\"]")));
}

#[test]
fn an_upgrade_and_a_parsed_pack_keep_what_they_say() {
    let manifest = h3_pack::parse_pack(h3_pack::SYNTHETIC_CORE)
        .unwrap()
        .manifest;
    let text = VALE.replace(
        r#"creatures = [["spearman"], ["synthetic:brute"]]"#,
        r#"creatures = [["spearman", "brute"]]"#,
    );
    let pack = parse_towns(&manifest, &text).unwrap();
    assert_eq!(pack.manifest, manifest);
    let line = &pack.towns[0].creatures[0];
    assert_eq!(
        line.creatures
            .iter()
            .map(ContentKey::as_str)
            .collect::<Vec<_>>(),
        ["synthetic:spearman", "synthetic:brute"]
    );
    assert_eq!(pack.towns[0].silo.len(), 2);
    assert!(pack.overrides.is_empty() && pack.params.is_some());
    let ext = parse_towns(&manifest, VALE_OVERRIDE).unwrap();
    let patch = &ext.overrides[0].patch;
    assert_eq!(patch.moat, Some(Moat::Damaging));
    assert_eq!(patch.siege_obstacles, Some(true));
    // A moat each way.
    for (word, moat) in [("absent", Moat::Absent), ("harmless", Moat::Harmless)] {
        let text = VALE_OVERRIDE.replace("\"damaging\"", &format!("\"{word}\""));
        let pack = parse_towns(&manifest, &text).unwrap();
        assert_eq!(pack.overrides[0].patch.moat, Some(moat));
    }
}

#[test]
fn packs_without_the_file_compile_to_the_empty_part() {
    let synthetic = compile(
        &[
            (h3_pack::SYNTHETIC_CORE, ""),
            (h3_pack::SYNTHETIC_EXT_CORE, ""),
        ],
        PROFILE,
    )
    .unwrap();
    let core = core(&[h3_pack::SYNTHETIC_CORE, h3_pack::SYNTHETIC_EXT_CORE]);
    assert_eq!(synthetic, TownRuleset::empty(&core));
    // The original core packs, which have no `towns.toml` until E09 T5b.
    let original = compile(
        &[
            (h3_pack::BASE_CORE, ""),
            (h3_pack::AB_CORE, ""),
            (h3_pack::SOD_CORE, ""),
        ],
        "base:faithful",
    )
    .unwrap();
    assert!(original.towns().is_empty() && original.params().is_none());
    assert!(original.town(FactionId::from_index(0).unwrap()).is_none());
}

fn parse(text: &str) -> Result<TownPack, TownPackError> {
    let manifest = h3_pack::parse_pack(h3_pack::SYNTHETIC_CORE)
        .unwrap()
        .manifest;
    parse_towns(&manifest, text)
}

#[test]
fn the_parser_is_strict() {
    let syntax = |text: &str| matches!(parse(text), Err(TownPackError::Syntax(_)));
    assert!(syntax("[town_params]\nbogus = 1"));
    // E12 T29b: Visions is the adventure part's (`[adventure_visions]`, `[params.spells]`).
    assert!(syntax("[town_visions]\ncreatures = [\"rogue\"]"));
    assert!(syntax(
        &VALE.replace("moat = \"harmless\"", "moat = \"deep\"")
    ));
    assert!(syntax(
        &VALE.replace("reveal = \"all\"", "reveal = \"some\"")
    ));
    assert!(syntax(&VALE.replace("reveal = 20", "reveal = 300")));
    // The puzzle (E09 T77a): a record needs one, each rectangle four numbers, no other field.
    assert!(syntax(&VALE.replace("[town.puzzle]", "[town.picture]")));
    assert!(syntax(&VALE.replace("[0, 0, 74, 90]", "[0, 0, 74]")));
    assert!(syntax(&VALE.replace("tile = 32,", "tile = 32, size = 1,")));
    assert!(syntax(
        &VALE.replace("castle_gate = true", "castle_gate = 1")
    ));
    assert!(syntax(
        &VALE.replace("skill = \"power\"", "skill = \"speed\"")
    ));
    assert!(syntax(
        &VALE.replace("amount = 2 }", "amount = 2, bonus = 1 }")
    ));
    assert!(syntax(
        &VALE.replace("necromancy = 1500", "necromancy = 70000")
    ));
    assert!(syntax(
        &VALE.replace("original_id = 23", "original_id = 300")
    ));
    assert!(syntax(
        &VALE.replace("pond_amount = [2, 3]", "pond_amount = [2]")
    ));
    assert!(syntax(
        &VALE.replace("defender = { attack = 2,", "defender = { speed = 2,")
    ));
    assert!(syntax(&VALE.replace("dwelling = [1, 0]", "dwelling = [1]")));
    assert!(syntax(&VALE.replace(
        r#"auto_with = ["horde", "dwelling_2"]"#,
        r#"auto_with = "horde""#
    )));
    assert!(syntax(
        &VALE.replace(r#"requires = ["tavern"]"#, r#"requires = "tavern""#)
    ));
    assert!(syntax(
        &VALE.replace("cost = { coin = 2500 }", "cost = { coin = -1 }")
    ));
    assert!(syntax(
        &VALE.replace("cost = { coin = 2500 }", "cost = 2500")
    ));
    assert!(syntax(&VALE.replace("shipyard = true", "shipyard = 1")));
    // Increment 3's fields (E09 T25a).
    assert!(syntax(&VALE.replace("horde = [2, 0]", "horde = [2]")));
    assert!(syntax(&VALE.replace("portal = true", "portal = 1")));
    assert!(syntax(&VALE.replace("week_of = 1", "week_of = \"imp\"")));
    assert!(syntax(
        &VALE.replace("moat = \"harmless\"", "moat = \"harmless\"\nroe = 1")
    ));
    assert!(syntax(
        &VALE.replace("week_creature_bonus = 4", "week_creature_bonus = -4")
    ));
    assert!(syntax(&VALE.replace(", weeks = 6", "")));
    assert!(syntax(&VALE.replace("weeks = 6", "weeks = 6, bogus = 1")));
    assert!(syntax(&VALE.replace("weights = [2, 3, 4]", "weights = 2")));
    assert!(syntax(&VALE.replace(
        "week_creature_chance = [1, 3]",
        "week_creature_chance = [1]"
    )));
    // Increment 5's fields (E09 T46).
    assert!(syntax(&VALE.replace(
        "guild_slots = [4, 3, 3, 2, 1]",
        "guild_slots = [4, 3, 3, 2]"
    )));
    assert!(syntax(
        &VALE.replace("vortex_factor = 3", "vortex_factor = 300")
    ));
    assert!(syntax(&VALE.replace(
        "spell_book_price = { coin = 400 }",
        "spell_book_price = 400"
    )));
    assert!(syntax(&VALE.replace("spark = 60", "spark = -60")));
    assert!(syntax(&VALE.replace("spark = 60", "spark = 70000")));
    assert!(syntax(&VALE.replace("guild = 2", "guild = \"two\"")));
    assert!(syntax(&VALE.replace("library = true", "library = 1")));
    assert!(syntax(&VALE.replace("aurora = true", "aurora = 1")));
    assert!(syntax(
        &VALE.replace("mana_vortex = true", "mana_vortex = 1")
    ));
    // Increment 6's fields (E09 T56).
    assert!(syntax(&VALE.replace("\"relic\"]", "\"rare\"]")));
    assert!(syntax(&VALE.replace("boat_type = 2", "boat_type = 256")));
    assert!(syntax(&VALE.replace("boat_type = 2", "boat_types = 2")));
    assert!(syntax(&VALE.replace(
        "university_skills = [\"warding\", \"stormcraft\", \"parley\"]",
        "university_skills = \"warding\""
    )));
    assert!(syntax(&VALE.replace(
        "transformer_into = \"shade\"",
        "transformer_into = [\"shade\"]"
    )));
    assert!(syntax(
        &VALE.replace("[town_transformer]", "[town_transformer]\nbogus = 1")
    ));
    assert!(syntax(
        &VALE.replace("marketplace = true", "marketplace = 1")
    ));
    assert!(syntax(
        &VALE.replace("artifact_merchants = true", "artifact_merchants = 1")
    ));
    assert!(syntax(
        &VALE.replace("freelancers = true", "freelancers = 1")
    ));
    assert!(syntax(&VALE.replace("university = true", "university = 1")));
    assert!(syntax(
        &VALE.replace("transformer = true", "transformer = 1")
    ));
    assert!(syntax(&VALE.replace(
        "war_machine = \"bolt_thrower_kit\"\n",
        "war_machine = [\"bolt_thrower_kit\"]\n"
    )));
    let key = |text: &str| matches!(parse(text), Err(TownPackError::Key(_)));
    assert!(key(
        &VALE.replace("faction = \"vale\"", "faction = \"Vale\"")
    ));
    assert!(key(&VALE.replace("gold = \"coin\"", "gold = \"Coin\"")));
    assert!(key(&VALE.replace("[\"spearman\"]", "[\"Spearman\"]")));
    assert!(key(
        &VALE.replace("[\"spearman\"]", "[\"spearman\", \"x:\"]")
    ));
    assert!(key(&VALE.replace("shard = 1", "Shard = 1")));
    assert!(key(
        &VALE.replace("cost = { coin = 2500 }", "cost = { Coin = 2500 }")
    ));
    assert!(key(&VALE.replace("spark = 60", "Spark = 60")));
    assert!(key(&VALE.replace(
        "spell_book_price = { coin = 400 }",
        "spell_book_price = { Coin = 400 }"
    )));
    assert!(key(
        &VALE.replace("boat_price = { coin", "boat_price = { Coin")
    ));
    assert!(key(&VALE.replace("\"warding\"", "\"Warding\"")));
    assert!(key(&VALE.replace(
        "university_price = { coin",
        "university_price = { Coin"
    )));
    assert!(key(&VALE.replace("\"shade\"", "\"Shade\"")));
    assert!(key(&VALE.replace("\"wisp\"", "\"Wisp\"")));
    assert!(key(&VALE.replace("\"drake\"", "\"Drake\"")));
    assert!(key(&VALE.replace(
        "war_machine = \"bolt_thrower_kit\"\n",
        "war_machine = \"Kit\"\n"
    )));
    assert!(key(&VALE_OVERRIDE.replace("synthetic:vale", "Vale")));
    assert!(key(&VALE_OVERRIDE.replace("\"lurker\"", "\"Lurker\"")));
    assert!(key(
        &VALE_OVERRIDE.replace("synthetic:shard", "synthetic:Shard")
    ));
    // A line of none or of more than four creatures (E09 T91b: `MAX_STEPS`).
    for lines in [
        "[[]]",
        r#"[["spearman", "brute", "brute", "brute", "brute"]]"#,
    ] {
        let text = VALE.replace(r#"[["spearman"], ["synthetic:brute"]]"#, lines);
        assert_eq!(
            parse(&text),
            Err(TownPackError::CreatureLine("vale".into()))
        );
    }
    // Four pass the adapter (the part's compile checks the chain).
    let four = r#"[["spearman", "brute", "brute", "brute"]]"#;
    let text = VALE.replace(r#"[["spearman"], ["synthetic:brute"]]"#, four);
    assert_eq!(
        parse(&text).unwrap().towns[0].creatures[0].creatures.len(),
        4
    );
    // An override's appended lines alike, its appended buildings as strict as a record's (E09
    // T91f).
    let five = r#"[["colossus", "a", "b", "c", "d"]]"#;
    let text = VALE_OVERRIDE.replace(r#"[["colossus"]]"#, five);
    let line = TownPackError::CreatureLine("synthetic:vale".into());
    assert_eq!(parse(&text), Err(line));
    let text = VALE_OVERRIDE.replace("dwelling = [3, 0]", "dwelling = [3, 0]\nlevel = 8");
    assert!(matches!(parse(&text), Err(TownPackError::Syntax(_))));
}

#[test]
fn a_record_past_the_engine_s_lines_is_refused_by_the_part() {
    // E09 T91d2b (ADR-0031 point 7): any number of lines passes the adapter; the part compiles
    // `MAX_LINES` (15) and refuses one more, before its lines are read.
    let lines = |n: usize| {
        let more = r#", ["synthetic:brute"]"#.repeat(n - 1);
        let lines = format!(r#"[["spearman"]{more}]"#);
        VALE.replace(r#"[["spearman"], ["synthetic:brute"]]"#, &lines)
    };
    let fifteen = compile(&[(h3_pack::SYNTHETIC_CORE, &lines(MAX_LINES))], PROFILE).unwrap();
    assert_eq!(fifteen.lines(), 15);
    let text = lines(MAX_LINES + 1);
    assert_eq!(parse(&text).unwrap().towns[0].creatures.len(), 16);
    assert_eq!(
        compile(&[(h3_pack::SYNTHETIC_CORE, &text)], PROFILE),
        Err(TownPackError::Compile(TownCompileError::Capacity {
            faction: Some("synthetic:vale".into()),
            what: "creature lines",
            count: 16,
            capacity: MAX_LINES,
        }))
    );
}

#[test]
fn compile_errors_name_their_stage() {
    let core = compile(&[("not toml", "")], PROFILE);
    assert!(matches!(
        core,
        Err(TownPackError::Core(PackError::Syntax(_)))
    ));
    let profile = compile(&[(h3_pack::SYNTHETIC_CORE, "")], "synthetic:none");
    assert!(matches!(
        profile,
        Err(TownPackError::Core(PackError::Compile(_)))
    ));
    let towns = compile(&[(h3_pack::SYNTHETIC_CORE, "town = 1")], PROFILE);
    assert!(matches!(towns, Err(TownPackError::Syntax(_))));
    let missing = VALE.replace("[town_params]", "[unused]");
    let missing = compile(&[(h3_pack::SYNTHETIC_CORE, &missing)], PROFILE);
    assert!(matches!(missing, Err(TownPackError::Syntax(_))));
    let without = VALE
        .split("[[town]]")
        .nth(1)
        .map(|records| format!("[[town]]{records}"))
        .unwrap();
    let error = compile(&[(h3_pack::SYNTHETIC_CORE, &without)], PROFILE).unwrap_err();
    assert_eq!(
        error,
        TownPackError::Compile(TownCompileError::MissingParams)
    );
    assert_eq!(error.to_string(), "no pack provides the town parameters");
}

#[test]
fn every_error_has_a_message() {
    let key = ContentKey::parse("Bad").unwrap_err();
    let cases = [
        (
            TownPackError::Syntax("why".into()),
            "syntax: why".to_owned(),
        ),
        (TownPackError::Key(key.clone()), key.to_string()),
        (
            TownPackError::CreatureLine("vale".into()),
            "town `vale`: a creature line holds one to 4 creatures".to_owned(),
        ),
        (
            TownPackError::Core(PackError::Syntax("why".into())),
            "core packs: syntax: why".to_owned(),
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }
    let error: &dyn std::error::Error = &TownPackError::Syntax(String::new());
    assert!(error.source().is_none());
}

/// The original packs' profile.
const ORIGINAL: &str = "base:faithful";

/// The original core packs, compiled with the original profile.
fn original_core(texts: &[&str]) -> Ruleset {
    let packs: Vec<_> = texts
        .iter()
        .map(|t| h3_pack::parse_pack(t).unwrap())
        .collect();
    Ruleset::compile(&packs, ORIGINAL).unwrap()
}

#[test]
fn the_original_packs_compile_with_every_faction() {
    // covers: TWN-BLD-006, TWN-BLD-007
    // E09 T5b2b2: the harvested files compile in every expansion combination; E09 T16b's
    // requirements, costs and Shipyards against the construction survey's §5 and §6.
    let roe = compile(&ORIGINAL_PACKS[..1], ORIGINAL).unwrap();
    let ab = compile(&ORIGINAL_PACKS[..2], ORIGINAL).unwrap();
    let sod = compile(&ORIGINAL_PACKS, ORIGINAL).unwrap();
    assert!(compile(&ORIGINAL_PACKS, "base:strict-fixed").is_ok());
    let core = original_core(&[h3_pack::BASE_CORE, h3_pack::AB_CORE, h3_pack::SOD_CORE]);
    assert_eq!(sod.core_hash(), core.content_hash());
    assert_eq!(
        (roe.towns().len(), ab.towns().len(), sod.towns().len()),
        (8, 9, 9)
    );
    let faction = |key: &str| core.faction_by_key(key).unwrap();
    // Each faction: seven levels, each with its upgrade; its listed buildings (survey E09-towns
    // §16.1's counts) and the Village Hall; its creatures the faction's of each level.
    let factions = [
        ("base:castle", 35),
        ("base:rampart", 37),
        ("base:tower", 36),
        ("base:inferno", 37),
        ("base:necropolis", 36),
        ("base:dungeon", 36),
        ("base:stronghold", 34),
        ("base:fortress", 34),
        ("ab:conflux", 35),
    ];
    // E09 T91d1: SoD's fourteen creature indexes, `level − 1`, `+ 7` for the upgrade.
    for part in [&roe, &ab, &sod] {
        assert_eq!((part.lines(), part.steps(), part.indexes()), (7, 2, 14));
        assert_eq!(
            (part.index_of(1, 1), part.index_of(7, 1)),
            (Some(7), Some(13))
        );
        assert_eq!(
            (part.line_step(6), part.line_step(13)),
            (Some((7, 0)), Some((7, 1)))
        );
    }
    let castle = sod.town(faction("base:castle")).unwrap();
    let creature = |k: &str| core.creature_by_key(k);
    assert_eq!(sod.index_creature(castle, 7), creature("base:halberdier"));
    assert_eq!(sod.index_creature(castle, 13), creature("base:archangel"));
    for (key, listed) in factions {
        let record = sod.town(faction(key)).unwrap();
        assert_eq!(record.creatures.len(), 7, "{key}");
        assert!(record.creatures.iter().all(|l| l.steps.len() == 2), "{key}");
        assert_eq!(record.buildings.len(), listed + 1, "{key}");
        let hall = building(record, "village_hall");
        assert_eq!((hall.roles.hall, hall.slot), (Some(1), None), "{key}");
        assert_eq!(
            record.building(record.capitol_demoted_to).unwrap().key,
            "city_hall"
        );
    }
    // The moats by edition (E09 decision 20): RoE and AB rules in base and ab, SoD's overrides.
    let siege = |part: &TownRuleset, key: &str| {
        let record = part.town(faction(key)).unwrap();
        (record.moat, record.siege_obstacles)
    };
    assert_eq!(siege(&roe, "base:castle"), (Moat::Harmless, false));
    assert_eq!(siege(&roe, "base:stronghold"), (Moat::Absent, true));
    assert_eq!(siege(&ab, "ab:conflux"), (Moat::Harmless, false));
    for (key, _) in factions {
        assert_eq!(siege(&sod, key), (Moat::Damaging, false), "{key}");
    }
    the_original_taverns(&roe, &sod, &core);
    the_original_guilds(&roe, &sod, &core);
    the_original_trades(&roe, &sod, &core);
    the_original_hero_buildings(&roe, &sod, &core);
    // The parameters.
    let params = sod.params().unwrap();
    assert_eq!(params.hall_gold, [500, 1000, 2000, 4000]);
    assert_eq!((params.grail_gold, params.reveal_radius), (5000, 5));
    assert_eq!(params.level_2_dwelling_chance, 30);
    assert_eq!(params.neutral_garrison[3].count, [1, 3]);
    assert_eq!(
        core.resources()[params.gold.index()].key.as_str(),
        "base:gold"
    );
    // Roles of one faction each (survey §16.6), the hordes' upgrade (decision 29).
    let castle = sod.town(faction("base:castle")).unwrap();
    let brotherhood = building(castle, "brotherhood_of_the_sword");
    assert!(brotherhood.roles.tavern && brotherhood.roles.morale == 2);
    let tavern = castle.building_by_key("tavern").unwrap();
    assert!(brotherhood.supersedes.contains(tavern));
    let horde = castle.building_by_key("griffin_bastion").unwrap();
    let upgraded = building(castle, "upg_griffin_bastion");
    assert_eq!(upgraded.forbidden_with, Some(horde));
    let dwelling = castle.building_by_key("upg_griffin_tower").unwrap();
    assert_eq!(
        upgraded.auto_with,
        BuildingSet::default().with(horde).with(dwelling)
    );
    let rampart = sod.town(faction("base:rampart")).unwrap();
    assert_eq!(building(rampart, "fountain_of_fortune").roles.luck, 2);
    let tower = sod.town(faction("base:tower")).unwrap();
    assert_eq!(
        building(tower, "lookout_tower").roles.reveal,
        Some(Reveal::Radius(20))
    );
    let skyship = building(tower, "skyship");
    assert!(skyship.roles.grail && skyship.roles.reveal == Some(Reveal::All));
    assert_eq!(skyship.roles.defender.mana, 150);
    let stronghold = sod.town(faction("base:stronghold")).unwrap();
    assert!(building(stronghold, "escape_tunnel").roles.escape_tunnel);
    // TD-8 by the code (decision 30).
    let fortress = sod.town(faction("base:fortress")).unwrap();
    assert_eq!(
        building(fortress, "glyphs_of_fear").roles.defender.attack,
        2
    );
    assert_eq!(
        building(fortress, "blood_obelisk").roles.defender.defense,
        2
    );
    let conflux = sod.town(faction("ab:conflux")).unwrap();
    assert!(building(conflux, "aurora_borealias").roles.grail);
    the_original_requirements_costs_and_shipyards(&sod, &core);
    the_original_growth_roles(&sod, &core);
    the_original_travel_and_grail_parts(&roe, &sod, &core);
    the_original_puzzles(&sod, &core);
    the_original_covers(&sod, &core);
    the_original_names(&roe, &sod, &core);
    // The growth's parameters (E09 T25a, design §38).
    assert_eq!(
        params.week,
        WeekParams {
            creature_chance: [1, 4],
            creature_bonus: 5,
        }
    );
    assert_eq!(
        params.garrison_week,
        GarrisonWeekParams {
            odds: [40, 80],
            out_of: 101,
            weights: vec![2, 3, 4, 5, 4, 3],
            weeks: 8,
            upgrade: 5,
        }
    );
}

/// E09 T36's harvest in the shipped packs (design §60; survey `E09-tavern.md` §2.2): every
/// faction's tavern weighs each class 5 or 6, its column summing to 100 with the AB pack's two
/// Conflux classes (its overrides of the base records) and to 90 without them; the hire's price
/// 2 500 gold.
fn the_original_taverns(roe: &TownRuleset, sod: &TownRuleset, core: &Ruleset) {
    let gold = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "base:gold")
        .unwrap();
    for part in [roe, sod] {
        let price: Vec<_> = part
            .params()
            .unwrap()
            .hire_price
            .iter()
            .map(|&(r, a)| (r.index(), a))
            .collect();
        assert_eq!(price, [(gold, 2500)]);
        // E09 T39b1: the Thieves' Guild's resource rows by `RESTYPES.TXT`'s index, the treasury's
        // as `thieves_guild_row_value` reads it: gold, wood and ore, the rare four.
        let rows = (part.params().unwrap().guild_resources.clone())
            .map(|row| row.iter().map(|r| r.index()).collect::<Vec<_>>());
        assert_eq!(rows, [vec![6], vec![0, 2], vec![1, 3, 4, 5]]);
    }
    assert_eq!(core.hero_classes().len(), 18);
    for record in sod.towns() {
        assert_eq!(record.tavern.len(), 18);
        assert!(record.tavern.iter().all(|&w| w == 5 || w == 6));
        assert_eq!(
            record.tavern.iter().map(|&w| u32::from(w)).sum::<u32>(),
            100
        );
    }
    // Castle's column (survey §2.2): its own, Rampart's, Tower's, Stronghold's and Fortress'
    // classes 6, Inferno's, Necropolis', Dungeon's and Conflux's 5.
    let castle = core.faction_by_key("base:castle").unwrap();
    assert_eq!(
        sod.town(castle).unwrap().tavern,
        [6, 6, 6, 6, 6, 6, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 5, 5]
    );
    for record in roe.towns() {
        assert_eq!(record.tavern.len(), 16);
        assert_eq!(record.tavern.iter().map(|&w| u32::from(w)).sum::<u32>(), 90);
    }
}

/// E09 T46's harvest in the shipped packs (design §83; survey `E09-guild.md` §2.2): each record's
/// guild weights, by spell level, sum to 100 at every level its Mage Guilds reach and are 0 at the
/// others (Castle's level 5, Stronghold's and Fortress' 4 and 5); no creature ability and not
/// Titan's Lightning Bolt weighs; Armageddon only in the Inferno, Necropolis and Dungeon, Death
/// Ripple and Animate Dead only in Necropolis; the four roles on their buildings alone; the
/// parameters the reading's (5, 4, 3, 2, 1 slots, 500 gold, a factor of 2).
// covers: TWN-GLD-001
fn the_original_guilds(roe: &TownRuleset, sod: &TownRuleset, core: &Ruleset) {
    let gold = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "base:gold")
        .unwrap();
    for part in [roe, sod] {
        let params = part.params().unwrap();
        assert_eq!(params.guild_slots, [5, 4, 3, 2, 1]);
        let book: Vec<_> = params
            .spell_book_price
            .iter()
            .map(|&(r, a)| (r.index(), a))
            .collect();
        assert_eq!((book, params.vortex_factor), (vec![(gold, 500)], 2));
    }
    let reached = [
        ("base:castle", 4),
        ("base:rampart", 5),
        ("base:tower", 5),
        ("base:inferno", 5),
        ("base:necropolis", 5),
        ("base:dungeon", 5),
        ("base:stronghold", 3),
        ("base:fortress", 3),
        ("ab:conflux", 5),
    ];
    let spell = |k: &str| core.spell_by_key(k).unwrap();
    for (key, top) in reached {
        let record = sod.town(core.faction_by_key(key).unwrap()).unwrap();
        assert_eq!(record.guild.len(), core.spells().len(), "{key}");
        let guilds: Vec<_> = record
            .buildings
            .iter()
            .filter_map(|b| b.roles.guild)
            .collect();
        assert_eq!(guilds, (1..=top).collect::<Vec<_>>(), "{key}");
        for level in 1..=5 {
            let sum: u32 = core
                .spells()
                .iter()
                .zip(&record.guild)
                .filter(|(s, _)| {
                    s.level == level && s.category != h3_content::SpellCategory::Ability
                })
                .map(|(_, &w)| u32::from(w))
                .sum();
            assert_eq!(
                sum,
                if level <= top { 100 } else { 0 },
                "{key} level {level}"
            );
        }
        let abilities = core.spells().iter().zip(&record.guild);
        assert!(
            abilities
                .filter(|(s, _)| s.category == h3_content::SpellCategory::Ability)
                .all(|(_, &w)| w == 0),
            "{key}"
        );
        assert_eq!(
            record.guild_weight(spell("sod:titans_lightning_bolt")),
            0,
            "{key}"
        );
        let weighs = |k: &str| record.guild_weight(spell(k)) > 0;
        let dark = ["base:inferno", "base:necropolis", "base:dungeon"].contains(&key);
        assert_eq!(weighs("base:armageddon"), dark, "{key}");
        let necropolis = key == "base:necropolis";
        assert_eq!(weighs("base:death_ripple"), necropolis, "{key}");
        assert_eq!(weighs("base:animate_dead"), necropolis, "{key}");
    }
    // The RoE pack alone: the same eight records' weights, over its core's spells.
    for record in roe.towns() {
        let full = sod.town(record.faction).unwrap();
        assert_eq!(record.guild[..], full.guild[..record.guild.len()]);
    }
    // The roles: the Library the Tower's, the Aurora the Conflux's Grail building, the Mana Vortex
    // the Dungeon's, each alone.
    let role = |has: fn(&BuildingRoles) -> bool| -> Vec<(FactionId, String)> {
        sod.towns()
            .iter()
            .flat_map(|t| {
                t.buildings
                    .iter()
                    .filter(|b| has(&b.roles))
                    .map(|b| (t.faction, b.key.clone()))
            })
            .collect()
    };
    let faction = |k: &str| core.faction_by_key(k).unwrap();
    assert_eq!(
        role(|r| r.library),
        [(faction("base:tower"), "library".into())]
    );
    assert_eq!(
        role(|r| r.mana_vortex),
        [(faction("base:dungeon"), "mana_vortex".into())]
    );
    assert_eq!(
        role(|r| r.aurora),
        [(faction("ab:conflux"), "aurora_borealias".into())]
    );
    let conflux = sod.town(faction("ab:conflux")).unwrap();
    assert!(building(conflux, "aurora_borealias").roles.grail);
}

/// E09 T25a's harvest in the shipped packs (design §38; survey `E09-growth.md` §1, §2, §5): the
/// eleven hordes, each with its upgrade, at their levels, their creatures' horde growth as the
/// original's horde table (the harvest checks it equal); the Dungeon's Portal of Summoning and the
/// Inferno's Deity of Fire alone; every record a Restoration of Erathia one but Conflux's.
fn the_original_growth_roles(sod: &TownRuleset, core: &Ruleset) {
    let hordes = [
        ("base:castle", "griffin_bastion", 3, 3),
        ("base:rampart", "miners_guild", 2, 4),
        ("base:rampart", "dendroid_saplings", 5, 2),
        ("base:tower", "sculptors_wings", 2, 4),
        ("base:inferno", "birthing_pools", 1, 8),
        ("base:inferno", "cages", 3, 3),
        ("base:necropolis", "unearthed_graves", 1, 6),
        ("base:dungeon", "mushroom_rings", 1, 7),
        ("base:stronghold", "mess_hall", 1, 8),
        ("base:fortress", "captains_quarters", 1, 6),
        ("ab:conflux", "garden_of_life", 1, 10),
    ];
    for (faction, key, level, growth) in hordes {
        let record = sod.town(core.faction_by_key(faction).unwrap()).unwrap();
        let creatures = &record.creatures[usize::from(level) - 1];
        for (key, upgraded, creature) in [
            (key.to_owned(), false, creatures.base()),
            (std::format!("upg_{key}"), true, creatures.step(1).unwrap()),
        ] {
            let roles = building(record, &key).roles;
            assert_eq!(
                roles.horde,
                Some(Horde {
                    line: level,
                    step: u8::from(upgraded)
                }),
                "{key}"
            );
            assert_eq!(
                core.creature(creature).unwrap().horde_growth,
                growth,
                "{key}"
            );
        }
    }
    let count = |role: fn(&BuildingRoles) -> bool| {
        sod.towns()
            .iter()
            .map(|r| r.buildings.iter().filter(|b| role(&b.roles)).count())
            .sum::<usize>()
    };
    assert_eq!(count(|r| r.horde.is_some()), 2 * hordes.len());
    let dungeon = sod
        .town(core.faction_by_key("base:dungeon").unwrap())
        .unwrap();
    assert!(building(dungeon, "portal_of_summoning").roles.portal);
    let inferno = sod
        .town(core.faction_by_key("base:inferno").unwrap())
        .unwrap();
    let deity = building(inferno, "deity_of_fire").roles;
    assert!(deity.grail && deity.week_of == Some(1));
    assert_eq!(count(|r| r.portal), 1);
    assert_eq!(count(|r| r.week_of.is_some()), 1);
    let conflux = core.faction_by_key("ab:conflux").unwrap();
    for record in sod.towns() {
        assert_eq!(record.roe, record.faction != conflux);
    }
}

/// E09 T56's harvest in the shipped packs (design §102; survey `E09-trades.md` §3.1, §4, §5.3, §6.3,
/// §6.4, §7.5): the trade roles on their buildings alone, the Blacksmiths' and the Ballista Yard's
/// machines, the parameters, the Transformer's targets and each edition's dragons.
// covers: TWN-TRD-001
fn the_original_trades(roe: &TownRuleset, sod: &TownRuleset, core: &Ruleset) {
    let at = |role: fn(&BuildingRoles) -> bool| -> Vec<(String, String)> {
        let mut at: Vec<(String, String)> = sod
            .towns()
            .iter()
            .flat_map(|r| {
                let faction = core.factions()[r.faction.index()].key.as_str().to_owned();
                r.buildings
                    .iter()
                    .filter(move |b| role(&b.roles))
                    .map(move |b| (faction.clone(), b.key.clone()))
            })
            .collect();
        at.sort_unstable();
        at
    };
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|&(f, b)| (f.to_owned(), b.to_owned()))
            .collect()
    };
    let markets = at(|r| r.marketplace);
    assert_eq!(markets.len(), 9);
    assert!(markets.iter().all(|(_, b)| b == "marketplace"));
    assert_eq!(
        at(|r| r.artifact_merchants),
        pairs(&[
            ("ab:conflux", "artifact_merchants"),
            ("base:dungeon", "artifact_merchants"),
            ("base:tower", "artifact_merchants"),
        ])
    );
    assert_eq!(
        at(|r| r.freelancers),
        pairs(&[("base:stronghold", "freelancers_guild")])
    );
    assert_eq!(
        at(|r| r.university),
        pairs(&[("ab:conflux", "magic_university")])
    );
    assert_eq!(
        at(|r| r.transformer),
        pairs(&[("base:necropolis", "skeleton_transformer")])
    );
    // The war machines (survey §4.3, §4.6): each Blacksmith's by its faction, the Stronghold's
    // Ballista Yard the Castle's Ballista; nothing else sells one.
    let artifact = |k: &str| core.artifact_by_key(k);
    let (ballista, cart, tent) = (
        artifact("base:ballista"),
        artifact("base:ammo_cart"),
        artifact("base:first_aid_tent"),
    );
    let machines = [
        ("base:castle", ballista),
        ("base:rampart", tent),
        ("base:tower", cart),
        ("base:inferno", cart),
        ("base:necropolis", tent),
        ("base:dungeon", ballista),
        ("base:stronghold", cart),
        ("base:fortress", tent),
        ("ab:conflux", ballista),
    ];
    for (key, machine) in machines {
        let record = sod.town(core.faction_by_key(key).unwrap()).unwrap();
        assert_eq!(building(record, "blacksmith").war_machine, machine, "{key}");
        let others = record
            .buildings
            .iter()
            .filter(|b| b.war_machine.is_some() && b.key != "blacksmith");
        let others: Vec<_> = others.map(|b| (b.key.as_str(), b.war_machine)).collect();
        let yard = if key == "base:stronghold" {
            vec![("ballista_yard", ballista)]
        } else {
            vec![]
        };
        assert_eq!(others, yard, "{key}");
    }
    // The parameters (survey §3.1, §5.3, §6.3, §6.4), the same from RoE on.
    use h3_content::ArtifactClass as C;
    let resource = |k: &str| {
        let index = core.resources().iter().position(|r| r.key.as_str() == k);
        index.and_then(h3_content::ResourceId::from_index).unwrap()
    };
    let params = sod.params().unwrap();
    assert_eq!(
        params.merchants_stock,
        [
            C::Treasure,
            C::Treasure,
            C::Treasure,
            C::Minor,
            C::Minor,
            C::Minor,
            C::Major
        ]
    );
    assert_eq!(
        params.boat_price,
        [(resource("base:wood"), 10), (resource("base:gold"), 1000)]
    );
    assert_eq!(params.boat_type, 1);
    let skills = ["fire_magic", "air_magic", "water_magic", "earth_magic"]
        .map(|k| core.skill_by_key(&format!("base:{k}")).unwrap());
    assert_eq!(params.university_skills, skills);
    assert_eq!(params.university_price, [(resource("base:gold"), 2000)]);
    // The Transformer (survey §7.5): Skeletons of everything but the dragons and hydras, Bone
    // Dragons of those; AB's four dragons from AB on.
    let creature = |k: &str| core.creature_by_key(k).unwrap();
    assert_eq!(params.transformer_into, creature("base:skeleton"));
    assert_eq!(
        params.transformer_dragons_into,
        creature("base:bone_dragon")
    );
    let base_dragons = [
        "green_dragon",
        "gold_dragon",
        "red_dragon",
        "black_dragon",
        "hydra",
        "chaos_hydra",
    ]
    .map(|k| format!("base:{k}"));
    let ab_dragons = [
        "azure_dragon",
        "crystal_dragon",
        "faerie_dragon",
        "rust_dragon",
    ]
    .map(|k| format!("ab:{k}"));
    let mut dragons: Vec<_> = base_dragons
        .iter()
        .chain(&ab_dragons)
        .map(|k| creature(k))
        .collect();
    dragons.sort_unstable();
    assert_eq!(params.transformer_dragons, dragons);
    let roe_core = original_core(&[h3_pack::BASE_CORE]);
    let mut roe_dragons: Vec<_> = base_dragons
        .iter()
        .map(|k| roe_core.creature_by_key(k).unwrap())
        .collect();
    roe_dragons.sort_unstable();
    assert_eq!(roe.params().unwrap().transformer_dragons, roe_dragons);
    assert!(
        roe.towns()
            .iter()
            .all(|r| r.buildings.iter().all(|b| !b.roles.university))
    );
}

/// E09 T66's harvest in the shipped packs (design §122; survey `E09-hero-buildings.md` §2 to §7):
/// each role on its building alone, with its value; the Pond's parameters; every building's
/// original id, the record's only one, the executable's id.
fn the_original_hero_buildings(roe: &TownRuleset, sod: &TownRuleset, core: &Ruleset) {
    // covers: TWN-HBL-001
    let at = |role: fn(&BuildingRoles) -> Option<String>| -> Vec<(String, String, String)> {
        let mut at: Vec<_> = sod
            .towns()
            .iter()
            .flat_map(|r| {
                let faction = core.factions()[r.faction.index()].key.as_str().to_owned();
                r.buildings.iter().filter_map(move |b| {
                    role(&b.roles).map(|value| (faction.clone(), b.key.clone(), value))
                })
            })
            .collect();
        at.sort_unstable();
        at
    };
    let triples = |list: &[(&str, &str, &str)]| -> Vec<(String, String, String)> {
        list.iter()
            .map(|&(f, b, v)| (f.to_owned(), b.to_owned(), v.to_owned()))
            .collect()
    };
    fn flag(on: bool) -> Option<String> {
        on.then(|| "true".to_owned())
    }
    assert_eq!(
        at(|r| {
            r.visit_primary
                .map(|v| format!("{} {}", v.skill.name(), v.amount))
        }),
        triples(&[
            ("base:fortress", "cage_of_warlords", "defense 1"),
            ("base:inferno", "order_of_fire", "power 1"),
            ("base:stronghold", "hall_of_valhalla", "attack 1"),
            ("base:tower", "wall_of_knowledge", "knowledge 1"),
        ])
    );
    assert_eq!(
        at(|r| r.visit_experience.map(|n| n.to_string())),
        triples(&[("base:dungeon", "battle_scholar_academy", "1000")])
    );
    assert_eq!(
        at(|r| flag(r.stables)),
        triples(&[("base:castle", "stables", "true")])
    );
    assert_eq!(
        at(|r| flag(r.lighthouse)),
        triples(&[("base:castle", "lighthouse", "true")])
    );
    assert_eq!(
        at(|r| r.treasury.map(|n| n.to_string())),
        triples(&[("base:rampart", "treasury", "10")])
    );
    assert_eq!(
        at(|r| flag(r.pond)),
        triples(&[("base:rampart", "mystic_pond", "true")])
    );
    assert_eq!(
        at(|r| r.cover.map(|n| n.to_string())),
        triples(&[("base:necropolis", "cover_of_darkness", "20")])
    );
    assert_eq!(
        at(|r| r.necromancy.map(|n| n.to_string())),
        triples(&[
            ("base:necropolis", "necromancy_amplifier", "1000"),
            ("base:necropolis", "soul_prison", "2000"),
        ])
    );
    // The Pond's draw: the table's mercury, sulfur, crystal and gems, 1 to 4, from RoE on.
    let resource = |k: &str| {
        let index = core.resources().iter().position(|r| r.key.as_str() == k);
        index.and_then(h3_content::ResourceId::from_index).unwrap()
    };
    let params = sod.params().unwrap();
    let pond = ["mercury", "sulfur", "crystal", "gems"].map(|k| resource(&format!("base:{k}")));
    assert_eq!(params.pond_resources, pond);
    assert_eq!(params.pond_amount, [1, 4]);
    assert_eq!(roe.params().unwrap().pond_amount, [1, 4]);
    // Every building's original id (AI-Q46): the dwellings 30 to 43 by level, the Village Hall
    // 10, the faction's specials as listed (the Castle's Stables 21, its Lighthouse 17).
    for record in sod.towns() {
        let ids: Vec<u8> = record
            .buildings
            .iter()
            .filter_map(|b| b.original_id)
            .collect();
        assert_eq!(ids.len(), record.buildings.len());
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
        assert!(ids.iter().all(|&id| id <= 43));
        let village = record.building_by_key("village_hall");
        assert_eq!(record.building_by_original_id(10), village);
        for b in &record.buildings {
            if let Some(d) = b.roles.dwelling {
                let first = if d.step != 0 { 37 } else { 30 };
                assert_eq!(b.original_id, Some(first + d.line - 1), "{}", b.key);
            }
        }
    }
    let castle = sod
        .town(core.faction_by_key("base:castle").unwrap())
        .unwrap();
    assert_eq!(
        (
            castle.building_by_original_id(21),
            castle.building_by_original_id(17)
        ),
        (
            castle.building_by_key("stables"),
            castle.building_by_key("lighthouse")
        )
    );
}

/// E09 T77a's harvest in the shipped packs (design §142; survey `E09-travel-grail.md` §5, §8.3):
/// the Inferno's Castle Gate, the Colossus' morale and the Spirit Guardian's luck, nobody else's;
/// the puzzle's parameters; every faction's puzzle, the Castle's first ranks the order's table's,
/// every piece inside the shown view but five of the Conflux's, which reach 3 past its 592.
fn the_original_travel_and_grail_parts(roe: &TownRuleset, sod: &TownRuleset, core: &Ruleset) {
    // covers: TWN-HBL-002
    let at = |role: fn(&BuildingRoles) -> Option<u8>| -> Vec<(String, String, u8)> {
        sod.towns()
            .iter()
            .flat_map(|r| {
                let faction = core.factions()[r.faction.index()].key.as_str().to_owned();
                r.buildings.iter().filter_map(move |b| {
                    role(&b.roles).map(|value| (faction.clone(), b.key.clone(), value))
                })
            })
            .collect()
    };
    let one = |faction: &str, key: &str, value| vec![(faction.to_owned(), key.to_owned(), value)];
    assert_eq!(
        at(|r| r.castle_gate.then_some(1)),
        one("base:inferno", "castle_gate", 1)
    );
    assert_eq!(at(|r| r.owner_morale), one("base:castle", "colossus", 2));
    assert_eq!(
        at(|r| r.owner_luck),
        one("base:rampart", "spirit_guardian", 2)
    );
    let original = PuzzleParams {
        pieces: 48,
        tile: 32,
        view: [592, 544],
        grail: [9, 8],
    };
    assert_eq!(sod.params().unwrap().puzzle, original);
    assert_eq!(roe.params().unwrap().puzzle, original);
    assert!(roe.towns().iter().all(|r| r.puzzle.pieces.len() == 48));
    let castle = sod
        .town(core.faction_by_key("base:castle").unwrap())
        .unwrap();
    assert_eq!(castle.puzzle.order[..7], [2, 7, 47, 39, 4, 19, 45]);
    assert_eq!(
        castle.puzzle.pieces[0],
        PuzzlePiece {
            x: 0,
            y: 0,
            width: 178,
            height: 179,
        }
    );
    let conflux = core.faction_by_key("ab:conflux").unwrap();
    for record in sod.towns() {
        let right = record.puzzle.pieces.iter().map(|p| p.x + p.width);
        let bottom = record.puzzle.pieces.iter().map(|p| p.y + p.height);
        let wide = if record.faction == conflux { 595 } else { 592 };
        assert_eq!((right.max(), bottom.max()), (Some(wide), Some(544)));
    }
}

/// E31 T5h's harvest in the shipped packs (AI-Q74; `puzzle_mask_piece` 0x52C8B0): every piece's
/// covered tiles the view's 17 rows inside its 19 columns; the Castle's piece 0's; every piece of
/// a base faction covered, every tile is covered but the last column's (the pictures end at 592,
/// the last column's centre), the Conflux's (to 595) the whole view; and T-B's day 3 (E31 T5h):
/// the Fortress' puzzle with the 18 pieces below uncovered leaves the 132 tiles in sight of the
/// throwaway's mask of the original's arithmetic on the pictures (`/tmp/gm/mask.py`).
fn the_original_covers(sod: &TownRuleset, core: &Ruleset) {
    // covers: TWN-HBL-002
    let record = |key| sod.town(core.faction_by_key(key).unwrap()).unwrap();
    // The tiles in sight with the pieces `uncovered` (bit p for piece p), a mask a row.
    let sight = |key, uncovered: u64| -> Vec<u64> {
        let covers = &record(key).puzzle.covers;
        (0..17)
            .map(|row| {
                (0..48)
                    .filter(|&p| uncovered >> p & 1 == 0)
                    .fold(0x7FFFF, |mask, p| mask & !covers[p][row])
            })
            .collect()
    };
    for r in sod.towns() {
        assert_eq!(r.puzzle.covers.len(), 48);
        assert!(r.puzzle.covers.iter().flatten().all(|&m| m >> 19 == 0));
        assert!(r.puzzle.covers.iter().all(|masks| masks.len() == 17));
    }
    let castle = &record("base:castle").puzzle.covers[0];
    assert_eq!(castle[..6], [0x1, 0x2, 0xC, 0x1C, 0x8, 0]);
    for key in [
        "base:castle",
        "base:rampart",
        "base:tower",
        "base:inferno",
        "base:necropolis",
        "base:dungeon",
        "base:stronghold",
        "base:fortress",
    ] {
        assert_eq!(sight(key, 0), [0x40000; 17], "{key}");
    }
    assert_eq!(sight("ab:conflux", 0), [0; 17]);
    let uncovered = [
        4, 8, 10, 15, 17, 19, 22, 23, 25, 26, 30, 32, 34, 36, 37, 41, 43, 46,
    ]
    .iter()
    .fold(0_u64, |set, &p| set | 1 << p);
    assert_eq!(
        sight("base:fortress", uncovered),
        [
            0x5FFF8, 0x5FFC0, 0x5FFC0, 0x47380, 0x43180, 0x42380, 0x40380, 0x40000, 0x40000,
            0x40010, 0x60030, 0x70000, 0x42000, 0x6FC41, 0x4FDF2, 0x5FFFB, 0x7FFFF,
        ]
    );
}

/// The original packs' puzzles in the puzzle's arithmetic (TWN-PUZ-001, -002; E09 T81a): the
/// Castle's pieces of batch rows TWN-8-1 and TWN-8-2 (red's and blue's first six through the one
/// order table), and every faction's pieces covering the view whole, its half-shown last column
/// tested at its shown half's centre (decision 304): every tile hidden with no piece uncovered,
/// every one in sight with all of them.
/// E09 T88's harvest in the shipped packs (design §162; survey `E09-last-rules.md` §1.1): each
/// record's sixteen names of `TownName.txt` in its rows' order, 144 with AB's Conflux and 128 in
/// an RoE game; "Strongglen" in Rampart's and Stronghold's lists (T-43); the Castle Gate's
/// computer points 100.
fn the_original_names(roe: &TownRuleset, sod: &TownRuleset, core: &Ruleset) {
    // covers: TWN-NAM-001
    let names = |part: &TownRuleset| part.towns().iter().map(|r| r.names.len()).sum::<usize>();
    assert_eq!((names(roe), names(sod)), (128, 144));
    assert!(sod.towns().iter().all(|r| r.names.len() == 16));
    let list = |k: &str| &sod.town(core.faction_by_key(k).unwrap()).unwrap().names;
    assert_eq!(list("base:castle")[..2], ["Castellatus", "Cornerstone"]);
    assert_eq!(list("ab:conflux")[0], "Elementon");
    assert_eq!(list("base:rampart")[10], "Strongglen");
    assert_eq!(list("base:stronghold")[13], "Strongglen");
    assert_eq!(sod.params().unwrap().castle_gate_computer_points, 100);
}

fn the_original_puzzles(sod: &TownRuleset, core: &Ruleset) {
    // covers: TWN-PUZ-001, TWN-PUZ-002
    let params = sod.params().unwrap().puzzle;
    let castle = &sod
        .town(core.faction_by_key("base:castle").unwrap())
        .unwrap()
        .puzzle;
    let pieces = |colour, count| {
        let pieces = castle.pieces(params.ranks(colour, count));
        (0..48)
            .filter(|&p| pieces >> p & 1 == 1)
            .collect::<Vec<u8>>()
    };
    assert_eq!(params.uncovered(5, 1), 6);
    assert_eq!(pieces(0, 6), [2, 4, 7, 19, 45, 47]);
    assert_eq!(pieces(1, 6), [2, 4, 7, 19, 39, 46]);
    assert_eq!(params.tiles(), [19, 17]);
    for record in sod.towns() {
        assert_eq!(params.shown(&record.puzzle, 0), vec![false; 19 * 17]);
        assert_eq!(
            params.shown(&record.puzzle, (1 << 48) - 1),
            vec![true; 19 * 17]
        );
    }
}

/// E09 T16b's harvest in the shipped packs (design §25): every closure inside its record, never
/// itself, the Capitol's holding the Town Hall; the closures of the Capitol and the upgraded
/// level-7 dwelling of every faction as survey `E09-construction.md` §6's lists give them (TD-9:
/// the Conflux's upgraded Altar of Fire keeps the list's upgraded Altar of Air, decision 41); §5's
/// costs (the neutral rows, a faction's special rows, a dwelling's rows); the Shipyards.
fn the_original_requirements_costs_and_shipyards(sod: &TownRuleset, core: &Ruleset) {
    let keys = |record: &TownRecord, set: BuildingSet| -> Vec<String> {
        let mut keys: Vec<String> = set
            .iter()
            .map(|b| record.building(b).unwrap().key.clone())
            .collect();
        keys.sort_unstable();
        keys
    };
    for record in sod.towns() {
        for (i, b) in record.buildings.iter().enumerate() {
            let id = BuildingId::from_index(i).unwrap();
            assert!(!b.requires.contains(id), "{}", b.key);
            assert!(
                b.requires
                    .iter()
                    .all(|r| r.index() < record.buildings.len()),
                "{}",
                b.key
            );
        }
        let capitol = building(record, "capitol");
        assert!(
            capitol
                .requires
                .contains(record.building_by_key("town_hall").unwrap())
        );
        assert_eq!(
            keys(record, capitol.requires),
            [
                "blacksmith",
                "castle",
                "citadel",
                "city_hall",
                "fort",
                "mage_guild_level_1",
                "marketplace",
                "tavern",
                "town_hall"
            ]
        );
    }
    let faction = |key: &str| sod.town(core.faction_by_key(key).unwrap()).unwrap();
    let level_7: [(&str, &str, &[&str]); 9] = [
        (
            "base:castle",
            "upg_portal_of_glory",
            &[
                "barracks",
                "blacksmith",
                "fort",
                "guardhouse",
                "mage_guild_level_1",
                "monastery",
                "portal_of_glory",
            ],
        ),
        (
            "base:rampart",
            "upg_dragon_cliffs",
            &[
                "centaur_stables",
                "dendroid_arches",
                "dragon_cliffs",
                "enchanted_spring",
                "fort",
                "homestead",
                "mage_guild_level_1",
                "mage_guild_level_2",
                "mage_guild_level_3",
                "unicorn_glade",
            ],
        ),
        (
            "base:tower",
            "upg_cloud_temple",
            &[
                "altar_of_wishes",
                "cloud_temple",
                "fort",
                "golden_pavilion",
                "golem_factory",
                "mage_guild_level_1",
                "mage_tower",
                "parapet",
                "workshop",
            ],
        ),
        (
            "base:inferno",
            "upg_forsaken_palace",
            &[
                "demon_gate",
                "fire_lake",
                "forsaken_palace",
                "fort",
                "hall_of_sins",
                "hell_hole",
                "imp_crucible",
                "mage_guild_level_1",
            ],
        ),
        (
            "base:necropolis",
            "upg_dragon_vault",
            &[
                "cursed_temple",
                "dragon_vault",
                "estate",
                "fort",
                "graveyard",
                "hall_of_darkness",
                "mage_guild_level_1",
                "mausoleum",
            ],
        ),
        (
            "base:dungeon",
            "upg_dragon_cave",
            &[
                "chapel_of_stilled_voices",
                "dragon_cave",
                "fort",
                "harpy_loft",
                "labyrinth",
                "mage_guild_level_1",
                "mage_guild_level_2",
                "mage_guild_level_3",
                "manticore_lair",
                "pillar_of_eyes",
                "warren",
            ],
        ),
        (
            "base:stronghold",
            "upg_behemoth_lair",
            &[
                "behemoth_lair",
                "cliff_nest",
                "fort",
                "goblin_barracks",
                "wolf_pen",
            ],
        ),
        (
            "base:fortress",
            "upg_hydra_pond",
            &[
                "basilisk_pit",
                "fort",
                "gnoll_hut",
                "hydra_pond",
                "lizard_den",
                "serpent_fly_hive",
                "wyvern_nest",
            ],
        ),
        (
            "ab:conflux",
            "upg_pyre",
            &[
                "altar_of_air",
                "altar_of_earth",
                "altar_of_fire",
                "altar_of_thought",
                "altar_of_water",
                "fort",
                "mage_guild_level_1",
                "magic_lantern",
                "pyre",
            ],
        ),
    ];
    for (f, key, closure) in level_7 {
        let record = faction(f);
        assert_eq!(keys(record, building(record, key).requires), closure, "{f}");
    }
    let conflux = faction("ab:conflux");
    let fire = building(conflux, "upg_altar_of_fire");
    for required in ["altar_of_fire", "upg_altar_of_air"] {
        assert!(
            fire.requires
                .contains(conflux.building_by_key(required).unwrap())
        );
    }
    // The costs in the core's order, each resource by its key.
    let cost = |record: &TownRecord, key: &str| -> Vec<(String, u32)> {
        building(record, key)
            .cost
            .iter()
            .map(|&(r, n)| (core.resources()[r.index()].key.as_str().to_owned(), n))
            .collect()
    };
    let amounts = |a: [u32; 7]| -> Vec<(String, u32)> {
        [
            "wood", "mercury", "ore", "sulfur", "crystal", "gems", "gold",
        ]
        .iter()
        .zip(a)
        .filter(|&(_, n)| n > 0)
        .map(|(r, n)| (format!("base:{r}"), n))
        .collect()
    };
    let castle = faction("base:castle");
    for (key, a) in [
        ("mage_guild_level_1", [5, 0, 5, 0, 0, 0, 2000]),
        ("mage_guild_level_2", [5, 4, 5, 4, 4, 4, 1000]),
        ("mage_guild_level_3", [5, 6, 5, 6, 6, 6, 1000]),
        ("mage_guild_level_4", [5, 8, 5, 8, 8, 8, 1000]),
        ("tavern", [5, 0, 0, 0, 0, 0, 500]),
        ("shipyard", [20, 0, 0, 0, 0, 0, 2000]),
        ("fort", [20, 0, 20, 0, 0, 0, 5000]),
        ("citadel", [0, 0, 5, 0, 0, 0, 2500]),
        ("castle", [10, 0, 10, 0, 0, 0, 5000]),
        ("village_hall", [0, 0, 0, 0, 0, 0, 1]),
        ("town_hall", [0, 0, 0, 0, 0, 0, 2500]),
        ("city_hall", [0, 0, 0, 0, 0, 0, 5000]),
        ("capitol", [0, 0, 0, 0, 0, 0, 10_000]),
        ("marketplace", [5, 0, 0, 0, 0, 0, 500]),
        ("resource_silo", [0, 0, 5, 0, 0, 0, 5000]),
        ("blacksmith", [5, 0, 0, 0, 0, 0, 1000]),
        ("griffin_bastion", [0, 0, 0, 0, 0, 0, 1000]),
        ("upg_griffin_bastion", [0, 0, 0, 0, 0, 0, 1000]),
    ] {
        assert_eq!(cost(castle, key), amounts(a), "{key}");
    }
    let guild_5 = cost(faction("base:tower"), "mage_guild_level_5");
    assert_eq!(guild_5, amounts([5, 10, 5, 10, 10, 10, 1000]));
    let rampart = faction("base:rampart");
    for key in ["dendroid_saplings", "upg_dendroid_saplings"] {
        assert_eq!(cost(rampart, key), amounts([0, 0, 0, 0, 0, 0, 2000]));
    }
    for (key, a) in [
        ("upg_altar_of_air", [2, 2, 0, 0, 0, 2, 1500]),
        ("upg_altar_of_water", [0, 5, 5, 0, 0, 0, 2000]),
        ("upg_altar_of_fire", [0, 5, 5, 0, 0, 0, 2000]),
        ("upg_altar_of_earth", [0, 0, 0, 5, 0, 0, 1000]),
    ] {
        assert_eq!(cost(conflux, key), amounts(a), "{key}");
    }
    // The Grail building alone is free; the Shipyard of the four factions that list it (§6) is
    // the building of the role `shipyard`.
    for (f, shipyard) in [
        ("base:castle", true),
        ("base:rampart", false),
        ("base:tower", false),
        ("base:inferno", false),
        ("base:necropolis", true),
        ("base:dungeon", false),
        ("base:stronghold", false),
        ("base:fortress", true),
        ("ab:conflux", true),
    ] {
        let record = faction(f);
        for b in &record.buildings {
            assert_eq!(b.cost.is_empty(), b.roles.grail, "{}", b.key);
        }
        let shipyards: Vec<&str> = record
            .buildings
            .iter()
            .filter(|b| b.roles.shipyard)
            .map(|b| b.key.as_str())
            .collect();
        assert_eq!(
            shipyards,
            if shipyard { &["shipyard"][..] } else { &[] },
            "{f}"
        );
    }
}

/// E09 T92 (E18 T6's item (b)): [`compile_setup`] reports each step's error, the options file's
/// among them, and [`compile`] is it with no options files.
#[test]
fn compile_setup_reports_each_step() {
    let core = h3_pack::SYNTHETIC_CORE;
    let setup = RulesetSetup::new(PROFILE);
    let fails = |texts: [&str; 3], setup: &RulesetSetup| {
        compile_setup(&[texts], setup).map(|_| ()).unwrap_err()
    };
    assert!(matches!(
        fails(["x", "", ""], &setup),
        TownPackError::Core(_)
    ));
    assert!(matches!(
        fails([core, "[[option]]\nname = 1\n", VALE], &setup),
        TownPackError::Core(_)
    ));
    assert!(matches!(
        fails([core, "", "x = 1"], &setup),
        TownPackError::Syntax(_)
    ));
    assert!(matches!(
        fails([core, "", VALE], &RulesetSetup::new("synthetic:nope")),
        TownPackError::Core(_)
    ));
    let both = compile_setup(&[[core, "", VALE]], &setup).unwrap();
    let one = compile(&[(core, VALE)], PROFILE).unwrap();
    assert_eq!(both.content_hash(), one.content_hash());
    assert_eq!(both.core_hash(), one.core_hash());
}
