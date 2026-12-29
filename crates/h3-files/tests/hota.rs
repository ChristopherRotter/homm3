//! A game with the `hota` pack enabled loads and plays (E34 M2 T2b): the committed `packs/hota/` on
//! `base`, `ab` and `sod` compiles into the game's rules whole (core, adventure, battle, towns), and
//! a game on a fixture map plays under them. HotA's rules (E34 M4) and its map format (M3) are not
//! built: a SoD-format map stands in.

use std::path::Path;
use std::sync::Arc;

use h3_files::adventure::{load_map, load_rules};
use h3_sim::adventure::replay::{RecordOptions, Replay};

#[test]
fn a_game_with_hota_loads_and_plays() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ids = ["base", "ab", "sod", "hota"].map(str::to_owned);
    for profile in ["base:faithful", "base:strict-fixed"] {
        let rules = load_rules(&root.join("packs"), &ids, profile).unwrap();
        assert_eq!(rules.core().factions().len(), 12);
        assert_eq!(rules.adventure().terrains().len(), 12);
        let (map, setup) = load_map(&root, "fixtures/maps/e08-economy-36.h3m", &rules).unwrap();
        let options = RecordOptions {
            seed: 7,
            agent_seed: 7,
            max_days: 14,
            max_steps: 2_000,
            checkpoint_every: 0,
            endless: false,
        };
        let play = || Replay::record_random(&rules, Arc::new(setup.clone()), map.clone(), options);
        let game = play().unwrap();
        assert!(!game.commands.is_empty());
        assert_eq!(game.final_hash, play().unwrap().final_hash);
    }
}
