//! Tests of the upgrades a town's screen offers (E24 M7 R6; TWN-UPG-001, TWN-VEW-008): the facts
//! [`town_screen`] tells the asking player give every upgrade its bars' stacks take, exactly those
//! `TownCommand::Upgrade` accepts at a treasury that holds the price: the upper bar's of an own
//! town and the visitor's, an ally's visit's visitor's alone, a specialist's target before the
//! town's; each dearer than the treasury told so.

use alloc::collections::BTreeMap;

use proptest::prelude::*;

use super::super::command::BLUE;
use super::super::learn::allied_setup;
use super::*;
use crate::{UpgradeOffer, town_screen};

/// The upgrades `player`'s screen of `town` offers; none without a screen.
fn offers(
    (rules, game): (&GameRuleset, &GameState),
    player: PlayerId,
    town: TownId,
) -> Vec<UpgradeOffer> {
    let before = game.state_hash();
    let screen = town_screen(game, rules, player, town);
    assert_eq!(game.state_hash(), before);
    screen.map_or_else(Vec::new, |screen| screen.upgrades)
}

/// The offer of `on`, a stack of `army`, into `target` for `gold`.
fn offer(
    army: TownArmy,
    on: ArmyStack,
    target: CreatureTypeId,
    (gold, payable): (u32, bool),
) -> UpgradeOffer {
    let ArmyStack {
        slot,
        creature,
        count,
    } = on;
    UpgradeOffer {
        army,
        slot,
        creature,
        count,
        target,
        price: if gold == 0 {
            vec![]
        } else {
            vec![(GOLD, gold)]
        },
        payable,
    }
}

// covers: TWN-UPG-001, TWN-VEW-008, HER-ADV-010
#[test]
fn a_screen_offers_each_bar_s_upgrades_with_their_price_payable_or_not() {
    let rules = specialist_rules();
    let [imp, ent, elf] = ["t:imp", "t:ent", "t:elf"].map(|k| creature(&rules, k));
    let (visitor, garrison) = (TownArmy::Visitor, TownArmy::Garrison);
    // Red's T0: its garrison's imps the town's upgrade, its specialist's its specialty's, then the
    // town's; the gogs (no upgrade) and the elves (another faction's, no specialty from them) none.
    let mut game = built(&rules, &[UPGRADED_SLOT], 400);
    let imps = stack(0, imp, 400);
    let expected = |held: bool| {
        [
            offer(garrison, stack(2, imp, 3), ent, (90, true)),
            offer(visitor, imps, elf, (8_000, true)),
            offer(visitor, imps, ent, (12_000, held)),
        ]
    };
    assert_eq!(offers((&rules, &game), RED, T0), expected(false));
    // The treasury's own: 12 000 gold holds the dearest too.
    game.set_resource(RED, GOLD, 12_000);
    assert_eq!(offers((&rules, &game), RED, T0), expected(true));
    // On another player's turn as in its own (the command waits for its turn); nothing of a town
    // that is not the player's, nor of one the game has not.
    super::super::command::end_turn(&rules, &mut game, RED);
    assert_eq!(offers((&rules, &game), RED, T0), expected(true));
    assert_eq!(offers((&rules, &game), BLUE, T0), []);
    assert_eq!(offers((&rules, &game), RED, T1), []);
    assert_eq!(offers((&rules, &game), RED, TownId::new(9)), []);
}

// covers: TWN-UPG-001, TWN-VEW-008, GAM-TEM-001
#[test]
fn an_ally_s_screen_offers_its_visitor_s_upgrades_alone() {
    let rules = rules();
    let [imp, ent] = ["t:imp", "t:ent"].map(|k| creature(&rules, k));
    let mut setup = allied_setup(&rules, (&[], &[UPGRADED_SLOT]), true, true);
    setup.heroes[0].army = HeroArmy::Custom(vec![stack(0, imp, 4)]);
    setup.towns[1].garrison = Some(vec![GarrisonStack {
        slot: 2,
        creature: GarrisonCreature::Creature(imp),
        count: 3,
    }]);
    let mut game = game(&rules, &setup);
    game.set_resource(BLUE, GOLD, 80);
    // Red's visitor's, against red's own treasury; blue's garrison's, against blue's 80 gold: the
    // one screen, each viewer's own offers.
    let visitors = offer(TownArmy::Visitor, stack(0, imp, 4), ent, (120, true));
    assert_eq!(offers((&rules, &game), RED, T1), [visitors]);
    let garrisons = offer(TownArmy::Garrison, stack(2, imp, 3), ent, (90, false));
    assert_eq!(offers((&rules, &game), BLUE, T1), [garrisons]);
}

/// Up to four stacks in seven slots: each a place among the tests' creatures and a count.
fn stacks(least: usize) -> impl Strategy<Value = BTreeMap<u8, (usize, u32)>> {
    proptest::collection::btree_map(0u8..7, (0usize..5, 1u32..=300), least..=4)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// E24 M7 R6: over random armies, treasuries, dwellings and visits (red's hero on its own
    /// T0's entrance, in its garrison, on its ally's, beside it, on an enemy's), whatever red's
    /// screen offers the command accepts when the treasury holds the price (the stack the target's,
    /// its count kept, the price paid) and refuses for the price alone else; whatever it does not
    /// offer (each bar, slot and creature) the command refuses, not for the price; the listing's
    /// upgrades are the payable offers.
    // covers: TWN-UPG-001, TWN-VEW-008
    #[test]
    fn a_screen_s_offers_are_what_the_command_takes(
        (hero, garrison) in (stacks(1), stacks(0)),
        gold in prop_oneof![0u32..=2_000, 0u32..=40_000],
        (upgraded, specialist) in any::<(bool, bool)>(),
        place in 0u8..5,
    ) {
        let rules = if specialist { specialist_rules() } else { rules() };
        let slots: &[u8] = if upgraded { &[UPGRADED_SLOT] } else { &[] };
        let kinds = ["t:imp", "t:gog", "t:elf", "t:ent", "t:cart"].map(|k| creature(&rules, k));
        let mut setup = match place {
            0 | 1 => setup(&rules, slots),
            _ => allied_setup(&rules, (slots, slots), place < 4, place != 3),
        };
        let army = |stacks: &BTreeMap<u8, (usize, u32)>| -> Vec<ArmyStack> {
            (stacks.iter()).map(|(&slot, &(kind, count))| stack(slot, kinds[kind], count)).collect()
        };
        setup.heroes[0].army = HeroArmy::Custom(army(&hero));
        for town in &mut setup.towns {
            let stacks = army(&garrison).into_iter().map(|s| GarrisonStack {
                slot: s.slot,
                creature: GarrisonCreature::Creature(s.creature),
                count: s.count,
            });
            town.garrison = Some(stacks.collect());
        }
        let mut game = game(&rules, &setup);
        if place == 1 {
            // Into the garrison where the two armies have room for one another.
            let enter = town_command(TownCommand::Heroes { town: T0, change: TownHeroChange::Enter });
            let _ = run(&rules, &mut game, RED, enter);
        }
        game.set_resource(RED, GOLD, gold);
        let mut payable = Vec::new();
        for town in [T0, T1] {
            let offered = offers((&rules, &game), RED, town);
            for bar in [TownArmy::Garrison, TownArmy::Visitor] {
                for slot in 0u8..8 {
                    for target in kinds {
                        let command = upgrade(town, bar, slot, target);
                        let found: Vec<&UpgradeOffer> = (offered.iter())
                            .filter(|o| (o.army, o.slot, o.target) == (bar, slot, target))
                            .collect();
                        let mut played = game.clone();
                        let result = run(&rules, &mut played, RED, command.clone());
                        let Some(offer) = found.first() else {
                            let error = result.unwrap_err();
                            prop_assert!(matches!(error, GameCommandError::Town(
                                TownCommandError::NotOwner
                                    | TownCommandError::EmptySlot
                                    | TownCommandError::NoUpgrade
                            )), "{error:?}");
                            continue;
                        };
                        prop_assert_eq!(found.len(), 1);
                        let price: u32 = offer.price.iter().map(|&(_, amount)| amount).sum();
                        prop_assert_eq!(offer.payable, price <= gold);
                        if offer.payable {
                            payable.push(command.clone());
                        } else {
                            prop_assert_eq!(result, Err(GameCommandError::CannotPay));
                            played.set_resource(RED, GOLD, price);
                            run(&rules, &mut played, RED, command).unwrap();
                        }
                        let held = if offer.payable { gold } else { price };
                        prop_assert_eq!(super::gold(&played), held - price);
                        let after = super::super::super::transform::army_of(
                            &played,
                            (town, RED),
                            bar,
                        );
                        let after = after.unwrap().1.iter().find(|s| s.slot == slot);
                        prop_assert_eq!(after, Some(&stack(slot, target, offer.count)));
                        let before = super::super::super::transform::army_of(
                            &game,
                            (town, RED),
                            bar,
                        );
                        let before = before.unwrap().1.iter().find(|s| s.slot == slot);
                        prop_assert_eq!(before, Some(&stack(slot, offer.creature, offer.count)));
                    }
                }
            }
        }
        let of = |commands: Vec<GameCommand>| {
            let mut texts: Vec<alloc::string::String> =
                commands.iter().map(|c| alloc::format!("{c:?}")).collect();
            texts.sort_unstable();
            texts
        };
        prop_assert_eq!(of(listed(&rules, &game)), of(payable));
    }
}
