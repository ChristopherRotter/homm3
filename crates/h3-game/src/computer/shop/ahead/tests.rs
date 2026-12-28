//! Tests of a purchase's preparation (E31, `AI-STUB-38`; CPU-ARM-010): the merges and the trades
//! on the trades' fixture (the hut's 15 imps free, its 8 gogs at 10 gold and 3 wood; guarded by 24
//! gogs unless red's; one Marketplace), the displaced stacks on the object values' (the imp at 50
//! gold worth 10, a dwelling's 4; the gog of level 1 free), its core with seven creatures more.

use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::{Rng, StreamId};
use proptest::prelude::*;

use super::*;
use crate::HeroArmy;
use crate::computer::choose;
use crate::computer::memory::{Marks, Memory, Pass, Turn};
use crate::computer::objects::tests as fixture;
use crate::computer::start::Record;
use crate::computer::towns::tests::HUT_AT;
use crate::computer::trades::tests::{
    GOLD, RED, T0, TIMBER, drive, market_game, market_rules, rich, run,
};
use crate::tests::key;

const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const ELF: CreatureTypeId = CreatureTypeId::from_raw(3);
/// The tile beside red's hero the object stands on.
const AT: Pos = Pos::new(1, 0, 0);

/// The preparation before red's hero steps onto `pos` in the faithful variant.
fn ahead(state: &GameState, rules: &GameRuleset, pos: Pos) -> Option<Errand> {
    before_visit(state, rules, (RED, HERO), (pos, SearchFog::Computer))
}

/// A slot of red's hero.
fn at(slot: u8) -> At {
    At(Bar::Hero(HERO), slot)
}

/// The trades' game with the hut `owner`'s and red's hero leading gogs, imps and gogs.
fn beside_the_hut(rules: &GameRuleset, owner: Option<PlayerId>) -> GameState {
    market_game(rules, (20_000, 0), true, |s| {
        let hut = s.map.objects.iter_mut().find(|o| o.anchor == HUT_AT);
        hut.unwrap().owner = owner;
        let army = fixture::army(&[(GOG, 1), (IMP, 2), (GOG, 3)]);
        s.heroes[0].army = HeroArmy::Custom(army);
    })
}

// covers: CPU-ARM-010
#[test]
fn before_its_own_dwelling_the_hero_merges_its_stacks_and_trades_for_the_whole_count() {
    let rules = market_rules();
    let mut state = beside_the_hut(&rules, Some(RED));
    let errand = ahead(&state, &rules, HUT_AT).unwrap();
    let commands = drive(&mut state, &rules, &mut rich(), errand);
    // The run tests' payment: 6 lots of 2 500 gold for the 2 gogs they pay.
    let steps = [
        Step::Move(at(2), at(0)),
        Step::Market(T0),
        Step::Trade(GOLD, TIMBER, 6),
        Step::Leave,
    ];
    assert_eq!(commands, steps.map(Step::command));
    assert_eq!(led(&state), [(GOG, 4), (IMP, 2)]);
    // Nothing left to do: no command.
    let again = ahead(&state, &rules, HUT_AT).unwrap();
    assert_eq!(drive(&mut state, &rules, &mut rich(), again), []);
    // The fair variant's world does not tell what the hut sells: the merge alone.
    let mut state = beside_the_hut(&rules, Some(RED));
    let fair = before_visit(&state, &rules, (RED, HERO), (HUT_AT, SearchFog::Human));
    let commands = drive(&mut state, &rules, &mut rich(), fair.unwrap());
    assert_eq!(commands, [steps[0].command()]);
}

// covers: CPU-ARM-010
#[test]
fn before_a_guarded_dwelling_the_hero_trades_alone_its_army_kept_for_the_fight() {
    let rules = market_rules();
    let mut state = beside_the_hut(&rules, None);
    let errand = ahead(&state, &rules, HUT_AT).unwrap();
    let commands = drive(&mut state, &rules, &mut rich(), errand);
    let steps = [Step::Market(T0), Step::Trade(GOLD, TIMBER, 6), Step::Leave];
    assert_eq!(commands, steps.map(Step::command));
}

// covers: CPU-ARM-010
#[test]
fn only_a_dwelling_not_an_ally_s_and_a_camp_with_creatures_are_prepared() {
    let rules = fixture::rules();
    let with = |k: &str, owner, team| {
        let hut = h3_adventure::ObjectSetup {
            owner,
            ..fixture::object(&rules, k, AT)
        };
        fixture::game(&rules, vec![hut], |s| {
            s.players[1].team = team;
            s.heroes[1].pos = Pos::new(5, 5, 0);
        })
    };
    let blue = Some(PlayerId::new(1));
    let some = |state: &GameState| ahead(state, &rules, AT).is_some();
    assert!(some(&with("t:hut_dwelling", None, 1)));
    assert!(some(&with("t:hut_dwelling", blue, 1)));
    assert!(!some(&with("t:hut_dwelling", blue, 0)));
    assert!(!some(&with("t:factory", None, 1)));
    assert!(!some(&with("t:mine", None, 1)));
    let camp = with("t:camp", None, 1);
    assert!(some(&camp));
    // The camp's creatures unknown to the fair variant; no object on the tile; a hero there.
    let fair = (AT, SearchFog::Human);
    assert_eq!(before_visit(&camp, &rules, (RED, HERO), fair), None);
    assert_eq!(ahead(&camp, &rules, Pos::new(4, 4, 0)), None);
    assert_eq!(ahead(&camp, &rules, Pos::new(5, 5, 0)), None);
}

/// The object values' rules with the gog worth `gog` and seven creatures more, all as the gog: the
/// elf (3) worth 20, the creature 4 worth 30, the others (5 to 9) 100.
fn crowded(gog: u32) -> GameRuleset {
    fixture::rules_edited("t:faithful", |pack| {
        pack.creatures[1].info.ai_value = gog;
        for i in 3..10 {
            let mut more = pack.creatures[1].clone();
            more.key = key(&if i == 3 {
                "t:elf".into()
            } else {
                alloc::format!("t:c{i}")
            });
            more.info.ai_value = match i {
                3 => 20,
                4 => 30,
                _ => 100,
            };
            pack.creatures.push(more);
        }
    })
}

/// The object `k` at [`AT`], red's hero beside it leading `army`.
fn beside(rules: &GameRuleset, k: &str, army: &[(CreatureTypeId, u32)]) -> GameState {
    fixture::game(rules, vec![fixture::object(rules, k, AT)], |s| {
        s.heroes[0].army = HeroArmy::Custom(fixture::army(army));
    })
}

/// Six stacks of the creatures 4 to 9, `count` each, after an elf's.
fn full(count: u32) -> Vec<(CreatureTypeId, u32)> {
    core::iter::once((ELF, 1))
        .chain((4..10).map(|i| (CreatureTypeId::from_raw(i), count)))
        .collect()
}

/// The record the drives read.
fn record() -> Record {
    Record {
        markets: 1,
        ..Record::default()
    }
}

/// Red's army.
fn led(state: &GameState) -> Vec<(CreatureTypeId, u32)> {
    let army = &state.adventure().hero(HERO).unwrap().army;
    army.iter().map(|s| (s.creature, s.count)).collect()
}

/// Red's hero stepped onto the object, its question and dialog answered by `choose` to their end.
fn visit(state: &mut GameState, rules: &GameRuleset) {
    fixture::play(state, rules, fixture::walk(&[AT]));
    let turn = Turn {
        day: state.day(),
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: vec![HERO],
        record: record(),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    while state.has_decision(RED) {
        let command = choose(state, rules, RED, &mut memory, &mut rng).unwrap();
        fixture::play(state, rules, command);
    }
}

// covers: CPU-ARM-010, CPU-ANS-006
#[test]
fn a_full_army_dismisses_the_stack_the_purchase_displaces_and_only_a_certain_one() {
    let rules = crowded(40);
    // The dwelling's 4 imps (40) for the elf (20), the weakest of seven stacks.
    let mut state = beside(&rules, "t:hut_dwelling", &full(10));
    let errand = ahead(&state, &rules, AT).unwrap();
    let commands = drive(&mut state, &rules, &mut record(), errand);
    assert_eq!(commands, [Step::Dismiss(at(0)).command()]);
    visit(&mut state, &rules);
    let mut after = full(10);
    after[0] = (IMP, 4);
    assert_eq!(led(&state), after);
    // Worth less than every stack, or not paid: nothing is dismissed.
    let mut strong = full(10);
    strong[0].1 = 9;
    let mut state = beside(&rules, "t:hut_dwelling", &strong);
    let errand = ahead(&state, &rules, AT).unwrap();
    assert_eq!(drive(&mut state, &rules, &mut record(), errand), []);
    let mut poor = beside(&rules, "t:hut_dwelling", &full(10));
    poor.set_resource(RED, GOLD, 0);
    let errand = ahead(&poor, &rules, AT).unwrap();
    assert_eq!(drive(&mut poor, &rules, &mut record(), errand), []);
    // A dwelling of two creatures: its 4 free gogs (160) for the elf, then its 4 imps (40) for
    // one of the creature 4 (30).
    let mut two = full(10);
    two[1].1 = 1;
    let mut state = beside(&rules, "t:pair_dwelling", &two);
    let errand = ahead(&state, &rules, AT).unwrap();
    let commands = drive(&mut state, &rules, &mut record(), errand);
    assert_eq!(
        commands,
        [0, 1].map(|slot| Step::Dismiss(at(slot)).command())
    );
    visit(&mut state, &rules);
    (two[0], two[1]) = ((GOG, 4), (IMP, 4));
    assert_eq!(led(&state), two);
    // The gogs worth 1: the run buys the imps alone, but the free gogs join first and would take
    // the slot: nothing is dismissed.
    let rules = crowded(1);
    let mut state = beside(&rules, "t:pair_dwelling", &full(10));
    let errand = ahead(&state, &rules, AT).unwrap();
    assert_eq!(drive(&mut state, &rules, &mut record(), errand), []);
}

proptest! {
    // covers: CPU-ARM-010, CPU-ANS-006
    #[test]
    fn a_dismissed_stack_s_slot_is_always_bought_into(
        k in prop::sample::select(vec!["t:hut_dwelling", "t:pair_dwelling", "t:camp"]),
        gog in prop::sample::select(vec![1_u32, 9, 40]),
        creatures in prop::sample::subsequence(vec![0_u16, 1, 3, 4, 5, 6, 7, 8, 9], 5..=7),
        counts in prop::collection::vec(1_u32..6, 7),
        gold in 0_u32..1500,
    ) {
        let rules = crowded(gog);
        let creatures = creatures.into_iter().map(CreatureTypeId::from_raw);
        let army: Vec<_> = creatures.zip(counts).collect();
        let mut state = beside(&rules, k, &army);
        state.set_resource(RED, GOLD, gold);
        let worth = |state: &GameState| {
            Army::of(&state.adventure().hero(HERO).unwrap().army).value(&rules)
        };
        let before = worth(&state);
        let errand = ahead(&state, &rules, AT).unwrap();
        let commands = drive(&mut state, &rules, &mut record(), errand);
        let merged = led(&state).len();
        let dismissed = commands
            .iter()
            .filter(|&c| (0..7).any(|slot| *c == Step::Dismiss(at(slot)).command()))
            .count();
        visit(&mut state, &rules);
        prop_assert!(worth(&state) >= before);
        prop_assert!(led(&state).len() >= merged + dismissed);
    }
}

// covers: CPU-TRN-005
#[test]
fn a_preparation_has_one_encoding_in_each_stage() {
    let rules = market_rules();
    let mut state = beside_the_hut(&rules, Some(RED));
    let mut errand = ahead(&state, &rules, HUT_AT).unwrap();
    let (mut record, mut seen) = (rich(), Vec::new());
    loop {
        let Routine::Ahead(now) = &errand.routine else {
            panic!("another routine");
        };
        let mut out = Vec::new();
        now.encode(&mut out);
        assert_eq!(Ahead::decode(&mut Reader(&out)), Some(now.clone()));
        for end in 0..out.len() {
            assert_eq!(Ahead::decode(&mut Reader(&out[..end])), None, "{end}");
        }
        // The stage's tag: after the hero, the two offers of 5 bytes each and the guarded flag.
        let stage = 2 + 4 + 10 + 1;
        seen.push(out[stage]);
        out[stage] = 3;
        assert_eq!(Ahead::decode(&mut Reader(&out)), None);
        if now.stage == Stage::Done {
            break;
        }
        let mut ctx = Ctx {
            state: &state,
            rules: &rules,
            player: RED,
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let command = errand.resume(&mut ctx);
        command
            .into_iter()
            .for_each(|command| run(&mut state, &rules, command));
    }
    seen.dedup();
    assert_eq!(seen, [0, 1, 2]);
}
