//! Legal commands (ADR-0004 §7): the exact set of commands `apply` accepts for an actor, built
//! from the same reachability and adjacency rules. Consistency with `apply` is property-tested.

use h3_content_battle::{BattleRuleset, MAX_FIELD_HEXES, MAX_WALL_TARGETS};
use h3_contracts::BattleSide;
use h3_kernel::FixedVec;

use crate::combat::can_shoot;
use crate::command::Command;
use crate::geometry::{ATTACK_SLOTS, Field, Hex};
use crate::movement::reachable;
use crate::state::{BattleState, STACK_CAPACITY, Stack, StackFlags, StackId, StackTraits};
use crate::{tactics, war};

/// Upper bound on the number of legal commands: Wait, Defend, one move per hex, and per enemy
/// stack either its canonical attack positions or two aimed shots (a commanded First Aid Tent:
/// Wait, Defend and at most one heal per stack; the tactics phase: Wait, `EndTactics` and one
/// placement per hex), one wall shot per wall-shot target, plus the two commands that leave the
/// battle.
pub const MAX_LEGAL_COMMANDS: usize =
    4 + MAX_FIELD_HEXES + ATTACK_SLOTS * STACK_CAPACITY + MAX_WALL_TARGETS;

/// Fixed-capacity buffer for [`legal_commands`] (no allocation in the hot path).
pub type LegalCommands = FixedVec<Command, MAX_LEGAL_COMMANDS>;

/// Fills `out` with every command `actor` may issue now (empty if the active stack's controller is
/// not `actor`, BAT-MAG-026, or the battle is over). In the tactics phase: Wait, `EndTactics`, then
/// the placements in the zone by hex (BAT-TAC-002). Otherwise (but for the commanded Catapult,
/// which only shoots the walls, BAT-SIE-011): Wait, Defend, moves by hex, then per
/// enemy stack its shots (a stack that can shoot, BAT-RNG-001: its front hex, then for area shots a
/// two-hex target's rear hex) or its melee attacks by canonical position slot
/// (`Field::attack_positions`; never for war machines, BAT-WAR-001), then for a commanded First Aid
/// Tent its heals by stack id (BAT-WAR-007), then the wall shots by target of a stack that may
/// shoot the walls (BAT-SIE-011, BAT-SIE-013). At the automatic Ballista's turn handed to its side
/// (BAT-WAR-009): `Automatic` without, then with `ask_no_more`. Last in every case, Retreat if the
/// side may retreat (BAT-FLE-001) and Surrender if it may surrender and can pay (BAT-FLE-002).
/// Casts are not listed (none at a handed turn):
/// a hero's are [`crate::cast_targets`] × [`crate::second_targets`] (BAT-MAG-001), a stack's
/// [`crate::creature_cast_targets`] (BAT-MAG-048).
pub fn legal_commands(
    state: &BattleState,
    ruleset: &BattleRuleset,
    actor: BattleSide,
    out: &mut LegalCommands,
) {
    out.clear();
    let Some((id, mover)) = state
        .active_stack()
        .filter(|(_, s)| s.controller() == actor)
    else {
        return;
    };
    // `out` has room for every command by construction (MAX_LEGAL_COMMANDS), so pushes cannot fail.
    let field = Field::new(ruleset.battle().field);
    if let Some(phase) = state.tactics {
        // rule: BAT-TAC-001, BAT-TAC-002
        let _ = out.push(Command::Wait);
        let _ = out.push(Command::EndTactics);
        let reach = tactics::reach(state, field, id, &mover);
        for i in 0..field.hex_count() {
            let hex = Hex(u8::try_from(i).unwrap_or(u8::MAX));
            if reach.can_move_to(hex) && phase.holds(field, &mover, hex) {
                let _ = out.push(Command::Move { to: hex });
            }
        }
    } else if war::handed(state, &mover) {
        // rule: BAT-WAR-009
        // The automatic Ballista's turn handed to its side: the machine acts, its side asked
        // again or not; or the side leaves (below).
        let _ = out.push(Command::Automatic { ask_no_more: false });
        let _ = out.push(Command::Automatic { ask_no_more: true });
    } else {
        // rule: BAT-SIE-011
        // The commanded Catapult only shoots the walls: no Wait, no Defend (BAT-Q50).
        if !mover.is_catapult() {
            turn_commands(state, field, (id, &mover), out);
        }
        // rule: BAT-SIE-010, BAT-SIE-011, BAT-SIE-013
        if let (Some(_), Some(siege)) = (
            crate::siege::commanded_wall_shots(state, ruleset, id),
            state.siege,
        ) {
            for part in (0..siege.targets).filter(|&t| crate::siege::may_shoot_part(state, id, t)) {
                let _ = out.push(Command::ShootWall { part });
            }
        }
    }
    // rule: BAT-FLE-001
    if state.may_retreat(actor) {
        let _ = out.push(Command::Retreat);
    }
    // rule: BAT-FLE-002
    if state.may_surrender(ruleset, actor) {
        let _ = out.push(Command::Surrender);
    }
}

/// The commands of the active stack `mover` on its turn, in the order of [`legal_commands`];
/// its targets are the stacks it may attack ([`Stack::may_attack`], BAT-MAG-025/026: those of
/// the side its controller fights). A melee attack from a position where the walk stops in a
/// seen pit is not listed: the attack would not happen, and the original offers none
/// (BAT-MAG-032; `installation.md` §7.16).
fn turn_commands(
    state: &BattleState,
    field: Field,
    (id, mover): (StackId, &Stack),
    out: &mut LegalCommands,
) {
    // rule: BAT-TRN-002
    if !mover.flags.contains(StackFlags::WAITED) && !state.wait_phase {
        let _ = out.push(Command::Wait);
    }
    let _ = out.push(Command::Defend);
    let reach = reachable(state, field, id, mover);
    for i in 0..field.hex_count() {
        let hex = Hex(u8::try_from(i).unwrap_or(u8::MAX));
        if reach.can_move_to(hex) {
            let _ = out.push(Command::Move { to: hex });
        }
    }
    let shooting = can_shoot(state, field, id);
    for (tid, target) in (0u8..).zip(state.stacks.iter()) {
        // A stack passes its own test only while hypnotized: the id test rarely runs.
        if !target.is_alive() || !mover.may_attack(target) || tid == id.0 {
            continue;
        }
        let fp = target.footprint(field);
        if shooting {
            let aims = [
                Some(fp.front),
                fp.rear.filter(|_| mover.has(StackTraits::AREA_SHOT)),
            ];
            for at in aims.into_iter().flatten() {
                let _ = out.push(Command::Shoot {
                    target: StackId(tid),
                    at,
                });
            }
            continue;
        }
        if mover.has(StackTraits::WAR_MACHINE) {
            continue;
        }
        let positions = field.attack_positions(mover.is_two_hex(), mover.side, fp);
        for from in positions.into_iter().flatten() {
            // rule: BAT-MAG-032
            if from == mover.hex || (reach.can_move_to(from) && !reach.stops_at(from)) {
                let _ = out.push(Command::Attack {
                    target: StackId(tid),
                    from,
                });
            }
        }
    }
    if war::commanded_tent(state, id).is_some() {
        for target in war::patients(state, id).iter().copied() {
            let _ = out.push(Command::Heal { target });
        }
    }
}
