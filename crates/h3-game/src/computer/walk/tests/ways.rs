//! The teleporters a hero came through in its walk (AI-Q102; CPU-PLN-012), on the object value's
//! fixture: `t:way`, a two-way monolith of channel 1.

use super::*;

const NEAR: Pos = p(1, 0);
const FAR: Pos = p(5, 0);

/// The fixture's game with two-way monoliths at `ways`, red's hero at `from`.
fn game(rules: &GameRuleset, ways: &[Pos], from: Pos) -> GameState {
    let ways = ways.iter().map(|&at| object(rules, "t:way", at));
    fixture::game(rules, ways.collect(), |s| {
        s.heroes[0].pos = from;
        s.heroes[1].pos = p(11, 11);
    })
}

/// The turn after `walk` played to its end by the variant whose fog is `fog`, from `state`.
fn played(fog: SearchFog, rules: &GameRuleset, state: &mut GameState, walk: Walk) -> Turn {
    let (mut turn, mut plans) = (turn(), Plans::default());
    let mut next = Some(walk);
    while let Some(walk) = next {
        let resumed = call_in(fog, (state, rules), (&mut turn, &mut plans), walk);
        if let Resumed::Command(command) = resumed {
            fixture::play(state, rules, command);
        }
        next = turn.walk.take();
    }
    turn
}

// covers: CPU-PLN-012
#[test]
fn a_walk_keeps_the_exit_its_hero_came_out_at_but_the_original_s_keeps_none() {
    let start = |path: Vec<Node>| Walk {
        phase: Phase::Start,
        ..walk(path)
    };
    // Onto the monolith, from its own tile, and onto a plain tile.
    let onto = start(vec![node(NEAR, STEP, 100), node(FAR, STEP, 100)]);
    let here = start(vec![node(FAR, STEP | VISIT_HERE, 0)]);
    let plain = start(vec![node(p(0, 1), STEP, 100)]);
    for (profile, fog, keeps) in [
        ("t:faithful", SearchFog::Computer, false),
        ("t:faithful", SearchFog::Human, true),
        ("t:fixed", SearchFog::Computer, true),
        ("t:fixed", SearchFog::Human, true),
    ] {
        let rules = fixture::rules_in(profile);
        let of = |ways: &[Pos], from, walk: &Walk| {
            let mut state = game(&rules, ways, from);
            let turn = played(fog, &rules, &mut state, walk.clone());
            let at = state.adventure().hero(HERO).unwrap().pos;
            (at, turn.crossed)
        };
        let kept = |exit| Vec::from_iter(keeps.then_some((HERO, exit)));
        let pair = [NEAR, FAR];
        assert_eq!(of(&pair, p(0, 0), &onto), (FAR, kept(FAR)), "{profile}");
        assert_eq!(of(&pair, NEAR, &here), (FAR, kept(FAR)), "{profile}");
        assert_eq!(of(&pair, p(0, 0), &plain), (p(0, 1), vec![]), "{profile}");
        // One of three exits is none it could count on.
        let four = [NEAR, FAR, p(7, 0), p(9, 0)];
        assert_eq!(of(&four, NEAR, &here).1, [], "{profile}");
    }
}

// covers: CPU-PLN-012
#[test]
fn a_hero_kept_off_the_exit_came_through_nothing() {
    // Still on the entrance after its visit (a hero in the way): nothing kept.
    let rules = fixture::rules();
    let state = game(&rules, &[NEAR, FAR], NEAR);
    let (mut turn, mut plans) = (turn(), Plans::default());
    let over = Walk {
        phase: Phase::Over,
        ..walk(vec![node(FAR, STEP | VISIT_HERE, 0)])
    };
    let reads = (&state, &rules);
    let resumed = call_in(SearchFog::Human, reads, (&mut turn, &mut plans), over);
    assert_eq!((resumed, turn.crossed), (Resumed::Over(HERO), vec![]));
}
