//! The war machine kinds a battle places (BAT-WAR-001; E18's CT-4 to CT-6, ADR-0031 point 7): a
//! machine's **role** is its behaviour, a closed set in code (a shooting machine, an ammunition
//! supply, first aid; the siege's Catapult apart, BAT-SIE-009), read from the creature's flags and
//! abilities; its **kind** is its place. Each role has a place of its own, the battle parameters'
//! `war_machine_positions` (SoD's Ballista, Ammo Cart and First Aid Tent take them), and a pack
//! may give a machine a place of its own beside its role's with a `[[war_machine]]` row
//! (pack format v54: an extension's machine next to SoD's; one that replaces SoD's of its role
//! needs none and takes its role's place). The kinds are an engine capacity
//! ([`MAX_WAR_MACHINE_KINDS`]): a ruleset with more rows is a compile error.

use alloc::collections::BTreeSet;

use h3_content::{ContentKey, CreatureFlag, CreatureTypeId};
use h3_kernel::{CanonicalHash, StateHasher};

use crate::ability::{Ability, CompiledAbility};
use crate::ruleset::CreatureType;

/// The roles of a war machine the battle places (BAT-WAR-001): one place each in the battle
/// parameters, in this order.
pub const MACHINE_ROLES: usize = 3;

/// Most war machine kinds a battle places: the roles' places and the packs' rows together, an
/// engine capacity with room for HotA's Cannon beside the Ballista (ADR-0031 point 7, E18's
/// CT-4). With the Catapult and [`h3_content::MAX_ARMY_SLOTS`] army slots it fits a side's 21
/// stack records (CT-10).
pub const MAX_WAR_MACHINE_KINDS: usize = 4;

/// What a war machine does (BAT-WAR-001): a closed set of behaviours (Tier 3), each with its own
/// rules and its hero's control (Artillery, First Aid; `h3_contracts::MachineControl` is by role,
/// so a kind of an existing role needs no new field, CT-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MachineRole {
    /// A shooting machine (the Ballista; flag `shooter`): BAT-WAR-002, BAT-WAR-006.
    Shooter,
    /// An ammunition supply (the Ammo Cart; ability `ammo_supply`): BAT-WAR-004.
    AmmoSupply,
    /// First aid (the First Aid Tent; ability `first_aid`): BAT-WAR-003, BAT-WAR-007.
    FirstAid,
}

impl MachineRole {
    /// The roles in the order of their places (`war_machine_positions`).
    pub const ALL: [Self; MACHINE_ROLES] = [Self::Shooter, Self::AmmoSupply, Self::FirstAid];

    /// The role's place among the battle parameters' positions.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The roles in the original's record order after the Catapult (E04c T10a,
    /// `docs/formats/installation.md` §7.27; 0x463600): the Ballista, the First Aid Tent, the
    /// Ammo Cart. A kind of a pack's own row comes after its role's place.
    pub const RECORD_ORDER: [Self; MACHINE_ROLES] =
        [Self::Shooter, Self::FirstAid, Self::AmmoSupply];

    /// The role of a creature the battle places as a war machine, if it is one: flag
    /// `war_machine`, neither the siege's Catapult (flag `catapult`) nor a town's turret (ability
    /// `turret`, set up by the siege, BAT-SIE-016), and a shooter, an ammunition supply or first
    /// aid.
    pub fn of(creature: &CreatureType, abilities: &[CompiledAbility]) -> Option<Self> {
        let has = |f: fn(&CompiledAbility) -> bool| abilities.iter().any(f);
        if !creature.flags.contains(CreatureFlag::WarMachine)
            || creature.flags.contains(CreatureFlag::Catapult)
            || has(|a| matches!(a, Ability::Turret))
        {
            None
        } else if creature.flags.contains(CreatureFlag::Shooter) {
            Some(Self::Shooter)
        } else if has(|a| matches!(a, Ability::AmmoSupply)) {
            Some(Self::AmmoSupply)
        } else if has(|a| matches!(a, Ability::FirstAid { .. })) {
            Some(Self::FirstAid)
        } else {
            None
        }
    }
}

/// A pack's `[[war_machine]]` row (pack format v54): a war machine with a place of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarMachineDef {
    /// The machine's creature, of the pack's dependency closure.
    pub creature: ContentKey,
    /// Its front hex `[x, y]` on the attacker's side, mirrored for the defender (a two-hex
    /// machine's position is the hex behind it, BAT-GEO-002).
    pub position: [u8; 2],
}

/// A war machine kind of the compiled ruleset: a role's place, or a pack's row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MachineKind {
    /// The kind's role.
    pub role: MachineRole,
    /// The creature of a pack's row; `None` for a role's place, which every machine of the role
    /// without a row of its own takes.
    pub creature: Option<CreatureTypeId>,
    /// The front hex `(x, y)` on the attacker's side.
    pub position: (u8, u8),
}

/// The hexes a machine at front hex `(x, y)` may cover on a field `w` wide, either side: its
/// front and rear hex, and the mirrored defender's (`x < w`, `x >= 1`).
pub(crate) const fn footprints(x: usize, y: usize, w: usize) -> [(usize, usize); 4] {
    [(x, y), (x - 1, y), (w - 1 - x, y), (w - x, y)]
}

/// The kinds' rows of the packs (their creatures' handles and hexes, in load order), checked
/// against the creatures and the field: each creature a placed war machine (it has a role) and
/// in at most one row, each hex on the field with room behind it, no footprint shared with a
/// role's place or another row, at most [`MAX_WAR_MACHINE_KINDS`] kinds. `Err` names the
/// reason.
pub(crate) fn compile(
    roles: &[(u8, u8); MACHINE_ROLES],
    rows: &[(CreatureTypeId, [u8; 2])],
    field: (u8, u8),
    creature: impl Fn(CreatureTypeId) -> Option<MachineRole>,
) -> Result<alloc::vec::Vec<MachineKind>, &'static str> {
    let (w, h) = (usize::from(field.0), usize::from(field.1));
    let mut kinds: alloc::vec::Vec<MachineKind> = MachineRole::ALL
        .iter()
        .map(|&role| MachineKind {
            role,
            creature: None,
            position: roles[role.index()],
        })
        .collect();
    let mut hexes: BTreeSet<(usize, usize)> = kinds
        .iter()
        .flat_map(|k| footprints(usize::from(k.position.0), usize::from(k.position.1), w))
        .collect();
    let mut seen = BTreeSet::new();
    for &(id, [x, y]) in rows {
        let role = creature(id).ok_or("a war machine row names no placed war machine")?;
        if !seen.insert(id.index()) {
            return Err("a war machine has two rows");
        }
        if kinds.len() == MAX_WAR_MACHINE_KINDS {
            return Err("more war machine kinds than the engine holds");
        }
        let (xu, yu) = (usize::from(x), usize::from(y));
        if xu == 0 || xu >= w || yu >= h {
            return Err("a war machine row needs a hex on the field with room behind it");
        }
        for hex in footprints(xu, yu, w) {
            if !hexes.insert(hex) {
                return Err("a war machine row overlaps another kind's place");
            }
        }
        kinds.push(MachineKind {
            role,
            creature: Some(id),
            position: (x, y),
        });
    }
    Ok(kinds)
}

/// The pack rows of `kinds` (after the roles' places) in the ruleset's hash: nothing without
/// any, so a ruleset with SoD's three places keeps its hash (ADR-0031 point 7); otherwise their
/// count and each one's creature handle and hex.
pub(crate) fn hash_rows(kinds: &[MachineKind], h: &mut StateHasher) {
    let rows = kinds.get(MACHINE_ROLES..).unwrap_or_default();
    if rows.is_empty() {
        return;
    }
    h.write_len(rows.len());
    for k in rows {
        k.creature.hash_into(h);
        h.write_u8(k.position.0);
        h.write_u8(k.position.1);
    }
}
