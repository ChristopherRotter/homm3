//! The arrow towers (E04c T7; `docs/formats/installation.md` §7.30): the town's turrets and
//! their stacks (BAT-SIE-016), a destroyed tower's turret (BAT-SIE-017), the turret's shot
//! (BAT-SIE-018) and what never reaches a turret (BAT-SIE-019), on the test ruleset with the
//! turret ([`turret_ruleset`]: the keep on 254 for target 7, the upper tower on 255 for target 0,
//! the lower tower on 251 for target 6; the keep's least count 4).

use std::vec;
use std::vec::Vec;

use h3_content::FULL_BP;
use h3_content_battle::BattleRuleset;
use h3_contracts::{
    BallistaControl, BattleHero, BattleResult, BattleSetup, BattleSide, FortLevel, Moat, Rate,
    Siege,
};

use super::spells::{mage, spell};
use super::support::*;
use crate::effects::Status;
use crate::geometry::Hex;
use crate::siege::damage_part;
use crate::state::{NO_CORPSE, TURRET_SLOT};
use crate::{
    BattleState, CastTarget, CastTargets, Command, CommandError, Event, EventKind, LegalCommands,
    SetupError, StackId, StackTraits, legal_commands, second_targets,
};

/// The town with `fort` and `structures`, no moat.
fn town(r: &BattleRuleset, fort: FortLevel, structures: u8) -> Siege {
    Siege {
        faction: r.faction_by_key("t:castle").unwrap(),
        fort,
        moat: Moat::Absent,
        structures,
        escape_tunnel: false,
        bonuses: h3_contracts::TownBonuses::NONE,
    }
}

/// The setup of a battle at `town` with `heroes`.
fn at(
    r: &BattleRuleset,
    town: Siege,
    heroes: [Option<BattleHero>; 2],
    attacker: &[Spec],
    defender: &[Spec],
) -> BattleSetup {
    BattleSetup {
        heroes,
        siege: Some(town),
        ..setup(r, attacker, defender)
    }
}

/// The battle of `setup`, started with its events.
fn start(r: &BattleRuleset, setup: &BattleSetup, seed: u64) -> (BattleState, Vec<Event>) {
    let mut events = Vec::new();
    let s = BattleState::start(r, setup, seed, &mut events).unwrap();
    (s, events)
}

/// The turrets' stack ids, positions and counts, in stack order.
fn turrets(s: &BattleState) -> Vec<(u8, u8, u32)> {
    (0u8..)
        .zip(s.stacks())
        .filter(|(_, st)| st.is_turret())
        .map(|(i, st)| (i, st.hex.0, st.count))
        .collect()
}

/// The strikes of `events`: attacker, target, damage.
fn strikes(events: &[Event]) -> Vec<(u8, u8, u64)> {
    events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Struck {
                attacker,
                target,
                damage,
                ..
            } => Some((attacker.0, target.0, damage)),
            _ => None,
        })
        .collect()
}

/// A hero with Artillery: it commands its Ballista, two shots a turn (BAT-WAR-006), and its
/// turrets.
fn gunner(r: &BattleRuleset) -> BattleHero {
    let mut h = hero(r);
    h.war_machines.ballista = Some(BallistaControl {
        level: 1,
        shots: 2,
        double_damage_chance_bp: 0,
    });
    h
}

// ---------------------------------------------------------------- BAT-SIE-016

// covers: BAT-SIE-016
#[test]
fn a_citadel_sets_up_the_keep_and_a_castle_the_towers_too() {
    let r = turret_ruleset("t:faithful");
    let army = |r: &BattleRuleset, fort, structures| {
        at(
            r,
            town(r, fort, structures),
            [None, None],
            &[(0, "fixed", 10)],
            &[(0, "fixed", 10), (1, "slow", 5)],
        )
    };
    // A Fort has none; the keep from a Citadel: 4 + the structures creatures, after the
    // defender's army, at the keep's position, in the first turret slot.
    let (s, _) = start(&r, &army(&r, FortLevel::Fort, 3), 1);
    assert!(turrets(&s).is_empty());
    let (s, _) = start(&r, &army(&r, FortLevel::Citadel, 3), 1);
    assert_eq!(turrets(&s), [(3, 254, 7)]);
    assert_eq!(s.stacks()[3].slot, TURRET_SLOT);
    assert_eq!(s.stacks()[3].side, BattleSide::Defender);
    // A Castle: the keep, then the upper and the lower tower with half its count, rounded up.
    let (s, _) = start(&r, &army(&r, FortLevel::Castle, 3), 1);
    assert_eq!(turrets(&s), [(3, 254, 7), (4, 255, 4), (5, 251, 4)]);
    let (s, _) = start(&r, &army(&r, FortLevel::Castle, 0), 1);
    assert_eq!(turrets(&s), [(3, 254, 4), (4, 255, 2), (5, 251, 2)]);
    // The targets hold them: the keep 7, the upper tower 0, the lower tower 6.
    let siege = s.siege.unwrap();
    let held: Vec<_> = (0..8).map(|t| siege.turret(t).map(|id| id.0)).collect();
    assert_eq!(
        held,
        [Some(4), None, None, None, None, None, Some(5), Some(3)]
    );
    // Without a turret creature in the ruleset, none (the other siege tests).
    let plain = ruleset();
    let (s, _) = start(&plain, &army(&plain, FortLevel::Castle, 3), 1);
    assert!(turrets(&s).is_empty());
    // No battle without a town has them; a setup may not list the turret as a war machine.
    let (s, _) = start(&r, &setup(&r, &[(0, "fixed", 10)], &[(0, "fixed", 10)]), 1);
    assert!(turrets(&s).is_empty());
    let mut listed = army(&r, FortLevel::Castle, 3);
    listed.war_machines[1] = vec![r.creature_by_key("t:arrow_tower").unwrap()];
    assert_eq!(
        BattleState::new(&r, &listed, 1).unwrap_err(),
        SetupError::InvalidWarMachine {
            side: BattleSide::Defender
        }
    );
}

// covers: BAT-SIE-016
#[test]
fn the_turrets_act_first_every_round_on_their_own_without_artillery() {
    let r = turret_ruleset("t:faithful");
    // The keep, the upper and the lower tower shoot before every other stack (the slower
    // defender's too), then the stacks by speed; every round.
    let setup = at(
        &r,
        town(&r, FortLevel::Castle, 0),
        [None, None],
        &[(0, "fixed", 50)],
        &[(0, "fast", 20)],
    );
    let (mut s, events) = start(&r, &setup, 3);
    let shots: Vec<u8> = strikes(&events).iter().map(|&(a, ..)| a).collect();
    assert_eq!(shots, [2, 3, 4]);
    assert!(strikes(&events).iter().all(|&(_, t, _)| t == 0));
    // The defender's fast stack is first of the rest (speed), then the attacker's.
    assert_eq!(s.active(), Some(StackId(1)));
    act(&mut s, &r, Command::Defend).unwrap();
    assert_eq!(s.active(), Some(StackId(0)));
    let events = act(&mut s, &r, Command::Defend).unwrap();
    let shots: Vec<u8> = strikes(&events).iter().map(|&(a, ..)| a).collect();
    assert_eq!(shots, [2, 3, 4]);
    // No morale for a turret (a war machine): it never gets a second turn.
    assert!(s.stacks()[2].has(StackTraits::NO_MORALE));
}

// covers: BAT-SIE-016, BAT-WAR-009
#[test]
fn a_marked_defender_s_turrets_shoot_on_their_own() {
    // The original's arrow towers act in their own handler before its computer's action: never
    // asked whether to leave (`installation.md` §7.68).
    let r = turret_ruleset("t:faithful");
    let setup = BattleSetup {
        leave_question: [true, true],
        ..at(
            &r,
            town(&r, FortLevel::Castle, 0),
            [Some(hero(&r)), Some(hero(&r))],
            &[(0, "fixed", 50)],
            &[(0, "fast", 20)],
        )
    };
    // Ids: 0 the attacker's stack, 1 its hero's Catapult, 2 the defender's, 3 to 5 the turrets.
    let (mut s, events) = start(&r, &setup, 3);
    let shots: Vec<u8> = strikes(&events).iter().map(|&(a, ..)| a).collect();
    assert_eq!(shots, [3, 4, 5]);
    assert!(!s.automatic_turn());
    act(&mut s, &r, Command::Defend).unwrap();
    let events = act(&mut s, &r, Command::Defend).unwrap();
    assert_eq!(strikes(&events).len(), 3);
}

// covers: BAT-SIE-016, BAT-SIE-018
#[test]
fn a_defender_with_artillery_commands_its_turrets() {
    let r = turret_ruleset("t:faithful");
    let setup = at(
        &r,
        town(&r, FortLevel::Citadel, 0),
        [None, Some(gunner(&r))],
        &[(0, "fixed", 20), (1, "archer", 10)],
        &[(0, "fast", 20)],
    );
    let (mut s, events) = start(&r, &setup, 3);
    // The keep waits for its side's command: no shot yet.
    assert!(strikes(&events).is_empty());
    assert_eq!(s.active(), Some(StackId(3)));
    assert_eq!(s.side_to_act(), Some(BattleSide::Defender));
    // Wait, Defend and a shot at each living enemy; no move, no attack, no turret target.
    let mut out = LegalCommands::new();
    legal_commands(&s, &r, BattleSide::Defender, &mut out);
    let fronts = |id: u8| s.stacks()[usize::from(id)].footprint(field(&r)).front;
    let listed: Vec<Command> = out
        .iter()
        .copied()
        .filter(|c| *c != Command::Retreat)
        .collect();
    assert_eq!(
        listed,
        [
            Command::Wait,
            Command::Defend,
            Command::Shoot {
                target: StackId(0),
                at: fronts(0),
            },
            Command::Shoot {
                target: StackId(1),
                at: fronts(1),
            },
        ]
    );
    // One shot, whatever the Ballista's shots; no shot used.
    let aim = fronts(1);
    let events = act(
        &mut s,
        &r,
        Command::Shoot {
            target: StackId(1),
            at: aim,
        },
    )
    .unwrap();
    assert_eq!(strikes(&events).len(), 1);
    assert_eq!(s.stacks()[3].shots, 99);
    // It may wait: it then acts first in the wait phase, before a waited stack that is slower
    // (the phase goes slowest first; the keep made faster than the defender's stack here).
    let (mut s, _) = start(&r, &setup, 3);
    s.stacks.as_mut_slice()[3].spells.speed = 10;
    act(&mut s, &r, Command::Wait).unwrap();
    assert_eq!(s.active(), Some(StackId(2)));
    act(&mut s, &r, Command::Wait).unwrap();
    act(&mut s, &r, Command::Defend).unwrap();
    act(&mut s, &r, Command::Defend).unwrap();
    assert_eq!(s.active(), Some(StackId(3)));
    act(&mut s, &r, Command::Defend).unwrap();
    assert_eq!(s.active(), Some(StackId(2)));
}

// A turret can always shoot, without shots left too (the original's 0x4428F0 answers yes for
// creature 149 before it asks the shots; installation.md §7.64): an attacker's helpful caster
// counts it as an enemy shooter (Air Shield, BAT-MAG-050) and its side with Artillery commands
// its shot.
// covers: BAT-SIE-018, BAT-MAG-050
#[test]
fn a_turret_without_shots_still_counts_as_an_enemy_shooter() {
    let r = turret_ruleset("t:faithful");
    let setup = at(
        &r,
        town(&r, FortLevel::Citadel, 0),
        [None, Some(gunner(&r))],
        &[(0, "fixed", 20)],
        &[(0, "fast", 20)],
    );
    let (mut s, _) = start(&r, &setup, 3);
    let keep = StackId(2);
    assert!(s.at(keep).is_turret());
    let air = spell(&r, "airshield");
    let useful = |s: &BattleState| {
        crate::casters::useful(
            s,
            &r,
            BattleSide::Attacker,
            (air, r.spell(air).unwrap()),
            StackId(0),
        )
    };
    assert!(useful(&s));
    s.stacks.as_mut_slice()[2].shots = 0;
    assert!(useful(&s));
    assert_eq!(s.active(), Some(keep));
    let mut out = LegalCommands::new();
    legal_commands(&s, &r, BattleSide::Defender, &mut out);
    let at = s.stacks()[0].footprint(field(&r)).front;
    assert!(out.iter().any(|c| *c
        == Command::Shoot {
            target: StackId(0),
            at
        }));
}

// covers: BAT-DMG-011, BAT-SIE-018
#[test]
fn a_commanded_turret_s_shot_lands_within_its_preview() {
    // The preview of the keep's shot is the shot's own (BAT-SIE-018): the creature's damage per
    // creature summed, through the target's protections only; not a strike's attack, defense or
    // penalties (the AI lane's E06 T6a: previewed 3 to 6 kills, 1 killed).
    let r = turret_ruleset("t:faithful");
    let setup = at(
        &r,
        town(&r, FortLevel::Citadel, 0),
        [None, Some(gunner(&r))],
        &[(0, "fixed", 20), (1, "archer", 10)],
        &[(0, "fast", 20)],
    );
    let mut damages = std::collections::BTreeSet::new();
    for seed in 0..16 {
        let (mut s, _) = start(&r, &setup, seed);
        assert_eq!(s.active(), Some(StackId(3)));
        let target = StackId(1);
        let shot = Command::Shoot {
            target,
            at: s.stacks()[1].footprint(field(&r)).front,
        };
        let p = crate::preview(&s, &r, BattleSide::Defender, shot).unwrap();
        let keep = s.stacks()[3];
        let c = r.creature(keep.creature).unwrap();
        let n = u64::from(keep.count);
        assert_eq!(
            p.damage,
            [n * u64::from(c.damage_min), n * u64::from(c.damage_max)]
        );
        let events = act(&mut s, &r, shot).unwrap();
        let kills = events.iter().find_map(|e| match e.kind {
            EventKind::Struck { kills, .. } => Some(kills),
            _ => None,
        });
        let [(_, _, damage)] = strikes(&events)[..] else {
            panic!("one shot");
        };
        assert!(p.damage[0] <= damage && damage <= p.damage[1]);
        assert!(kills.is_some_and(|k| p.kills[0] <= k && k <= p.kills[1]));
        damages.insert(damage);
    }
    assert!(damages.len() > 1);
    // Under the target's Air Shield its share comes off both ends, as off the shot.
    let (mut s, _) = start(&r, &setup, 0);
    s.stacks.as_mut_slice()[1].spells.ranged_protection = 50;
    let shot = Command::Shoot {
        target: StackId(1),
        at: s.stacks()[1].footprint(field(&r)).front,
    };
    let halved = crate::preview(&s, &r, BattleSide::Defender, shot).unwrap();
    let (s, _) = start(&r, &setup, 0);
    let whole = crate::preview(&s, &r, BattleSide::Defender, shot).unwrap();
    assert!(halved.damage[0] < whole.damage[0] && halved.damage[1] < whole.damage[1]);
}

// ---------------------------------------------------------------- BAT-SIE-017

// covers: BAT-SIE-017
#[test]
fn a_destroyed_tower_or_keep_takes_its_turret_down() {
    let r = turret_ruleset("t:faithful");
    let setup = at(
        &r,
        town(&r, FortLevel::Castle, 0),
        [None, None],
        &[(0, "fixed", 50)],
        &[(0, "fast", 20)],
    );
    let (mut s, _) = start(&r, &setup, 3);
    let mut events = Vec::new();
    // The keep (target 7): its turret dies, leaves no corpse, and never acts again.
    damage_part(&mut s, 7, 2, &mut events);
    assert!(!s.stacks()[2].is_alive());
    assert_eq!(s.corpse(StackId(2)), NO_CORPSE);
    assert!(
        events
            .iter()
            .any(|e| e.kind == EventKind::WallDestroyed { part: 7 })
    );
    // A wall's destruction kills nothing.
    damage_part(&mut s, 1, 2, &mut events);
    assert_eq!(turrets(&s).iter().filter(|t| t.2 > 0).count(), 2);
    // The next round: only the towers shoot.
    act(&mut s, &r, Command::Defend).unwrap();
    let shots: Vec<u8> = strikes(&act(&mut s, &r, Command::Defend).unwrap())
        .iter()
        .map(|&(a, ..)| a)
        .collect();
    assert_eq!(shots, [3, 4]);
    // At a Citadel the absent towers' targets hold no turret: their fall harms no stack
    // (BAT-QUIRK-22).
    let setup = BattleSetup {
        siege: Some(town(&r, FortLevel::Citadel, 0)),
        ..setup
    };
    let (mut s, _) = start(&r, &setup, 3);
    let before: Vec<u32> = s.stacks().iter().map(|st| st.count).collect();
    damage_part(&mut s, 0, 2, &mut events);
    damage_part(&mut s, 6, 2, &mut events);
    let after: Vec<u32> = s.stacks().iter().map(|st| st.count).collect();
    assert_eq!(before, after);
    // A ruleset without the Arrow Tower sets no turret up: a Castle's keep and towers fall
    // without harming a stack.
    let plain = ruleset();
    let setup = at(
        &plain,
        town(&plain, FortLevel::Castle, 0),
        [None, None],
        &[(0, "fixed", 50)],
        &[(0, "fast", 20)],
    );
    let (mut s, _) = start(&plain, &setup, 3);
    let before: Vec<u32> = s.stacks().iter().map(|st| st.count).collect();
    for t in [0, 6, 7] {
        damage_part(&mut s, t, u8::MAX, &mut events);
        assert!(!s.siege.as_ref().unwrap().stands(t));
    }
    let after: Vec<u32> = s.stacks().iter().map(|st| st.count).collect();
    assert_eq!(before, after);
}

// ---------------------------------------------------------------- BAT-SIE-018

/// The keep's shot at the attacker's stack 0 at the battle's start, with the target's `edit`
/// and the heroes `heroes`: the damage, and the sum of the keep's roll (the same draws).
fn keep_shot(
    r: &BattleRuleset,
    heroes: [Option<BattleHero>; 2],
    edit: impl Fn(&mut BattleState),
) -> (u64, u64) {
    let setup = at(
        r,
        town(r, FortLevel::Citadel, 2),
        heroes,
        &[(0, "fixed", 200)],
        &[(0, "fast", 20)],
    );
    // The setup's draws before the keep's turn are the same with or without the edit: build the
    // battle, edit the target, then let the keep act.
    let mut s = BattleState::new(r, &setup, 5).unwrap();
    let keep = turrets(&s)[0];
    // The target as it was before the keep's first shot.
    s.stacks.as_mut_slice()[0].count = 200;
    s.stacks.as_mut_slice()[0].top_hp = s.stacks()[0].max_hp;
    edit(&mut s);
    let mut rng = s.rng.clone();
    let sum: u64 = (0..keep.2)
        .map(|_| u64::from(rng.range_inclusive(2, 4)))
        .sum();
    let mut events = Vec::new();
    crate::combat::shoot(&mut s, r, StackId(keep.0), StackId(0), Hex(0), &mut events);
    (strikes(&events)[0].2, sum)
}

// covers: BAT-SIE-018
#[test]
fn the_turret_s_shot_sums_a_draw_per_creature_and_takes_only_the_protections() {
    let r = turret_ruleset("t:faithful");
    // The keep of 6 (4 + 2 structures): 2 to 4 per creature, nothing else.
    let (damage, sum) = keep_shot(&r, [None, None], |_| {});
    assert_eq!(damage, sum);
    assert!((12..=24).contains(&sum));
    // No attack or defense, Bless or luck, hero's Archery: the target's defense 50, the
    // defender's hero with +200 % shots and attack 30, luck everywhere.
    let mut archer = hero(&r);
    archer.attack = 30;
    archer.damage.ranged = Rate::bp(20_000);
    let (damage, sum) = keep_shot(&r, [None, Some(archer)], |s| {
        let t = &mut s.stacks.as_mut_slice()[0];
        t.defense = 50;
        t.luck = 3;
    });
    assert_eq!(damage, sum);
    // Air Shield's share, the half while petrified, the target's hero's Armorer, each in turn.
    let (damage, sum) = keep_shot(&r, [None, None], |s| {
        s.stacks.as_mut_slice()[0].spells.ranged_protection = 50;
    });
    assert_eq!(damage, sum / 2);
    let (damage, sum) = keep_shot(&r, [None, None], |s| {
        let st = &mut s.stacks.as_mut_slice()[0].spells.status;
        *st = st.with(Status::PETRIFIED, true);
    });
    assert_eq!(damage, sum / 2);
    let mut armorer = hero(&r);
    armorer.damage.reduction = Rate::bp(1500);
    let (damage, sum) = keep_shot(&r, [Some(armorer.clone()), None], |_| {});
    assert_eq!(damage, sum * 85 / 100);
    // All three: 0.5 · 0.5 · 0.85, truncated; at least 1 with the Armorer at 100 %.
    let (damage, sum) = keep_shot(&r, [Some(armorer), None], |s| {
        let t = &mut s.stacks.as_mut_slice()[0];
        t.spells.ranged_protection = 50;
        t.spells.status = t.spells.status.with(Status::PETRIFIED, true);
    });
    assert_eq!(damage, sum * 2125 / 10_000);
    let mut plated = hero(&r);
    plated.damage.reduction = Rate::bp(FULL_BP.into());
    let (damage, _) = keep_shot(&r, [Some(plated), None], |_| {});
    assert_eq!(damage, 1);
    // The Armorer is that of the target's controller: the defender's hero's for a hypnotized
    // target, not its own side's.
    let hypnotized = |s: &mut BattleState| {
        let st = &mut s.stacks.as_mut_slice()[0].spells.status;
        *st = st.with(Status::HYPNOTIZED, true);
    };
    let mut armorer = hero(&r);
    armorer.damage.reduction = Rate::bp(1500);
    let (damage, sum) = keep_shot(&r, [None, Some(armorer.clone())], hypnotized);
    assert_eq!(damage, sum * 85 / 100);
    let (damage, sum) = keep_shot(&r, [Some(armorer), None], hypnotized);
    assert_eq!(damage, sum);
    // With the executable's stages (quirk Q-0005) the same truncation.
    let staged = turret_ruleset("t:single");
    let (damage, sum) = keep_shot(&staged, [None, None], |s| {
        s.stacks.as_mut_slice()[0].spells.ranged_protection = 50;
    });
    assert_eq!(damage, sum / 2);
}

// ---------------------------------------------------------------- BAT-SIE-019

// covers: BAT-SIE-019
#[test]
fn nothing_reaches_a_turret() {
    let r = turret_ruleset("t:faithful");
    let setup = at(
        &r,
        town(&r, FortLevel::Castle, 0),
        [None, None],
        &[(0, "archer", 30)],
        &[(0, "fast", 20)],
    );
    let (mut s, _) = start(&r, &setup, 3);
    // No shot at a turret (stacks 2 to 4): neither listed nor accepted.
    activate(&mut s, 0);
    let mut out = LegalCommands::new();
    legal_commands(&s, &r, BattleSide::Attacker, &mut out);
    let targets: Vec<u8> = out
        .iter()
        .filter_map(|c| match *c {
            Command::Shoot { target, .. } => Some(target.0),
            _ => None,
        })
        .collect();
    assert_eq!(targets, [1]);
    assert_eq!(
        act(
            &mut s,
            &r,
            Command::Shoot {
                target: StackId(2),
                at: Hex(254),
            },
        )
        .unwrap_err(),
        CommandError::NotAnEnemy
    );
    // Immune to every spell (the effect test).
    for (k, spell) in r.spells().iter().enumerate() {
        let id = h3_content::SpellId::from_index(k).unwrap();
        for side in BattleSide::BOTH {
            for turret in 2..5 {
                assert!(!crate::magic::affects_stack(
                    &s,
                    &r,
                    side,
                    (id, spell),
                    StackId(turret)
                ));
            }
        }
    }
    // A berserk shooter picks the nearest other stack, never a turret (the lower tower is
    // nearer by the hexes' arithmetic than the defender's stack across the field).
    place(&mut s, &r, 0, 1, 10);
    place(&mut s, &r, 1, 15, 0);
    let st = &mut s.stacks.as_mut_slice()[0].spells.status;
    *st = st.with(Status::BERSERK, true);
    activate(&mut s, 0);
    let mut events = Vec::new();
    crate::control::berserk(&mut s, &r, StackId(0), &mut events);
    assert_eq!(
        strikes(&events).first().map(|&(a, t, _)| (a, t)),
        Some((0, 1))
    );
}

// covers: BAT-SIE-016, BAT-SIE-019, BAT-SIE-024
#[test]
fn the_turrets_are_left_out_of_the_outcome_and_the_surrender_price() {
    let r = turret_ruleset("t:faithful");
    let setup = at(
        &r,
        town(&r, FortLevel::Castle, 0),
        [Some(hero(&r)), Some(hero(&r))],
        &[(0, "fixed", 10)],
        &[(0, "fast", 1)],
    );
    let (mut s, _) = start(&r, &setup, 3);
    // A town's defender never surrenders (BAT-SIE-024), so its turrets never enter a price.
    assert_eq!(
        crate::flee::surrender_price(&s, &r, BattleSide::Defender),
        None
    );
    // The defender wins; its outcome lists its army stack only, its war machines none.
    s.stacks.as_mut_slice()[0].count = 0;
    let mut events = Vec::new();
    crate::combat::check_end(&mut s, &r, &mut events);
    let outcome = s.outcome().unwrap();
    assert_eq!(outcome.stacks[1].len(), 1);
    assert!(outcome.war_machines[1].is_empty());
    // The turrets do not hold the town: its army gone (stack 2, after the attacker's Catapult),
    // the attacker wins while they stand.
    let (mut s, _) = start(&r, &setup, 3);
    s.stacks.as_mut_slice()[2].count = 0;
    crate::combat::check_end(&mut s, &r, &mut events);
    assert_eq!(
        s.result(),
        Some(BattleResult::Victory(BattleSide::Attacker))
    );
    assert_eq!(turrets(&s).iter().filter(|t| t.2 > 0).count(), 3);
}

// covers: BAT-SIE-018, BAT-MAG-059
#[test]
fn a_turret_s_shot_may_end_the_battle_or_bring_a_rebirth() {
    let r = turret_ruleset("t:faithful");
    // The keep of 4 (2 to 4 each, at least 8) kills the attacker's only stack at the battle's
    // start: the defender wins before any other stack acts.
    let setup = at(
        &r,
        town(&r, FortLevel::Citadel, 0),
        [None, None],
        &[(0, "slow", 1)],
        &[(0, "fast", 20)],
    );
    let (s, events) = start(&r, &setup, 3);
    assert_eq!(strikes(&events).len(), 1);
    assert_eq!(
        s.result(),
        Some(BattleResult::Victory(BattleSide::Defender))
    );
    // The keep of 30 (at least 60) kills five phoenixes (50 hit points): one comes back.
    let setup = at(
        &r,
        town(&r, FortLevel::Citadel, 26),
        [None, None],
        &[(0, "phoenix", 5)],
        &[(0, "fast", 20)],
    );
    let (s, events) = start(&r, &setup, 3);
    let reborn: Vec<(u8, u32)> = events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Reborn { stack, creatures } => Some((stack.0, creatures)),
            _ => None,
        })
        .collect();
    assert_eq!(reborn, [(0, 1)]);
    assert_eq!(s.result(), None);
    assert_eq!(s.stacks()[0].count, 1);
}

// covers: BAT-SIE-019, BAT-MAG-022
#[test]
fn a_magic_mirror_never_sends_a_spell_to_a_turret() {
    let r = turret_ruleset("t:faithful");
    let mut caster = mage(&r, &["bolt"]);
    caster.magic.masteries = masteries(&r, [3; 4]);
    caster.magic.mana = 100;
    // The defender's hero bolts the attacker's stack, whose Expert mirror (100 %) sends it to a
    // living stack of the defender's: its army's only stack, never one of the three turrets.
    for seed in 0..16 {
        let setup = at(
            &r,
            town(&r, FortLevel::Castle, 0),
            [None, Some(caster.clone())],
            &[(0, "fixed", 200)],
            &[(0, "fixed", 30)],
        );
        let mut s = BattleState::new(&r, &setup, seed).unwrap();
        let mirror = spell(&r, "mirror");
        let cast = crate::effects::TimedCast {
            id: mirror,
            spell: r.spell(mirror).unwrap(),
            mastery: 3,
            rounds: 5,
            own: crate::magic::SpellBonus::default(),
        };
        crate::effects::apply(&mut s, &r, cast, StackId(0), &mut Vec::<Event>::new());
        activate(&mut s, 1);
        let events = act(
            &mut s,
            &r,
            Command::Cast {
                spell: spell(&r, "bolt"),
                target: CastTarget::Stack(StackId(0)),
                second: CastTarget::None,
            },
        )
        .unwrap();
        let sent: Vec<(u8, u8)> = events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::SpellRedirected { from, to } => Some((from.0, to.0)),
                _ => None,
            })
            .collect();
        assert_eq!(sent, [(0, 1)], "{seed}");
    }
}

// covers: BAT-SIE-019, BAT-MAG-036
#[test]
fn sacrifice_never_takes_a_turret_whatever_the_spell_s_conditions() {
    // A pack whose Sacrifice spares no creature (the packs' own exclude war machines): the
    // turret stays out by the rule itself.
    let r = ruleset_from(
        "t:faithful",
        |_| {},
        |core, battle| {
            add_turret(core, battle);
            for def in &mut battle.spells {
                if def.key.name() == "offering" {
                    def.magic.conditions.requires = h3_content::CreatureFlags::default();
                    def.magic.conditions.excludes = h3_content::CreatureFlags::default();
                }
            }
        },
    );
    let mut raiser = mage(&r, &["offering"]);
    raiser.magic.masteries = masteries(&r, [0, 1, 0, 0]);
    raiser.magic.mana = 100;
    let setup = at(
        &r,
        town(&r, FortLevel::Citadel, 0),
        [None, Some(raiser)],
        &[(0, "fixed", 10)],
        &[(0, "serf", 3), (1, "serf", 5)],
    );
    let mut s = BattleState::new(&r, &setup, 1).unwrap();
    assert_eq!(turrets(&s)[0].0, 3);
    // The defender's stack 1 dies: Sacrifice may raise it from stack 2, never from the keep.
    let dead = &mut s.stacks.as_mut_slice()[1];
    dead.count = 0;
    dead.top_hp = 0;
    crate::effects::remove_dead(&mut s, &r);
    crate::raise::mark_corpses(&mut s);
    activate(&mut s, 2);
    let offering = spell(&r, "offering");
    let mut out = CastTargets::new();
    second_targets(
        &s,
        &r,
        BattleSide::Defender,
        (offering, CastTarget::Stack(StackId(1))),
        &mut out,
    );
    assert_eq!(out.as_slice(), [CastTarget::Stack(StackId(2))]);
    assert_eq!(
        act(
            &mut s,
            &r,
            Command::Cast {
                spell: offering,
                target: CastTarget::Stack(StackId(1)),
                second: CastTarget::Stack(StackId(3)),
            },
        ),
        Err(CommandError::InvalidSpellTarget)
    );
}

// ---------------------------------------------------------------- one command's automatic turns

/// The state and events of one Defend by the active stack once every creature stack of both
/// sides is blind for `rounds` rounds, the active one too (as after a retaliation that blinds
/// it): every later turn is automatic until a stack awaits a command again.
fn blind_run(r: &BattleRuleset, setup: &BattleSetup, rounds: u16) -> (BattleState, Vec<Event>) {
    let (mut s, _) = start(r, setup, 1);
    let blind = spell(r, "blind");
    for i in 0..u8::try_from(s.stacks().len()).unwrap() {
        let st = &s.stacks()[usize::from(i)];
        if st.has(StackTraits::WAR_MACHINE) {
            continue;
        }
        let cast = crate::effects::TimedCast {
            id: blind,
            spell: r.spell(blind).unwrap(),
            mastery: 3,
            rounds,
            own: crate::magic::SpellBonus::default(),
        };
        crate::effects::apply(&mut s, r, cast, StackId(i), &mut Vec::<Event>::new());
    }
    let events = act(&mut s, r, Command::Defend).unwrap();
    (s, events)
}

// E04c's security review ("Bounded work"; the battle inbox's D-8, installation.md §7.66): one
// command runs every automatic turn until a stack awaits a command. Seven blind creature stacks
// a side for the longest a hero's cast lasts (power 255, plus 6 from the three Conjuring
// artifacts), the attacker's Catapult and First Aid Tent, at a Castle with its three turrets
// (the costliest case found) and on the open field: the command runs the 261 rounds to Blind's
// end; the turrets' shots all go to the war machines, none to a blind stack. In a release build
// about 10 million instructions and 2 ms at the Castle, 8 million on the open field.
// covers: BAT-SIE-020, BAT-MAG-024
#[test]
fn one_command_runs_the_automatic_turns_until_blind_ends() {
    let r = turret_ruleset("t:faithful");
    let army: Vec<Spec> = (0..7).map(|i| (i, "fixed", 10)).collect();
    for (siege, turns, shots) in [
        (Some(town(&r, FortLevel::Castle, 3)), 3967, 51),
        (None, 3915, 0),
    ] {
        let mut setup = BattleSetup {
            heroes: [Some(hero(&r)), Some(hero(&r))],
            siege,
            ..setup(&r, &army, &army)
        };
        setup.war_machines[0] = vec![r.creature_by_key("t:tent").unwrap()];
        let (s, events) = blind_run(&r, &setup, 261);
        let count = |f: fn(&EventKind) -> bool| events.iter().filter(|e| f(&e.kind)).count();
        assert_eq!(count(|k| matches!(k, EventKind::RoundStarted { .. })), 261);
        assert_eq!(count(|k| matches!(k, EventKind::TurnStarted { .. })), turns);
        assert_eq!(strikes(&events).len(), shots);
        let machines = |t: u8| s.at(StackId(t)).has(StackTraits::WAR_MACHINE);
        assert!(strikes(&events).iter().all(|&(_, t, _)| machines(t)));
        // Blind ended: a creature stack awaits its command in round 262.
        assert_eq!((s.round(), s.result()), (262, None));
        let active = s.active().unwrap();
        assert!(!s.at(active).has(StackTraits::WAR_MACHINE));
        assert!(!s.at(active).spells.status.contains(Status::NO_TURNS));
    }
}
