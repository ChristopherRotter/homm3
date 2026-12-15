//! Tests of the town screen's growth (E09 T90a, design §168.2; TWN-VEW-008, TWN-GRO-001,
//! MCL-Q303) on the growth tests' four towns (red's T0 visited by red's hero wearing the Legs and
//! the Statue, blue's T1, red's T2, the neutral T3; red's hut flagged): the answer's inputs are
//! the town's, its cells the growth with them, and the week adds what the screen showed.

use h3_contracts::TownId;

use super::super::command::{BLUE, RED};
use super::super::growth::{T0, T1, T2, T3, built, rules_on, setup, to_day};
use crate::town_screen;

// covers: TWN-VEW-008, TWN-GRO-001, TWN-GRO-003
#[test]
fn the_screen_s_growth_is_its_town_s_inputs_and_the_cells_growth_with_them() {
    let rules = rules_on([1, 0, 0], |_| {});
    let mut game = built(&rules, &setup(&rules));
    let all = game.growth_inputs(&rules);
    let (part, core) = (rules.towns(), rules.core());
    let owners = [(T0, RED), (T1, BLUE), (T2, RED)];
    for town in [T0, T1, T2, T3] {
        for player in [RED, BLUE] {
            let screen = town_screen(&game, &rules, player, town);
            let owns = owners.contains(&(town, player));
            assert_eq!(screen.is_some(), owns, "{town:?} {player:?}");
            let Some(screen) = screen else { continue };
            // E09 T91e: the part's lengths, its levels and indexes (the test part's).
            let engine = &all[town.index()];
            assert_eq!(
                (screen.inputs.owned, screen.inputs.share_bp),
                (engine.owned, engine.share_bp)
            );
            let (levels, indexes) = (usize::from(part.levels()), part.indexes());
            assert_eq!(screen.inputs.legion.as_slice(), &engine.legion[..levels]);
            assert_eq!(
                screen.inputs.dwellings.as_slice(),
                &engine.dwellings[..indexes]
            );
            assert_eq!(screen.growth.len(), indexes);
            assert!(screen.inputs.owned);
            let record = game.towns().get(town).unwrap();
            for (at, &growth) in screen.growth.as_slice().iter().enumerate() {
                let expected = h3_towns::growth(record, part, core, at, engine);
                assert_eq!(growth, expected, "{town:?} {at}");
            }
        }
    }
    let imps = |town: TownId| {
        town_screen(&game, &rules, if town == T1 { BLUE } else { RED }, town).map(|screen| {
            (
                screen.inputs.share_bp,
                screen.inputs.legion.get(0),
                screen.growth.get(0),
            )
        })
    };
    // T0: the Statue's share (15 × 5 000 ÷ 10 000), the visitor's Legs at level 1, red's hut at
    // the imps' index: 15 + 7 + 5 + 1. T2: the Statue worn by red's hero at T0 and the hut,
    // no visitor: 15 + 7 + 1. Blue's T1: the imps' own.
    assert_eq!(imps(T0), Some((5_000, 5, 28)));
    assert_eq!(imps(T2), Some((5_000, 0, 23)));
    assert_eq!(imps(T1), Some((0, 0, 15)));
    // The week's first day adds what each screen showed (the growth tests' counts: 15 each).
    let shown = [T0, T1, T2].map(|town| imps(town).unwrap().2);
    to_day(&rules, &mut game, 8);
    let after = [T0, T1, T2].map(|town| game.towns().get(town).unwrap().available(0));
    assert_eq!(after, shown.map(|growth| 15 + growth));
}
