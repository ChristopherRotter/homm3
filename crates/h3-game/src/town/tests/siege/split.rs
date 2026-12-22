//! Tests of a computer defender's split in a siege (CPU-ANS-012; survey
//! `E31-computer-player.md` §3.6 row 8): the original's `town_visit` gives its battle the visitor
//! with the garrison merged in or the garrison hero, each a defending hero whose army
//! `adventure_battle` 0x4AE2B8 reshapes for the side of a town's owner who is no human; the
//! town's own army without a hero stands as it is.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{BattleStart, Defender};
use h3_content::{CreatureTypeId, HeroEffect, SecondarySkillDef};
use h3_contracts::{ArmyStack, PlayerId};
use h3_towns::{GarrisonCreature, GarrisonStack};

use super::held::{enter, held_start};
use super::{
    BLUE, BLUE_HERO, RED, ROCK, T1, battle, expected_setup, garrison, siege_rules_edited,
    siege_setup, siege_start, stack, standard, step_onto_gate,
};
use crate::tests::key;
use crate::{GameRuleset, GameSetup, GameState, HeroArmy, PlayerSetup};

/// The third player, on blue's team.
const GREEN: PlayerId = PlayerId::new(2);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// The siege's rules with armies of seven slots, the imp worth 10, the gog 40 and a shooter, and
/// `t:tactics`.
fn split_rules() -> GameRuleset {
    siege_rules_edited(
        "t:faithful",
        |core| {
            core.creatures[0].info.ai_value = 10;
            core.creatures[1].info.ai_value = 40;
            core.creatures[1].info.flags.push("shooter".into());
            core.skills.push(SecondarySkillDef {
                key: key("t:tactics"),
                name: "Tactics".into(),
                levels: [1, 2, 3].map(|level| vec![HeroEffect::Tactics { level }]),
            });
        },
        |part| part.params.as_mut().unwrap().army_slots = 7.try_into().unwrap(),
    )
}

/// The siege's setup, blue a computer: red's hero with twenty imps, blue's (with Tactics, its
/// town's visitor when `visitor`) with sixty gogs, ninety-six imps and forty gogs, the garrison
/// four imps.
fn setup(rules: &GameRuleset, visitor: bool) -> GameSetup {
    let tactics = rules.core().skill_by_key("t:tactics").unwrap();
    let mut setup = siege_setup(rules, visitor, standard(false));
    setup.players[1].human = false;
    setup.heroes[0].army = HeroArmy::Custom(vec![stack(0, IMP, 20)]);
    let army = vec![stack(0, GOG, 60), stack(1, IMP, 96), stack(2, GOG, 40)];
    setup.heroes[1].army = HeroArmy::Custom(army);
    setup.heroes[1].details.skills = Some(vec![(tactics, 1)]);
    for hero in &mut setup.heroes[..2] {
        hero.details.primary = Some([0, 0, 1, 1]);
    }
    setup
}

/// Blue's hero's army with the garrison's four imps, before the split.
fn whole() -> Vec<ArmyStack> {
    vec![stack(0, GOG, 60), stack(1, IMP, 100), stack(2, GOG, 40)]
}

/// And after it: the gogs in four parts of five times the twenty imps' worth.
fn parts() -> Vec<ArmyStack> {
    let mut army: Vec<_> = [0, 2, 4, 6].map(|slot| stack(slot, GOG, 25)).into();
    army.insert(1, stack(1, IMP, 100));
    army
}

/// Red's step onto the gate in `game`: the siege `start`'s, its defending army `army`.
fn besieged(rules: &GameRuleset, game: &GameState, start: &BattleStart, army: Vec<ArmyStack>) {
    let mut after = game.clone();
    let events = step_onto_gate(rules, &mut after);
    let mut expected = expected_setup(game, rules, start, (ROCK, None));
    expected.0.defender.stacks = army;
    let open = after.battle(RED).unwrap();
    assert_eq!(open.state(), &battle(rules, &expected), "{events:?}");
}

/// [`siege_start`] against blue's visitor with the garrison merged into its army.
fn visitor_start(game: &GameState) -> BattleStart {
    let mut start = siege_start(game, Some(T1));
    if let Defender::Hero(visitor) = &mut start.defender {
        visitor.army = whole();
        visitor.owner = BLUE;
    }
    start
}

// covers: CPU-ANS-012, TWN-SIE-001, TWN-SIE-002
#[test]
fn a_computers_towns_hero_splits_its_army_in_the_siege() {
    let rules = split_rules();
    // The visitor, the garrison merged into its army first; the map keeps the merged army until
    // the battle ends.
    let game = GameState::new(&rules, &setup(&rules, true), 7).unwrap();
    besieged(&rules, &game, &visitor_start(&game), parts());
    let mut after = game.clone();
    step_onto_gate(&rules, &mut after);
    assert_eq!(after.adventure().hero(BLUE_HERO).unwrap().army, whole());
    // The garrison hero, the garrison's imps its own since it entered.
    let mut game = game;
    let army = enter(&rules, &mut game, BLUE_HERO);
    assert_eq!(army, whole());
    besieged(&rules, &game, &held_start(&game, army), parts());
}

// covers: CPU-ANS-012, TWN-SIE-001
#[test]
fn a_towns_army_without_a_hero_is_not_split() {
    let rules = split_rules();
    let mut setup = setup(&rules, false);
    setup.towns[1]
        .garrison
        .as_mut()
        .unwrap()
        .push(GarrisonStack {
            slot: 3,
            creature: GarrisonCreature::Creature(IMP),
            count: 4,
        });
    let game = GameState::new(&rules, &setup, 7).unwrap();
    let army = garrison(&game).to_vec();
    assert_eq!(army.len(), 2);
    besieged(&rules, &game, &siege_start(&game, Some(T1)), army);
}

// covers: CPU-ANS-012, TWN-SIE-001
#[test]
fn an_allys_visitor_splits_by_the_towns_owner() {
    // The side's player is the town's owner (0x4AB319, 0x4AD500), so a human ally's hero is split
    // on a computer's side, and a computer ally's is not on a human's.
    let rules = split_rules();
    for (blue, green, army) in [(false, true, parts()), (true, false, whole())] {
        let mut setup = setup(&rules, true);
        setup.players[1].human = blue;
        setup.players.push(PlayerSetup {
            colour: 2,
            human: green,
            team: 1,
            start: Default::default(),
            bonus: None,
            handicap: Default::default(),
        });
        setup.heroes[1].owner = GREEN;
        let game = GameState::new(&rules, &setup, 7).unwrap();
        besieged(&rules, &game, &visitor_start(&game), army);
    }
}
