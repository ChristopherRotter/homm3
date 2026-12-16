//! Disguise over the shipped packs (ADV-INF-008; E12 T33, increment 3's design note §46): every
//! creature but the war machines worth more than creature −1's static 12 (`ADV-QUIRK-84`), and
//! Expert's creature by the owner's faction in the RoE and SoD rulesets
//! (`h3_game::shown_stacks`; the rule's other cases: `h3-game`'s `tests/disguise.rs`).

use h3_content::{CreatureFlag, CreatureTypeId, Ruleset};
use h3_contracts::ArmyStack;
use h3_game::{GameRuleset, QUICK_TOP, shown_stacks};

use super::import::{ROE, SOD};

/// The value `hero_displayed_army` 0x52EAD0's best-type loop gives an empty slot: creature −1's
/// AI value, a static 12 (A-71, 0x52EF91).
const EMPTY_SLOT_VALUE: u32 = 12;

/// The core's creatures but the war machines, with their AI values.
fn values(core: &Ruleset) -> Vec<(CreatureTypeId, u32)> {
    (0..core.creature_count())
        .filter_map(CreatureTypeId::from_index)
        .filter_map(|id| core.creature(id).map(|info| (id, info)))
        .filter(|(_, info)| !info.flags.contains(CreatureFlag::WarMachine))
        .map(|(id, info)| (id, info.ai_value))
        .collect()
}

/// The creature `key` of `rules`.
fn creature(rules: &GameRuleset, key: &str) -> CreatureTypeId {
    rules.core().creature_by_key(key).unwrap()
}

// covers: ADV-INF-008
// quirk: ADV-QUIRK-84
#[test]
fn every_shipped_creature_is_worth_more_than_an_empty_slot_s_12() {
    // `ADV-QUIRK-84` (preserve): the original weighs an empty slot as creature −1, at 12; the
    // engine takes the best of the non-empty stacks, the same result while every creature is
    // worth more. The least in SoD the Peasant's 15.
    for rules in [&*ROE, &*SOD] {
        let values = values(rules.core());
        assert!(!values.is_empty());
        assert!(values.iter().all(|&(_, value)| value > EMPTY_SLOT_VALUE));
    }
    let least = values(SOD.core())
        .into_iter()
        .min_by_key(|&(id, value)| (value, id));
    assert_eq!(least, Some((creature(&SOD, "ab:peasant"), 15)));
}

/// The creature Expert Disguise shows for an owner of `faction` (a key, or none) under `rules`.
fn expert(rules: &GameRuleset, faction: Option<&str>) -> CreatureTypeId {
    let core = rules.core();
    let faction = faction.map(|key| core.faction_by_key(key).unwrap());
    let army = [ArmyStack {
        slot: 0,
        creature: creature(rules, "base:pikeman"),
        count: 30,
    }];
    let shown = shown_stacks(
        (core, rules.adventure()),
        (&army, Some(3), faction),
        QUICK_TOP,
    );
    assert_eq!(shown[0].count, Some(0));
    shown[0].creature
}

// covers: ADV-INF-008
#[test]
fn expert_disguise_shows_the_owner_s_faction_s_most_valuable_creature_in_the_shipped_rulesets() {
    // 0x52EFDF: the owner's faction's most valuable creature, ids from the highest down (the war
    // machines apart); a player without a faction the factionless creatures' (the owner's −1
    // against each creature's −1): in SoD the Azure Dragon, in RoE (no AB creatures, the
    // elementals factionless) the most valuable of RoE's neutrals.
    assert_eq!(
        expert(&SOD, Some("base:castle")),
        creature(&SOD, "base:archangel")
    );
    assert_eq!(
        expert(&SOD, Some("ab:conflux")),
        creature(&SOD, "ab:phoenix")
    );
    assert_eq!(expert(&SOD, None), creature(&SOD, "ab:azure_dragon"));
    let roe = ROE.core();
    let neutral = values(roe)
        .into_iter()
        .filter(|&(id, _)| roe.creature(id).unwrap().faction.is_none())
        .max_by_key(|&(id, value)| (value, id))
        .map(|(id, _)| id);
    assert_eq!(Some(expert(&ROE, None)), neutral);
    assert_eq!(roe.creature(expert(&ROE, None)).unwrap().faction, None);
    assert_eq!(
        expert(&ROE, Some("base:castle")),
        creature(&ROE, "base:archangel")
    );
}
