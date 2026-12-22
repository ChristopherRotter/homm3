//! Tests of a town's creature upgrade (E09 T70, design note `E09-design.md` §131; TWN-UPG-001):
//! `TownCommand::Upgrade` turns one whole stack of the upper bar of an own town, or of the
//! player's visitor's army, into the town's upgrade of its creature, its count kept, for the cost
//! difference times the count; each refusal changes nothing; the legal commands list each stack
//! the town upgrades at a price the treasury holds. On the town tests' game (red's T0 on (1, 1)
//! and blue's T1 on (3, 0), each built by its setup's slots only) with an upgraded level-1
//! dwelling (map slot 23) upgrading the imp (50 gold) into the ent (80 gold).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureCommand, ArmyRef, ArmySlot, Pos};
use h3_content::{CreatureTypeId, HeroEffect, ResourceId};
use h3_contracts::{ArmyStack, PlayerId, TownId};
use h3_towns::{
    BuildingDef, BuildingRoles, Dwelling, GarrisonCreature, GarrisonStack, TownArmy, TownCommand,
    TownCommandError, TownHeroChange,
};

use super::command::{RED, T0, T1, run};
use super::learn::{RED_HERO, game, setup, town_command};
use super::{rules_edited, town_pack, towns_core_pack};
use crate::tests::key;
use crate::{
    Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameState, HeroArmy, Manage,
    ManageError, legal_management,
};

const GOLD: ResourceId = ResourceId::from_raw(0);
/// The upgraded level-1 dwelling's map slot.
const UPGRADED_SLOT: u8 = 23;

/// The tests' rules: the town tests' core with the elf and the ent, the ent the imp's upgrade at
/// 80 gold; `t:town`'s level 1 upgrading into the ent, with an upgraded level-1 dwelling (map
/// slot 23); seven army slots.
fn rules() -> GameRuleset {
    rules_with_stacks(None)
}

/// [`rules`] with a stack's most creatures `most` where given (the part's otherwise).
fn rules_with_stacks(most: Option<u32>) -> GameRuleset {
    rules_with(most, |_| {})
}

/// [`rules`] with red's hero's type `t:orrin` an upgrade specialist (E09 T92d, HER-ADV-010): the
/// imp and its upgrade the ent into the elf (70 gold).
fn specialist_rules() -> GameRuleset {
    rules_with(None, |core| {
        for creature in &mut core.creatures {
            if creature.key.as_str() == "t:elf" {
                creature.info.cost = vec![(key("t:gold"), 70)];
            }
        }
        let orrin = core.heroes.iter_mut().find(|h| h.key.as_str() == "t:orrin");
        orrin.unwrap().specialty = vec![HeroEffect::CreatureUpgrade {
            from: vec![key("t:imp")],
            to: key("t:elf"),
        }];
    })
}

/// [`rules_with_stacks`] with the core pack edited by `edit` last.
fn rules_with(most: Option<u32>, edit: impl FnOnce(&mut h3_content::ContentPack)) -> GameRuleset {
    let mut core = towns_core_pack(true);
    for creature in &mut core.creatures {
        match creature.key.as_str() {
            "t:imp" => creature.info.upgrades = vec![key("t:ent")],
            "t:ent" => creature.info.cost = vec![(key("t:gold"), 80)],
            _ => {}
        }
    }
    edit(&mut core);
    let core = h3_content::Ruleset::compile(&[core], "t:faithful").unwrap();
    let mut towns = town_pack(true);
    towns.towns[0].creatures[0].creatures.push(key("t:ent"));
    towns.towns[0].buildings.push(BuildingDef {
        key: "upgraded_dwelling_1".into(),
        name: "Upgraded Dwelling".into(),
        slot: Some(UPGRADED_SLOT),
        original_id: None,
        supersedes: vec![],
        forbidden_with: None,
        auto_with: vec![],
        requires: vec![],
        cost: vec![],
        roles: BuildingRoles {
            dwelling: Some(Dwelling { line: 1, step: 1 }),
            ..BuildingRoles::default()
        },
        war_machine: None,
    });
    // The original's seven army slots (the tests' adventure part has two).
    rules_edited(core, &towns, true, 4, |adventure| {
        let params = adventure.params.as_mut().unwrap();
        params.army_slots = core::num::NonZeroU8::new(7).unwrap();
        if let Some(most) = most.and_then(core::num::NonZeroU32::new) {
            params.max_stack_count = most;
        }
    })
}

fn creature(rules: &GameRuleset, k: &str) -> CreatureTypeId {
    rules.core().creature_by_key(k).unwrap()
}

fn stack(slot: u8, creature: CreatureTypeId, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature,
        count,
    }
}

fn upgrade(town: TownId, army: TownArmy, slot: u8, target: CreatureTypeId) -> GameCommand {
    town_command(TownCommand::Upgrade {
        town,
        army,
        slot,
        target,
    })
}

/// The game with both towns built by `slots`, red's hero on T0's entrance with `imps` imps in
/// slot 0, 2 gogs in slot 1 and 2 elves in slot 3, T0's garrison 3 imps in slot 2; red holds
/// 10 000 gold.
fn built(rules: &GameRuleset, slots: &[u8], imps: u32) -> GameState {
    let mut setup = setup(rules, slots);
    let [imp, gog, elf] = ["t:imp", "t:gog", "t:elf"].map(|k| creature(rules, k));
    setup.heroes[0].army = HeroArmy::Custom(vec![
        stack(0, imp, imps),
        stack(1, gog, 2),
        stack(3, elf, 2),
    ]);
    setup.towns[0].garrison = Some(vec![GarrisonStack {
        slot: 2,
        creature: GarrisonCreature::Creature(imp),
        count: 3,
    }]);
    game(rules, &setup)
}

/// Red's listed upgrades, in the listing's order.
fn listed(rules: &GameRuleset, game: &GameState) -> Vec<GameCommand> {
    crate::legal_commands(game, rules, Actor::Player(RED))
        .into_iter()
        .filter(|c| matches!(c, GameCommand::Town(TownCommand::Upgrade { .. })))
        .collect()
}

/// `player`'s upgrade refused with `error` (`run` checks the state unchanged).
fn refused(
    rules: &GameRuleset,
    game: &mut GameState,
    (player, command): (PlayerId, GameCommand),
    error: GameCommandError,
) {
    assert_eq!(run(rules, game, player, command), Err(error));
}

/// The army of red's hero, by slot.
fn army(game: &GameState) -> Vec<ArmyStack> {
    let adventure = game.adventure();
    let hero = adventure
        .hero(RED_HERO)
        .or_else(|| adventure.garrisoned(RED_HERO).map(|(_, on)| on))
        .unwrap();
    hero.army.clone()
}

/// Red's gold.
fn gold(game: &GameState) -> u32 {
    game.treasury(RED).unwrap()[GOLD.index()]
}

/// Red's payment of `amount` gold.
const fn paid(amount: u32) -> GameEvent {
    GameEvent::ResourcePaid {
        player: RED,
        resource: GOLD,
        amount,
    }
}

/// The stack-changed event of the slot `slot` of `army`, red's, now holding `stack`.
fn changed(army: ArmyRef, slot: u8, stack: ArmyStack) -> GameEvent {
    GameEvent::StackChanged {
        player: RED,
        at: ArmySlot { army, slot },
        stack: Some(stack),
    }
}

// covers: TWN-UPG-001
#[test]
fn a_stack_is_upgraded_whole_for_the_cost_difference_times_its_count() {
    let rules = rules();
    let ent = creature(&rules, "t:ent");
    let mut game = built(&rules, &[UPGRADED_SLOT], 4);
    // The imps of each army: the visitor's, then the upper bar's (the gogs' level has no upgrade,
    // the elves are another faction's).
    assert_eq!(
        listed(&rules, &game),
        [
            upgrade(T0, TownArmy::Visitor, 0, ent),
            upgrade(T0, TownArmy::Garrison, 2, ent),
        ]
    );
    let movement = game.adventure().hero(RED_HERO).unwrap().movement;
    let before = game.state_hash();
    // 4 imps into 4 ents for 4 × (80 − 50) gold, the count kept (E12 T32: but the quick views
    // told after the command, ADV-INF-007, blue seeing the hero).
    let events = run(
        &rules,
        &mut game,
        RED,
        upgrade(T0, TownArmy::Visitor, 0, ent),
    )
    .unwrap();
    assert_eq!(
        crate::tests::unglanced(events),
        [
            paid(120),
            changed(ArmyRef::Hero(RED_HERO), 0, stack(0, ent, 4))
        ]
    );
    assert_ne!(game.state_hash(), before);
    assert_eq!(gold(&game), 10_000 - 120);
    assert_eq!(army(&game)[0], stack(0, ent, 4));
    // No visit, no movement point (the Kingdom Overview's, batch TWN-7's TWN-7-9).
    assert_eq!(game.adventure().hero(RED_HERO).unwrap().movement, movement);
    // The town's own garrison, with the visitor there.
    assert_eq!(
        listed(&rules, &game),
        [upgrade(T0, TownArmy::Garrison, 2, ent)]
    );
    let events = run(
        &rules,
        &mut game,
        RED,
        upgrade(T0, TownArmy::Garrison, 2, ent),
    )
    .unwrap();
    assert_eq!(
        events[..2],
        [
            paid(90),
            changed(ArmyRef::Garrison(T0), 2, stack(2, ent, 3))
        ]
    );
    let index = game.adventure().map().town_object(T0).unwrap();
    assert_eq!(
        game.adventure().town_garrison(index).unwrap(),
        [stack(2, ent, 3)]
    );
    assert_eq!(gold(&game), 10_000 - 210);
    // Nothing more to upgrade.
    assert!(listed(&rules, &game).is_empty());
}

// covers: TWN-UPG-001
#[test]
fn each_refusal_changes_nothing_in_its_order() {
    let rules = rules();
    let [imp, gog, ent] = ["t:imp", "t:gog", "t:ent"].map(|k| creature(&rules, k));
    let mut game = built(&rules, &[UPGRADED_SLOT], 4);
    let town = |error| GameCommandError::Town(error);
    refused(
        &rules,
        &mut game,
        (RED, upgrade(TownId::new(9), TownArmy::Visitor, 0, ent)),
        town(TownCommandError::UnknownTown),
    );
    // Blue's town: neither row is red's.
    for army in [TownArmy::Visitor, TownArmy::Garrison] {
        refused(
            &rules,
            &mut game,
            (RED, upgrade(T1, army, 2, ent)),
            town(TownCommandError::NotOwner),
        );
    }
    // An empty slot, a slot past the army's, the garrison's empty slot.
    for (army, slot) in [
        (TownArmy::Visitor, 2),
        (TownArmy::Visitor, 7),
        (TownArmy::Garrison, 0),
    ] {
        refused(
            &rules,
            &mut game,
            (RED, upgrade(T0, army, slot, ent)),
            town(TownCommandError::EmptySlot),
        );
    }
    // The gogs' level has no upgrade, the elves are not the town's, the imps' target is the ent.
    for (slot, target) in [(1, ent), (3, ent), (0, gog), (0, imp)] {
        refused(
            &rules,
            &mut game,
            (RED, upgrade(T0, TownArmy::Visitor, slot, target)),
            town(TownCommandError::NoUpgrade),
        );
    }
    // No upgraded dwelling: nothing listed, nothing upgraded.
    let mut bare = built(&rules, &[], 4);
    assert!(listed(&rules, &bare).is_empty());
    refused(
        &rules,
        &mut bare,
        (RED, upgrade(T0, TownArmy::Visitor, 0, ent)),
        town(TownCommandError::NoUpgrade),
    );
    // A price past the treasury: 400 imps cost 12 000 gold; with a stack's most raised, T-31's
    // 200 000 000 imps cost 6 × 10⁹, past 2³² (the original's 32-bit price wraps negative and
    // "pays"), saturated and refused alike.
    let large = rules_with_stacks(Some(200_000_000));
    for (rules, imps) in [(&rules, 400), (&large, 200_000_000)] {
        let mut rich = built(rules, &[UPGRADED_SLOT], imps);
        assert_eq!(
            listed(rules, &rich),
            [upgrade(T0, TownArmy::Garrison, 2, ent)]
        );
        refused(
            rules,
            &mut rich,
            (RED, upgrade(T0, TownArmy::Visitor, 0, ent)),
            GameCommandError::CannotPay,
        );
    }
    // No visitor: the hero leaves the entrance; the upper bar needs none.
    let step = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: RED_HERO,
        path: vec![Pos::new(1, 2, 0)],
    });
    run(&rules, &mut game, RED, step).unwrap();
    assert_eq!(
        listed(&rules, &game),
        [upgrade(T0, TownArmy::Garrison, 2, ent)]
    );
    refused(
        &rules,
        &mut game,
        (RED, upgrade(T0, TownArmy::Visitor, 0, ent)),
        town(TownCommandError::NotOwner),
    );
}

// covers: TWN-UPG-001
#[test]
fn the_upper_bar_is_the_garrison_heros_army_where_one_stands() {
    let rules = rules();
    let ent = creature(&rules, "t:ent");
    let mut game = built(&rules, &[UPGRADED_SLOT], 4);
    // The visitor enters the garrison, the garrison's imps joining its army (TWN-ROW-002).
    let enter = town_command(TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, RED, enter).unwrap();
    assert!(game.adventure().town_visitor(T0).is_none());
    let joined = army(&game);
    let imps: Vec<&ArmyStack> = joined
        .iter()
        .filter(|s| s.creature == creature(&rules, "t:imp"))
        .collect();
    let expected: Vec<GameCommand> = imps
        .iter()
        .map(|s| upgrade(T0, TownArmy::Garrison, s.slot, ent))
        .collect();
    assert_eq!(listed(&rules, &game), expected);
    let at = imps[0];
    let events = run(&rules, &mut game, RED, expected[0].clone()).unwrap();
    assert_eq!(
        events[..2],
        [
            paid(30 * at.count),
            changed(
                ArmyRef::Hero(RED_HERO),
                at.slot,
                stack(at.slot, ent, at.count)
            )
        ]
    );
}

// covers: TWN-UPG-001, HER-ADV-010
/// E09 T92d: a stack of a hero whose specialty upgrades its creature (Gelu's in the original,
/// survey §8.2 point 4) may name the specialty's target as well as the town's, whatever the town
/// builds, for the cost difference to the target named; the town's own garrison (no hero) the
/// town's alone; the listing names the specialty's after the town's, at a price held.
#[test]
fn a_specialists_stack_may_name_its_specialtys_target() {
    let rules = specialist_rules();
    let [ent, elf] = ["t:ent", "t:elf"].map(|k| creature(&rules, k));
    let (visitor, garrison) = (TownArmy::Visitor, TownArmy::Garrison);
    let mut game = built(&rules, &[UPGRADED_SLOT], 4);
    assert_eq!(
        listed(&rules, &game),
        [
            upgrade(T0, visitor, 0, ent),
            upgrade(T0, garrison, 2, ent),
            upgrade(T0, visitor, 0, elf),
        ]
    );
    let no_upgrade = GameCommandError::Town(TownCommandError::NoUpgrade);
    let garrisons = upgrade(T0, garrison, 2, elf);
    refused(&rules, &mut game, (RED, garrisons), no_upgrade);
    // The specialty's target: (70 - 50) gold times the count.
    let events = run(&rules, &mut game, RED, upgrade(T0, visitor, 0, elf)).unwrap();
    let elves = stack(0, elf, 4);
    assert_eq!(
        events[..2],
        [paid(80), changed(ArmyRef::Hero(RED_HERO), 0, elves)]
    );
    assert_eq!(army(&game)[0], elves);
    // The town's upgrade first, then the specialty's from it (a direct upgrade of the imp): the
    // ent's 80 gold above the elf's, nothing to pay.
    let mut game = built(&rules, &[UPGRADED_SLOT], 4);
    run(&rules, &mut game, RED, upgrade(T0, visitor, 0, ent)).unwrap();
    assert!(listed(&rules, &game).contains(&upgrade(T0, visitor, 0, elf)));
    let events = run(&rules, &mut game, RED, upgrade(T0, visitor, 0, elf)).unwrap();
    assert_eq!(events[0], changed(ArmyRef::Hero(RED_HERO), 0, elves));
    // No dwelling built: the specialty's alone; a price red cannot pay: none.
    let mut game = built(&rules, &[], 4);
    assert_eq!(listed(&rules, &game), [upgrade(T0, visitor, 0, elf)]);
    refused(
        &rules,
        &mut game,
        (RED, upgrade(T0, visitor, 0, ent)),
        no_upgrade,
    );
    let game = built(&rules, &[], 600);
    assert!(listed(&rules, &game).is_empty());
}

// covers: GAM-MAN-004, TWN-UPG-001, TWN-VEW-002
/// E12 T46: the specialty's upgrade with no town named, of a hero in a town: a visitor's is the
/// town command's to its specialty's target, event for event; a garrison hero's (its hero screen
/// opens from the town) too, and its town's viewers are told the upper bar it changed. The town's
/// own target is the town command's alone.
#[test]
fn a_specialist_in_a_town_upgrades_by_its_hero_as_by_the_town() {
    let rules = specialist_rules();
    let [ent, elf] = ["t:ent", "t:elf"].map(|k| creature(&rules, k));
    let away = |slot, target| {
        GameCommand::Manage(Manage::Upgrade {
            hero: RED_HERO,
            slot,
            target,
        })
    };
    let entered = |game: &mut GameState| {
        let enter = town_command(TownCommand::Heroes {
            town: T0,
            change: TownHeroChange::Enter,
        });
        run(&rules, game, RED, enter).unwrap();
    };
    for (army, garrisoned) in [(TownArmy::Visitor, false), (TownArmy::Garrison, true)] {
        let mut game = built(&rules, &[UPGRADED_SLOT], 4);
        if garrisoned {
            entered(&mut game);
            assert!(game.adventure().garrisoned(RED_HERO).is_some());
        }
        let no_upgrade = GameCommandError::Manage(ManageError::NoUpgrade);
        refused(&rules, &mut game, (RED, away(0, ent)), no_upgrade);
        let listed = legal_management(&game, &rules, Actor::Player(RED), RED_HERO);
        let upgrades: Vec<_> = listed
            .into_iter()
            .filter(|command| matches!(command, Manage::Upgrade { .. }))
            .map(GameCommand::Manage)
            .collect();
        assert_eq!(upgrades[0], away(0, elf));
        let mut by_town = game.clone();
        let told = run(&rules, &mut by_town, RED, upgrade(T0, army, 0, elf)).unwrap();
        let events = run(&rules, &mut game, RED, away(0, elf)).unwrap();
        assert_eq!(events, told);
        assert_eq!(game, by_town);
        let viewed =
            |event: &GameEvent| matches!(event, GameEvent::TownChanged { town, .. } if *town == T0);
        assert_eq!(events.iter().any(viewed), garrisoned);
    }
}

mod ally;
mod offered;
