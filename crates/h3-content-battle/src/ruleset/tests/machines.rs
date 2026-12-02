//! The war machine kinds (BAT-WAR-001; E18's CT-4 to CT-6, CT-10): the roles' places and the
//! packs' `[[war_machine]]` rows.

use std::vec;
use std::vec::Vec;

use super::*;
use crate::machines::{MAX_WAR_MACHINE_KINDS, MachineKind, MachineRole, WarMachineDef};

/// A war machine of `flags` (beside `war_machine`) and `abilities`.
fn machine(k: &str, flags: &[&str], abilities: Vec<AbilityDef>) -> Creature {
    let mut c = creature(k);
    c.core.info.flags = core::iter::once("war_machine")
        .chain(flags.iter().copied())
        .map(Into::into)
        .collect();
    c.battle.abilities = abilities;
    c.core.speed = 0;
    c
}

/// `base` with a Ballista, an Ammo Cart, a First Aid Tent, a Catapult, a second shooting machine
/// (a Cannon) and a turret.
fn machines() -> Pack {
    let mut p = base();
    let first_aid = AbilityDef::FirstAid {
        min_hp: 1,
        max_hp: 25,
    };
    for c in [
        machine("base:ballista", &["shooter"], vec![]),
        machine("base:cart", &[], vec![AbilityDef::AmmoSupply]),
        machine("base:tent", &[], vec![first_aid]),
        machine("base:catapult", &["catapult"], vec![]),
        machine("base:cannon", &["shooter"], vec![]),
        machine("base:turret", &["shooter"], vec![AbilityDef::Turret]),
    ] {
        p.core.creatures.push(c.core);
        p.battle.creatures.push(c.battle);
    }
    p
}

fn row(creature: &str, position: [u8; 2]) -> WarMachineDef {
    WarMachineDef {
        creature: key(creature),
        position,
    }
}

// covers: BAT-WAR-001
#[test]
fn machines_take_their_roles_places_or_rows_of_their_own() {
    let r = compile(&[machines()], "base:faithful").unwrap();
    let id = |k: &str| r.creature_by_key(k).unwrap();
    // The roles' places, from the battle parameters (shooting, ammo, first aid).
    let roles: Vec<(MachineRole, Option<CreatureTypeId>, (u8, u8))> = r
        .war_machine_kinds()
        .iter()
        .map(|k| (k.role, k.creature, k.position))
        .collect();
    assert_eq!(
        roles,
        [
            (MachineRole::Shooter, None, (1, 3)),
            (MachineRole::AmmoSupply, None, (1, 1)),
            (MachineRole::FirstAid, None, (1, 9)),
        ]
    );
    assert_eq!(
        r.war_machine_kind(id("base:ballista")),
        Some((0, MachineRole::Shooter))
    );
    assert_eq!(
        r.war_machine_kind(id("base:cart")),
        Some((1, MachineRole::AmmoSupply))
    );
    assert_eq!(
        r.war_machine_kind(id("base:tent")),
        Some((2, MachineRole::FirstAid))
    );
    // Without a row the Cannon takes its role's place, the Ballista's.
    assert_eq!(
        r.war_machine_kind(id("base:cannon")),
        Some((0, MachineRole::Shooter))
    );
    // Not placed as war machines: the Catapult, a turret, a creature.
    for k in ["base:catapult", "base:turret", "base:a"] {
        assert_eq!(r.war_machine_kind(id(k)), None, "{k}");
    }
    assert_eq!(r.war_machine_kind(CreatureTypeId::from_raw(99)), None);
    // A row of its own: a fourth kind beside the Ballista, in the hash.
    let mut beside = machines();
    beside.battle.war_machines = vec![row("base:cannon", [3, 3])];
    let b = compile(&[beside.clone()], "base:faithful").unwrap();
    assert_eq!(
        b.war_machine_kinds()[3],
        MachineKind {
            role: MachineRole::Shooter,
            creature: Some(id("base:cannon")),
            position: (3, 3),
        }
    );
    assert_eq!(
        b.war_machine_kind(id("base:cannon")),
        Some((3, MachineRole::Shooter))
    );
    assert_ne!(b.content_hash(), r.content_hash());
    beside.battle.war_machines[0].position = [3, 5];
    let moved = compile(&[beside], "base:faithful").unwrap();
    assert_ne!(moved.content_hash(), b.content_hash());
}

// covers: BAT-WAR-001
#[test]
fn war_machine_row_errors() {
    let cases: [(Vec<WarMachineDef>, &str); 6] = [
        (
            vec![row("base:a", [3, 3])],
            "a war machine row names no placed war machine",
        ),
        (
            vec![row("base:catapult", [3, 3])],
            "a war machine row names no placed war machine",
        ),
        (
            vec![row("base:cannon", [3, 3]), row("base:cannon", [5, 3])],
            "a war machine has two rows",
        ),
        (
            vec![row("base:cannon", [0, 3])],
            "a war machine row needs a hex on the field with room behind it",
        ),
        (
            vec![row("base:cannon", [3, 11])],
            "a war machine row needs a hex on the field with room behind it",
        ),
        (
            vec![row("base:cannon", [2, 3])],
            "a war machine row overlaps another kind's place",
        ),
    ];
    for (rows, reason) in cases {
        let mut p = machines();
        p.battle.war_machines = rows;
        assert_eq!(
            expect(&[p], "base:faithful"),
            BattleCompileError::InvalidBattleParams(reason)
        );
    }
    // The engine's capacity: the three places and one row (CT-10's budget).
    assert_eq!(MAX_WAR_MACHINE_KINDS, 4);
    let mut p = machines();
    p.battle.war_machines = vec![row("base:cannon", [3, 3]), row("base:ballista", [5, 3])];
    assert_eq!(
        expect(&[p], "base:faithful"),
        BattleCompileError::InvalidBattleParams("more war machine kinds than the engine holds")
    );
    // A row's creature must be of the pack's dependency closure.
    let mut p = machines();
    p.battle.war_machines = vec![row("ext:c", [3, 3])];
    assert!(matches!(
        content(expect(&[p, ext()], "base:faithful")),
        CompileError::ReferenceOutsideDependencies { .. }
    ));
}
