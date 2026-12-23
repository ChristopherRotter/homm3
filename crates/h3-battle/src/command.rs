//! Commands and the single mutation entry point (ADR-0004, ADR-0008).
//!
//! `apply` validates the whole command against the state and the *trusted* actor before touching
//! anything; a rejected command leaves the state unchanged. Commands carry intent only: which hex
//! to move to, which enemy to attack from where. The acting stack, its owner, and every derived
//! value (reach, damage) come from the state.

use alloc::boxed::Box;

use h3_content::SpellId;
use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleResult, BattleSide};

use crate::casters;
use crate::combat::{DamagePreview, can_shoot, melee, shoot, strike_preview};
use crate::effects;
use crate::error::CommandError;
use crate::event::{Event, EventKind, Sink, StrikeFlags};
use crate::geometry::{Field, Hex};
use crate::magic::{self, Cast, CastTarget};
use crate::movement::reachable;
use crate::obstacles;
use crate::raise;
use crate::state::{BattleState, Stack, StackFlags, StackId, StackTraits};
use crate::tactics::{self, TacticsPhase};
use crate::turn::{self, TurnEnd, end_turn};
use crate::war;

/// A player's intent for the active stack. In the tactics phase (BAT-TAC-002) `Move` places the
/// active stack in the zone, `Wait` passes to the next stack and `EndTactics` ends the phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Command {
    /// Walk to a hex (BAT-MOV-001).
    Move {
        /// The destination position (BAT-GEO-002).
        to: Hex,
    },
    /// Walk to `from` (or stay, if already there) and strike `target` in melee (BAT-ATK-001).
    Attack {
        /// The enemy stack.
        target: StackId,
        /// The position to strike from (BAT-GEO-002); the footprint there must touch the target.
        from: Hex,
    },
    /// Shoot at `target` (BAT-RNG-001).
    Shoot {
        /// The enemy stack.
        target: StackId,
        /// The target's hex aimed at: its front hex, or (area shots only) a two-hex target's rear
        /// hex (BAT-RNG-004).
        at: Hex,
    },
    /// Postpone the turn to the wait phase (BAT-TRN-002).
    #[default]
    Wait,
    /// End the turn with the Defend bonus (BAT-TRN-004).
    Defend,
    /// Heal `target` with the commanded First Aid Tent (BAT-WAR-007).
    Heal {
        /// The allied stack to heal.
        target: StackId,
    },
    /// End the tactics phase; round 1 starts (BAT-TAC-002).
    EndTactics,
    /// Leave the battle: the actor's side retreats (BAT-FLE-001).
    Retreat,
    /// Leave the battle: the actor's side surrenders and pays its price (BAT-FLE-002).
    Surrender,
    /// The actor's hero casts `spell` at `target` during the active stack's turn, which goes on
    /// (BAT-MAG-001).
    Cast {
        /// The spell.
        spell: SpellId,
        /// What it is aimed at.
        target: CastTarget,
        /// Its second target: Teleport's destination hex (BAT-MAG-029), Sacrifice's victim stack
        /// (BAT-MAG-036); none for every other spell.
        second: CastTarget,
    },
    /// The active stack casts its spell at `target` as its action (BAT-MAG-048): the command
    /// names no spell, the stack's creature decides it (ADR-0014 point 3).
    CreatureCast {
        /// What it is aimed at.
        target: CastTarget,
    },
    /// The active stack shoots the town's walls at wall-shot target `part` (BAT-SIE-011,
    /// BAT-SIE-013, BAT-SIE-014): the commanded Catapult or an attacker's Cyclops.
    ShootWall {
        /// The wall-shot target aimed at (the siege field's index).
        part: u8,
    },
    /// At the automatic Ballista's turn handed to its side (BAT-WAR-009, BAT-Q65 (b)): the
    /// machine acts as it would on its own (BAT-WAR-002, BAT-WAR-008); the only command there
    /// besides leaving the battle.
    Automatic {
        /// The side is not asked again this battle: its machines act on their own from now on
        /// (the original's question's Cancel, which clears +0x1402F).
        ask_no_more: bool,
    },
}

impl Command {
    /// Whether the command ends the battle by leaving it (Retreat, Surrender).
    pub const fn leaves_battle(self) -> bool {
        matches!(self, Self::Retreat | Self::Surrender)
    }
}

/// A command that passed validation, with everything `apply` needs.
enum Plan<'r> {
    Move {
        mover: StackId,
        from: Hex,
        to: Hex,
    },
    Attack {
        mover: StackId,
        from: Hex,
        to: Hex,
        charge: u8,
        target: StackId,
    },
    Shoot {
        mover: StackId,
        target: StackId,
        at: Hex,
    },
    Wait {
        mover: StackId,
    },
    Defend {
        mover: StackId,
    },
    Heal {
        mover: StackId,
        target: StackId,
    },
    Place {
        mover: StackId,
        from: Hex,
        to: Hex,
        phase: TacticsPhase,
    },
    Pass {
        mover: StackId,
        phase: TacticsPhase,
    },
    EndTactics,
    Retreat {
        side: BattleSide,
    },
    Surrender {
        side: BattleSide,
        price: u32,
    },
    /// Boxed: a cast carries the caster's bonuses, far larger than the other plans.
    Cast(Box<Cast<'r>>),
    /// A stack's cast as its action (BAT-MAG-048).
    CreatureCast {
        mover: StackId,
        cast: Box<Cast<'r>>,
    },
    /// A stack's raise of `target` as its action (BAT-MAG-051, BAT-MAG-052).
    CreatureRaise {
        mover: StackId,
        target: StackId,
    },
    /// A wall shot at `part` with the Ballistics record of `level` (BAT-SIE-014).
    ShootWall {
        mover: StackId,
        part: u8,
        level: u8,
    },
    /// The automatic Ballista's turn handed to its side, played as the machine's own
    /// (BAT-WAR-009).
    Automatic {
        mover: StackId,
        ask_no_more: bool,
    },
}

/// Checks `command` for `actor` without changing anything. Shared by `apply` and
/// `legal_commands` consistency tests (docs/06-security.md "Legal-command consistency").
pub fn validate(
    state: &BattleState,
    ruleset: &BattleRuleset,
    actor: BattleSide,
    command: Command,
) -> Result<(), CommandError> {
    plan(state, ruleset, actor, command).map(|_| ())
}

/// Refuses a command other than a wall shot for the commanded Catapult (BAT-SIE-011): it may not
/// Wait or Defend, as the original offers neither (BAT-Q50).
// rule: BAT-SIE-011
fn not_the_catapult(mover: &Stack) -> Result<(), CommandError> {
    if mover.is_catapult() {
        return Err(CommandError::MustShoot);
    }
    Ok(())
}

/// The living stack `target`, which the active stack `mover` may attack or shoot: a stack of
/// the side its controller fights ([`Stack::may_attack`], BAT-MAG-025/026).
fn enemy(
    state: &BattleState,
    (id, mover): (StackId, &Stack),
    target: StackId,
) -> Result<(), CommandError> {
    let Some(victim) = state.stack(target).filter(|s| s.is_alive()) else {
        return Err(CommandError::NoSuchTarget);
    };
    if target == id || !mover.may_attack(victim) {
        return Err(CommandError::NotAnEnemy);
    }
    Ok(())
}

fn plan<'r>(
    state: &BattleState,
    ruleset: &'r BattleRuleset,
    actor: BattleSide,
    command: Command,
) -> Result<Plan<'r>, CommandError> {
    let Some((id, mover)) = state.active_stack() else {
        // A battle only set up is nobody's turn yet (CLT-Q69 (a)).
        return Err(if state.has_begun() {
            CommandError::BattleOver
        } else {
            CommandError::NotYourTurn
        });
    };
    // rule: BAT-MAG-026
    if mover.controller() != actor {
        return Err(CommandError::NotYourTurn);
    }
    let field = Field::new(ruleset.battle().field);
    if let Some(phase) = state.tactics {
        return plan_tactics(state, ruleset, (phase, actor), (id, &mover), command);
    }
    // rule: BAT-WAR-009
    // The automatic Ballista's turn handed to its side: leave the battle or let it act.
    let handed = war::handed(state, &mover);
    if handed
        && !matches!(
            command,
            Command::Retreat | Command::Surrender | Command::Automatic { .. }
        )
    {
        return Err(CommandError::AutomaticOnly);
    }
    match command {
        Command::Automatic { ask_no_more } => {
            if handed {
                Ok(Plan::Automatic {
                    mover: id,
                    ask_no_more,
                })
            } else {
                Err(CommandError::NotAutomatic)
            }
        }
        Command::EndTactics => Err(CommandError::NoTacticsPhase),
        Command::Retreat => retreat(state, actor),
        Command::Surrender => surrender(state, ruleset, actor),
        Command::Cast {
            spell,
            target,
            second,
        } => magic::plan_cast(state, ruleset, actor, spell, (target, second))
            .map(|c| Plan::Cast(Box::new(c))),
        Command::CreatureCast { target } => {
            casters::plan(state, ruleset, actor, target).map(|action| match action {
                casters::CreatureAction::Cast(c) => Plan::CreatureCast {
                    mover: id,
                    cast: Box::new(c),
                },
                casters::CreatureAction::Raise(mover, target) => {
                    Plan::CreatureRaise { mover, target }
                }
            })
        }
        Command::Wait => {
            not_the_catapult(&mover)?;
            // rule: BAT-TRN-002
            // Not in the round's wait phase either (the original's Wait button disabled there,
            // 0x478755; batch 2g WP, WK: neither the button nor the key).
            if mover.flags.contains(StackFlags::WAITED) || state.wait_phase {
                return Err(CommandError::AlreadyWaited);
            }
            Ok(Plan::Wait { mover: id })
        }
        Command::Defend => not_the_catapult(&mover).map(|()| Plan::Defend { mover: id }),
        Command::Move { to } => {
            if !field.is_standable(to) {
                return Err(CommandError::InvalidHex);
            }
            if !reachable(state, field, id, &mover).can_move_to(to) {
                return Err(CommandError::Unreachable);
            }
            Ok(Plan::Move {
                mover: id,
                from: mover.hex,
                to,
            })
        }
        Command::Attack { target, from } => {
            enemy(state, (id, &mover), target)?;
            // rule: BAT-RNG-001
            if can_shoot(state, field, id) {
                return Err(CommandError::MustShoot);
            }
            // rule: BAT-WAR-001
            if mover.has(StackTraits::WAR_MACHINE) {
                return Err(CommandError::NoMelee);
            }
            let Some(position) = field
                .footprint(from, mover.is_two_hex(), mover.side)
                .filter(|fp| fp.hexes().all(|h| field.is_standable(h)))
            else {
                return Err(CommandError::InvalidHex);
            };
            // rule: BAT-ATK-001
            if !field.touches(position, state.at(target).footprint(field)) {
                return Err(CommandError::NotAdjacent);
            }
            // The hexes travelled count for jousting (BAT-DMG-005).
            let charge = if from == mover.hex {
                0
            } else {
                let reach = reachable(state, field, id, &mover);
                // No attack from a position where the walk stops in a seen pit (the original
                // offers none, `installation.md` §7.16).
                // rule: BAT-MAG-032
                let Some(steps) = reach.steps(from).filter(|_| !reach.stops_at(from)) else {
                    return Err(CommandError::Unreachable);
                };
                steps
            };
            Ok(Plan::Attack {
                mover: id,
                from: mover.hex,
                to: from,
                charge,
                target,
            })
        }
        Command::Shoot { target, at } => {
            enemy(state, (id, &mover), target)?;
            // rule: BAT-RNG-001
            if !can_shoot(state, field, id) {
                return Err(CommandError::CannotShoot);
            }
            let fp = state.at(target).footprint(field);
            // rule: BAT-RNG-004
            let aimable = at == fp.front || (mover.has(StackTraits::AREA_SHOT) && fp.covers(at));
            if !aimable {
                return Err(CommandError::NotOnTarget);
            }
            Ok(Plan::Shoot {
                mover: id,
                target,
                at,
            })
        }
        Command::ShootWall { part } => {
            // rule: BAT-SIE-011, BAT-SIE-013
            let Some(level) = crate::siege::commanded_wall_shots(state, ruleset, id) else {
                return Err(CommandError::CannotShootWalls);
            };
            // rule: BAT-SIE-010, BAT-SIE-013
            if !crate::siege::may_shoot_part(state, id, part) {
                return Err(CommandError::NoSuchPart);
            }
            Ok(Plan::ShootWall {
                mover: id,
                part,
                level,
            })
        }
        Command::Heal { target } => {
            // rule: BAT-WAR-007
            if war::commanded_tent(state, id).is_none() {
                return Err(CommandError::CannotHeal);
            }
            if state.stack(target).is_none_or(|s| !s.is_alive()) {
                return Err(CommandError::NoSuchTarget);
            }
            if !war::is_patient(state, id, target) {
                return Err(CommandError::NotAPatient);
            }
            Ok(Plan::Heal { mover: id, target })
        }
    }
}

/// Validates a retreat of `side`, whose stack is active or whose tactics phase runs.
// rule: BAT-FLE-001
fn retreat(state: &BattleState, side: BattleSide) -> Result<Plan<'static>, CommandError> {
    if state.may_retreat(side) {
        Ok(Plan::Retreat { side })
    } else {
        Err(CommandError::CannotRetreat)
    }
}

/// Validates a surrender of `side`, whose stack is active or whose tactics phase runs.
// rule: BAT-FLE-002
fn surrender(
    state: &BattleState,
    ruleset: &BattleRuleset,
    side: BattleSide,
) -> Result<Plan<'static>, CommandError> {
    let Some(price) = state.surrender_price(ruleset, side) else {
        return Err(CommandError::CannotSurrender);
    };
    if state.may_surrender(ruleset, side) {
        Ok(Plan::Surrender { side, price })
    } else {
        Err(CommandError::CannotAffordSurrender)
    }
}

/// Validates `command` of `actor` for the active stack `mover` in the tactics phase: a placement
/// in the zone, Wait (the game's "next creature", always allowed), `EndTactics`, or leaving the
/// battle, which the actor does for itself as on any turn (BAT-FLE-001/002); nothing else.
// rule: BAT-TAC-001, BAT-TAC-002
fn plan_tactics(
    state: &BattleState,
    ruleset: &BattleRuleset,
    (phase, actor): (TacticsPhase, BattleSide),
    (id, mover): (StackId, &Stack),
    command: Command,
) -> Result<Plan<'static>, CommandError> {
    let field = Field::new(ruleset.battle().field);
    match command {
        Command::Move { to } => {
            if !field.is_standable(to) {
                return Err(CommandError::InvalidHex);
            }
            if !phase.holds(field, mover, to) {
                return Err(CommandError::OutsideZone);
            }
            if !tactics::reach(state, field, id, mover).can_move_to(to) {
                return Err(CommandError::Unreachable);
            }
            Ok(Plan::Place {
                mover: id,
                from: mover.hex,
                to,
                phase,
            })
        }
        Command::Wait => Ok(Plan::Pass { mover: id, phase }),
        Command::EndTactics => Ok(Plan::EndTactics),
        Command::Retreat => retreat(state, actor),
        Command::Surrender => surrender(state, ruleset, actor),
        Command::Attack { .. }
        | Command::Shoot { .. }
        | Command::Defend
        | Command::Heal { .. }
        | Command::Cast { .. }
        | Command::CreatureCast { .. }
        | Command::ShootWall { .. }
        | Command::Automatic { .. } => Err(CommandError::InTacticsPhase),
    }
}

/// The engine's damage preview of `command` for `actor` (BAT-DMG-011; AI-Q6, ADR-0025 point 5):
/// for an attack or a shot that validates, the least and greatest damage and kills of its first
/// strike on its target, counting every modifier the strike reveals (the target's defense and
/// protections, its hero's Armorer) and none of the rolls; `None` for any other command or one
/// that does not validate. Never the retaliation, nor a second strike or the other stacks an
/// attack hits: the original shows none of them before the strike.
pub fn preview(
    state: &BattleState,
    ruleset: &BattleRuleset,
    actor: BattleSide,
    command: Command,
) -> Option<DamagePreview> {
    let (pair, flags, charge) = match plan(state, ruleset, actor, command).ok()? {
        Plan::Attack {
            mover,
            target,
            charge,
            ..
        } => ((mover, target), StrikeFlags::NONE, charge),
        Plan::Shoot { mover, target, .. } => ((mover, target), StrikeFlags::RANGED, 0),
        _ => return None,
    };
    Some(strike_preview(state, ruleset, pair, flags, charge))
}

/// Applies `command` on behalf of `actor` (supplied by the trusted caller, never decoded from the
/// command). On error the state is unchanged. Events go to `sink`.
pub fn apply<S: Sink>(
    state: &mut BattleState,
    ruleset: &BattleRuleset,
    actor: BattleSide,
    command: Command,
    sink: &mut S,
) -> Result<(), CommandError> {
    let plan = plan(state, ruleset, actor, command)?;
    // Validation is complete: nothing below can fail, and every stack id in the plan is valid.
    match plan {
        Plan::Wait { mover } => {
            sink.emit(Event::public(EventKind::Waited { stack: mover }));
            obstacles::stand(state, ruleset, mover, sink);
            end_turn(state, ruleset, mover, TurnEnd::Waited, sink);
        }
        Plan::Defend { mover } => {
            state.at_mut(mover).flags.set(StackFlags::DEFENDING, true);
            sink.emit(Event::public(EventKind::Defended { stack: mover }));
            obstacles::stand(state, ruleset, mover, sink);
            end_turn(state, ruleset, mover, TurnEnd::Defended, sink);
        }
        Plan::Move { mover, from, to } => {
            // A pit may stop it short (BAT-MAG-032).
            obstacles::travel(state, ruleset, mover, (from, to), sink);
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::Attack {
            mover,
            from,
            to,
            charge,
            target,
        } => {
            // A stack that dies on its way (BAT-MAG-028) or stops in a pit (BAT-MAG-032) does not
            // attack; one that attacks from where it stands burns after the attack.
            if from == to {
                melee(state, ruleset, mover, target, from, charge, sink);
                obstacles::stand(state, ruleset, mover, sink);
            } else if obstacles::travel(state, ruleset, mover, (from, to), sink) {
                melee(state, ruleset, mover, target, from, charge, sink);
            }
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::Shoot { mover, target, at } => {
            shoot(state, ruleset, mover, target, at, sink);
            obstacles::stand(state, ruleset, mover, sink);
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::Heal { mover, target } => {
            war::heal(state, ruleset, mover, target, sink);
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::Place {
            mover,
            from,
            to,
            phase,
        } => {
            tactics::place(state, ruleset, mover, (from, to), sink);
            tactics::placed(state, phase, mover, sink);
        }
        Plan::Pass { mover, phase } => tactics::skip(state, phase, mover, sink),
        Plan::EndTactics => tactics::end(state, ruleset, sink),
        Plan::Retreat { side } => leave(state, BattleResult::Retreat(side), sink),
        Plan::Surrender { side, price } => {
            state.surrender_cost = Some(price);
            leave(state, BattleResult::Surrender(side), sink);
        }
        Plan::Cast(cast) => {
            magic::apply_cast(state, ruleset, *cast, sink);
            // A cast that killed the active stack ends its turn (BAT-MAG-004: its hero's area or
            // battle-wide spell, BAT-MAG-036: a sacrifice).
            if let Some(id) = state.active.filter(|&id| !state.at(id).is_alive()) {
                end_turn(state, ruleset, id, TurnEnd::Acted, sink);
            }
            // A stack the cast made berserk on its own turn acts at once (BAT-MAG-025).
            turn::berserk_now(state, ruleset, sink);
            // rule: BAT-SIE-011
            turn::catapult_passes(state, ruleset, sink);
        }
        Plan::CreatureCast { mover, cast } => {
            // rule: BAT-MAG-048
            // The turn ends as after a move, an attack or a shot (good morale may follow, the
            // original's 0x464920), without entering its hexes again (no 0x441F70).
            magic::apply_cast(state, ruleset, *cast, sink);
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::CreatureRaise { mover, target } => {
            // rule: BAT-MAG-051, BAT-MAG-052
            casters::raise(state, ruleset, (mover, target), sink);
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::ShootWall { mover, part, level } => {
            // rule: BAT-SIE-014
            // The turn ends as after a shot, good morale included (the original's 0x479AE9 rolls
            // it), without entering its hexes again (no 0x441F70).
            // Validated: a siege, whose field the ruleset has (BAT-SIE-001).
            ruleset.siege_field().into_iter().for_each(|field| {
                crate::siege::shoot_walls(state, field, (mover, part, level), sink);
            });
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
        Plan::Automatic { mover, ask_no_more } => {
            // rule: BAT-WAR-009
            // The machine's own turn (BAT-WAR-002, BAT-WAR-008), as `turn::begins` plays an
            // unmarked side's; the Cancel stops the question for the rest of the battle.
            if ask_no_more {
                state.leave_question[state.at(mover).side.index()] = false;
            }
            war::act(state, ruleset, mover, sink);
            end_turn(state, ruleset, mover, TurnEnd::Acted, sink);
        }
    }
    // rule: BAT-SIE-003
    crate::siege::close_gate(state, sink);
    // rule: BAT-MAG-010
    effects::remove_dead(state, ruleset);
    // rule: BAT-MAG-035
    raise::mark_corpses(state);
    Ok(())
}

/// Ends the open battle at once as `side`'s retreat (GAM-END-010, E24 M8 T10), whichever side acts
/// and whatever forbids one to a side that stays (BAT-FLE-001, BAT-SIE-024; a side without a hero
/// too): its player left the game. The original's `network_player_left` 0x47A500 sets the
/// defender's retreat flag (+0x132B1) and asks for the winner. No player's command: the host's,
/// through the whole game (`h3_game::SystemCommand::Battle`).
// rule: GAM-END-010
pub fn forfeit<S: Sink>(state: &mut BattleState, side: BattleSide, sink: &mut S) {
    leave(state, BattleResult::Retreat(side), sink);
}

/// Ends the battle at once with `result` (a retreat or a surrender, BAT-FLE-001/002), also from
/// the tactics phase.
fn leave<S: Sink>(state: &mut BattleState, result: BattleResult, sink: &mut S) {
    state.tactics = None;
    state.active = None;
    state.result = Some(result);
    sink.emit(Event::public(EventKind::BattleEnded { result }));
}
