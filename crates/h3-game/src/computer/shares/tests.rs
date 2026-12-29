//! Tests of the allies' shares (E31 T3d) on the build fixture (`build::tests::rules_with`: the
//! gold, resource 0, and the wood, 1; T0's Marketplace at slot 14) with a third player, green (2),
//! a computer holding blue's hero: blue (1), a human, on red's team, green on it too (the game's
//! one team: read only, no command applied) or on its own (the game goes on).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::SearchFog;

use super::*;
use crate::computer::build::tests::{on_day, players, rules_with};
use crate::computer::errand::{Errand, Routine};
use crate::computer::memory::{Marks, Memory, Pass, Turn};
use crate::computer::start::{self, Record};
use crate::computer::towns::tests::built;
use crate::computer::trades::tests::{GOLD, RED, T0, TIMBER, drive};
use crate::{GameRuleset, GameState, PlayerSetup};

const BLUE: PlayerId = PlayerId::new(1);
const GREEN: PlayerId = PlayerId::new(2);

/// The game with blue on red's team and green on it when `teamed`, T0 with its Marketplace when
/// `market`; red holds 30 000 gold and 100 wood, blue 10 wood.
fn allied(rules: &GameRuleset, (market, teamed): (bool, bool)) -> GameState {
    allied_as(rules, (market, teamed), false)
}

/// [`allied`] with green human when `human`.
fn allied_as(rules: &GameRuleset, shape: (bool, bool), human: bool) -> GameState {
    seated(rules, shape, (false, human))
}

/// [`allied`] with red and green human when `red` and `human`.
fn seated(
    rules: &GameRuleset,
    (market, teamed): (bool, bool),
    (red, human): (bool, bool),
) -> GameState {
    let mut state = on_day(rules, 1, (30_000, 100), |s| {
        players(1)(s);
        s.players[0].human = red;
        s.players[1].team = 0;
        s.players.push(PlayerSetup {
            colour: 2,
            human,
            team: if teamed { 0 } else { 1 },
            start: Default::default(),
            bonus: None,
            handicap: Default::default(),
        });
        s.heroes[1].owner = GREEN;
        let mut slots = vec![0, 1, 2, 22, 30, 31];
        if market {
            slots.push(14);
        }
        s.towns[0].buildings = built(&slots);
    });
    state.set_resource(BLUE, TIMBER, 10);
    state
}

/// A record whose surplus is 50 000 gold and 30 wood, its reserve 1 000 gold.
fn giving() -> Record {
    Record {
        reserve: vec![1_000, 0],
        means: vec![60_000, 40],
        demand: vec![10_000, 10],
        markets: 1,
        mean: 50,
        ..Record::default()
    }
}

/// What red gives `ally` on `state` with `record`.
fn given_with(
    state: &GameState,
    rules: &GameRuleset,
    mut record: Record,
    ally: PlayerId,
) -> Vec<(ResourceId, u32)> {
    let ctx = Ctx {
        state,
        rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    given(&ctx, ally)
}

// covers: CPU-TWN-015
#[test]
fn a_share_is_the_surplus_held_to_half_the_difference_and_what_is_kept() {
    let rules = rules_with(|_, _| {});
    let state = allied(&rules, (true, true));
    // Gold: the surplus 50 000, half the difference 15 000, 20 000 above the 10 000 kept: 15 000,
    // less the reserve 1 000. Wood: the surplus 30, half the difference 45, 80 above the 20
    // kept: 30, below five times blue's 10: none.
    assert_eq!(given_with(&state, &rules, giving(), BLUE), [(GOLD, 14_000)]);
    // No surplus: none; a share below the least (gold 1 000): none.
    let even = Record {
        means: vec![10_000, 10],
        ..giving()
    };
    assert_eq!(given_with(&state, &rules, even, BLUE), []);
    let reserved = Record {
        reserve: vec![14_001, 0],
        ..giving()
    };
    assert_eq!(given_with(&state, &rules, reserved, BLUE), []);
    // Blue at 6 wood (five times 30 at most): 30 wood given too.
    let mut poorer = state.clone();
    poorer.set_resource(BLUE, TIMBER, 6);
    let both = given_with(&poorer, &rules, giving(), BLUE);
    assert_eq!(both, [(GOLD, 14_000), (TIMBER, 30)]);
    // A computer ally takes each share up to its need, its demand less its means now.
    let need = start::weights(&poorer, &rules, GREEN);
    let held = |r: usize, share: i32| share.min(need.demand[r] - need.means[r]);
    let expected: Vec<(ResourceId, u32)> = [(GOLD, 14_000), (TIMBER, 30)]
        .into_iter()
        .enumerate()
        .filter_map(|(r, (resource, share))| {
            let amount = u32::try_from(held(r, share)).ok().filter(|&a| a > 0);
            amount.map(|a| (resource, a))
        })
        .collect();
    assert_eq!(given_with(&poorer, &rules, giving(), GREEN), expected);
}

// covers: CPU-TWN-015
#[test]
fn the_gifts_go_through_the_first_market_to_the_computers_then_the_humans() {
    let rules = rules_with(|_, _| {});
    let state = allied(&rules, (true, true));
    let mut record = giving();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let shares = Shares::of(&ctx).unwrap();
    assert_eq!(shares.town, T0);
    assert_eq!(shares.allies, [GREEN, BLUE]);
    // Both human allies given, unapplied: blue's gold, then in the open window green's gold and
    // its wood (it holds none: five times nothing).
    let humans = allied_as(&rules, (true, true), true);
    let mut queue = Vec::new();
    let mut record = giving();
    let mut ctx = Ctx {
        state: &humans,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let mut walking = Shares::of(&ctx).unwrap();
    assert_eq!(walking.allies, [BLUE, GREEN]);
    while walking.next(&mut ctx, &mut queue) {}
    let expected = [
        Step::Market(T0),
        Step::Transfer(GOLD, 14_000, BLUE),
        Step::Transfer(GOLD, 14_000, GREEN),
        Step::Transfer(TIMBER, 30, GREEN),
        Step::Leave,
    ];
    assert_eq!(queue, expected);
    let mut record = giving();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    // No Marketplace: no gifts.
    let bare = allied(&rules, (false, true));
    let ctx = Ctx {
        state: &bare,
        ..ctx
    };
    assert_eq!(Shares::of(&ctx), None);
    // Green an enemy: blue's gold through T0's market, one window.
    let mut applied = allied(&rules, (true, false));
    let mut record = giving();
    let ctx = Ctx {
        state: &applied,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let shares = Shares::of(&ctx).unwrap();
    assert_eq!(shares.allies, [BLUE]);
    let errand = Errand::of(Routine::Shares(shares.clone()));
    let commands = drive(&mut applied, &rules, &mut giving(), errand);
    let expected = [
        Step::Market(T0),
        Step::Transfer(GOLD, 14_000, BLUE),
        Step::Leave,
    ];
    assert_eq!(commands, expected.map(Step::command));
    assert_eq!(applied.treasury(BLUE).unwrap()[0], 14_000);
    // Nothing to give: no window.
    let mut nothing = allied(&rules, (true, false));
    let mut none = Record {
        means: vec![10_000, 10],
        ..giving()
    };
    let commands = drive(
        &mut nothing,
        &rules,
        &mut none,
        Errand::of(Routine::Shares(shares)),
    );
    assert_eq!(commands, []);
}

// covers: ADV-MKT-009, CPU-TWN-015
#[test]
fn a_human_ally_given_something_is_asked_for_what_the_giver_is_short_of() {
    // Gold in plenty, the wood 25 short: asked of each human ally after its gifts, never of a
    // computer nor of one that is given nothing (0x429273).
    let rules = rules_with(|_, _| {});
    let short = || Record {
        means: vec![60_000, 5],
        demand: vec![10_000, 30],
        ..giving()
    };
    let steps = |state: &GameState, mut record: Record| {
        let mut ctx = Ctx {
            state,
            rules: &rules,
            player: RED,
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let mut shares = Shares::of(&ctx).unwrap();
        let mut queue = Vec::new();
        while shares.next(&mut ctx, &mut queue) {}
        queue
    };
    let humans = allied_as(&rules, (true, true), true);
    let expected = [
        Step::Market(T0),
        Step::Transfer(GOLD, 14_000, BLUE),
        Step::Ask(TIMBER, BLUE),
        Step::Transfer(GOLD, 14_000, GREEN),
        Step::Ask(TIMBER, GREEN),
        Step::Leave,
    ];
    assert_eq!(steps(&humans, short()), expected);
    let asks = |steps: Vec<Step>| {
        let asked = steps
            .into_iter()
            .filter(|step| matches!(step, Step::Ask(..)));
        asked.collect::<Vec<_>>()
    };
    let computer = allied(&rules, (true, true));
    assert_eq!(asks(steps(&computer, short())), [Step::Ask(TIMBER, BLUE)]);
    // Nothing given (a reserve that leaves no share): nothing asked.
    let reserved = Record {
        reserve: vec![14_001, 0],
        ..short()
    };
    assert_eq!(steps(&humans, reserved), []);
    // A human's seat the policy plays gives and asks nothing.
    let seat = seated(&rules, (true, true), (true, true));
    let given = steps(&seat, short());
    assert!(given.contains(&Step::Transfer(GOLD, 14_000, BLUE)));
    assert_eq!(asks(given), []);
    // The engine takes it: the asked player alone told, nothing moved.
    let mut applied = allied(&rules, (true, false));
    let mut record = short();
    let ctx = Ctx {
        state: &applied,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let errand = Errand::of(Routine::Shares(Shares::of(&ctx).unwrap()));
    let commands = drive(&mut applied, &rules, &mut short(), errand);
    assert_eq!(commands[2], Step::Ask(TIMBER, BLUE).command());
    assert_eq!(commands.len(), 4);
    assert_eq!(applied.treasury(BLUE).unwrap()[1], 10);
}

// covers: CPU-TRN-005, CPU-TWN-015
#[test]
fn the_memory_holds_the_gifts_and_refuses_any_other_bytes() {
    let rules = rules_with(|_, _| {});
    let state = allied(&rules, (true, true));
    for open in [false, true] {
        let shares = Shares {
            town: T0,
            allies: vec![GREEN, BLUE],
            next: 1,
            open,
        };
        let turn = Turn {
            day: state.day(),
            pass: Pass::Shares,
            flag: false,
            next: None,
            visit: None,
            asleep: Vec::new(),
            record: giving(),
            selected: None,
            spent: Vec::new(),
            walk: None,
            errand: Some(Errand::of(Routine::Shares(shares.clone()))),
            fold: None,
            marks: Marks::default(),
            gated: Vec::new(),
            crossed: Vec::new(),
            held: Vec::new(),
            goal: None,
        };
        let mut memory = Memory::new();
        let _ = memory.turn_of(state.day(), |_| turn, |_| true);
        let bytes = memory.encode();
        assert_eq!(Memory::decode(&bytes), Ok(memory), "{shares:?}");
        for end in 0..bytes.len() {
            assert!(Memory::decode(&bytes[..end]).is_err(), "{end}");
        }
        // The open flag (1 before the fold's tag).
        let mut edited = bytes.clone();
        let at = bytes.len() - crate::computer::errand::tests::TAIL - 1;
        edited[at] = 2;
        assert!(Memory::decode(&edited).is_err());
    }
}
