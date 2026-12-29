//! A game with the `hota` pack enabled loads and plays (E34 M2 T2b): the committed `packs/hota/` on
//! `base`, `ab` and `sod` compiles into the game's rules whole (core, adventure, battle, towns), and
//! a game on a fixture map plays under them. HotA's rules (E34 M4) and its map format (M3) are not
//! built: a SoD-format map stands in.

use std::path::Path;
use std::sync::Arc;

use h3_adventure::ObjectKind;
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
        // T2c3c: HotA's largest map and its objects, the last of each table among them.
        assert_eq!(rules.adventure().params().max_map_size(), 252);
        for key in ["grave", "jetsam", "monolith_exit_11", "monolith_two_way_24"] {
            let key = format!("hota:{key}");
            assert!(
                rules.adventure().object_type_by_key(&key).is_some(),
                "{key}"
            );
        }
        // T2d3: the game's objects as HotA changes them.
        let object = |key: &str| {
            let id = rules.adventure().object_type_by_key(key).unwrap();
            rules.adventure().object_type(id).unwrap()
        };
        assert!(matches!(
            object("base:stables").kind,
            ObjectKind::Stables { points: 300, .. }
        ));
        assert_eq!(object("ab:thatched_hut").name, "Halfling Hut");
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
