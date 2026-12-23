//! A few of the original's maps whose statistics the look's table names by their digest: when a
//! statistic changes and the table was not written again, the digest tells. The lab that writes the
//! table (`examples/look/`) takes this file in.

use h3_content::Ruleset;
use h3_rmg::{
    Choices, CrtRand, LookMeasure, MapFormat, MapSize, Monsters, NoTrace, RmgRuleset, Water,
    generate, resolve_random,
};

/// By size, levels and water, each a seed.
const WITNESSES: [(MapSize, bool, Water, u32); 5] = [
    (MapSize::Small, false, Water::None, 1),
    (MapSize::Small, false, Water::Islands, 2),
    (MapSize::Small, true, Water::Normal, 3),
    (MapSize::Medium, false, Water::Normal, 4),
    (MapSize::Medium, true, Water::Islands, 5),
];

/// The statistics of these maps, digested (FNV-1a).
pub fn witness(core: &Ruleset, part: &RmgRuleset) -> u64 {
    let mut digest: u64 = 0xCBF2_9CE4_8422_2325;
    let mut take = |n: u32| {
        for byte in n.to_le_bytes() {
            digest = (digest ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    };
    for (size, two_levels, water, seed) in WITNESSES {
        let mut humans = [false; 8];
        humans[0] = true;
        let choices = Choices {
            size,
            two_levels,
            humans,
            towns: [None; 8],
            players: Some(2),
            teams: Some(0),
            computers: Some(0),
            computer_teams: Some(0),
            water,
            monsters: Some(Monsters::Normal),
            format: MapFormat::SoD,
        };
        let settings = resolve_random(&choices, &mut CrtRand::new(0)).expect("the tab gives them");
        let map = generate(core, part, &settings, seed, &mut NoTrace).expect("a map");
        for value in LookMeasure::new(&map).levels.iter().flatten() {
            take(value.map_or(u32::MAX, |v| v));
        }
    }
    digest
}
