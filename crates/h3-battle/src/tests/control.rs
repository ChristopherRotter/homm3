//! Control (E04b T4c): Berserk (BAT-MAG-025) and Hypnotize (BAT-MAG-026), after the original's
//! code (`docs/formats/installation.md` §7.14).

use std::string::String;
use std::vec;
use std::vec::Vec;

use h3_content_battle::BattleRuleset;
use h3_contracts::{BattleHero, BattleSide, FortLevel, Moat, Rate, Siege};

use super::spells::{arena, arena_on, cast, mage, spell, stack};
use super::support::*;
use crate::effects::TimedCast;
use crate::state::StackFlags;
use crate::{
    BattleState, CastTarget, CastTargets, Command, CommandError, Event, EventKind, LegalCommands,
    StackId, Status, cast_targets, legal_commands,
};

/// Gives stack `id` the timed effect of `name` at `mastery` for five rounds.
fn give(s: &mut BattleState, r: &BattleRuleset, (id, name): (u8, &str), mastery: u8) {
    let spell_id = spell(r, name);
    let cast = TimedCast {
        id: spell_id,
        spell: r.spell(spell_id).unwrap(),
        mastery,
        rounds: 5,
        own: crate::magic::SpellBonus::default(),
    };
    crate::effects::apply(s, r, cast, StackId(id), &mut Vec::<Event>::new());
}

/// A mage with `spells`, the air mastery `mastery` and enough mana.
fn adept(r: &BattleRuleset, spells: &[&str], mastery: u8) -> BattleHero {
    let mut h = mage(r, spells);
    h.magic.masteries = masteries(r, [mastery, 0, 0, 0]);
    h.magic.mana = 200;
    h
}

/// The names of the spells whose effects stack `id` has, sorted.
fn on(s: &BattleState, r: &BattleRuleset, id: u8) -> Vec<String> {
    let mut names: Vec<String> = s
        .effects()
        .iter()
        .filter(|e| e.stack == StackId(id))
        .map(|e| r.spell(e.spell).unwrap().key.as_str()[2..].into())
        .collect();
    names.sort();
    names
}

/// The strikes `events` report, as `(attacker, target)`.
fn strikes(events: &[Event]) -> Vec<(u8, u8)> {
    events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Struck {
                attacker, target, ..
            } => Some((attacker.0, target.0)),
            _ => None,
        })
        .collect()
}

/// The stack targets of `name` for `side` now.
fn targets(s: &BattleState, r: &BattleRuleset, side: BattleSide, name: &str) -> Vec<CastTarget> {
    let mut out = CastTargets::new();
    cast_targets(s, r, side, spell(r, name), &mut out);
    out.as_slice().to_vec()
}

/// The legal commands of `side` now.
fn legal(s: &BattleState, r: &BattleRuleset, side: BattleSide) -> Vec<Command> {
    let mut out = LegalCommands::new();
    legal_commands(s, r, side, &mut out);
    out.as_slice().to_vec()
}

/// Whether `commands` attack stack `id`.
fn attacks(commands: &[Command], id: u8) -> bool {
    commands
        .iter()
        .any(|c| matches!(c, Command::Attack { target, .. } if target.0 == id))
}

/// Whether `commands` shoot at stack `id`.
fn shoots(commands: &[Command], id: u8) -> bool {
    commands
        .iter()
        .any(|c| matches!(c, Command::Shoot { target, .. } if target.0 == id))
}

/// Whether stack `id` has `status`.
fn has(s: &BattleState, id: u8, status: Status) -> bool {
    s.stacks()[usize::from(id)].spells.status.contains(status)
}

/// The active berserk stack takes its automatic turn now; returns the events.
fn berserk_now(s: &mut BattleState, r: &BattleRuleset) -> Vec<Event> {
    let mut events = Vec::new();
    crate::turn::berserk_now(s, r, &mut events);
    events
}

/// Places a Quicksand pit of `side` on `(x, y)` as its cast would (test setup only).
fn pit(s: &mut BattleState, r: &BattleRuleset, side: BattleSide, (x, y): (i32, i32)) {
    let id = spell(r, "quicksand");
    let shape = r.spell(id).unwrap().magic.obstacle.clone().unwrap();
    let placed = (id, h3_content_battle::ObstacleKind::Pit, &shape);
    let hexes = [at(r, x, y)];
    crate::obstacles::place(s, placed, side, (&hexes, 0), &mut Vec::<Event>::new());
}

// covers: BAT-MAG-025
#[test]
fn berserk_reaches_both_sides_around_its_hex_and_ends_hypnotize() {
    let r = ruleset();
    let place = |mastery| {
        let mut s = arena(
            &r,
            [Some(adept(&r, &["berserk"], mastery)), None],
            &[("fixed", 5, 2, 1), ("fixed", 5, 6, 5)],
            &[("fixed", 5, 7, 5), ("fixed", 5, 9, 5)],
            1,
        );
        give(&mut s, &r, (2, "hypnotize"), 1);
        act(
            &mut s,
            &r,
            cast(&r, "berserk", CastTarget::Hex(at(&r, 7, 5))),
        )
        .unwrap();
        s
    };
    // Basic: the stack on the hex only, which loses its Hypnotize.
    let s = place(1);
    let berserk: Vec<bool> = (0..4).map(|i| has(&s, i, Status::BERSERK)).collect();
    assert_eq!(berserk, [false, false, true, false]);
    assert_eq!(on(&s, &r, 2), ["berserk"]);
    // Advanced: one hex around, the caster's own stack too.
    let s = place(2);
    let berserk: Vec<bool> = (0..4).map(|i| has(&s, i, Status::BERSERK)).collect();
    assert_eq!(berserk, [false, true, true, false]);
    // It lasts 255 rounds whatever the caster's power.
    let entry = s.effects().iter().find(|e| e.stack == StackId(1)).unwrap();
    assert_eq!(entry.rounds, Some(255));
    // Hypnotize ends Berserk in turn.
    let mut s = place(1);
    give(&mut s, &r, (2, "hypnotize"), 1);
    assert_eq!(on(&s, &r, 2), ["hypnotize"]);
}

// covers: BAT-MAG-025
#[test]
fn a_berserk_stack_attacks_the_nearest_stack_on_its_own_turn() {
    let r = ruleset();
    // Ids: 0 fixed (berserk), 1 fixed (attacker); 2 brute, 3 slow (defender).
    let mut s = arena(
        &r,
        [None, None],
        &[("fixed", 10, 5, 5), ("fixed", 10, 7, 5)],
        &[("brute", 5, 2, 1), ("slow", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    // Its own side may not attack it (E04b T11b review, F-r3-control-battlefield-2: this test
    // had the attacker's brute attack it), nor its other stacks; the other side may, as ever.
    activate(&mut s, 1);
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(!attacks(&commands, 0) && attacks(&commands, 3));
    let own = Command::Attack {
        target: StackId(0),
        from: at(&r, 6, 5),
    };
    assert_eq!(act(&mut s, &r, own), Err(CommandError::NotAnEnemy));
    activate(&mut s, 2);
    assert!(attacks(&legal(&s, &r, BattleSide::Defender), 0));
    let attack = Command::Attack {
        target: StackId(0),
        from: at(&r, 4, 5),
    };
    let events = act(&mut s, &r, attack).unwrap();
    // The brute's attack and the retaliation, which does not end Berserk; then the berserk
    // stack's own turn: it attacks the nearest stack, the brute next to it, and its Berserk ends.
    assert_eq!(strikes(&events), [(2, 0), (0, 2), (0, 2), (2, 0)]);
    let ended = events.iter().position(|e| {
        e.kind
            == EventKind::EffectEnded {
                target: StackId(0),
                spell: spell(&r, "berserk"),
            }
    });
    assert!(
        ended.unwrap()
            > events
                .iter()
                .rposition(|e| matches!(e.kind, EventKind::Struck { .. }))
                .unwrap()
    );
    assert!(s.stacks()[0].flags.contains(StackFlags::ACTED));
    assert_eq!(s.active(), Some(StackId(1)));
    // Without the brute next to it, it walks to its own stack, the nearest, and attacks it.
    let mut s = arena(
        &r,
        [None, None],
        &[("fixed", 10, 5, 5), ("fixed", 10, 7, 5)],
        &[("slow", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    assert!(events.contains(&Event::public(EventKind::Moved {
        stack: StackId(0),
        from: at(&r, 5, 5),
        to: at(&r, 6, 5),
    })));
    assert_eq!(strikes(&events), [(0, 1), (1, 0)]);
    assert!(!has(&s, 0, Status::BERSERK));
}

/// E04b T11b review (F-r3-control-battlefield-2): a berserk stack is not its own side's to
/// attack or shoot (the original's cursor compares the target's own side with the acting side
/// and has no Berserk test, the reviewers' reading of 0x476490; VCMI's `battleCanAttackUnit`
/// has none either), while the other side attacks and shoots it as ever. Next to another stack it
/// counts as that stack's enemy whatever the sides (the two callers of the original's 0x442880):
/// it blocks a shooter and a multi-headed strike reaches it.
// covers: BAT-MAG-025, BAT-RNG-001, BAT-ATK-003
#[test]
fn a_berserk_stack_is_no_target_of_its_own_side_and_an_enemy_next_to_any_stack() {
    let r = ruleset();
    // Ids: 0 archer above the berserk fixed (1), 2 archer far away (attacker); 3 archer beside
    // the berserk stack, 4 archer far away (defender). Each archer beside it touches no other
    // stack.
    let mut s = arena(
        &r,
        [None, None],
        &[("archer", 5, 7, 4), ("fixed", 5, 8, 5), ("archer", 5, 2, 1)],
        &[("archer", 5, 9, 5), ("archer", 5, 14, 8)],
        1,
    );
    let distance =
        |a: (i32, i32), b: (i32, i32)| field(&r).distance(at(&r, a.0, a.1), at(&r, b.0, b.1));
    assert_eq!((distance((7, 4), (8, 5)), distance((7, 4), (9, 5))), (1, 2));
    give(&mut s, &r, (1, "berserk"), 1);
    let shot = |target: u8, (x, y): (i32, i32)| Command::Shoot {
        target: StackId(target),
        at: at(&r, x, y),
    };
    // Its own side's archers beside it are blocked and may not strike it either.
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(!commands.iter().any(|c| matches!(c, Command::Shoot { .. })));
    assert!(!attacks(&commands, 1) && attacks(&commands, 3));
    assert_eq!(
        act(&mut s, &r, shot(4, (14, 8))),
        Err(CommandError::CannotShoot)
    );
    // Those far away shoot the other side's stacks only.
    activate(&mut s, 2);
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(shoots(&commands, 3) && shoots(&commands, 4) && !shoots(&commands, 1));
    assert_eq!(
        act(&mut s, &r, shot(1, (8, 5))),
        Err(CommandError::NotAnEnemy)
    );
    // The other side's archers beside it are blocked too and strike it; those far away shoot it.
    activate(&mut s, 3);
    let commands = legal(&s, &r, BattleSide::Defender);
    assert!(!commands.iter().any(|c| matches!(c, Command::Shoot { .. })));
    assert!(attacks(&commands, 1));
    activate(&mut s, 4);
    assert!(shoots(&legal(&s, &r, BattleSide::Defender), 1));
    // A hydra strikes the berserk stack of its own side beside it with the stack it attacks.
    let mut s = arena(
        &r,
        [None, None],
        &[("hydra", 10, 6, 5), ("fixed", 10, 6, 4)],
        &[("fixed", 10, 8, 5)],
        1,
    );
    give(&mut s, &r, (1, "berserk"), 1);
    let attack = Command::Attack {
        target: StackId(2),
        from: at(&r, 6, 5),
    };
    let events = act(&mut s, &r, attack).unwrap();
    assert_eq!(strikes(&events)[..2], [(0, 2), (0, 1)]);
}

// covers: BAT-MAG-025
#[test]
fn a_berserk_shooter_shoots_the_nearest_stack_and_ties_are_drawn() {
    let r = ruleset();
    let mut s = arena(
        &r,
        [None, None],
        &[("archer", 10, 5, 5), ("fixed", 5, 8, 5)],
        &[("fixed", 5, 13, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    assert_eq!(strikes(&events), [(0, 1)]);
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::Struck { flags, .. } if flags.contains(crate::StrikeFlags::RANGED)
    )));
    assert!(!has(&s, 0, Status::BERSERK));
    // Between two stacks equally near it draws with equal chances.
    let mut seen = [false; 3];
    for seed in 1..40 {
        let mut s = arena(
            &r,
            [None, None],
            &[("fixed", 10, 7, 5)],
            &[("slow", 5, 6, 5), ("slow", 5, 8, 5)],
            seed,
        );
        give(&mut s, &r, (0, "berserk"), 1);
        let events = berserk_now(&mut s, &r);
        seen[usize::from(strikes(&events)[0].1)] = true;
    }
    assert_eq!(seen, [false, true, true]);
}

// covers: BAT-MAG-025
#[test]
fn a_berserk_stack_out_of_reach_walks_towards_its_target_or_passes() {
    let r = ruleset();
    // A walker beyond its speed: two steps on its way, no attack, still berserk.
    let mut s = arena(
        &r,
        [None, None],
        &[("slow", 5, 2, 5)],
        &[("fixed", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    // Hex by hex (BAT-MOV-003).
    for c in 2..4 {
        assert!(events.contains(&Event::public(EventKind::Moved {
            stack: StackId(0),
            from: at(&r, c, 5),
            to: at(&r, c + 1, 5),
        })));
    }
    assert!(strikes(&events).is_empty());
    assert!(has(&s, 0, Status::BERSERK));
    assert!(s.stacks()[0].flags.contains(StackFlags::ACTED));
    // A flyer: the position within its speed nearest to the attack position.
    let mut s = arena(
        &r,
        [None, None],
        &[("flyer", 5, 1, 5)],
        &[("fixed", 5, 14, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    assert!(events.contains(&Event::public(EventKind::Moved {
        stack: StackId(0),
        from: at(&r, 1, 5),
        to: at(&r, 8, 5),
    })));
    // Unable to move, or with no stack to attack, its turn passes.
    let mut s = arena(
        &r,
        [None, None],
        &[("slow", 5, 2, 5)],
        &[("fixed", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    s.stacks.as_mut_slice()[0].spells.speed = 0;
    let events = berserk_now(&mut s, &r);
    assert!(events.contains(&Event::public(EventKind::TurnPassed { stack: StackId(0) })));
    let mut s = arena(
        &r,
        [None, None],
        &[("slow", 5, 2, 5)],
        &[("fixed", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    s.stacks.as_mut_slice()[1].count = 0;
    let events = berserk_now(&mut s, &r);
    assert!(events.contains(&Event::public(EventKind::TurnPassed { stack: StackId(0) })));
    // A shooter too.
    let mut s = arena(
        &r,
        [None, None],
        &[("archer", 5, 2, 5)],
        &[("fixed", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    s.stacks.as_mut_slice()[1].count = 0;
    let events = berserk_now(&mut s, &r);
    assert!(events.contains(&Event::public(EventKind::TurnPassed { stack: StackId(0) })));
}

// covers: BAT-MAG-025, BAT-MAG-032
#[test]
fn a_berserk_stack_does_not_attack_from_a_pit_its_side_sees() {
    // E04b T11b review (r3 F-4; the user, BAT-Q30): no attack starts from a position where the
    // walk stops in a pit the stack's side sees, a berserk stack's automatic one neither, in
    // every profile (under the retired flag of BAT-QUIRK-2 it walked into the pit and did not
    // strike). Ids: 0 fixed (berserk, the attacker's); 1 slow, three steps away, whose only free
    // neighbouring hex holds the pit; 2 slow, four steps away (the defender's).
    for profile in ["t:faithful", "t:quirky"] {
        let r = ruleset_with(profile, |_| {});
        let battle = |pit_of: BattleSide| {
            let mut s = arena(
                &r,
                [None, None],
                &[("fixed", 10, 2, 5)],
                &[("slow", 5, 6, 5), ("slow", 5, 2, 10)],
                1,
            );
            let free = at(&r, 5, 5);
            let around = field(&r).neighbors(at(&r, 6, 5));
            for hex in around.into_iter().flatten().filter(|&hex| hex != free) {
                s.natural.block(hex);
            }
            pit(&mut s, &r, pit_of, (5, 5));
            give(&mut s, &r, (0, "berserk"), 1);
            s
        };
        // Its own side's pit, which it sees: the nearer stack has no position to attack it from,
        // so it walks to the farther one and attacks it.
        let mut s = battle(BattleSide::Attacker);
        let events = berserk_now(&mut s, &r);
        assert_eq!(strikes(&events).first(), Some(&(0, 2)), "{profile}");
        assert_ne!(s.stacks()[0].hex, at(&r, 5, 5));
        // The other side's hidden pit, which it does not see: it goes for the nearer stack, is
        // stopped in the pit, which shows itself, and does not strike (BAT-MAG-032).
        let mut s = battle(BattleSide::Defender);
        let events = berserk_now(&mut s, &r);
        assert!(strikes(&events).is_empty(), "{profile}");
        assert_eq!(s.stacks()[0].hex, at(&r, 5, 5));
        assert!(
            events
                .iter()
                .any(|e| matches!(e.kind, EventKind::ObstacleRevealed { .. }))
        );
    }
}

/// The `Moved` events' destinations in `events`, as `(x, y)`.
fn moves(r: &BattleRuleset, events: &[Event]) -> Vec<(i32, i32)> {
    events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Moved { to, .. } => Some(field(r).coords(to)),
            _ => None,
        })
        .collect()
}

/// Whether `events` hold the berserk stack 0's passed turn.
fn passed(events: &[Event]) -> bool {
    events.contains(&Event::public(EventKind::TurnPassed { stack: StackId(0) }))
}

// covers: BAT-MAG-025
#[test]
fn with_bat_quirk_24_a_berserk_walker_attacks_a_two_hex_stack_only_from_beside_its_position() {
    // Survey S-11, `installation.md` §7.41: the pathfinder's search for the berserk walk ends
    // only on a blocked step onto the target's position hex, though the candidates' marks count
    // either hex. Ids: 0 the attacker's berserk walker on (11, 0); 1 the defender's wide, its
    // position (15, 0) in the top row's corner, its front (14, 0); 2 another stack on (15, 1),
    // the position's only other neighbour, or far off (2, 10).
    let battle = |r: &BattleRuleset, walker: &'static str, other: (i32, i32)| {
        let mut s = arena(
            r,
            [None, None],
            &[(walker, 5, 11, 0), ("fixed", 1, other.0, other.1)],
            &[("wide", 1, 15, 0)],
            1,
        );
        give(&mut s, r, (0, "berserk"), 1);
        s
    };
    let (fixed, quirk) = (ruleset(), ruleset_with("t:berserk_position", |_| {}));
    // Fixed: the front's mark ends the search, two steps on (13, 0) (BAT-QUIRK-24 off).
    let mut s = battle(&fixed, "fixed", (15, 1));
    let events = berserk_now(&mut s, &fixed);
    assert_eq!(moves(&fixed, &events), [(12, 0), (13, 0)]);
    assert_eq!(strikes(&events).first(), Some(&(0, 2)));
    // With the quirk: no position beside (15, 0) is free, so the search finds none and the
    // walker does nothing, though the wide is its nearest candidate.
    let mut s = battle(&quirk, "fixed", (15, 1));
    let events = berserk_now(&mut s, &quirk);
    assert!(passed(&events) && moves(&quirk, &events).is_empty());
    assert!(strikes(&events).is_empty() && has(&s, 0, Status::BERSERK));
    // With (15, 1) free it goes round there, four steps, and attacks.
    let mut s = battle(&quirk, "fixed", (2, 10));
    let events = berserk_now(&mut s, &quirk);
    assert_eq!(moves(&quirk, &events), [(12, 0), (13, 0), (14, 1), (15, 1)]);
    assert_eq!(strikes(&events).first(), Some(&(0, 2)));
    // At speed 2 the front's mark (2) is within its move but (15, 1) is not: the original's move
    // there fails (0x445950) and the walker does nothing; fixed, it attacks from (13, 0).
    let mut s = battle(&quirk, "slow", (2, 10));
    let events = berserk_now(&mut s, &quirk);
    assert!(passed(&events) && moves(&quirk, &events).is_empty());
    let mut s = battle(&fixed, "slow", (2, 10));
    let events = berserk_now(&mut s, &fixed);
    assert_eq!(strikes(&events).first(), Some(&(0, 2)));
}

// covers: BAT-MAG-025
#[test]
fn a_berserk_walker_aims_at_a_war_machines_hex_on_the_field() {
    // 0x4222E0: a two-hex target whose position stands in an edge column (a war machine's, in
    // the side column) is searched for by its other hex. The defender's First Aid Tent stands
    // on (16, 9), its front on (15, 9): with BAT-QUIRK-24 the walker on (11, 9) attacks it from
    // (14, 9), three steps, not from (15, 8) or (15, 10) beside the position.
    let r = ruleset_with("t:berserk_position", |_| {});
    let tent = r.creature_by_key("t:tent").unwrap();
    let mut s = arena_on(
        &r,
        [None, None],
        &[("fixed", 5, 11, 9)],
        &[("slow", 1, 8, 0)],
        1,
        |setup| {
            setup.war_machines = [vec![], vec![tent]];
            setup.heroes[1] = Some(bare_hero(&r));
        },
    );
    assert_eq!(field(&r).coords(s.stacks()[2].hex), (16, 9));
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    assert_eq!(moves(&r, &events), [(12, 9), (13, 9), (14, 9)]);
    assert_eq!(strikes(&events).first(), Some(&(0, 2)));
}

// covers: BAT-MAG-025
#[test]
fn a_two_hex_berserk_walker_attacks_from_where_its_front_meets_the_target() {
    // A two-hex walker's step is blocked by the stack beside the step's position (its front
    // there): that stack is marked and ends the search. The wide on (3, 5) and (4, 5) attacks
    // the fixed on (8, 5) from (6, 5), its front on (7, 5).
    let r = ruleset();
    let mut s = arena(
        &r,
        [None, None],
        &[("wide", 5, 3, 5)],
        &[("fixed", 1, 8, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    assert_eq!(moves(&r, &events), [(4, 5), (5, 5), (6, 5)]);
    assert_eq!(strikes(&events).first(), Some(&(0, 1)));
}

// covers: BAT-MAG-025, BAT-MOV-002
#[test]
fn a_berserk_flyer_passes_over_what_blocks_it_but_never_lands_there() {
    // The pathfinder lets a flyer pass over a hex it does not fit on as a step of its path, which
    // is no end (0x4B39C4, §7.40). Ids: 0 the flyer (speed 7) on (1, 5); 1 its target.
    let r = ruleset();
    let flight = |target: (i32, i32), rocks: &[(i32, i32)]| {
        let hexes = rocks.iter().map(|&(x, y)| at(&r, x, y).0).collect();
        let mut s = arena_on(
            &r,
            [None, None],
            &[("flyer", 5, 1, 5)],
            &[("fixed", 1, target.0, target.1)],
            1,
            |setup| setup.obstacles = blocked(hexes),
        );
        give(&mut s, &r, (0, "berserk"), 1);
        s
    };
    // Towards a target out of its reach along row 5 over the rocks on (2, 5) and (8, 5): its
    // seventh step is a rock, so it lands on the sixth.
    let mut s = flight((14, 5), &[(2, 5), (8, 5)]);
    let events = berserk_now(&mut s, &r);
    assert_eq!(moves(&r, &events), [(7, 5)]);
    // Rocks on the target's near side: the search reaches one of them first, three steps on,
    // and marks the target from there; the flight to that rock fails and it does nothing.
    let mut s = flight((5, 5), &[(4, 4), (4, 5), (4, 6)]);
    let events = berserk_now(&mut s, &r);
    assert!(passed(&events) && moves(&r, &events).is_empty() && strikes(&events).is_empty());
    // The same beyond its speed: the walk towards that rock searches anew and reaches it on no
    // step it stands on (0x41F580), so it does nothing either.
    let mut s = flight((12, 5), &[(11, 4), (11, 5), (11, 6)]);
    let events = berserk_now(&mut s, &r);
    assert!(passed(&events) && moves(&r, &events).is_empty());
}

// covers: BAT-MAG-025, BAT-MAG-032
#[test]
fn a_berserk_walker_beyond_its_speed_stops_in_a_pit_on_its_path() {
    // 0x41F580 without scores: the walk towards a target out of reach follows the pathfinder's
    // path and ends after a stop it enters. From (2, 5) at speed 2 towards (12, 5) the path
    // enters its own side's pit on (3, 5) first (a step that costs the rest of the turn, queued
    // before the way round by (2, 4) and (3, 4)): it stops there.
    let r = ruleset();
    let mut s = arena(
        &r,
        [None, None],
        &[("slow", 5, 2, 5)],
        &[("fixed", 5, 12, 5)],
        1,
    );
    pit(&mut s, &r, BattleSide::Attacker, (3, 5));
    give(&mut s, &r, (0, "berserk"), 1);
    let events = berserk_now(&mut s, &r);
    assert_eq!(moves(&r, &events), [(3, 5)]);
    assert!(strikes(&events).is_empty());
}

/// A Castle siege of a Citadel with a damaging moat (70), players `human`: the defender's
/// `count` fixed (10 hit points each) berserk at speed 3 inside before the gate (11, 5), the
/// attacker's slow at (8, 1) beyond its reach, the only other stack; the gate `open` or not.
fn before_the_gate(r: &BattleRuleset, count: u32, human: [bool; 2], open: bool) -> BattleState {
    let mut s = arena_on(
        r,
        [None, None],
        &[("slow", 1, 8, 1)],
        &[("fixed", count, 12, 5)],
        1,
        |setup| {
            setup.human = human;
            setup.siege = Some(Siege {
                faction: r.faction_by_key("t:castle").unwrap(),
                fort: FortLevel::Citadel,
                moat: Moat::Damaging,
                structures: 0,
                escape_tunnel: false,
                bonuses: h3_contracts::TownBonuses::NONE,
            });
        },
    );
    let mut town = s.siege.unwrap();
    town.gate_open = open;
    s.siege = Some(town);
    give(&mut s, r, (1, "berserk"), 1);
    s.stacks.as_mut_slice()[1].spells.speed = 3;
    activate(&mut s, 1);
    s
}

// covers: BAT-MAG-025, BAT-SIE-022
#[test]
fn a_computer_s_weak_berserk_walker_keeps_out_of_the_moat() {
    // Through the gate and over the bridge (10, 5), its third step goes on the pathfinder's
    // path to the slow up the moat's column: the moat's (9, 4) (BAT-MOV-003's order, the step
    // into the moat costing only its turn's last step), where a human player's stack stops and
    // takes 70. The computer's pathfinder keeps a weak stack out of its stops in the berserk turn
    // too (0x445582, 0x42232C: 0x4B3400 with the side argument -1, where only the gate counts for
    // the 40 times): with at most 4 times the moat's damage (28 fixed), or at most 40 times (29)
    // with the gate open, it goes round by (9, 5).
    let r = ruleset();
    let walk = |count, human, open| {
        let mut s = before_the_gate(&r, count, human, open);
        let events = berserk_now(&mut s, &r);
        assert!(strikes(&events).is_empty());
        (s.stacks()[1].hex, s.stacks()[1].count)
    };
    let (moat, beside) = (at(&r, 9, 4), at(&r, 9, 5));
    assert_eq!(walk(28, [false, true], false), (moat, 21));
    assert_eq!(walk(28, [false, false], false), (beside, 28));
    assert_eq!(walk(29, [false, false], true), (beside, 29));
    // Its target beyond its speed, the walk searches anew with the acting side (0x41F580,
    // §7.67): the defender's 40 times count there although the gate is closed, so 29 go round
    // too (they waded in before E-2), and only above 40 times (281) they wade in.
    assert_eq!(walk(29, [false, false], false), (beside, 29));
    assert_eq!(walk(281, [false, false], false), (moat, 274));
}

// covers: BAT-MAG-025
#[test]
fn a_cast_that_makes_the_active_stack_berserk_lets_it_act_at_once() {
    let r = ruleset();
    let mut s = arena(
        &r,
        [Some(adept(&r, &["berserk"], 2)), None],
        &[("fixed", 10, 5, 5), ("fixed", 5, 2, 1)],
        &[("slow", 5, 7, 5)],
        1,
    );
    let events = act(
        &mut s,
        &r,
        cast(&r, "berserk", CastTarget::Hex(at(&r, 6, 5))),
    )
    .unwrap();
    // Both stacks next to the hex are berserk; the active one attacks the slow stack at once.
    assert!(strikes(&events).first() == Some(&(0, 2)));
    assert!(!has(&s, 0, Status::BERSERK));
    assert!(s.stacks()[0].flags.contains(StackFlags::ACTED));
    assert_ne!(s.active(), Some(StackId(0)));
    // A cast that leaves the active stack alone changes nothing about its turn.
    let mut s = arena(
        &r,
        [Some(adept(&r, &["berserk"], 1)), None],
        &[("fixed", 10, 5, 5)],
        &[("slow", 5, 9, 5)],
        1,
    );
    act(
        &mut s,
        &r,
        cast(&r, "berserk", CastTarget::Hex(at(&r, 9, 5))),
    )
    .unwrap();
    assert_eq!(s.active(), Some(StackId(0)));
}

// covers: BAT-MAG-026
#[test]
fn hypnotize_needs_full_hit_points_within_its_value_and_no_mirror() {
    let r = ruleset();
    let arena_at = |mastery| {
        let mut s = arena(
            &r,
            [Some(adept(&r, &["hypnotize"], mastery)), None],
            &[("fixed", 5, 2, 5)],
            &[("fixed", 8, 9, 3), ("fixed", 9, 9, 5), ("fixed", 8, 9, 7)],
            1,
        );
        // Power 3: 75 + 10 at Basic, 75 + 50 at Expert. The wounded stack's top creature does
        // not count less.
        s.stacks.as_mut_slice()[2].top_hp = 1;
        give(&mut s, &r, (3, "mirror"), 1);
        s
    };
    let s = arena_at(1);
    assert_eq!(
        targets(&s, &r, BattleSide::Attacker, "hypnotize"),
        [stack(1)]
    );
    let s = arena_at(3);
    assert_eq!(
        targets(&s, &r, BattleSide::Attacker, "hypnotize"),
        [stack(1), stack(2)]
    );
    // Full hit points equal to the limit are within it (the original compares with "at most",
    // 0x5A83BA; E04b T11b review, r3 F-10): power 2 at Basic gives 2 × 25 + 10 = 60, batch 2c
    // H1's limit. Six creatures of 10 hit points are a target; one hit point more is too much.
    let mut hero = adept(&r, &["hypnotize"], 1);
    hero.power = 2;
    let mut s = arena(
        &r,
        [Some(hero), None],
        &[("fixed", 5, 2, 5)],
        &[("fixed", 6, 9, 3), ("fixed", 1, 9, 5), ("fixed", 7, 9, 7)],
        1,
    );
    s.stacks.as_mut_slice()[2].max_hp = 61;
    assert_eq!(
        targets(&s, &r, BattleSide::Attacker, "hypnotize"),
        [stack(1)]
    );
    s.stacks.as_mut_slice()[2].max_hp = 60;
    assert_eq!(
        targets(&s, &r, BattleSide::Attacker, "hypnotize"),
        [stack(1), stack(2)]
    );
}

// covers: BAT-MAG-026
#[test]
fn a_hypnotized_stack_fights_for_the_other_side() {
    let r = ruleset();
    let mut hero = adept(&r, &["hypnotize"], 3);
    hero.damage.melee = Rate::bp(5000);
    let mut s = arena(
        &r,
        [Some(hero), None],
        &[("fixed", 5, 2, 5)],
        &[("fixed", 5, 9, 5), ("fixed", 5, 11, 5)],
        1,
    );
    act(&mut s, &r, cast(&r, "hypnotize", stack(1))).unwrap();
    assert_eq!(s.stacks()[1].controller(), BattleSide::Attacker);
    act(&mut s, &r, Command::Defend).unwrap();
    // Its turn is the attacker's: it may attack its own side's stack, not the attacker's.
    assert_eq!(s.active(), Some(StackId(1)));
    assert_eq!(s.side_to_act(), Some(BattleSide::Attacker));
    assert!(legal(&s, &r, BattleSide::Defender).is_empty());
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(attacks(&commands, 2) && !attacks(&commands, 0));
    let attack = Command::Attack {
        target: StackId(2),
        from: at(&r, 10, 5),
    };
    let events = act(&mut s, &r, attack).unwrap();
    // With the attacker's hero's +50 % melee damage: 5 × 2 × 1.5.
    let damage = events.iter().find_map(|e| match e.kind {
        EventKind::Struck {
            attacker: StackId(1),
            damage,
            ..
        } => Some(damage),
        _ => None,
    });
    assert_eq!(damage, Some(15));
    // While its side's only stack fights for the other side, the battle goes on.
    let mut s = arena(
        &r,
        [Some(adept(&r, &["hypnotize"], 3)), None],
        &[("fixed", 5, 2, 5)],
        &[("fixed", 5, 9, 5)],
        1,
    );
    act(&mut s, &r, cast(&r, "hypnotize", stack(1))).unwrap();
    act(&mut s, &r, Command::Defend).unwrap();
    assert_eq!(s.result(), None);
    assert!(!attacks(&legal(&s, &r, BattleSide::Attacker), 0));
}

/// E04b T11b review (F-r3-control-battlefield-1, scenarios a and b): who may attack or shoot a
/// stack is decided by the acting stack's controller against the other stack's own side, as the
/// original's cursor and pathfinder (the reviewers' reading of 0x476490) and VCMI's
/// `battleMatchOwner` have it; batch 2c row H1: "Blue's stacks cannot attack the hypnotized
/// stack". The engine compared the two controllers, the other way round on both counts.
// covers: BAT-MAG-026
#[test]
fn a_hypnotized_stack_is_attacked_by_the_side_that_controls_it_and_not_by_its_own() {
    let r = ruleset();
    // Ids: 0 fixed, 1 archer (attacker); 2 fixed (hypnotized), 3 fixed, 4 archer (defender).
    let mut s = arena(
        &r,
        [None, None],
        &[("fixed", 5, 8, 5), ("archer", 5, 2, 2)],
        &[
            ("fixed", 5, 9, 5),
            ("fixed", 5, 10, 5),
            ("archer", 5, 14, 8),
        ],
        1,
    );
    give(&mut s, &r, (2, "hypnotize"), 1);
    // The attacker, who controls it, may attack and shoot it like any stack of the defender.
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(attacks(&commands, 2) && attacks(&commands, 3));
    activate(&mut s, 1);
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(shoots(&commands, 2) && shoots(&commands, 3) && !shoots(&commands, 0));
    // Its own side may neither attack nor shoot it.
    activate(&mut s, 3);
    let commands = legal(&s, &r, BattleSide::Defender);
    assert!(!attacks(&commands, 2) && attacks(&commands, 0));
    let attack = Command::Attack {
        target: StackId(2),
        from: at(&r, 10, 5),
    };
    assert_eq!(act(&mut s, &r, attack), Err(CommandError::NotAnEnemy));
    activate(&mut s, 4);
    let commands = legal(&s, &r, BattleSide::Defender);
    assert!(!shoots(&commands, 2) && shoots(&commands, 0));
    let shot = Command::Shoot {
        target: StackId(2),
        at: at(&r, 9, 5),
    };
    assert_eq!(act(&mut s, &r, shot), Err(CommandError::NotAnEnemy));
    // The hypnotized stack itself attacks the stacks of its own side, another hypnotized one
    // among them, and none of the side that commands it.
    give(&mut s, &r, (3, "hypnotize"), 1);
    activate(&mut s, 2);
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(attacks(&commands, 3) && !attacks(&commands, 0));
    // The attacker's attack on the stack it controls is carried out.
    activate(&mut s, 0);
    let attack = Command::Attack {
        target: StackId(2),
        from: at(&r, 8, 5),
    };
    let events = act(&mut s, &r, attack).unwrap();
    assert_eq!(strikes(&events).first(), Some(&(0, 2)));
}

/// E04b T11b review (F-r3-control-battlefield-1, scenario c): next to another stack a
/// hypnotized stack counts as the enemy of the stacks whose controller is not its own side (the
/// two callers of the original's 0x442880, which takes the first stack's controller and the
/// second stack's own side): it blocks the shooters of the side that controls it, not those of
/// its own side, and a multi-headed strike of the side that controls it reaches it.
// covers: BAT-MAG-026, BAT-RNG-001, BAT-ATK-003
#[test]
fn a_hypnotized_stack_blocks_and_is_struck_as_a_stack_of_its_own_side() {
    let r = ruleset();
    // Ids: 0 archer (attacker); 1 fixed (hypnotized) between it and 2 archer, 3 fixed (defender).
    let mut s = arena(
        &r,
        [None, None],
        &[("archer", 5, 7, 5)],
        &[("fixed", 5, 8, 5), ("archer", 5, 9, 5), ("fixed", 5, 14, 1)],
        1,
    );
    give(&mut s, &r, (1, "hypnotize"), 1);
    // The attacker's archers are blocked by the stack their side controls, and strike it.
    let commands = legal(&s, &r, BattleSide::Attacker);
    assert!(!commands.iter().any(|c| matches!(c, Command::Shoot { .. })));
    assert!(attacks(&commands, 1));
    let shot = Command::Shoot {
        target: StackId(3),
        at: at(&r, 14, 1),
    };
    assert_eq!(act(&mut s, &r, shot), Err(CommandError::CannotShoot));
    // The defender's archers beside it are free to shoot, though not at it.
    activate(&mut s, 2);
    let commands = legal(&s, &r, BattleSide::Defender);
    assert!(shoots(&commands, 0) && !shoots(&commands, 1));
    assert!(!commands.iter().any(|c| matches!(c, Command::Attack { .. })));
    // The attacker's hydra strikes the hypnotized stack beside it with the stack it attacks.
    let mut s = arena(
        &r,
        [None, None],
        &[("hydra", 10, 6, 5)],
        &[("fixed", 10, 8, 5), ("fixed", 10, 6, 4)],
        1,
    );
    give(&mut s, &r, (2, "hypnotize"), 1);
    let attack = Command::Attack {
        target: StackId(1),
        from: at(&r, 6, 5),
    };
    let events = act(&mut s, &r, attack).unwrap();
    assert_eq!(strikes(&events), [(0, 1), (0, 2)]);
    // The defender's hydra spares its own side's hypnotized stack beside it.
    let mut s = arena(
        &r,
        [None, None],
        &[("fixed", 10, 7, 5)],
        &[("hydra", 10, 9, 5), ("fixed", 10, 8, 4)],
        1,
    );
    assert_eq!(field(&r).distance(at(&r, 8, 4), at(&r, 8, 5)), 1);
    give(&mut s, &r, (2, "hypnotize"), 1);
    activate(&mut s, 1);
    let attack = Command::Attack {
        target: StackId(0),
        from: at(&r, 9, 5),
    };
    let events = act(&mut s, &r, attack).unwrap();
    assert_eq!(strikes(&events), [(1, 0)]);
}

// covers: BAT-MAG-026
#[test]
fn mass_versions_pass_over_hypnotized_stacks_and_expert_cure_only_with_q0012() {
    // The defender's hero cures with `mastery`; the result: whether its hypnotized stack still
    // is, and whether its other mass spell hastened it.
    let run = |profile: &str, mastery: u8, aim: CastTarget| {
        let r = ruleset_with(profile, |_| {});
        let mut s = arena(
            &r,
            [None, Some(adept(&r, &["cure", "haste"], mastery))],
            &[("fixed", 5, 2, 5)],
            &[("fixed", 5, 9, 5), ("fixed", 5, 10, 7)],
            1,
        );
        give(&mut s, &r, (1, "hypnotize"), 1);
        activate(&mut s, 2);
        act(&mut s, &r, cast(&r, "cure", aim)).unwrap();
        let hypnotized = has(&s, 1, Status::HYPNOTIZED);
        crate::turn::start_round(&mut s, &r, &mut Vec::<Event>::new());
        activate(&mut s, 2);
        let hasted = if mastery == 3 {
            give(&mut s, &r, (1, "hypnotize"), 1);
            act(&mut s, &r, cast(&r, "haste", CastTarget::None)).unwrap();
            on(&s, &r, 1).contains(&"haste".into())
        } else {
            false
        };
        (hypnotized, hasted)
    };
    // Expert Cure reaches the caster's hypnotized stack without quirk Q-0012, not with it; the
    // mass versions of the timed spells never do (Expert Dispel always does: the next test).
    assert_eq!(run("t:faithful", 3, CastTarget::None), (false, false));
    assert_eq!(run("t:hypnosis", 3, CastTarget::None), (true, false));
    // A single Cure from its owner ends Hypnotize in every profile.
    assert_eq!(run("t:faithful", 1, stack(1)), (false, false));
    assert_eq!(run("t:hypnosis", 1, stack(1)), (false, false));
}

/// E04b T11b review (F-r2a-2, F-r3-control-battlefield-3): Expert Dispel reaches hypnotized
/// stacks in every profile. The original's Dispel has a loop of its own over both sides' stacks
/// (the reviewers' reading of its handler 0x5A15CE), which tests no Hypnotize, unlike the mass
/// handler of the timed spells and Expert Cure's loop; VCMI's Dispel has no such exception
/// either. With quirk Q-0012 the engine passed over them, as if Dispel were Cure: a mass Dispel,
/// the natural answer to Hypnotize, did nothing to it.
// covers: BAT-MAG-016, BAT-MAG-026
#[test]
fn expert_dispel_reaches_hypnotized_stacks_in_every_profile() {
    for profile in ["t:faithful", "t:hypnosis"] {
        let r = ruleset_with(profile, |_| {});
        // Ids: 0 fixed (attacker); 1 fixed (hypnotized and hastened), 2 fixed (defender). What
        // stack 1 is left with after an Expert Dispel of the hero among `heroes`, cast in the
        // turn of stack `active`: its effects and its controller.
        let after = |heroes: [Option<BattleHero>; 2], active: u8| {
            let mut s = arena(
                &r,
                heroes,
                &[("fixed", 5, 2, 5)],
                &[("fixed", 5, 9, 5), ("fixed", 5, 10, 7)],
                1,
            );
            give(&mut s, &r, (1, "hypnotize"), 1);
            give(&mut s, &r, (1, "haste"), 1);
            assert_eq!(on(&s, &r, 1), ["haste", "hypnotize"]);
            activate(&mut s, active);
            act(&mut s, &r, cast(&r, "dispel", CastTarget::None)).unwrap();
            (on(&s, &r, 1), s.stacks()[1].controller())
        };
        let hero = || Some(adept(&r, &["dispel"], 3));
        // Whether its owner's hero casts or the hero of the side that controls it: its Hypnotize
        // ends, and its other effect too.
        let free = (Vec::new(), BattleSide::Defender);
        assert_eq!(
            [after([None, hero()], 2), after([hero(), None], 0)],
            [free.clone(), free],
            "{profile}"
        );
    }
}

/// E04b T11b review (F-r1-3): whether a spell without a target would affect some stack is asked
/// of hypnotized stacks too, as the original's book asks it (the reviewer's reading of the check
/// from 0x59ED5A: its target test 0x5A39C0 reads a stack's Hypnotize only for the hero that
/// controls it; the mass handler passes over such stacks afterwards). The engine left out the
/// stacks a mass version passes over: with no other stack in reach the spell was refused.
// covers: BAT-MAG-003, BAT-MAG-026
#[test]
fn a_mass_version_is_cast_when_only_hypnotized_stacks_would_be_affected() {
    let r = ruleset();
    // The defender's only stack fights for the attacker, whose hero has the mass Slow and keeps
    // `resistance` of every hostile spell off the stacks it controls.
    let start = |resistance: u32| {
        let mut hero = adept(&r, &["sloth"], 3);
        hero.effects
            .push(h3_contracts::BattleEffect::MagicResistance {
                rate: Rate::bp(resistance),
            });
        let mut s = arena(
            &r,
            [Some(hero), None],
            &[("fixed", 5, 2, 5)],
            &[("fixed", 5, 9, 5)],
            1,
        );
        give(&mut s, &r, (1, "hypnotize"), 1);
        s
    };
    // The spell would affect the hypnotized stack, so it may be cast; the cast is paid for and
    // reaches nobody, the mass version passing over that stack.
    let mut s = start(0);
    assert_eq!(
        targets(&s, &r, BattleSide::Attacker, "sloth"),
        [CastTarget::None]
    );
    let events = act(&mut s, &r, cast(&r, "sloth", CastTarget::None)).unwrap();
    let kinds: Vec<EventKind> = events.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        [EventKind::SpellCast {
            side: BattleSide::Attacker,
            spell: spell(&r, "sloth"),
            target: CastTarget::None,
            second: CastTarget::None,
        }]
    );
    assert_eq!(on(&s, &r, 1), ["hypnotize"]);
    let hero = s.hero(BattleSide::Attacker).unwrap();
    assert_eq!((hero.mana, hero.casts), (196, 1));
    // The stack counts with the chance the cast has on it: when the hero that controls it
    // resists all of the spell, nobody would be affected and the cast is refused.
    let mut s = start(10_000);
    assert_eq!(targets(&s, &r, BattleSide::Attacker, "sloth"), []);
    let before = s.clone();
    assert_eq!(
        act(&mut s, &r, cast(&r, "sloth", CastTarget::None)),
        Err(CommandError::InvalidSpellTarget)
    );
    assert_eq!(s, before);
}

// covers: BAT-MAG-026
#[test]
fn the_controllers_hero_resists_spells_on_a_hypnotized_stack() {
    let r = ruleset();
    let mut hero = adept(&r, &["bolt"], 1);
    hero.effects
        .push(h3_contracts::BattleEffect::MagicResistance {
            rate: Rate::bp(10_000),
        });
    let mut s = arena(
        &r,
        [Some(hero), None],
        &[("fixed", 5, 2, 5)],
        &[("fixed", 5, 9, 5), ("fixed", 5, 12, 5)],
        1,
    );
    assert_eq!(
        targets(&s, &r, BattleSide::Attacker, "bolt"),
        [stack(1), stack(2)]
    );
    // Hypnotized, it is still the defender's stack to the side tests, so the attacker's bolt
    // may be aimed at it; but its controller's hero resists all of it, so it is no target.
    give(&mut s, &r, (1, "hypnotize"), 1);
    assert_eq!(targets(&s, &r, BattleSide::Attacker, "bolt"), [stack(2)]);
}

// covers: BAT-MAG-025
#[test]
fn good_morale_gives_a_berserk_stack_another_turn() {
    let r = ruleset_with("t:faithful", |b| {
        b.morale_dice = 255;
        b.good_morale_chances = vec![255, 255, 255];
    });
    let good = |events: &[Event]| {
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::GoodMorale { .. }))
            .count()
    };
    // Still berserk after walking, its extra turn is automatic too: two walks.
    let mut s = arena(
        &r,
        [None, None],
        &[("slow", 5, 2, 5)],
        &[("fixed", 5, 12, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    s.stacks.as_mut_slice()[0].morale = 1;
    let events = berserk_now(&mut s, &r);
    assert_eq!(good(&events), 1);
    assert_eq!(s.stacks()[0].hex, at(&r, 6, 5));
    assert!(s.stacks()[0].flags.contains(StackFlags::ACTED));
    // After its attack Berserk is over: the extra turn is its side's to command.
    let mut s = arena(
        &r,
        [None, None],
        &[("fixed", 5, 5, 5)],
        &[("fixed", 5, 6, 5)],
        1,
    );
    give(&mut s, &r, (0, "berserk"), 1);
    s.stacks.as_mut_slice()[0].morale = 1;
    let events = berserk_now(&mut s, &r);
    assert_eq!(good(&events), 1);
    assert_eq!(s.active(), Some(StackId(0)));
    assert!(!has(&s, 0, Status::BERSERK));
    assert!(!s.stacks()[0].flags.contains(StackFlags::ACTED));
}

// covers: BAT-MAG-026, BAT-SIE-025
#[test]
fn a_hypnotized_stack_takes_its_controller_s_morale_and_luck() {
    // Batch 2g HM (the original's 0x469750 reads the record's controller): Red's hero gives its
    // stacks morale +2 and luck +1; Blue's stack, hypnotized by Red, has Red's values while the
    // effect lasts and its own again when it ends.
    use h3_content::Affects;
    use h3_contracts::BattleEffect;
    let r = ruleset_with("t:faithful", |b| {
        b.good_morale_chances = vec![1, 2, 3];
        b.bad_morale_chances = vec![2, 4, 6];
        b.good_luck_chances = vec![1, 2, 3];
    });
    let mut red = hero(&r);
    red.effects = vec![
        BattleEffect::Morale {
            amount: 2,
            affects: Affects::Own,
            source: h3_contracts::EffectSource::Temporary,
        },
        BattleEffect::Luck {
            amount: 1,
            affects: Affects::Own,
            source: h3_contracts::EffectSource::Temporary,
        },
    ];
    let setup = h3_contracts::BattleSetup {
        heroes: [Some(red), None],
        ..setup(&r, &[(0, "fixed", 5)], &[(0, "slow", 5)])
    };
    let mut s = BattleState::new(&r, &setup, 1).unwrap();
    let values = |s: &BattleState, id: usize| (s.stacks()[id].morale, s.stacks()[id].luck);
    let (own, reds) = (values(&s, 1), values(&s, 0));
    assert_ne!(own, reds);
    let spell_id = spell(&r, "hypnotize");
    let cast = TimedCast {
        id: spell_id,
        spell: r.spell(spell_id).unwrap(),
        mastery: 1,
        rounds: 1,
        own: crate::magic::SpellBonus::default(),
    };
    crate::effects::apply(&mut s, &r, cast, StackId(1), &mut Vec::<Event>::new());
    assert_eq!(values(&s, 1), reds);
    // The effect ends when the next round starts: its owner's values again.
    let round = s.round();
    while s.round() == round {
        act(&mut s, &r, Command::Defend).unwrap();
    }
    assert!(!s.stacks()[1].spells.status.contains(Status::HYPNOTIZED));
    assert_eq!(values(&s, 1), own);
}
