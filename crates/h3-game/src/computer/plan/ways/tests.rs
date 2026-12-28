//! Tests of the closed ways (AI-Q102) on the object value's fixture (`objects::tests`: a 12 × 12
//! map of grass, here on two levels; `t:way` a two-way monolith of channel 1, `t:stairs` a
//! Subterranean Gate).

use h3_adventure::SearchFog;

use super::*;
use crate::GameRuleset;
use crate::computer::objects::tests::{self as fixture, Case, object};
use crate::computer::plan::Planner;
use crate::computer::plan::tests::Reads;

const HERO: HeroId = HeroId::new(0);
const OTHER: HeroId = HeroId::new(1);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// The tile below `(x, y)`.
fn below(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 1)
}

/// The fixture's game on two levels with `objects`, red's hero on `from`, blue's away.
fn deep(rules: &GameRuleset, objects: &[(&str, Pos)], from: Pos) -> GameState {
    let objects = objects.iter().map(|&(k, at)| object(rules, k, at));
    fixture::game(rules, objects.collect(), |s| {
        s.heroes[0].pos = from;
        s.heroes[1].pos = p(11, 11);
        s.map.levels = 2;
        s.map.tiles = [&s.map.tiles[..], &s.map.tiles].concat();
    })
}

// covers: CPU-PLN-012
#[test]
fn a_gate_and_a_channel_of_two_have_one_exit_the_other_teleporters_none_or_several() {
    let rules = fixture::rules();
    let pair = [("t:way", p(1, 0)), ("t:way", p(5, 0))];
    let gate = [("t:stairs", p(2, 2)), ("t:stairs", below(2, 2))];
    let state = deep(&rules, &[pair, gate].concat(), p(0, 0));
    let (way, stairs) = ((p(1, 0), p(5, 0)), (p(2, 2), below(2, 2)));
    for (from, to) in [way, stairs] {
        assert_eq!(
            (exit(&state, from), exit(&state, to)),
            (Some(to), Some(from))
        );
    }
    assert_eq!(exit(&state, p(3, 3)), None);
    // A third member, a lone one, a gate alone, a one-way entrance with one exit.
    let third = deep(
        &rules,
        &[&pair[..], &[("t:way", below(5, 5))]].concat(),
        p(0, 0),
    );
    assert_eq!(
        [p(1, 0), p(5, 0), below(5, 5)].map(|at| exit(&third, at)),
        [None; 3]
    );
    let lone = [("t:way", p(1, 0)), ("t:stairs", p(2, 2))];
    let lone = deep(
        &rules,
        &[&lone[..], &[("t:entrance", p(3, 0)), ("t:exit", p(6, 0))]].concat(),
        p(0, 0),
    );
    assert_eq!(
        [p(1, 0), p(2, 2), p(3, 0), p(6, 0)].map(|at| exit(&lone, at)),
        [None; 4]
    );
}

// covers: CPU-PLN-012
#[test]
fn a_way_is_closed_to_the_hero_that_came_out_at_both_its_ends() {
    let rules = fixture::rules();
    let (one, two) = (p(1, 0), below(1, 0));
    let gates = [("t:stairs", one), ("t:stairs", two)];
    let state = deep(&rules, &gates, p(0, 0));
    let both = [(HERO, one), (HERO, two)];
    let of =
        |crossed: &[(HeroId, Pos)], hero| [one, two].map(|at| closed(&state, crossed, hero, at));
    assert_eq!(of(&both, HERO), [true; 2]);
    // Through it once; both ends, but of another hero; no way there.
    for once in [&[], &both[..1], &both[1..]] {
        assert_eq!(of(once, HERO), [false; 2], "{once:?}");
    }
    assert_eq!(of(&both, OTHER), [false; 2]);
    assert!(!closed(&state, &[(HERO, p(4, 4))], HERO, p(4, 4)));
    // Its searches go no way through it then, from beside it and from its own tile, in the fog of
    // both variants; the third member of a channel keeps it open.
    let third = [("t:way", one), ("t:way", two), ("t:way", p(9, 9))];
    for (objects, open) in [(&gates[..], false), (&third[..], true)] {
        for from in [p(0, 0), one] {
            let state = deep(&rules, objects, from);
            let case = Case::new(&state, &rules);
            let reaches = |crossed: &[(HeroId, Pos)], fog| {
                Reads::of(&case).red((&state, &rules), |planner| {
                    let planner = Planner {
                        crossed,
                        fog,
                        ..*planner
                    };
                    let search = planner.search(1000, planner.asking(None)).unwrap();
                    search.node(two).is_some()
                })
            };
            for fog in [SearchFog::Computer, SearchFog::Human] {
                assert!(reaches(&[], fog) && reaches(&both[..1], fog) && reaches(&both[1..], fog));
                assert_eq!(reaches(&both, fog), open, "{from:?}");
            }
        }
    }
}
