//! Tests of the stocks a player is not shown (E31 T7d) on the object values' fixture (its Black
//! Market of two treasures, drawn from the charm 2 and the scroll 3 among the core's; red's hero
//! beside it): the guess, what the fair variant keeps of a window, its encoding.

use alloc::vec;

use h3_content::ResourceId;
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::memory::Memory;
use crate::computer::objects::tests::{BIG, Case, army, game, object, play, rules, walk};
use crate::computer::start::Record;
use crate::computer::{choose, choose_fair};
use crate::tests::world::WORLD_SEED;
use crate::{Actor, Answer, GameCommand, HeroArmy, MarketAnswer, NoopSink, apply};

const RED: PlayerId = PlayerId::new(0);
/// The Black Market's tile, beside red's hero.
const AT: Pos = Pos::new(1, 0, 0);

fn artifact(raw: u16) -> ArtifactTypeId {
    ArtifactTypeId::from_raw(raw)
}

// covers: CPU-OBJ-017
#[test]
fn the_guess_is_each_entrys_mean_over_the_artifacts_not_banned() {
    let rules = rules();
    let state = game(&rules, vec![], |_| {});
    let treasures: Vec<_> = pool(&state, &rules, ArtifactClass::Treasure).collect();
    assert!(treasures.len() > 1, "{treasures:?}");
    let ids = |list: &[ArtifactTypeId]| list.iter().map(|a| i32::from(a.raw())).sum::<i32>();
    let count = |list: &[ArtifactTypeId]| i32::try_from(list.len()).unwrap();
    let by_id = |artifact: ArtifactTypeId| i32::from(artifact.raw()) * 100;
    let mean = ids(&treasures) * 100 / count(&treasures);
    let two = [ArtifactClass::Treasure; 2];
    assert_eq!(guess(&state, &rules, &two, by_id), 2 * mean);
    assert_eq!(guess(&state, &rules, &[], by_id), 0);
    // A sum past 32 bits is held at their most.
    assert_eq!(guess(&state, &rules, &two, |_| i32::MAX), i32::MAX);
    // A banned artifact is no longer in the pool; a class with every artifact banned gives nothing.
    let bans = |bans: Vec<ArtifactTypeId>| {
        game(&rules, vec![], move |setup| setup.banned_artifacts = bans)
    };
    let one = bans(vec![treasures[0]]);
    let left = &treasures[1..];
    assert_eq!(
        pool(&one, &rules, ArtifactClass::Treasure).collect::<Vec<_>>(),
        left
    );
    assert_eq!(
        guess(&one, &rules, &two[..1], by_id),
        ids(left) * 100 / count(left)
    );
    let all = bans(treasures);
    assert_eq!(guess(&all, &rules, &two, by_id), 0);
}

// covers: CPU-OBJ-011, CPU-OBJ-017
#[test]
fn a_closed_black_market_is_worth_its_stocks_mean_then_what_was_left_in_its_window() {
    let rules = rules();
    let mut state = game(&rules, vec![object(&rules, "t:black_market", AT)], |_| {});
    // 100 of the second resource pay every treasure.
    state.set_resource(RED, ResourceId::from_raw(1), 100);
    let of = |state: &GameState, seen: Option<Vec<ArtifactTypeId>>| {
        let mut case = Case::new(state, &rules);
        seen.into_iter()
            .for_each(|left| case.record.seen.see(AT, left));
        case.value(AT, 0).0
    };
    let entries = state
        .adventure()
        .object(0)
        .unwrap()
        .resolved
        .stock()
        .to_vec();
    assert_eq!(entries.len(), 2);
    let told = of(&state, None);
    assert!(told > 0);
    // The faithful variant's state holds the stock: no memory changes its worth.
    assert_eq!(of(&state, Some(vec![])), told);
    // Red's world does not: each of the two entries the mean of the core's treasures.
    let world = state.world(&rules, RED, WORLD_SEED);
    let treasures: Vec<_> = pool(&world, &rules, ArtifactClass::Treasure).collect();
    let each = |artifact| of(&world, Some(vec![artifact]));
    let sum: i32 = treasures.iter().map(|&artifact| each(artifact)).sum();
    let mean = sum / i32::try_from(treasures.len()).unwrap();
    assert!(mean > 0);
    assert_eq!(of(&world, None), 2 * mean);
    // Looked into: what was left, as the faithful variant's sum; nothing left, nothing.
    assert_eq!(of(&world, Some(entries)), told);
    assert_eq!(of(&world, Some(vec![])), 0);
}

// covers: CPU-OBJ-017, CPU-TRN-007
#[test]
fn the_fair_variant_remembers_what_its_purchases_left_in_a_black_market() {
    let rules = rules();
    let mut state = game(
        &rules,
        vec![object(&rules, "t:black_market", AT)],
        |setup| {
            setup.heroes[0].army = HeroArmy::Custom(army(&BIG));
        },
    );
    // Gems for the market's prices (the shop tests').
    state.set_resource(RED, ResourceId::from_raw(5), 20);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let (mut memory, mut faithful) = (Memory::new(), Memory::new());
    // Red's turn begins (its record), then its hero steps into the market.
    let _ = choose_fair(&state, &rules, RED, &mut memory, &mut rng);
    let _ = choose(&state, &rules, RED, &mut faithful, &mut rng);
    let seen = |memory: &mut Memory, day| memory.today(day).unwrap().record.seen.clone();
    let today = state.day();
    for memory in [&mut memory, &mut faithful] {
        let turn = memory.today(today).unwrap();
        // The shop tests' record: no resource short, so the gold is worth little.
        turn.record = Record {
            markets: 1,
            ..Record::default()
        };
        (turn.errand, turn.walk) = (None, None);
    }
    play(&mut state, &rules, walk(&[AT]));
    // The window just opened, nothing is remembered yet.
    let visit = *state.market(RED).unwrap();
    assert_eq!(seen(&mut memory, today), Seen::default());
    let leave = GameCommand::Answer(Answer::Market(MarketAnswer::Leave));
    let mut bought = 0;
    loop {
        // The faithful variant answers the open window as the fair one, and keeps nothing of it.
        let same = choose(&state, &rules, RED, &mut faithful, &mut rng).unwrap();
        let command = choose_fair(&state, &rules, RED, &mut memory, &mut rng).unwrap();
        assert_eq!(command, same);
        if command == leave {
            break;
        }
        bought += 1;
        play(&mut state, &rules, command);
    }
    assert!(bought > 0);
    let entries = shop::black_market_entries(&state, &rules, &visit).unwrap();
    let left: Vec<_> = entries
        .iter()
        .filter_map(|&(_, artifact)| artifact)
        .collect();
    assert_eq!(left.len(), entries.len() - bought);
    assert_eq!(seen(&mut memory, today).at(AT), Some(&left[..]));
    assert_eq!(seen(&mut faithful, today), Seen::default());
    // The window closed, the world holds no stock again; the next turn's records keep what was
    // seen.
    play(&mut state, &rules, leave);
    let world = state.world(&rules, RED, WORLD_SEED);
    let closed = world.adventure().object(0).unwrap();
    assert!(closed.resolved.stock().is_empty());
    for player in [RED, PlayerId::new(1)] {
        let (actor, end) = (Actor::Player(player), GameCommand::EndTurn);
        apply(&mut state, &rules, actor, end, &mut NoopSink).unwrap();
    }
    assert_eq!(state.day(), today + 1);
    let _ = choose_fair(&state, &rules, RED, &mut memory, &mut rng);
    assert_eq!(seen(&mut memory, today + 1).at(AT), Some(&left[..]));
}

// covers: CPU-OBJ-017
#[test]
fn a_trading_posts_window_shows_no_stock_to_remember() {
    let rules = rules();
    let mut state = game(&rules, vec![object(&rules, "t:trading_post", AT)], |_| {});
    play(&mut state, &rules, walk(&[AT]));
    assert!(state.market(RED).is_some());
    let mut seen = Seen::default();
    look(&state, &rules, RED, &mut seen);
    assert_eq!(seen, Seen::default());
}

// covers: CPU-OBJ-017, CPU-TRN-005
#[test]
fn the_markets_seen_have_one_encoding() {
    let (near, far) = (Pos::new(1, 0, 0), Pos::new(2, 0x0304, 1));
    let mut seen = Seen::default();
    seen.see(far, vec![artifact(7), artifact(0x0102)]);
    seen.see(near, vec![artifact(9)]);
    assert_eq!(seen.at(near), Some(&[artifact(9)][..]));
    // Seen again: what is left now.
    seen.see(near, vec![]);
    assert_eq!(seen.at(near), Some(&[][..]));
    assert_eq!(seen.at(far), Some(&[artifact(7), artifact(0x0102)][..]));
    assert_eq!(seen.at(Pos::new(0, 0, 0)), None);
    let mut bytes = Vec::new();
    seen.encode(&mut bytes);
    assert_eq!(
        bytes,
        [
            2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 4, 3, 1, 2, 0, 0, 0, 7, 0, 2, 1, 0
        ]
    );
    seen.see_merchants(vec![artifact(0x0506)]);
    assert_eq!(seen.merchants(), Some(&[artifact(0x0506)][..]));
    assert_eq!(bytes.pop(), Some(0));
    bytes.extend([1, 1, 0, 0, 0, 6, 5]);
    let mut again = Vec::new();
    seen.encode(&mut again);
    assert_eq!(again, bytes);
    assert_eq!(Seen::decode(&mut Reader(&bytes)), Some(seen));
    for end in 0..bytes.len() {
        assert_eq!(Seen::decode(&mut Reader(&bytes[..end])), None, "{end}");
    }
    // The markets out of their order are refused.
    bytes[4] = 3;
    assert_eq!(Seen::decode(&mut Reader(&bytes)), None);
}
