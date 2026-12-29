//! The original's obstacles for a map tile (BAT-GEO-004, ADV-QUIRK-5), on the harvested packs:
//! `generate_original_obstacles`, fed the C runtime's `rand` as a shown battle's opening leaves it
//! (`installation.md` §7.66), places what the original placed in every battle whose obstacles this
//! repository has recorded. None of the recordings was used to find the draws, which are read from
//! the code.

use h3_battle::generate_original_obstacles;
use h3_content::ContentKey;
use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleSetup, Obstacle};
use h3_kernel::rng::CrtRand;
use h3_pack_battle::{AB_PACK, BASE_PACK, SOD_PACK, compile};

fn ruleset() -> BattleRuleset {
    compile(&[BASE_PACK, AB_PACK, SOD_PACK], "base:faithful").unwrap()
}

/// The obstacles of a shown battle at `(x, y)` on `terrain` and `field`: the seed from the tile
/// (0x463A08), the opening sound's draw (0x462AEF), then the obstacles'.
fn placed(
    r: &BattleRuleset,
    (x, y): (u32, u32),
    terrain: &str,
    field: Option<&str>,
) -> Vec<Obstacle> {
    let mut rand = CrtRand::new(110_291 * x + 167_801 * y + 81_569);
    rand.rand();
    let setup = BattleSetup {
        terrain: r.terrain_by_key(&format!("base:{terrain}")),
        battlefield: field.map(|f| {
            ["base", "sod"]
                .map(|pack| ContentKey::parse(&format!("{pack}:{f}")).unwrap())
                .into_iter()
                .find(|key| r.battlefield_by_key(key.as_str()).is_some())
                .unwrap()
        }),
        ..BattleSetup::default()
    };
    assert!(setup.terrain.is_some());
    generate_original_obstacles(r, &setup, &mut rand)
}

/// The number of an obstacle's type: its place in the original's tables, an absolute one's 100
/// more.
fn number(o: &Obstacle) -> u16 {
    let key = o.kind.as_ref().unwrap().as_str();
    key.rsplit('_').next().unwrap().parse().unwrap()
}

/// The blocked hexes of `ps`, in hex order.
fn blocked(ps: &[Obstacle]) -> Vec<u8> {
    let mut hexes: Vec<u8> = ps.iter().flat_map(|o| o.hexes.iter().copied()).collect();
    hexes.sort_unstable();
    hexes
}

// The samplers draw a type's number in the original's two tables (0x63C7C8, 91 usual types;
// 0x63BEC0, 34 absolute ones), so the ruleset must hold them in the tables' order. The harvester
// names each by its number (`h3-harvest`, `battlefields.rs`).
// covers: BAT-GEO-004
#[test]
fn the_packs_hold_the_obstacle_types_in_the_originals_order() {
    let r = ruleset();
    let numbers = |absolute: bool| -> Vec<String> {
        r.obstacles()
            .iter()
            .filter(|o| o.absolute == absolute)
            .map(|o| o.key.as_str().split(':').nth(1).unwrap().to_owned())
            .collect()
    };
    let named = |from: u16, count: u16| -> Vec<String> {
        (from..from + count)
            .map(|n| format!("obstacle_{n}"))
            .collect()
    };
    assert_eq!(numbers(false), named(0, 91));
    assert_eq!(numbers(true), named(100, 34));
}

/// A battlefield seen in the original's own frames: its tile, terrain and special battlefield,
/// each piece's type and anchor (0 an absolute obstacle's, which has none) by type, and the blocked
/// hexes in hex order.
type Seen = (
    (u32, u32),
    &'static str,
    Option<&'static str>,
    &'static [(u16, u8)],
    &'static [u8],
);

/// The battlefields of the client's situations (`clients/situations/`), whose pieces were found by
/// their pictures in the original's frames (E17, `clients/capture/README.md`): 102 scenarios on
/// these 21 battlefields.
const SEEN: &[Seen] = &[
    (
        (11, 10),
        "desert",
        None,
        &[(16, 142), (18, 41)],
        &[25, 26, 42, 43, 44, 93, 94, 109, 110, 126, 127],
    ),
    (
        (11, 10),
        "desert",
        Some("shore"),
        &[(56, 104), (57, 91), (58, 74)],
        &[58, 59, 60, 75, 76, 77, 88, 89, 91, 92, 93, 105],
    ),
    (
        (11, 10),
        "dirt",
        None,
        &[(4, 160), (6, 40), (11, 22), (13, 107)],
        &[22, 23, 24, 25, 92, 108, 109, 160, 161],
    ),
    (
        (11, 10),
        "grass",
        None,
        &[(19, 122), (20, 91), (22, 74)],
        &[58, 59, 60, 61, 75, 76, 77, 78, 91, 92, 122, 123],
    ),
    (
        (11, 10),
        "grass",
        Some("clover_field"),
        &[(71, 112), (72, 25), (73, 144)],
        &[25, 26, 27, 112, 128, 129, 145, 146],
    ),
    (
        (11, 10),
        "grass",
        Some("cursed_ground"),
        &[(15, 93), (41, 61)],
        &[28, 29, 44, 45, 46, 60, 76, 94],
    ),
    (
        (11, 10),
        "grass",
        Some("evil_fog"),
        &[(67, 46), (69, 141), (70, 55)],
        &[41, 42, 46, 47, 56, 57, 58, 142, 143],
    ),
    (
        (11, 10),
        "grass",
        Some("fiery_fields"),
        &[(79, 81), (80, 130), (82, 54)],
        &[37, 38, 55, 56, 57, 81, 130, 131],
    ),
    (
        (11, 10),
        "grass",
        Some("holy_ground"),
        &[(62, 144), (63, 58), (64, 38), (65, 95)],
        &[38, 39, 40, 59, 95, 96, 97, 98, 144, 145],
    ),
    (
        (11, 10),
        "grass",
        Some("lucid_pools"),
        &[(75, 106), (76, 144), (78, 61)],
        &[44, 45, 46, 47, 62, 63, 64, 106, 144, 145],
    ),
    (
        (11, 10),
        "grass",
        Some("magic_clouds"),
        &[(88, 106), (89, 61), (90, 146)],
        &[44, 62, 106, 131, 132, 146, 147],
    ),
    (
        (11, 10),
        "grass",
        Some("magic_plains"),
        &[(20, 91), (22, 73)],
        &[57, 58, 59, 60, 74, 75, 76, 77, 91, 92],
    ),
    (
        (11, 10),
        "grass",
        Some("rocklands"),
        &[(86, 75), (87, 61)],
        &[44, 45, 62, 63, 64, 75, 76, 77],
    ),
    (
        (11, 10),
        "lava",
        None,
        &[(48, 93), (50, 122)],
        &[60, 61, 78, 89, 90, 91, 92, 106, 107, 108],
    ),
    (
        (11, 10),
        "rough",
        None,
        &[(15, 93), (41, 61)],
        &[28, 29, 44, 45, 46, 60, 76, 94],
    ),
    (
        (11, 10),
        "snow",
        None,
        &[(27, 112), (29, 40), (31, 146)],
        &[41, 42, 112, 113, 114, 146, 147, 148],
    ),
    (
        (11, 10),
        "subterranean",
        None,
        &[(4, 122), (45, 74), (47, 128)],
        &[
            58, 59, 74, 75, 76, 111, 112, 113, 122, 123, 128, 129, 130, 131,
        ],
    ),
    (
        (11, 10),
        "swamp",
        None,
        &[(19, 144), (20, 91), (35, 125), (36, 60)],
        &[60, 61, 91, 92, 108, 109, 110, 111, 112, 113, 114, 144, 145],
    ),
    (
        (11, 10),
        "water",
        Some("deck"),
        &[(55, 158)],
        &[125, 141, 142],
    ),
    (
        (18, 5),
        "desert",
        Some("shore"),
        &[(4, 128), (57, 59), (126, 0)],
        &[59, 60, 61, 73, 91, 108, 109, 110, 111, 112, 113, 128, 129],
    ),
    (
        (20, 20),
        "dirt",
        None,
        &[(2, 62), (13, 145), (100, 0)],
        &[
            45, 46, 47, 62, 63, 80, 94, 95, 96, 97, 105, 106, 107, 108, 109, 110, 130, 146, 147,
        ],
    ),
];

// covers: BAT-GEO-004
#[test]
fn the_obstacles_of_every_captured_battlefield_are_the_originals() {
    let r = ruleset();
    for &(tile, terrain, field, pieces, hexes) in SEEN {
        let ps = placed(&r, tile, terrain, field);
        let mut found: Vec<(u16, u8)> = ps
            .iter()
            .map(|o| (number(o), o.anchor.unwrap_or(0)))
            .collect();
        found.sort_unstable();
        assert_eq!(found, pieces, "{tile:?} {terrain} {field:?}");
        assert_eq!(blocked(&ps), hexes, "{tile:?} {terrain} {field:?}");
    }
}

/// Battlefields read from the original's memory at their start (`experiments/results/`): the
/// result file and the scenario, the battle's tile (a wandering monster's and a guarded event's
/// their own), the terrain and the blocked hexes.
type Read = (&'static str, (u32, u32), &'static str, &'static [u8]);

const READ: &[Read] = &[
    (
        "E08-batch-8a: E8-15",
        (50, 16),
        "grass",
        &[21, 22, 23, 76, 77, 126, 127, 128, 129, 143, 144, 145, 146],
    ),
    (
        "E08-batch-10a: E10-1, hero D",
        (8, 10),
        "grass",
        &[81, 91, 92, 93, 94, 95, 96, 97, 98, 106, 107, 123],
    ),
    (
        "E08-batch-10a: E10-1, hero F",
        (13, 10),
        "grass",
        &[74, 75, 76, 77, 92, 93, 94, 95, 110, 111, 164, 165],
    ),
    (
        "E08-batch-10a: E10-1, hero X",
        (18, 10),
        "grass",
        &[61, 62, 72, 73, 77, 78, 79, 80, 95, 96, 97, 98, 132],
    ),
    (
        "E08-batch-11a: E11-7",
        (44, 30),
        "subterranean",
        &[122, 123, 124, 128, 129, 130, 144, 145, 146, 147],
    ),
    (
        "E08-batch-12a: E12-4, battle 2",
        (9, 21),
        "grass",
        &[42, 43, 44, 45, 60, 61, 62, 63],
    ),
    (
        "E08-batch-12a: E12-4, battle 1",
        (9, 22),
        "grass",
        &[21, 22, 23, 24, 38, 39, 40, 41, 56, 57, 97, 98],
    ),
    (
        "E08-batch-9a-run2: E9-1, hero A",
        (8, 8),
        "subterranean",
        &[91, 92, 93, 128, 129],
    ),
    (
        "E08-batch-9a-run2: E9-1, hero B",
        (14, 8),
        "subterranean",
        &[41, 42, 43, 58, 59, 60, 61, 156, 157, 158],
    ),
    (
        "E08-batch-9a-run2: E9-2, hero C",
        (7, 26),
        "subterranean",
        &[112, 113, 129, 130, 131, 143, 144, 145, 160, 161, 162, 163],
    ),
    (
        "E08-batch-9a-run2: E9-2, hero S",
        (13, 26),
        "grass",
        &[77, 78, 110, 111, 143],
    ),
    (
        "E08-batch-8b-run2: E8-11",
        (61, 4),
        "water",
        &[98, 114, 115],
    ),
    ("E08-batch-8b-run2: E8-13", (8, 63), "water", &[79, 96, 97]),
    (
        "E08-batch-8b-run2: E8-14",
        (11, 68),
        "water",
        &[90, 106, 107],
    ),
];

// covers: BAT-GEO-004
#[test]
fn the_blocked_hexes_of_every_battle_read_from_memory_are_the_originals() {
    let r = ruleset();
    for &(name, tile, terrain, hexes) in READ {
        assert_eq!(blocked(&placed(&r, tile, terrain, None)), hexes, "{name}");
    }
}

// MCL-Q49's observation: in the map client's sequence `battle-won` the original shows a pond,
// rocks and a stump at the Peasants' tile (5, 4), on grass (`ObGrS01`, `ObGRk01`, `ObGSt01`: types
// 22, 20 and 21).
// covers: BAT-GEO-004
#[test]
fn the_peasants_tile_of_battle_won_has_its_pond_rocks_and_stump() {
    let ps = placed(&ruleset(), (5, 4), "grass", None);
    let placed: Vec<(u16, Option<u8>, &[u8])> = ps
        .iter()
        .map(|o| (number(o), o.anchor, &o.hexes[..]))
        .collect();
    assert_eq!(
        placed,
        [
            (21, Some(164), &[164][..]),
            (20, Some(139), &[139, 140]),
            (22, Some(142), &[126, 127, 128, 129, 143, 144, 145, 146]),
        ]
    );
}
