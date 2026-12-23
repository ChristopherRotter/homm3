//! Tests of the battle with no human side decided at its start (GAM-BAT-018, `AI-QUIRK-7`; E31's
//! quick battle): when it is and when not, the simulated combat's result with its draws, what it tells,
//! each kind of battle on the map with each side winning, and what the outcome does to the
//! heroes. A siege's are the town module's (`town::tests::siege`'s `quick`).

use h3_adventure::{AdventureEvent, AdventureEventKind, Holds, ObjectSetup, Viewers};
use h3_battle::estimate::{EstimateHero, Ground, Side, run, side};
use h3_content::{HeroEffect, SecondarySkillDef, SkillId, SpellDef, SpellId};
use h3_contracts::{BattleHero, BattleResult, BattleSide, FortLevel};
use h3_heroes::{ArtifactInstance, HeroChange, wearing};
use h3_kernel::arith::{SINGLE_BITS, X87};
use h3_kernel::{Rng, StreamId};
use proptest::prelude::*;

use super::aftermath::{equipped, necromancer, raised};
use super::banks::bank_rules_on;
use super::battles::{attack, three_players};
use super::decisions::{ACCEPT, BLUE, GOLD, RED, move_hero, play};
use super::events::event_at;
use super::garrisons::garrison;
use super::jumps::monolith;
use super::mines::mine;
use super::monsters::{gogs, gogs_in, guarded_pile, object};
use super::rewards::{AT, HERO, reward_at};
use super::*;
use crate::town::pool::HeroStatus;

const BLUE_HERO: HeroId = HeroId::new(1);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// The core pack with Fight Values (the simulation's worth of a creature) and AI values for the
/// imp and the gog, an Eagle Eye skill `t:hawk` (levels 2, 3 and 4 at its masteries) and a second
/// combat spell `t:zap` of level 2 after the others.
fn quick_pack() -> ContentPack {
    let mut pack = core_pack(false);
    for (creature, value) in pack.creatures.iter_mut().zip([50, 100]) {
        creature.info.ai_value = value;
        creature.info.fight_value = value;
    }
    pack.skills.push(SecondarySkillDef {
        key: key("t:hawk"),
        name: "Hawk".into(),
        levels: [2, 3, 4].map(|max_level| vec![HeroEffect::EagleEye { bp: 1, max_level }]),
    });
    let zap = SpellDef {
        key: key("t:zap"),
        level: 2,
        ..pack.spells[0].clone()
    };
    pack.spells.push(zap);
    pack
}

/// The rules of [`quick_pack`] with armies of seven slots and the banks, under `profile`.
fn rules_on(profile: &str) -> GameRuleset {
    let core = Ruleset::compile(&[quick_pack()], profile).unwrap();
    bank_rules_on(core, |battle| {
        let zap = BattleSpellDef {
            key: key("t:zap"),
            ..battle.spells[0].clone()
        };
        battle.spells.push(zap);
    })
}

/// [`rules_on`] with AI-QUIRK-7 on.
fn quick_rules() -> GameRuleset {
    rules_on("t:quick")
}

/// `count` of `creature` in `slot`.
const fn stack(slot: u8, creature: CreatureTypeId, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature,
        count,
    }
}

/// `setup` with every player a computer.
fn computers(mut setup: GameSetup) -> GameSetup {
    for player in &mut setup.players {
        player.human = false;
    }
    setup
}

/// Red's hero's attack on blue's by `setup`'s armies at `seed`: the game before, after, and the
/// events but the steps' and the days without a town.
fn duel(
    rules: &GameRuleset,
    setup: &GameSetup,
    seed: u64,
) -> (GameState, GameState, Vec<GameEvent>) {
    let before = GameState::new(rules, setup, seed).unwrap();
    let mut after = before.clone();
    let events = play(&mut after, rules, RED, attack()).unwrap();
    (before, after, undated(events))
}

/// The end `events` tell.
fn result(events: &[GameEvent]) -> BattleResult {
    let ended = events.iter().find_map(|e| match e {
        GameEvent::BattleEnded { result, .. } => Some(*result),
        _ => None,
    });
    ended.unwrap()
}

/// The change told of `hero`.
fn changes(events: &[GameEvent], of: HeroId) -> Vec<HeroChange> {
    let change = |e: &GameEvent| match *e {
        GameEvent::HeroChanged { hero, change, .. } if hero == of => Some(change),
        _ => None,
    };
    events.iter().filter_map(change).collect()
}

/// What the battle's stream decides from `before` for red's hero's attack on blue's: the two
/// sides as simulated, the winner by the strengths left and whether the beaten hero retreats
/// (no rule of the module read: the estimate and the draws as the original's `ai_quick_battle`).
fn simulated(before: &GameState, rules: &GameRuleset) -> ([Side; 2], BattleResult) {
    let seed = before.stream(RED).next_u64();
    let mut rng = Rng::for_stream(seed, StreamId::BATTLE);
    let factors =
        [(); 2].map(|()| X87::ratio(rng.range_inclusive(75, 125), 100, SINGLE_BITS).unwrap());
    let heroes: [BattleHero; 2] =
        [HERO, BLUE_HERO].map(|hero| before.battle_hero(rules, hero).unwrap());
    let reads = heroes
        .each_ref()
        .map(|hero| EstimateHero { hero, spells: &[] });
    let armies = [HERO, BLUE_HERO].map(|hero| before.adventure().hero(hero).unwrap().army.clone());
    let ground = Ground {
        battlefield: None,
        no_casting: false,
    };
    let [mut a, mut d] = [0, 1].map(|i| {
        let heroes = (Some(reads[i]), Some(reads[1 - i]));
        let fort = FortLevel::None;
        side(rules.battle(), &armies[i], factors[i], heroes, fort, ground)
    });
    run(rules.battle(), &mut a, &mut d);
    // Both beaten at once: the original calls it the defender's win, whose hero then leaves the
    // game with the attacker's, no retreat drawn (0x426FCD).
    let winner = match (a.strength() > 0, d.strength() > 0) {
        (true, _) => BattleSide::Attacker,
        (false, true) => BattleSide::Defender,
        (false, false) => return ([a, d], BattleResult::Draw),
    };
    let result = if rng.range_inclusive(0, 99) < 60 {
        BattleResult::Retreat(winner.opponent())
    } else {
        BattleResult::Victory(winner)
    };
    ([a, d], result)
}

// covers: GAM-BAT-018, GAM-BAT-002, GAM-BAT-003, TWN-SET-005
#[test]
fn a_battle_with_no_human_side_is_decided_by_the_simulation_at_its_start() {
    let rules = quick_rules();
    let both = Viewers::NONE.with(RED).with(BLUE);
    let mut seen = Vec::new();
    for seed in 0..40 {
        let (before, after, events) = duel(&rules, &computers(three_players()), seed);
        let (sides, expected) = simulated(&before, &rules);
        // No battle is left to anybody; red's stream gave the battle's seed alone.
        assert_eq!((after.battle(RED), after.battle(BLUE)), (None, None));
        let mut stream = before.stream(RED);
        stream.next_u64();
        assert_eq!(after.stream(RED), stream);
        assert_eq!(after.stream(BLUE), before.stream(BLUE));
        // Told as the battle's start, hidden, and its end, no event of a battle between.
        let start = events
            .iter()
            .position(|e| matches!(e, GameEvent::BattleStarted { .. }))
            .unwrap();
        let heroes = [Some(HERO), Some(BLUE_HERO)];
        assert_eq!(
            events[start..start + 2],
            [
                GameEvent::BattleStarted {
                    heroes,
                    tile: Pos::new(2, 2, 0),
                    hidden: true,
                    seen_by: both,
                },
                GameEvent::BattleEnded {
                    heroes,
                    result: expected,
                    seen_by: both,
                },
            ]
        );
        assert!(!events.iter().any(|e| matches!(e, GameEvent::Battle { .. })));
        // The winner keeps what the simulation left it, the loser leaves the game, its type free
        // whether it retreated or not.
        let ids = [HERO, BLUE_HERO];
        let army = |game: &GameState, id| game.adventure().hero(id).map(|h| h.army.clone());
        seen.push(expected);
        let Some(winner) = expected.winner() else {
            assert_eq!(ids.map(|id| army(&after, id)), [None, None]);
            continue;
        };
        let (won, lost) = (ids[winner.index()], ids[winner.opponent().index()]);
        let started = army(&before, won).unwrap();
        let left = sides[winner.index()].survivors(&started);
        assert!(!left.is_empty());
        assert_eq!(army(&after, won), Some(left));
        assert_eq!(army(&after, lost), None);
        let of_type = after.hero(lost).unwrap().hero_type;
        assert_eq!(after.pool().status(of_type), Some(HeroStatus::Free));
        // The loser's whole army's hit points as experience, 500 more for a hero that did not
        // retreat.
        let hit_points =
            |s: &ArmyStack| s.count * rules.battle().creature(s.creature).unwrap().hit_points;
        let beaten: u32 = army(&before, lost).unwrap().iter().map(hit_points).sum();
        let defeated = matches!(expected, BattleResult::Victory(_));
        let gained = beaten + if defeated { 500 } else { 0 };
        assert_eq!(changes(&events, won), [HeroChange::GainExperience(gained)]);
    }
    // Each side won, over heroes that retreated and heroes that did not, and nobody did.
    assert!(seen.contains(&BattleResult::Draw), "{seen:?}");
    for side in BattleSide::BOTH {
        assert!(seen.contains(&BattleResult::Victory(side)), "{seen:?}");
        assert!(seen.contains(&BattleResult::Retreat(side)), "{seen:?}");
    }
}

// covers: GAM-BAT-018, GAM-BAT-016
#[test]
fn a_battle_with_a_human_side_or_without_the_quirk_is_fought() {
    let fought = |profile: &str, human: [bool; 2]| {
        let mut setup = three_players();
        setup.players[0].human = human[0];
        setup.players[1].human = human[1];
        let (_, after, events) = duel(&rules_on(profile), &setup, 5);
        let hidden = events.iter().find_map(|e| match e {
            GameEvent::BattleStarted { hidden, .. } => Some(*hidden),
            _ => None,
        });
        let open = after.battle(RED).is_some();
        let ended = events
            .iter()
            .any(|e| matches!(e, GameEvent::BattleEnded { .. }));
        assert_eq!(open, !ended);
        (open, hidden.unwrap())
    };
    for human in [[true, false], [false, true], [true, true]] {
        assert_eq!(fought("t:quick", human), (true, false), "{human:?}");
    }
    assert_eq!(fought("t:quick", [false, false]), (false, true));
    assert_eq!(fought("t:faithful", [false, false]), (true, true));
}

/// A creature without a Fight Value is worth nothing to the simulation: neither side has a
/// strength, so nobody wins and both heroes leave the game, as when both armies are beaten at once.
// covers: GAM-BAT-018, GAM-BAT-003
#[test]
fn a_quick_battle_nobody_wins_takes_both_heroes() {
    let worthless = Ruleset::compile(&[core_pack(false)], "t:quick").unwrap();
    let rules = bank_rules_on(worthless, |_| {});
    let (_, after, events) = duel(&rules, &computers(three_players()), 5);
    assert_eq!(result(&events), BattleResult::Draw);
    for hero in [HERO, BLUE_HERO] {
        assert_eq!(after.adventure().hero(hero), None);
        assert_eq!(changes(&events, hero), []);
    }
}

/// [`duel`] from the first seed that ends it by `wanted`.
fn duel_ending(
    rules: &GameRuleset,
    setup: &GameSetup,
    wanted: BattleResult,
) -> (GameState, GameState, Vec<GameEvent>) {
    (0..200)
        .map(|seed| duel(rules, setup, seed))
        .find(|(_, _, events)| result(events) == wanted)
        .unwrap()
}

/// `setup` with green's hero beside its players (so no loss ends the game) and red's army `red`.
fn strong(mut setup: GameSetup, red: Vec<ArmyStack>) -> GameSetup {
    let three = three_players();
    setup.players = three.players;
    setup.heroes.extend(three.heroes.into_iter().skip(2));
    setup.heroes[0].army = HeroArmy::Custom(red);
    computers(setup)
}

/// The rule of a fought battle holds for who gets a beaten hero's artifacts (GAM-BAT-004): the
/// winner, unless the beaten hero retreated. A hero's war machines come through.
// covers: GAM-BAT-018, GAM-BAT-004
#[test]
fn a_defeated_hero_s_artifacts_go_to_the_winner_and_a_retreated_one_keeps_them() {
    let rules = quick_rules();
    let setup = strong(equipped(&rules), vec![stack(1, IMP, 500)]);
    let held = |game: &GameState, hero| {
        let details = game.hero(hero).unwrap();
        let worn = details.worn.iter().flatten().count();
        (worn, details.backpack.len())
    };
    let beaten = BattleSide::Defender;
    let (before, after, _) = duel_ending(&rules, &setup, BattleResult::Retreat(beaten));
    assert_eq!(held(&after, BLUE_HERO), held(&before, BLUE_HERO));
    assert_eq!(held(&after, HERO), held(&before, HERO));
    let (before, after, _) =
        duel_ending(&rules, &setup, BattleResult::Victory(BattleSide::Attacker));
    let count = |(worn, pack): (usize, usize)| worn + pack;
    // Two rings, a scroll and a charm move; the book and the cart's artifact are never captured.
    assert_eq!(count(held(&after, HERO)), count(held(&before, HERO)) + 4);
    assert_eq!(count(held(&after, BLUE_HERO)), 2);
    let cart = rules.core().artifact_by_key("t:cart_art").unwrap();
    let worn = &after.hero(HERO).unwrap().worn;
    assert!(worn.iter().flatten().any(|a| a.artifact == cart));
}

// covers: GAM-BAT-018, GAM-BAT-006
#[test]
fn a_quick_battle_s_necromancy_raises_one_creature() {
    let rules = quick_rules();
    let setup = strong(necromancer(&rules, 3, 0, false), vec![stack(1, IMP, 500)]);
    let (_, after, events) = duel(&rules, &setup, 5);
    // 70 % of the beaten army would be more; the original counts it after clearing it.
    assert_eq!(raised(&events), [(RED, HERO, IMP, 1)]);
    assert!(after.adventure().hero(HERO).is_some());
}

// covers: GAM-BAT-018, GAM-BAT-007, HER-SPL-006
#[test]
fn a_quick_battle_s_eagle_eye_learns_the_lowest_spell_the_beaten_hero_has() {
    let rules = quick_rules();
    let core = rules.core();
    let [gust, zap] = ["t:gust", "t:zap"].map(|k| core.spell_by_key(k).unwrap());
    let book: ArtifactInstance = core.artifact_by_key("t:book").unwrap().into();
    let hawk = core.skill_by_key("t:hawk").unwrap();
    // Red's hero with `skills`, a book with `red`, and blue's a book with both combat spells.
    let learned = |skills: Vec<(SkillId, u8)>, book_worn: bool, red: Vec<SpellId>| {
        let details = |skills, spells, worn: &[ArtifactInstance]| HeroDetailsSetup {
            skills: Some(skills),
            spells: Some(spells),
            artifacts: Some(HeroArtifactsSetup {
                worn: wearing(core, worn),
                backpack: vec![],
            }),
            ..HeroDetailsSetup::default()
        };
        let mut setup = strong(setup(), vec![stack(1, IMP, 5000)]);
        let worn = if book_worn { vec![book] } else { vec![] };
        setup.heroes[0].details = details(skills, red, &worn);
        setup.heroes[1].details = details(vec![], vec![gust, zap], &[book]);
        let (_, _, events) = duel(&rules, &setup, 5);
        assert_eq!(result(&events).winner(), Some(BattleSide::Attacker));
        let learns = |c: &HeroChange| matches!(c, HeroChange::LearnSpell(_));
        let mut told = changes(&events, HERO);
        told.retain(learns);
        told
    };
    let basic = vec![(hawk, 1)];
    // No chance is drawn (the skill's is 0.01 %) and one spell is learned: the first it lacks.
    let learn = HeroChange::LearnSpell;
    assert_eq!(learned(basic.clone(), true, vec![]), [learn(gust)]);
    assert_eq!(learned(basic.clone(), true, vec![gust]), [learn(zap)]);
    // None with both, without a book, or without the skill.
    assert_eq!(learned(basic.clone(), true, vec![gust, zap]), []);
    assert_eq!(learned(basic, false, vec![]), []);
    assert_eq!(learned(vec![], true, vec![]), []);
}

/// Red's gold in `state` (its computer starts with less than a human).
fn gold(state: &GameState) -> u32 {
    state.treasury(RED).unwrap()[usize::from(GOLD.raw())]
}

/// Red's computer hero with `imps` imps visiting `object` (its question, if any, accepted): the
/// game after with the gold red gained, and the events, no battle left open.
fn visiting(
    rules: &GameRuleset,
    imps: u32,
    object: ObjectSetup,
) -> (GameState, u32, Vec<GameEvent>) {
    let at = object.anchor;
    let mut setup = strong(setup(), vec![stack(1, IMP, imps)]);
    setup.map.objects = vec![object];
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    let before = gold(&state);
    let mut events = play(&mut state, rules, RED, move_hero(0, &[at])).unwrap();
    if state.decision(RED).is_some() {
        events.extend(play(&mut state, rules, RED, ACCEPT).unwrap());
    }
    let told = |f: fn(&GameEvent) -> bool| events.iter().filter(|e| f(e)).count();
    assert_eq!(told(|e| matches!(e, GameEvent::BattleStarted { .. })), 1);
    assert_eq!(told(|e| matches!(e, GameEvent::BattleEnded { .. })), 1);
    assert!(state.battle(RED).is_none() && state.unowned_battle().is_none());
    let gained = gold(&state) - before;
    (state, gained, events)
}

/// The creatures of `army`.
fn creatures(army: &[ArmyStack]) -> u32 {
    army.iter().map(|s| s.count).sum()
}

// covers: GAM-BAT-018, ADV-MON-009, ADV-MON-010, ADV-MON-011
#[test]
fn a_computer_s_battle_with_a_monster_is_decided_at_once() {
    let rules = quick_rules();
    let monster = |count| object(&rules, "t:monster", AT, gogs(count, 4));
    // Won: the monster gone, its treasure taken.
    let (state, gained, events) = visiting(&rules, 300, monster(12));
    assert_eq!(result(&events), BattleResult::Victory(BattleSide::Attacker));
    assert!(state.adventure().is_removed(0));
    assert_eq!(gained, 100);
    let left = &state.adventure().hero(HERO).unwrap().army;
    assert!((1..=300).contains(&creatures(left)));
    // Lost: a hero alone never retreats; the monster keeps the count the simulation left it, all
    // of them against an army too weak to kill one.
    let mut left = Vec::new();
    for imps in [9, 30, 60, 90] {
        let (state, _, events) = visiting(&rules, imps, monster(40));
        if result(&events) == BattleResult::Victory(BattleSide::Defender) {
            assert_eq!(state.adventure().hero(HERO), None);
            assert!(!state.adventure().is_removed(0));
            left.push(state.adventure().monster_count(0).unwrap());
        }
    }
    assert_eq!(left[0], 40);
    assert!(left.iter().all(|left| (1..=40).contains(left)), "{left:?}");
    assert!(left.iter().any(|&left| left < 40), "{left:?}");
}

// covers: GAM-BAT-018, ADV-PIK-004, ADV-BNK-004, ADV-OBJ-007
#[test]
fn a_computer_s_battle_with_guards_or_a_bank_goes_on_with_its_visit() {
    let rules = quick_rules();
    let pile = |question| guarded_pile(&rules, AT, vec![gogs_in(0, 40)], question);
    for question in [false, true] {
        let (state, gained, _) = visiting(&rules, 900, pile(question));
        assert!(state.adventure().is_removed(0));
        assert_eq!(gained, 500);
        let (state, gained, _) = visiting(&rules, 9, pile(question));
        assert_eq!(state.adventure().hero(HERO), None);
        let left = state.adventure().guards_left(0);
        assert!((1..=40).contains(&creatures(left)), "{left:?}");
        assert_eq!(gained, 0);
    }
    // A bank: its gold and its creatures, or the guards the simulation left.
    let bank = || reward_at(&rules, "t:utopia", Holds::Nothing);
    let (state, gained, _) = visiting(&rules, 900, bank());
    assert!(state.adventure().is_emptied(0));
    assert_eq!(gained, 500);
    let army = &state.adventure().hero(HERO).unwrap().army;
    assert!(army.iter().any(|s| (s.creature, s.count) == (GOG, 2)));
    let (state, _, _) = visiting(&rules, 2, bank());
    assert_eq!(state.adventure().hero(HERO), None);
    assert!(!state.adventure().is_emptied(0));
    let left = creatures(state.adventure().guards_left(0));
    assert!((1..=10).contains(&left), "{left}");
    // An event's guards: its record after them.
    let event = event_at(&rules, AT, (0b01, true, true), true);
    assert_eq!(visiting(&rules, 900, event).1, 300);
}

// covers: GAM-BAT-018, ADV-GAR-002, ADV-GAR-005, ADV-MIN-002
#[test]
fn a_computer_s_battle_for_a_garrison_or_a_mine_captures_it() {
    let rules = quick_rules();
    for owner in [None, Some(BLUE)] {
        for kind in ["t:garrison", "t:anti_garrison"] {
            let held = || garrison(&rules, kind, AT, owner, vec![stack(1, IMP, 40)]);
            let (state, _, _) = visiting(&rules, 900, held());
            assert_eq!(state.adventure().owner(0), Some(RED));
            assert_eq!(state.adventure().garrison_army(0), []);
            let (state, _, _) = visiting(&rules, 9, held());
            assert_eq!(state.adventure().owner(0), owner);
            let left = creatures(state.adventure().garrison_army(0));
            assert!((1..=40).contains(&left), "{left}");
        }
    }
    // An abandoned mine's own guards, three to five gogs, behind its question.
    let abandoned = || mine(&rules, "t:abandoned", AT, None);
    let (state, _, _) = visiting(&rules, 900, abandoned());
    assert_eq!(state.adventure().owner(0), Some(RED));
    let (state, _, _) = visiting(&rules, 1, abandoned());
    assert_eq!(state.adventure().owner(0), None);
    let left = creatures(&state.adventure().mine_guards(rules.adventure(), 0));
    assert!((1..=5).contains(&left), "{left}");
}

/// The level-ups of the winner open after a quick battle as after any.
// covers: GAM-BAT-018, GAM-DEC-007
#[test]
fn a_quick_battle_s_levels_open_before_the_visit_goes_on() {
    let rules = quick_rules();
    let mut setup = strong(setup(), vec![stack(1, IMP, 900)]);
    setup.heroes[0].details.experience = Some(999);
    setup.map.objects = vec![reward_at(&rules, "t:utopia", Holds::Nothing)];
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
    play(&mut state, &rules, RED, ACCEPT).unwrap();
    // The battle is over, the bank's reward waits for the level's skill.
    assert!(state.battle(RED).is_none() && state.has_decision(RED));
    assert!(!state.adventure().is_emptied(0));
    let answer = default_answer(&state, &rules, RED).unwrap();
    play(&mut state, &rules, RED, GameCommand::Answer(answer)).unwrap();
    assert!(state.adventure().is_emptied(0));
}

/// A hero that a jump's exit shows is told before the quick battle that may take it off the map in
/// the same command: the jump explores its tile with no event, so a viewer that never saw the hero
/// would be told of its removal alone.
// covers: GAM-BAT-018, ADV-FOG-004, ADV-TEL-007
#[test]
fn a_hero_a_jump_shows_is_told_before_its_quick_battle() {
    let rules = quick_rules();
    let red = Viewers::NONE.with(RED);
    // Blue's hero on the exit out of red's sight, then in it, against a strong and a weak red.
    for (exit, imps) in [(13, 300), (13, 1), (2, 300)].map(|(x, imps)| (Pos::new(x, 1, 0), imps)) {
        let mut setup = strong(setup(), vec![stack(1, IMP, imps)]);
        setup.map.width = 14;
        setup.map.height = 4;
        setup.map.tiles = vec![setup.map.tiles[0]; 56];
        setup.map.objects = [("t:entrance", AT), ("t:exit", exit)]
            .map(|(k, at)| monolith(&rules, k, at))
            .into();
        setup.heroes[1].pos = exit;
        let mut state = GameState::new(&rules, &setup, 7).unwrap();
        let known = state.adventure().is_explored(RED, exit);
        assert_eq!(known, exit.x == 2);
        let events = play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
        let sighted: Vec<(usize, AdventureEvent)> = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match *e {
                GameEvent::Adventure(event) => Some((i, event)),
                _ => None,
            })
            .filter(|(_, e)| matches!(e.kind, AdventureEventKind::HeroSighted { .. }))
            .filter(|(_, e)| e.seen_by.contains(RED))
            .collect();
        let started = events
            .iter()
            .position(|e| matches!(e, GameEvent::BattleStarted { .. }))
            .unwrap();
        if known {
            assert_eq!(sighted, []);
        } else {
            let told = AdventureEvent {
                kind: AdventureEventKind::HeroSighted {
                    hero: BLUE_HERO,
                    hero_type: state.hero(BLUE_HERO).map(|details| details.hero_type),
                    owner: BLUE,
                    pos: exit,
                    boat: None,
                    facing: 2,
                },
                seen_by: red,
            };
            assert_eq!(sighted, [(started - 1, told)]);
        }
        // Beaten, blue's hero leaves the map after it, told to red too, and red's arrives; else it
        // stays, in red's sight.
        let gone = events.iter().position(|e| {
            matches!(e, GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroRemoved { hero: BLUE_HERO, .. },
                seen_by,
            }) if seen_by.contains(RED))
        });
        assert_eq!(gone.is_some_and(|gone| gone > started), imps > 1);
        assert_eq!(state.adventure().hero(BLUE_HERO).is_none(), imps > 1);
        let arrived = state.adventure().hero(HERO).map(|hero| hero.pos);
        assert_eq!(arrived, (imps > 1).then_some(exit));
        let seen = observe(&state, &rules, Viewer::Player(RED))
            .adventure
            .heroes;
        assert_eq!(seen.iter().any(|h| h.id == BLUE_HERO), imps == 1);
    }
}

/// An army of one to seven stacks of up to 300 imps or gogs.
fn armies() -> impl Strategy<Value = Vec<ArmyStack>> {
    let slot = prop::option::of((prop::bool::ANY, 1..=300_u32));
    prop::collection::vec(slot, 7)
        .prop_map(|slots| {
            let stacks = (0_u8..).zip(slots);
            stacks
                .filter_map(|(slot, held)| {
                    let (gog, count) = held?;
                    Some(stack(slot, if gog { GOG } else { IMP }, count))
                })
                .collect::<Vec<_>>()
        })
        .prop_filter("an army has a stack", |army| !army.is_empty())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// GAM-BAT-018 for any two armies: the same state, seed and command give the same game and
    /// events; one hero stays at most, its army no more in any slot than before; no battle is
    /// left, and every command listed after it is accepted.
    // covers: GAM-BAT-018
    #[test]
    fn a_quick_battle_is_deterministic_and_never_grows_an_army(
        red in armies(), blue in armies(), seed in any::<u64>()
    ) {
        let rules = quick_rules();
        let mut setup = computers(three_players());
        setup.heroes[0].army = HeroArmy::Custom(red);
        setup.heroes[1].army = HeroArmy::Custom(blue);
        let (before, after, events) = duel(&rules, &setup, seed);
        let (_, again, told) = duel(&rules, &setup, seed);
        prop_assert_eq!(after.state_hash(), again.state_hash());
        prop_assert_eq!(&events, &told);
        prop_assert!(after.battle(RED).is_none() && after.battle(BLUE).is_none());
        let left = |hero| after.adventure().hero(hero).map(|h| h.army.clone());
        let armies = [HERO, BLUE_HERO].map(|hero| (hero, left(hero)));
        let winner = result(&events).winner().map(BattleSide::index);
        for (i, (hero, army)) in armies.into_iter().enumerate() {
            prop_assert_eq!(army.is_some(), winner == Some(i));
            let Some(army) = army else { continue };
            prop_assert!(!army.is_empty());
            let started = &before.adventure().hero(hero).unwrap().army;
            for s in &army {
                let was = started.iter().find(|w| w.slot == s.slot).unwrap();
                prop_assert_eq!(was.creature, s.creature);
                prop_assert!((1..=was.count).contains(&s.count));
            }
        }
        for player in [RED, BLUE] {
            for command in legal_commands(&after, &rules, Actor::Player(player)) {
                let mut next = after.clone();
                prop_assert!(play(&mut next, &rules, player, command).is_ok());
            }
        }
    }
}
