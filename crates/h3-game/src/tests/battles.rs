//! Tests of battles through the game (E08 T19a): a visit of another player's hero opens a battle
//! both players own, with its setup from the map and the store of heroes and its seeds by the
//! profile; its commands go to the owner of the side to act; its events and observation to its
//! owners; its outcome's armies, removals and a surrender's gold apply when it ends.

use h3_adventure::{
    AdventureCommand, AdventureEvent, AdventureEventKind, ObjectTypeId, Offer, Viewers,
};
use h3_battle::{BattleState, Command, Event, EventKind, LegalCommands, Observation};
use h3_content::ResourceId;
use h3_contracts::{
    Army, BattleOutcome, BattleResult, BattleSetup, BattleSide, HeroOutcome, HeroSex,
};
use h3_heroes::HeroChange;
use h3_kernel::Rng;
use h3_kernel::rng::CrtRand;

use super::*;
use crate::town::pool::HeroStatus;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const GREEN: PlayerId = PlayerId::new(2);
const RED_HERO: HeroId = HeroId::new(0);
const BLUE_HERO: HeroId = HeroId::new(1);
const GOLD: ResourceId = ResourceId::from_raw(0);

/// Red's hero's attack on blue's hero at (2, 2) from (1, 1).
pub(super) fn attack() -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: RED_HERO,
        path: vec![Pos::new(1, 1, 0), Pos::new(2, 2, 0)],
    })
}

/// [`setup`] with a third player (green) and blue's tile on the coast; since E10 T4 each player
/// with a [`bystander`] (green's its only hero), so that the battle's loser and green stay in the
/// game (GAM-END-001).
pub(super) fn three_players() -> GameSetup {
    let mut setup = setup();
    setup.players.push(PlayerSetup {
        colour: 2,
        human: true,
        team: 2,
        start: Default::default(),
        bonus: None,
        handicap: Default::default(),
    });
    setup.map.tiles[10].coast = true;
    setup.heroes.extend([
        bystander(RED, Pos::new(3, 0, 0)),
        bystander(BLUE, Pos::new(0, 3, 0)),
        bystander(GREEN, Pos::new(3, 1, 0)),
    ]);
    setup
}

/// The rules with the profile `profile` (`t:faithful`, or `t:tile` with ADV-QUIRK-5).
fn rules_for(profile: &str) -> GameRuleset {
    let core = Arc::new(core_with(false, profile));
    let part = part(&core);
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// The battle's setup as GAM-BAT-001 builds it from `game` before the attack, the obstacles drawn
/// from `obstacles`: the heroes' armies and formations, their battle heroes (with their maximum
/// spell points and the sexes the setup gave) and war machines, blue's tile (on the coast: rock
/// and the shore), the owners' gold; since E08 T54 the game's difficulty, whether each owner
/// counts as human, the owners' colours (red 0, blue 1), the third picture (nothing around) and
/// no ground under red's hero.
fn expected_setup(game: &GameState, rules: &GameRuleset, obstacles: u64) -> BattleSetup {
    let core = rules.core();
    let side = |id: HeroId| {
        let on_map = game.adventure().hero(id).unwrap();
        let details = game.hero(id).unwrap();
        // E08 T115a: with the hero on the map's battle bonuses (none here).
        let bonuses = game.adventure().visit_marks(id).bonuses().battle();
        let mut hero = h3_heroes::derive_battle_hero(details, bonuses, core).unwrap();
        hero.magic.max_mana = h3_heroes::max_mana(details, core);
        hero.sex = game.hero_sex(id);
        let machines = h3_heroes::war_machines(details, core);
        (
            Army {
                stacks: on_map.army.clone(),
            },
            hero,
            machines,
        )
    };
    let ((attacker, red, red_machines), (defender, blue, blue_machines)) =
        (side(RED_HERO), side(BLUE_HERO));
    let mut setup = BattleSetup {
        attacker,
        defender,
        heroes: [Some(red), Some(blue)],
        terrain: Some(TerrainId::from_raw(1)),
        battlefield: Some(key("t:shore")),
        war_machines: [red_machines, blue_machines],
        formations: [Formation::Loose; 2],
        funds: [RED, BLUE].map(|player| game.treasury(player).unwrap()[usize::from(GOLD.raw())]),
        difficulty: game.adventure().difficulty(),
        human: [RED, BLUE].map(|player| game.human(player).unwrap()),
        background: Some(2),
        colours: [Some(0), Some(1)],
        ..BattleSetup::default()
    };
    // E31 T4c (GAM-BAT-015): a computer side's hero's retreat facts and its leave question.
    for (i, (player, hero)) in [(RED, RED_HERO), (BLUE, BLUE_HERO)].into_iter().enumerate() {
        if game.human(player) == Some(false) {
            let side = (player, player, hero);
            setup.retreat[i] = computer::retreat_facts(game, rules, side, None);
            setup.leave_question[i] = true;
        }
    }
    setup.obstacles =
        h3_battle::generate_setup_obstacles(rules.battle(), &setup, &mut Rng::from_seed(obstacles));
    setup
}

/// The game after red's attack, with the events and the state before it.
fn attacked(rules: &GameRuleset, seed: u64) -> (GameState, Vec<GameEvent>, GameState) {
    let mut game = GameState::new(rules, &three_players(), seed).unwrap();
    let before = game.clone();
    let mut events = Vec::new();
    apply(&mut game, rules, Actor::Player(RED), attack(), &mut events).unwrap();
    (game, moved(events), before)
}

/// The battle's legal commands for `side`.
fn legal(battle: &BattleState, rules: &GameRuleset, side: BattleSide) -> Vec<GameCommand> {
    let mut out = LegalCommands::new();
    h3_battle::legal_commands(battle, rules.battle(), side, &mut out);
    out.iter().map(|&c| GameCommand::Battle(c)).collect()
}

/// The owner of the side to act in `game`'s battle (red's), and that side.
fn to_act(game: &GameState) -> (PlayerId, BattleSide) {
    let battle = game.battle(RED).unwrap();
    let side = battle.state().side_to_act().unwrap();
    (battle.owners()[side.index()].unwrap(), side)
}

// covers: GAM-BAT-001, GAM-BAT-004
#[test]
fn a_visit_of_another_players_hero_opens_a_battle_both_own() {
    let rules = rules();
    let (game, events, before) = attacked(&rules, 5);
    // The battle's seed, then the obstacles' (strict: no ADV-QUIRK-5), from red's stream.
    let mut stream = before.stream(RED);
    let seed = stream.next_u64();
    let obstacles = stream.next_u64();
    assert_eq!(game.stream(RED), stream);
    assert_eq!(game.stream(BLUE), before.stream(BLUE));
    let setup = expected_setup(&before, &rules, obstacles);
    let mut started = Vec::new();
    let expected = BattleState::start(rules.battle(), &setup, seed, &mut started).unwrap();
    let battle = game.battle(RED).unwrap();
    assert_eq!(battle.state(), &expected);
    assert_eq!(game.battle(BLUE), Some(battle));
    assert_eq!(game.battle(GREEN), None);
    assert_eq!(battle.owners(), [Some(RED), Some(BLUE)]);
    assert_eq!(battle.heroes(), [Some(RED_HERO), Some(BLUE_HERO)]);
    assert_eq!(battle.tile(), Pos::new(2, 2, 0));
    assert_eq!(
        (
            battle.side_of(RED),
            battle.side_of(BLUE),
            battle.side_of(GREEN)
        ),
        (Some(BattleSide::Attacker), Some(BattleSide::Defender), None)
    );
    // Red's hero stays on (1, 1), the visit paid as a step: 1500 - 2 × 141.
    let red = game.adventure().hero(RED_HERO).unwrap();
    assert_eq!((red.pos, red.movement), (Pos::new(1, 1, 0), 1218));
    // The step, the start told to both owners, the battle's start's events by their visibility.
    let both = Viewers::NONE.with(RED).with(BLUE);
    let seen = |event: &Event| match event.visibility {
        h3_battle::Visibility::Public => both,
        h3_battle::Visibility::Side(BattleSide::Attacker) => Viewers::NONE.with(RED),
        h3_battle::Visibility::Side(BattleSide::Defender) => Viewers::NONE.with(BLUE),
    };
    let mut told = vec![GameEvent::BattleStarted {
        heroes: [Some(RED_HERO), Some(BLUE_HERO)],
        tile: Pos::new(2, 2, 0),
        hidden: false,
        seen_by: both,
    }];
    told.extend(started.iter().map(|&event| GameEvent::Battle {
        event,
        seen_by: seen(&event),
    }));
    assert!(matches!(events[0], GameEvent::Adventure(_)));
    assert_eq!(events[1..], told[..]);
    assert!(!started.is_empty());
    // The battle is in the hash, and a fork shares it.
    assert_ne!(game.state_hash(), before.state_hash());
    let fork = game.clone();
    assert_eq!(fork.state_hash(), game.state_hash());
}

// covers: GAM-BAT-001, GAM-DEC-001
#[test]
fn only_the_owner_of_the_side_to_act_commands_the_battle() {
    let rules = rules();
    let (game, _, _) = attacked(&rules, 5);
    let (owner, side) = to_act(&game);
    let waiting = if owner == RED { BLUE } else { RED };
    let battle = game.battle(RED).unwrap().state().clone();
    // The legal commands: the battle's for the owner to act, none for the other nor green.
    let listed = legal(&battle, &rules, side);
    assert!(!listed.is_empty());
    assert_eq!(legal_commands(&game, &rules, Actor::Player(owner)), listed);
    assert_eq!(legal_commands(&game, &rules, Actor::Player(waiting)), []);
    assert_eq!(legal_commands(&game, &rules, Actor::Player(GREEN)), []);
    // E08 T30: a battle has no default answer (the server lane's), nor has a player without one.
    assert_eq!(default_answer(&game, &rules, owner), None);
    assert_eq!(default_answer(&game, &rules, GREEN), None);
    // Red, whose turn runs, may neither move nor end its turn.
    assert_eq!(
        legal_moves(&game, &rules, Actor::Player(RED), RED_HERO),
        None
    );
    let rejected = |actor: PlayerId, command: GameCommand| {
        let mut probe = game.clone();
        let mut events = Vec::new();
        let result = apply(
            &mut probe,
            &rules,
            Actor::Player(actor),
            command,
            &mut events,
        );
        assert_eq!(probe, game);
        assert_eq!(probe.state_hash(), game.state_hash());
        assert!(events.is_empty());
        result.unwrap_err()
    };
    use GameCommandError as E;
    assert_eq!(rejected(RED, GameCommand::EndTurn), E::DecisionOpen);
    assert_eq!(rejected(RED, attack()), E::DecisionOpen);
    assert_eq!(
        rejected(owner, GameCommand::Answer(Answer::Offer(Consent::Accept))),
        E::BattleOpen
    );
    let any = listed[0].clone();
    assert_eq!(rejected(waiting, any.clone()), E::NotYourSide);
    assert_eq!(rejected(GREEN, any.clone()), E::NoBattle);
    assert_eq!(
        rejected(PlayerId::new(5), any.clone()),
        E::UnknownPlayer(PlayerId::new(5))
    );
    assert_eq!(
        rejected(owner, GameCommand::Battle(Command::EndTactics)),
        E::Battle(
            h3_battle::validate(&battle, rules.battle(), side, Command::EndTactics).unwrap_err()
        )
    );
    // Every listed command applies, in the owner's turn or not.
    for command in &listed {
        let mut probe = game.clone();
        apply(
            &mut probe,
            &rules,
            Actor::Player(owner),
            command.clone(),
            &mut NoopSink,
        )
        .unwrap();
        assert_ne!(probe, game);
    }
}

// covers: GAM-BAT-001
#[test]
fn each_owner_sees_its_side_and_no_one_else_the_battle() {
    let rules = rules();
    let (game, events, _) = attacked(&rules, 5);
    // Each owner's world keeps its side's battle; green's none (no side of it).
    world::holds(&game, &rules);
    assert!(
        game.world(&rules, GREEN, world::WORLD_SEED)
            .battle(RED)
            .is_none()
    );
    assert!(
        game.world(&rules, BLUE, world::WORLD_SEED)
            .battle(BLUE)
            .is_some()
    );
    let battle = game.battle(RED).unwrap();
    let view = |player| observe(&game, &rules, Viewer::Player(player)).battle;
    let side = |side| Some(h3_battle::observe(battle.state(), rules.battle(), side));
    assert_eq!(view(RED), side(BattleSide::Attacker));
    assert_eq!(view(BLUE), side(BattleSide::Defender));
    assert_eq!(view(GREEN), None::<Observation>);
    // The events: each owner its own, green nothing of the battle.
    for event in &events[1..] {
        assert_eq!(project(event, Viewer::Player(GREEN)), None);
        for player in [RED, BLUE] {
            let projected = project(event, Viewer::Player(player));
            let seen_by = match *event {
                GameEvent::BattleStarted { seen_by, .. }
                | GameEvent::Battle { seen_by, .. }
                | GameEvent::BattleEnded { seen_by, .. } => seen_by,
                _ => panic!("{event:?} is no battle event"),
            };
            assert_eq!(projected.is_some(), seen_by.contains(player));
            if let Some(
                GameEvent::Battle { seen_by, .. } | GameEvent::BattleStarted { seen_by, .. },
            ) = projected
            {
                assert_eq!(seen_by, Viewers::NONE.with(player));
            }
        }
    }
    let ended = GameEvent::BattleEnded {
        heroes: [Some(RED_HERO), Some(BLUE_HERO)],
        result: BattleResult::Draw,
        seen_by: Viewers::NONE.with(RED).with(BLUE),
    };
    assert_eq!(
        project(&ended, Viewer::Player(BLUE)),
        Some(GameEvent::BattleEnded {
            heroes: [Some(RED_HERO), Some(BLUE_HERO)],
            result: BattleResult::Draw,
            seen_by: Viewers::NONE.with(BLUE),
        })
    );
    assert_eq!(project(&ended, Viewer::Player(GREEN)), None);
}

/// Plays `game`'s battle to its end, each owner to act picking its last legal command (an attack
/// where it can), and returns the events of the last command, checked against the battle's own
/// outcome of it.
// covers: GAM-SYS-003, GAM-SYS-002
#[test]
fn the_system_plays_a_players_side_as_its_own_commands() {
    let rules = rules();
    let (game, _, _) = attacked(&rules, 5);
    let (owner, side) = to_act(&game);
    let waiting = if owner == RED { BLUE } else { RED };
    let battle = game.battle(RED).unwrap().state().clone();
    let listed = legal(&battle, &rules, side);
    let for_side = |player, command| SystemCommand::Battle { player, command };
    // Every listed command of the owner's applies from the system as the owner's own.
    for command in &listed {
        let GameCommand::Battle(battle_command) = command else {
            panic!("{command:?} is no battle command")
        };
        let mut own = game.clone();
        let mut told = Vec::new();
        apply(
            &mut own,
            &rules,
            Actor::Player(owner),
            command.clone(),
            &mut told,
        )
        .unwrap();
        let mut by_system = game.clone();
        let events = system::system(&mut by_system, &rules, for_side(owner, *battle_command));
        assert_eq!(events, Ok(undated(told)));
        assert_eq!(by_system, own);
    }
    // Refused for the side not to act, a player without a battle, a stranger, the battle's own
    // refusal; the battle has no default answer, nor may the plain battle command (an unowned
    // side's) command an owned side.
    let mut probe = game.clone();
    let any = Command::Wait;
    use GameCommandError as E;
    let stranger = PlayerId::new(5);
    for (command, error) in [
        (for_side(waiting, any), E::NotYourSide),
        (for_side(GREEN, any), E::NoBattle),
        (for_side(stranger, any), E::UnknownPlayer(stranger)),
        (
            for_side(owner, Command::EndTactics),
            E::Battle(
                h3_battle::validate(&battle, rules.battle(), side, Command::EndTactics)
                    .unwrap_err(),
            ),
        ),
        (SystemCommand::Answer { player: owner }, E::BattleOpen),
        (SystemCommand::EndTurn { player: RED }, E::DecisionOpen),
    ] {
        assert_eq!(system::system(&mut probe, &rules, command), Err(error));
    }
    let plain = apply(
        &mut probe,
        &rules,
        Actor::System,
        GameCommand::Battle(any),
        &mut NoopSink,
    );
    assert_eq!(plain, Err(E::NoBattle));
}

/// GAM-END-010 (E24 M8 T10, MCL-Q152; the original's `network_player_left` 0x47A500): the system's
/// Retreat for the defending side of a colour handed over is taken whichever side acts, its hero
/// back in its owner's tavern; for a human's side, an attacker's or another command as ever.
// covers: GAM-END-010, GAM-SYS-003
#[test]
fn a_handed_over_defender_retreats_whichever_side_acts() {
    let rules = rules();
    let (game, _, _) = attacked(&rules, 5);
    let retreat = |player| SystemCommand::Battle {
        player,
        command: Command::Retreat,
    };
    let hand_over = |player| SystemCommand::HandOver { player };
    // On the attacker's turn.
    let mut game = game;
    while to_act(&game).0 != RED {
        let defend = SystemCommand::Battle {
            player: BLUE,
            command: Command::Defend,
        };
        system::system(&mut game, &rules, defend).unwrap();
    }
    use GameCommandError as E;
    // A human's side only on its own turn; an attacker handed over too.
    assert_eq!(
        system::system(&mut game, &rules, retreat(BLUE)),
        Err(E::NotYourSide)
    );
    let mut other = game.clone();
    system::system(&mut game, &rules, hand_over(BLUE)).unwrap();
    let wait = SystemCommand::Battle {
        player: BLUE,
        command: Command::Wait,
    };
    assert_eq!(
        system::system(&mut game, &rules, wait),
        Err(E::NotYourSide),
        "its retreat alone"
    );
    let events = system::system(&mut game, &rules, retreat(BLUE)).unwrap();
    let result = BattleResult::Retreat(BattleSide::Defender);
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::BattleEnded { result: r, .. } if *r == result
    )));
    assert!(game.battle(RED).is_none() && game.battle(BLUE).is_none());
    assert!(game.adventure().hero(BLUE_HERO).is_none());
    assert!(game.adventure().hero(RED_HERO).is_some());
    let hero_type = game.hero(BLUE_HERO).unwrap().hero_type;
    assert!(game.pool().is_offered(hero_type), "it may be hired again");
    // Nothing more to leave.
    assert_eq!(
        system::system(&mut game, &rules, retreat(BLUE)),
        Err(E::NoBattle)
    );
    // The attacker's side, on the defender's turn.
    while to_act(&other).0 != BLUE {
        let defend = SystemCommand::Battle {
            player: RED,
            command: Command::Defend,
        };
        system::system(&mut other, &rules, defend).unwrap();
    }
    system::system(&mut other, &rules, hand_over(RED)).unwrap();
    assert_eq!(
        system::system(&mut other, &rules, retreat(RED)),
        Err(E::NotYourSide)
    );
}

fn play_out(game: &mut GameState, rules: &GameRuleset) -> (Vec<GameEvent>, BattleOutcome) {
    for _ in 0..2000 {
        let (owner, side) = to_act(game);
        let listed = legal_commands(game, rules, Actor::Player(owner));
        let fights = |c: &&GameCommand| !matches!(c, GameCommand::Battle(c) if c.leaves_battle());
        let command = listed.iter().rfind(fights).unwrap().clone();
        let mut battle = game.battle(RED).unwrap().state().clone();
        let mut events = Vec::new();
        apply(
            game,
            rules,
            Actor::Player(owner),
            command.clone(),
            &mut events,
        )
        .unwrap();
        let GameCommand::Battle(command) = command else {
            panic!("{command:?} is no battle command")
        };
        h3_battle::apply(&mut battle, rules.battle(), side, command, &mut Vec::new()).unwrap();
        if let Some(outcome) = battle.outcome() {
            return (events, outcome);
        }
        assert_eq!(game.battle(RED).unwrap().state(), &battle);
    }
    panic!("the battle did not end");
}

// covers: GAM-BAT-002, GAM-BAT-003, TWN-SET-005
#[test]
fn a_battle_played_to_its_end_applies_its_outcome() {
    let rules = rules();
    for seed in [5, 6, 7] {
        let (mut game, _, _) = attacked(&rules, seed);
        let before = game.clone();
        assert!(game.shares_pool(&before));
        let (events, outcome) = play_out(&mut game, &rules);
        // E10 T4: but the days without a town the check after it tells (`undated`).
        let events = undated(events);
        let winner = outcome.result.winner().unwrap();
        let heroes = [RED_HERO, BLUE_HERO];
        let (won, lost) = (heroes[winner.index()], heroes[winner.opponent().index()]);
        // The decision closed: both players act again as before (red in its turn).
        assert_eq!((game.battle(RED), game.battle(BLUE)), (None, None));
        // E09 T82: red's other hero, which has not moved, may dig.
        assert_eq!(
            legal_commands(&game, &rules, Actor::Player(RED)),
            [GameCommand::EndTurn, dig(2)]
        );
        // The winner keeps its survivors; the loser left the map, told where it was seen.
        assert_eq!(
            game.adventure().hero(won).unwrap().army,
            outcome.survivors[winner.index()].stacks
        );
        assert_eq!(game.adventure().hero(lost), None);
        // Its type went back free in the hero pool (TWN-SET-005, E09 T7b1), the fork's pool
        // copied on the write (both heroes are Orrin: blue's, placed last, took it).
        let orrin = game.hero(lost).unwrap().hero_type;
        let taken = Some(HeroStatus::Taken(1));
        assert_eq!(before.pool().status(orrin), taken);
        let free = Some(HeroStatus::Free);
        assert_eq!(game.pool().status(orrin), free);
        assert!(!game.shares_pool(&before));
        let lost_at = before.adventure().hero(lost).unwrap().pos;
        let both = Viewers::NONE.with(RED).with(BLUE);
        let ended = events
            .iter()
            .position(|e| matches!(e, GameEvent::BattleEnded { .. }))
            .unwrap();
        // The winner gains the hit points the loser's army lost and 500 for its hero (E08
        // T19a2a); neither hero has artifacts or spells to change.
        let killed: u32 = outcome.stacks[winner.opponent().index()]
            .iter()
            .map(|s| (s.start - s.end) * rules.battle().creature(s.creature).unwrap().hit_points)
            .sum();
        assert!(killed > 0);
        assert_eq!(
            events[ended..],
            [
                GameEvent::BattleEnded {
                    heroes: [Some(RED_HERO), Some(BLUE_HERO)],
                    result: outcome.result,
                    seen_by: both,
                },
                // E10 T4: green's bystander sees the tile too.
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroRemoved {
                        hero: lost,
                        pos: lost_at,
                    },
                    seen_by: both.with(GREEN),
                }),
                GameEvent::HeroChanged {
                    player: [RED, BLUE][winner.index()],
                    hero: won,
                    change: HeroChange::GainExperience(killed + 500),
                },
            ]
        );
        let experience = |game: &GameState, id| game.hero(id).unwrap().experience;
        assert_eq!(
            experience(&game, won),
            experience(&before, won) + killed + 500
        );
        assert_eq!(experience(&game, lost), experience(&before, lost));
        // The treasuries did not change; the store keeps both heroes' details (and since E10 T4
        // the three bystanders').
        assert_eq!(game.treasury(RED), before.treasury(RED));
        assert_eq!(game.heroes().len(), 5);
    }
}

/// A sink that keeps its events and each battle as it ended, with the number of events before it.
#[derive(Default)]
struct Ending {
    events: Vec<GameEvent>,
    ended: Vec<(usize, OpenBattle)>,
}

impl Sink for Ending {
    fn emit(&mut self, event: GameEvent) {
        self.events.push(event);
    }

    fn battle_ended(&mut self, battle: &OpenBattle) {
        self.ended.push((self.events.len(), battle.clone()));
    }
}

// covers: GAM-BAT-001
#[test]
fn the_command_that_ends_a_battle_gives_the_sink_the_battle_as_it_ended() {
    // SRV-Q27 (1), the server lane's SRV-STUB-14: the session sends each owner its battle as it
    // ended, which the command that ended it closed.
    let rules = rules();
    let (mut game, _, _) = attacked(&rules, 5);
    for _ in 0..2000 {
        let (owner, _) = to_act(&game);
        let listed = legal_commands(&game, &rules, Actor::Player(owner));
        let fights = |c: &&GameCommand| !matches!(c, GameCommand::Battle(c) if c.leaves_battle());
        let command = listed.iter().rfind(fights).unwrap().clone();
        let mut sink = Ending::default();
        apply(&mut game, &rules, Actor::Player(owner), command, &mut sink).unwrap();
        if game.battle(RED).is_some() {
            // A command that ends no battle gives none.
            assert!(sink.ended.is_empty());
            continue;
        }
        let [(before, battle)] = &sink.ended[..] else {
            panic!("{:?}", sink.ended.len())
        };
        // Before its outcome's events, `BattleEnded` first.
        let outcome = battle.state().outcome().unwrap();
        assert!(matches!(
            sink.events[*before],
            GameEvent::BattleEnded { result, .. } if result == outcome.result
        ));
        assert_eq!(battle.owners(), [Some(RED), Some(BLUE)]);
        assert_eq!(battle.heroes(), [Some(RED_HERO), Some(BLUE_HERO)]);
        // Each owner's side as it ended, as a battle session's last snapshot.
        for (player, side) in [(RED, BattleSide::Attacker), (BLUE, BattleSide::Defender)] {
            assert_eq!(battle.side_of(player), Some(side));
            let last: Observation = h3_battle::observe(battle.state(), rules.battle(), side);
            assert_eq!(last.viewer, side);
        }
        return;
    }
    panic!("the battle did not end");
}

/// A sink that keeps its events but says it does not record (`Sink::RECORDS`).
struct Quiet(Vec<GameEvent>);

impl Sink for Quiet {
    const RECORDS: bool = false;

    fn emit(&mut self, event: GameEvent) {
        self.0.push(event);
    }
}

/// The game's battle sink records what the game's sink records (E08 T19b1): a sink that does not
/// gets no walker's path hex by hex, the state is the same either way.
#[test]
fn a_battle_reports_a_walkers_path_to_a_recording_sink_only() {
    let rules = rules();
    let (mut loud, _, _) = attacked(&rules, 5);
    let mut quiet = loud.clone();
    let (mut heard, mut said) = (Vec::new(), Quiet(Vec::new()));
    while loud.battle(RED).is_some() {
        let (owner, _) = to_act(&loud);
        let listed = legal_commands(&loud, &rules, Actor::Player(owner));
        let fights = |c: &&GameCommand| !matches!(c, GameCommand::Battle(c) if c.leaves_battle());
        let command = listed.iter().rfind(fights).unwrap().clone();
        apply(
            &mut loud,
            &rules,
            Actor::Player(owner),
            command.clone(),
            &mut heard,
        )
        .unwrap();
        apply(&mut quiet, &rules, Actor::Player(owner), command, &mut said).unwrap();
        assert_eq!(loud, quiet);
    }
    // Only the moves differ: a quiet sink gets a walk as one move.
    assert!(said.0.len() < heard.len());
    let not_a_move = |e: &&GameEvent| match e {
        GameEvent::Battle { event, .. } => !matches!(event.kind, EventKind::Moved { .. }),
        _ => true,
    };
    assert!(
        said.0
            .iter()
            .filter(not_a_move)
            .eq(heard.iter().filter(not_a_move))
    );
}

// covers: GAM-BAT-003, GAM-BAT-005
#[test]
fn a_surrender_pays_the_winners_owner_and_a_retreat_leaves_the_map() {
    let rules = rules();
    let (game, _, _) = attacked(&rules, 5);
    let (owner, side) = to_act(&game);
    let other = if owner == RED { BLUE } else { RED };
    let (leaver, stayer) = if side == BattleSide::Attacker {
        (RED_HERO, BLUE_HERO)
    } else {
        (BLUE_HERO, RED_HERO)
    };
    // A surrender: the price from the surrendering side's owner to the other side's.
    let mut surrendered = game.clone();
    let mut events = Vec::new();
    let surrender = GameCommand::Battle(Command::Surrender);
    apply(
        &mut surrendered,
        &rules,
        Actor::Player(owner),
        surrender,
        &mut events,
    )
    .unwrap();
    // E10 T4: but the days without a town the check after it tells (`undated`).
    let events = undated(events);
    let price = game
        .battle(RED)
        .unwrap()
        .state()
        .surrender_price(rules.battle(), side)
        .unwrap();
    assert!(price > 0);
    // The payment, then (E09 T38b1) the surrendered hero's return into its owner's tavern told
    // last (TWN-TAV-006: the town lane's tests).
    let paid = events
        .iter()
        .position(|e| matches!(e, GameEvent::ResourcePaid { .. }))
        .unwrap();
    assert!(matches!(
        events.last(),
        Some(GameEvent::TavernOffered { player, .. } | GameEvent::TavernPartSeen { player, .. })
            if *player == owner
    ));
    assert_eq!(
        events[paid..paid + 2],
        [
            GameEvent::ResourcePaid {
                player: owner,
                resource: GOLD,
                amount: price,
            },
            GameEvent::ResourceGained {
                player: other,
                resource: GOLD,
                amount: price,
            },
        ]
    );
    assert_eq!(surrendered.treasury(owner), Some(&[2000 - price][..]));
    assert_eq!(surrendered.treasury(other), Some(&[2000 + price][..]));
    assert_eq!(surrendered.adventure().hero(leaver), None);
    let stays = surrendered.adventure().hero(stayer).unwrap();
    assert_eq!(&stays.army, &game.adventure().hero(stayer).unwrap().army);
    // A retreat: the hero leaves the map, no gold moves.
    let mut retreated = game.clone();
    let retreat = GameCommand::Battle(Command::Retreat);
    apply(
        &mut retreated,
        &rules,
        Actor::Player(owner),
        retreat,
        &mut NoopSink,
    )
    .unwrap();
    assert_eq!(retreated.adventure().hero(leaver), None);
    assert!(retreated.adventure().hero(stayer).is_some());
    assert_eq!(retreated.treasury(owner), game.treasury(owner));
    assert_eq!(retreated.treasury(other), game.treasury(other));
}

/// An outcome of `result` with these army survivors (by side) and surrender price.
fn outcome(result: BattleResult, survivors: [&[ArmyStack]; 2], cost: Option<u32>) -> BattleOutcome {
    BattleOutcome {
        result,
        survivors: survivors.map(|stacks| Army {
            stacks: stacks.to_vec(),
        }),
        war_machines: [vec![], vec![]],
        stacks: [vec![], vec![]],
        surrender_cost: cost,
        heroes: [
            Some(HeroOutcome {
                mana: 0,
                learned: vec![],
            }),
            None,
        ],
        rounds: 1,
    }
}

// covers: GAM-BAT-002, GAM-BAT-003, GAM-BAT-005
#[test]
fn every_result_takes_the_heroes_that_did_not_win_off_the_map() {
    let rules = rules();
    let game = GameState::new(&rules, &three_players(), 5).unwrap();
    let stack = ArmyStack {
        slot: 0,
        creature: IMP,
        count: 3,
    };
    let sides = (
        [Some(RED), Some(BLUE)],
        [Some(RED_HERO), Some(BLUE_HERO)],
        Pos::new(0, 0, 0),
    );
    let end = |outcome: BattleOutcome| {
        let mut ended = game.clone();
        let mut events = Vec::new();
        ended.end_battle(&rules, sides, None, &outcome, &mut events);
        let on_map =
            [RED_HERO, BLUE_HERO].map(|id| ended.adventure().hero(id).map(|h| h.army.clone()));
        (on_map, ended, events)
    };
    let attacker = BattleSide::Attacker;
    // A victory with survivors: the winner keeps them.
    let (on_map, ..) = end(outcome(
        BattleResult::Victory(attacker),
        [&[stack], &[]],
        None,
    ));
    assert_eq!(on_map, [Some(vec![stack]), None]);
    // A draw: both leave.
    let (on_map, ..) = end(outcome(BattleResult::Draw, [&[], &[]], None));
    assert_eq!(on_map, [None, None]);
    // The other side retreated, but the winner has no army survivors (only stacks created in the
    // battle were left, BAT-END-001): it has lost too.
    let (on_map, ..) = end(outcome(
        BattleResult::Retreat(BattleSide::Defender),
        [&[], &[stack]],
        None,
    ));
    assert_eq!(on_map, [None, None]);
    // A surrender without a price moves no gold.
    let (on_map, ended, _) = end(outcome(
        BattleResult::Surrender(attacker),
        [&[stack], &[stack]],
        None,
    ));
    assert_eq!(on_map, [None, Some(vec![stack])]);
    assert_eq!(ended.treasury(RED), game.treasury(RED));
    // A surrender's price above the payer's gold: what it holds moves.
    let (_, ended, events) = end(outcome(
        BattleResult::Surrender(attacker),
        [&[stack], &[stack]],
        Some(5000),
    ));
    assert_eq!(ended.treasury(RED), Some(&[0][..]));
    assert_eq!(ended.treasury(BLUE), Some(&[4000][..]));
    assert!(events.contains(&GameEvent::ResourceGained {
        player: BLUE,
        resource: GOLD,
        amount: 2000,
    }));
}

// covers: GAM-BAT-010, GAM-BAT-012
#[test]
fn a_battles_setup_carries_the_difficulty_the_human_sides_colours_and_sexes() {
    let rules = rules();
    let mut setup = three_players();
    setup.difficulty = 0;
    // Blue counts as a computer player; red's hero is female by the map.
    setup.players[1].human = false;
    setup.heroes[0].details.sex = Some(HeroSex::Female);
    let mut game = GameState::new(&rules, &setup, 5).unwrap();
    assert_eq!(game.human(RED), Some(true));
    assert_eq!(game.human(BLUE), Some(false));
    assert_eq!(game.human(PlayerId::new(3)), None);
    assert_eq!(game.hero_sex(RED_HERO), Some(HeroSex::Female));
    let before = game.clone();
    apply(
        &mut game,
        &rules,
        Actor::Player(RED),
        attack(),
        &mut Vec::new(),
    )
    .unwrap();
    let mut stream = before.stream(RED);
    let seed = stream.next_u64();
    let expected = expected_setup(&before, &rules, stream.next_u64());
    assert_eq!(expected.difficulty, 0);
    assert_eq!(expected.human, [true, false]);
    let red = expected.heroes[0].as_ref().unwrap();
    assert_eq!(red.sex, Some(HeroSex::Female));
    assert_eq!(expected.heroes[1].as_ref().unwrap().sex, None);
    let battle = BattleState::start(rules.battle(), &expected, seed, &mut Vec::new()).unwrap();
    assert_eq!(game.battle(RED).unwrap().state(), &battle);
    // The flags and the sexes are hashed: another human flag or sex is another game.
    let mut other = setup.clone();
    other.players[1].human = true;
    let hash = |setup: &GameSetup| GameState::new(&rules, setup, 5).unwrap().state_hash();
    assert_ne!(hash(&other), hash(&setup));
    other = setup.clone();
    other.heroes[0].details.sex = Some(HeroSex::Male);
    assert_ne!(hash(&other), hash(&setup));
}

/// GAM-END-008 (E10 T6a, design note §14): a battle started after the host handed red over reads
/// its cleared flag: red's side is a computer's (BAT-MOR-004's human side), blue's still human.
// covers: GAM-END-008, GAM-BAT-010
#[test]
fn a_battle_after_a_hand_over_takes_the_colour_for_a_computers() {
    let rules = rules();
    let mut game = GameState::new(&rules, &three_players(), 5).unwrap();
    let hand_over = GameCommand::System(SystemCommand::HandOver { player: RED });
    apply(&mut game, &rules, Actor::System, hand_over, &mut Vec::new()).unwrap();
    assert_eq!(game.human(RED), Some(false));
    let before = game.clone();
    apply(
        &mut game,
        &rules,
        Actor::Player(RED),
        attack(),
        &mut Vec::new(),
    )
    .unwrap();
    let battle = game.battle(RED).unwrap().state();
    assert!(!h3_battle::computer::human(battle, BattleSide::Attacker));
    assert!(h3_battle::computer::human(battle, BattleSide::Defender));
    let mut stream = before.stream(RED);
    let seed = stream.next_u64();
    let expected = expected_setup(&before, &rules, stream.next_u64());
    assert_eq!(expected.human, [false, true]);
    let started = BattleState::start(rules.battle(), &expected, seed, &mut Vec::new()).unwrap();
    assert_eq!(battle, &started);
    assert!(!battle.is_hidden());
}

/// GAM-BAT-016 (E31 T5f1, AI-Q66): a battle with no human side is hidden, from its setup (past its
/// 30th round the simulation ends it, BAT-END-004); one with a human side is not.
// covers: GAM-BAT-016
#[test]
fn a_battle_with_no_human_side_is_hidden() {
    let rules = rules();
    let mut setup = three_players();
    setup.players[0].human = false;
    setup.players[1].human = false;
    let mut game = GameState::new(&rules, &setup, 5).unwrap();
    let before = game.clone();
    apply(
        &mut game,
        &rules,
        Actor::Player(RED),
        attack(),
        &mut Vec::new(),
    )
    .unwrap();
    let battle = game.battle(RED).unwrap().state();
    assert!(battle.is_hidden());
    let mut stream = before.stream(RED);
    let seed = stream.next_u64();
    let expected = expected_setup(&before, &rules, stream.next_u64());
    assert_eq!(expected.human, [false, false]);
    let mut started = BattleState::start(rules.battle(), &expected, seed, &mut Vec::new()).unwrap();
    started.hide(&expected);
    assert_eq!(battle, &started);
}

/// The rules of the computer defender's split (CPU-ANS-012): armies of `slots` slots, the imp
/// worth 10, the gog 40 and a shooter, and `t:tactics` (Tactics 1 to 3).
fn split_rules(slots: u8) -> GameRuleset {
    split_rules_with(slots, |_| {})
}

/// [`split_rules`] with `edit` made to the pack last.
fn split_rules_with(slots: u8, edit: impl FnOnce(&mut ContentPack)) -> GameRuleset {
    let mut pack = core_pack(false);
    pack.creatures[0].info.ai_value = 10;
    pack.creatures[1].info.ai_value = 40;
    pack.creatures[1].info.flags.push("shooter".into());
    pack.skills.push(SecondarySkillDef {
        key: key("t:tactics"),
        name: "Tactics".into(),
        levels: [1, 2, 3].map(|level| vec![HeroEffect::Tactics { level }]),
    });
    edit(&mut pack);
    let core = Arc::new(Ruleset::compile(&[pack], "t:faithful").unwrap());
    let part = part_with(&core, vec![88, 25], slots);
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// The stacks `(slot, creature, count)`.
fn stacks(army: &[(u8, CreatureTypeId, u32)]) -> Vec<ArmyStack> {
    army.iter()
        .map(|&(slot, creature, count)| ArmyStack {
            slot,
            creature,
            count,
        })
        .collect()
}

/// The gog.
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// [`three_players`] with red's hero's twenty imps against blue's `army`, the heroes' Tactics
/// `levels` (0: none), their skills all 0 (their factors 1), the players' human flags `human`.
fn split_setup(
    rules: &GameRuleset,
    army: &[(u8, CreatureTypeId, u32)],
    (levels, human): ([u8; 2], [bool; 2]),
) -> GameSetup {
    let tactics = rules.core().skill_by_key("t:tactics").unwrap();
    let mut setup = three_players();
    let armies = [stacks(&[(0, IMP, 20)]), stacks(army)];
    for (i, army) in armies.into_iter().enumerate() {
        let hero = &mut setup.heroes[i];
        hero.army = HeroArmy::Custom(army);
        hero.details.primary = Some([0, 0, 1, 1]);
        hero.details.skills = Some(
            (levels[i] > 0)
                .then_some((tactics, levels[i]))
                .into_iter()
                .collect(),
        );
        setup.players[i].human = human[i];
    }
    setup
}

/// Red's attack in `game`: its battle is GAM-BAT-001's with `army` for blue's hero's (none: as on
/// the map). The game after it.
fn defended(
    rules: &GameRuleset,
    game: &GameState,
    army: Option<&[(u8, CreatureTypeId, u32)]>,
) -> GameState {
    let mut after = game.clone();
    let mut events = Vec::new();
    apply(&mut after, rules, Actor::Player(RED), attack(), &mut events).unwrap();
    let mut stream = game.stream(RED);
    let seed = stream.next_u64();
    let mut setup = expected_setup(game, rules, stream.next_u64());
    if let Some(army) = army {
        setup.defender.stacks = stacks(army);
    }
    let mut started = Vec::new();
    let mut battle = BattleState::start(rules.battle(), &setup, seed, &mut started).unwrap();
    let state = after.battle(RED).unwrap().state();
    if state.is_hidden() {
        battle.hide(&setup);
    }
    assert_eq!(state, &battle);
    // The start's events are that battle's.
    let told: Vec<Event> = events
        .iter()
        .filter_map(|event| match event {
            GameEvent::Battle { event, .. } => Some(*event),
            _ => None,
        })
        .collect();
    assert_eq!(told, started);
    after
}

/// Blue's hero's army before the split: two stacks of gogs around a hundred imps.
const UNSPLIT: [(u8, CreatureTypeId, u32); 3] = [(0, GOG, 60), (1, IMP, 100), (2, GOG, 40)];
/// And after it: the gogs merged (100, worth 4 000) into four parts of five times red's strongest
/// stack (twenty imps, 200), the shooters in slots 0, 2, 4 and 6, the imps in the first free one.
const SPLIT: [(u8, CreatureTypeId, u32); 5] = [
    (0, GOG, 25),
    (1, IMP, 100),
    (2, GOG, 25),
    (4, GOG, 25),
    (6, GOG, 25),
];

/// CPU-ANS-012 (E31 increment 7, survey §3.6 row 8): a computer's defending hero with the better
/// Tactics merges and splits its army at a human's attack; what it reads of the attacker the
/// battle shows it at once; the army stays split after the battle.
// covers: CPU-ANS-012, GAM-BAT-001, GAM-BAT-002
#[test]
fn a_computers_defending_hero_with_the_better_tactics_splits_its_army_for_good() {
    let rules = split_rules(7);
    let computer = ([0, 1], [true, false]);
    let game = GameState::new(&rules, &split_setup(&rules, &UNSPLIT, computer), 5).unwrap();
    let mut open = defended(&rules, &game, Some(&SPLIT));
    // What the split read: red's stacks and its hero's attack and defence are in blue's
    // observation of the battle, and so is the better Tactics, blue's phase.
    let seen = observe(&open, &rules, Viewer::Player(BLUE)).battle.unwrap();
    let red = game.hero(RED_HERO).unwrap();
    let shown = seen.heroes[0].unwrap();
    assert_eq!(
        (shown.attack, shown.defense),
        h3_heroes::attack_defense(red, rules.core())
    );
    let phase = seen.tactics.unwrap();
    assert_eq!(phase.side, BattleSide::Defender);
    let shown: Vec<_> = (seen.stacks.iter())
        .filter(|stack| stack.side == BattleSide::Attacker)
        .map(|stack| (stack.creature, stack.count))
        .collect();
    assert_eq!(shown, [(IMP, 20)]);
    // The map's army is the unsplit one until the battle ends; red retreats at its turn, and
    // blue's hero keeps the split one.
    let on_map = |game: &GameState| game.adventure().hero(BLUE_HERO).unwrap().army.clone();
    assert_eq!(on_map(&open), stacks(&UNSPLIT));
    while open.battle(RED).is_some() {
        let (owner, _) = to_act(&open);
        let command = if owner == RED {
            Command::Retreat
        } else if open.battle(RED).unwrap().state().tactics().is_some() {
            Command::EndTactics
        } else {
            Command::Defend
        };
        let command = GameCommand::Battle(command);
        apply(
            &mut open,
            &rules,
            Actor::Player(owner),
            command,
            &mut NoopSink,
        )
        .unwrap();
    }
    assert_eq!(on_map(&open), stacks(&SPLIT));
    // Red's hero's Attack and Defense 20 (its factor 2 over blue's 1): its imps weigh twice, so
    // two parts of the gogs.
    let mut setup = split_setup(&rules, &UNSPLIT, computer);
    setup.heroes[0].details.primary = Some([20, 20, 1, 1]);
    let game = GameState::new(&rules, &setup, 5).unwrap();
    let two = [(0, GOG, 50), (1, IMP, 100), (2, GOG, 50)];
    defended(&rules, &game, Some(&two));
    // Nothing to split: the army as it stands, in formation.
    let one = [(3, GOG, 5)];
    let game = GameState::new(&rules, &split_setup(&rules, &one, computer), 5).unwrap();
    defended(&rules, &game, Some(&[(0, GOG, 5)]));
}

/// CPU-ANS-012 with GAM-BAT-001's computer side (E31 increment 7 and E12 T41 together): the split
/// army stands in the loose rows though its hero's formation is tight, the human attacker's as its
/// hero's: the original reshapes the army first (0x4AE2B8), then places it (0x463679).
// covers: CPU-ANS-012, GAM-BAT-001
#[test]
fn a_computers_split_army_stands_loose() {
    let rules = split_rules_with(7, |pack| {
        let slips = "quirk.computer.original_ai_slips".into();
        pack.profiles[0].quirks.push((slips, true));
    });
    let mut setup = split_setup(&rules, &UNSPLIT, ([0, 1], [true, false]));
    for hero in &mut setup.heroes[..2] {
        hero.formation = Formation::Tight;
    }
    let game = GameState::new(&rules, &setup, 5).unwrap();
    let mut after = game.clone();
    let mut events = Vec::new();
    apply(
        &mut after,
        &rules,
        Actor::Player(RED),
        attack(),
        &mut events,
    )
    .unwrap();
    let mut stream = game.stream(RED);
    let (seed, obstacles) = (stream.next_u64(), stream.next_u64());
    let mut expected = expected_setup(&game, &rules, obstacles);
    let started = |expected: &BattleSetup| {
        BattleState::start(rules.battle(), expected, seed, &mut Vec::new()).unwrap()
    };
    expected.formations = [Formation::Tight; 2];
    expected.defender.stacks = stacks(&SPLIT);
    let battle = after.battle(RED).unwrap().state();
    assert_ne!(battle, &started(&expected));
    expected.formations[1] = Formation::Loose;
    assert_eq!(battle, &started(&expected));
}

/// CPU-ANS-012: no other defender's army changes (`adventure_battle` 0x4AE298 to 0x4AE2AE): blue's
/// Tactics not above red's, blue human, red a computer (whose own split its policy gives before
/// the move); a hidden battle (red's Quick Combat) and blue's own tactics flag off change
/// nothing of it.
// covers: CPU-ANS-012, GAM-BAT-010, GAM-BAT-017
#[test]
fn only_a_computers_better_tactics_against_a_human_splits_the_defender() {
    let rules = split_rules(7);
    let game = |levels, human| {
        GameState::new(&rules, &split_setup(&rules, &UNSPLIT, (levels, human)), 5).unwrap()
    };
    let computer = [true, false];
    for (levels, human) in [
        ([0, 0], computer),
        ([1, 1], computer),
        ([2, 1], computer),
        ([0, 3], [true, true]),
        ([0, 3], [false, true]),
        ([0, 3], [false, false]),
    ] {
        defended(&rules, &game(levels, human), None);
    }
    defended(&rules, &game([1, 2], computer), Some(&SPLIT));
    let mut quick = game([0, 1], computer);
    let setting = GameCommand::QuickCombat { on: true };
    apply(
        &mut quick,
        &rules,
        Actor::Player(RED),
        setting,
        &mut NoopSink,
    )
    .unwrap();
    let hidden = defended(&rules, &quick, Some(&SPLIT));
    assert!(hidden.battle(RED).unwrap().state().is_hidden());
    // Blue's flag off in its own turn: the phase denied (GAM-BAT-009), the split made.
    let mut flagged = game([0, 1], computer);
    let flag = GameCommand::Manage(Manage::Tactics {
        hero: BLUE_HERO,
        on: false,
    });
    for (player, command) in [
        (RED, GameCommand::EndTurn),
        (BLUE, flag),
        (BLUE, GameCommand::EndTurn),
        (GREEN, GameCommand::EndTurn),
        (RED, attack()),
    ] {
        apply(
            &mut flagged,
            &rules,
            Actor::Player(player),
            command,
            &mut NoopSink,
        )
        .unwrap();
    }
    let battle = flagged.battle(RED).unwrap().state();
    assert_eq!(battle.tactics(), None);
    let seen = observe(&flagged, &rules, Viewer::Player(BLUE))
        .battle
        .unwrap();
    let gogs = (seen.stacks.iter())
        .filter(|stack| stack.creature == GOG && stack.count == 25)
        .count();
    assert_eq!(gogs, 4);
}

/// CPU-ANS-012: an army the original's record cannot hold as the engine does fights as it stands:
/// more creatures than one stack may hold (ADV-ARM-007: the merge would pass the bound), and an
/// army of other than seven slots.
// covers: CPU-ANS-012, ADV-ARM-007
#[test]
fn a_defending_army_past_a_stacks_bound_or_the_seven_slots_is_not_split() {
    let computer = ([0, 1], [true, false]);
    let rules = split_rules(7);
    let most = rules.adventure().params().max_stack_count();
    let whole = [(0, GOG, most / 2), (2, GOG, most / 2)];
    let game = GameState::new(&rules, &split_setup(&rules, &whole, computer), 5).unwrap();
    // 1 000 000 in seven parts, each the count left over the parts left: the remainder's one stays
    // in the first slot, which the formation of equal speeds puts last (slot 5).
    let part = most / 7;
    let seven = [
        (0, GOG, part),
        (1, GOG, part),
        (2, GOG, part),
        (3, GOG, part),
        (4, GOG, part),
        (5, GOG, part + 1),
        (6, GOG, part),
    ];
    assert_eq!(seven.iter().map(|&(_, _, n)| n).sum::<u32>(), most);
    defended(&rules, &game, Some(&seven));
    let past = [(0, GOG, most / 2), (2, GOG, most / 2 + 1)];
    let game = GameState::new(&rules, &split_setup(&rules, &past, computer), 5).unwrap();
    defended(&rules, &game, None);
    let rules = split_rules(3);
    let game = GameState::new(&rules, &split_setup(&rules, &UNSPLIT, computer), 5).unwrap();
    defended(&rules, &game, None);
}

/// [`three_players`] with red's and blue's human flags `human` and Quick Combat settings `quick`
/// (each player's own command, GAM-BAT-017), after red's attack: whether `BattleStarted` told
/// the battle hidden, and the game.
fn quick_attack(rules: &GameRuleset, human: [bool; 2], quick: [bool; 2]) -> (bool, GameState) {
    let mut setup = three_players();
    setup.players[0].human = human[0];
    setup.players[1].human = human[1];
    let mut game = GameState::new(rules, &setup, 5).unwrap();
    for (player, on) in [RED, BLUE].into_iter().zip(quick) {
        let setting = GameCommand::QuickCombat { on };
        apply(
            &mut game,
            rules,
            Actor::Player(player),
            setting,
            &mut Vec::new(),
        )
        .unwrap();
    }
    let mut events = Vec::new();
    apply(&mut game, rules, Actor::Player(RED), attack(), &mut events).unwrap();
    let told = events.iter().find_map(|event| match *event {
        GameEvent::BattleStarted { hidden, .. } => Some(hidden),
        _ => None,
    });
    let hidden = told.unwrap();
    assert_eq!(game.battle(RED).unwrap().state().is_hidden(), hidden);
    (hidden, game)
}

/// GAM-BAT-017 (E24 M8 T6c, design-m8 §8.39): the hidden rule's table. A battle from the map is
/// hidden when every human side's player has Quick Combat on: none with no human side
/// (GAM-BAT-016), a computer's setting read for nothing; `BattleStarted` tells it, the battle's
/// state keeps it, and a change during the battle does not touch it.
// covers: GAM-BAT-017, GAM-BAT-016
#[test]
fn a_battle_is_hidden_when_every_human_sides_player_has_quick_combat_on() {
    let rules = rules();
    let table = [
        // No human side, whatever the settings.
        ([false, false], [false, false], true),
        ([false, false], [true, true], true),
        // One human side: its own setting, the computer's read for nothing.
        ([true, false], [false, true], false),
        ([true, false], [true, false], true),
        ([false, true], [true, false], false),
        ([false, true], [false, true], true),
        // Two human sides: both on, else shown.
        ([true, true], [true, true], true),
        ([true, true], [true, false], false),
        ([true, true], [false, true], false),
        ([true, true], [false, false], false),
    ];
    for (human, quick, expected) in table {
        let (hidden, _) = quick_attack(&rules, human, quick);
        assert_eq!(hidden, expected, "{human:?} {quick:?}");
    }
    // Decided at the start: both settings off in the battle, it stays hidden.
    let (_, mut game) = quick_attack(&rules, [true, true], [true, true]);
    for player in [RED, BLUE] {
        let off = GameCommand::QuickCombat { on: false };
        apply(
            &mut game,
            &rules,
            Actor::Player(player),
            off,
            &mut Vec::new(),
        )
        .unwrap();
    }
    assert!(game.battle(RED).unwrap().state().is_hidden());
}

/// GAM-BAT-017 with BAT-END-004 (E24 M8 T6c): a hidden battle of two human sides, played by their
/// owners with no blow struck, is ended by the simulation past its 30th round; the same battle
/// shown goes on.
// covers: GAM-BAT-017
#[test]
fn a_hidden_battle_of_human_sides_ends_by_the_simulation_past_round_30() {
    let rules = rules();
    let (_, mut hidden) = quick_attack(&rules, [true, true], [true, true]);
    let (_, mut shown) = quick_attack(&rules, [true, true], [false, false]);
    let mut ended = Vec::new();
    for _ in 0..1_000 {
        let (player, side) = to_act(&hidden);
        let legal = legal(hidden.battle(RED).unwrap().state(), &rules, side);
        // Defend, else the first command that does not leave (a machine's turn).
        let leaves = |c: &&GameCommand| {
            matches!(
                c,
                GameCommand::Battle(Command::Retreat | Command::Surrender)
            )
        };
        let defend = GameCommand::Battle(Command::Defend);
        let command = if legal.contains(&defend) {
            defend
        } else {
            legal.iter().find(|c| !leaves(c)).unwrap().clone()
        };
        apply(
            &mut shown,
            &rules,
            Actor::Player(player),
            command.clone(),
            &mut Vec::new(),
        )
        .unwrap();
        apply(
            &mut hidden,
            &rules,
            Actor::Player(player),
            command,
            &mut ended,
        )
        .unwrap();
        if hidden.battle(RED).is_none() {
            break;
        }
    }
    assert_eq!(hidden.battle(RED), None);
    assert!(
        ended
            .iter()
            .any(|e| matches!(e, GameEvent::BattleEnded { .. }))
    );
    assert!(shown.battle(RED).is_some());
}

/// The original's obstacles for blue's tile (GAM-BAT-001, `installation.md` §7.66): its `rand`
/// seeded from the tile, one draw for a shown battle's opening sound, then the obstacles' own.
// covers: GAM-BAT-001
#[test]
fn the_obstacles_follow_the_tile_under_adv_quirk_5() {
    let rules = rules_for("t:tile");
    // 110 291 × 2 + 167 801 × 2 + 81 569.
    let seed = 637_753;
    let layout = |game: &GameState, hidden: bool| {
        let mut rand = CrtRand::new(seed);
        if !hidden {
            rand.rand();
        }
        let mut setup = expected_setup(game, &rules, 0);
        setup.obstacles = h3_battle::generate_original_obstacles(rules.battle(), &setup, &mut rand);
        setup
    };
    let mut layouts = Vec::new();
    for game_seed in [5, 6] {
        let (game, _, before) = attacked(&rules, game_seed);
        // One draw from red's stream: the battle's seed.
        let mut stream = before.stream(RED);
        let battle_seed = stream.next_u64();
        assert_eq!(game.stream(RED), stream);
        let setup = layout(&before, false);
        let expected = BattleState::new(rules.battle(), &setup, battle_seed).unwrap();
        assert_eq!(game.battle(RED).unwrap().state(), &expected);
        layouts.push(setup.obstacles);
    }
    // The same tile, the same obstacles, whatever the game's seed.
    assert_eq!(layouts[0], layouts[1]);
    assert!(!layouts[0].is_empty());
    // A hidden battle (both players' Quick Combat) plays no opening sound: its own layout there.
    let before = GameState::new(&rules, &three_players(), 5).unwrap();
    let (hidden, game) = quick_attack(&rules, [true, true], [true, true]);
    assert!(hidden);
    let setup = layout(&before, true);
    let mut expected =
        BattleState::new(rules.battle(), &setup, before.stream(RED).next_u64()).unwrap();
    expected.hide(&setup);
    assert_eq!(game.battle(RED).unwrap().state(), &expected);
    assert_ne!(setup.obstacles, layouts[0]);
}

// covers: GAM-BAT-001
#[test]
fn a_battle_its_part_refuses_does_not_open() {
    // The battle part gives the cart no kind, and red's hero wears its artifact: the battle
    // refuses the war machine (the parts disagree; a game of matching parts never does), and the
    // visit ends there.
    let core = Arc::new(core(false));
    let part = part(&core);
    let battle = battle_part_with(&core, 7, |pack| pack.creatures[2].abilities.clear());
    let rules = GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap();
    let mut setup = three_players();
    let cart = rules.core().artifact_by_key("t:cart_art").unwrap().into();
    setup.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
        worn: wearing(rules.core(), &[cart]),
        backpack: vec![],
    });
    let mut game = GameState::new(&rules, &setup, 5).unwrap();
    let mut events = Vec::new();
    apply(&mut game, &rules, Actor::Player(RED), attack(), &mut events).unwrap();
    let events = moved(events);
    assert_eq!(game.battle(RED), None);
    assert_eq!(events.len(), 1);
    assert_eq!(
        game.adventure().hero(RED_HERO).unwrap().pos,
        Pos::new(1, 1, 0)
    );
}

// covers: GAM-BAT-001
#[test]
fn a_battle_command_with_an_offer_open_is_refused() {
    // Green owns an offer and red a battle (two decisions of different kinds open at once, as
    // in simultaneous play): green's battle command finds no battle, red's answer no offer.
    let rules = rules();
    let (mut game, _, _) = attacked(&rules, 5);
    let offer = Offer {
        hero: RED_HERO,
        object_type: ObjectTypeId::from_raw(1),
        anchor: Pos::new(3, 0, 0),
        kind: h3_adventure::OfferKind::Pass,
    };
    game.open(&rules, GREEN, offer.clone(), &mut NoopSink);
    assert_eq!(game.decision(GREEN), Some(&offer));
    assert_eq!(game.battle(GREEN), None);
    assert_eq!(game.decision(RED), None);
    let (owner, _) = to_act(&game);
    let command = legal_commands(&game, &rules, Actor::Player(owner))[0].clone();
    let mut probe = game.clone();
    assert_eq!(
        apply(
            &mut probe,
            &rules,
            Actor::Player(GREEN),
            command,
            &mut NoopSink
        ),
        Err(GameCommandError::NoBattle)
    );
    assert_eq!(probe, game);
    // Green's decline closes its offer and leaves the battle open.
    apply(
        &mut game,
        &rules,
        Actor::Player(GREEN),
        GameCommand::Answer(Answer::Offer(Consent::Decline)),
        &mut NoopSink,
    )
    .unwrap();
    assert_eq!(game.decision(GREEN), None);
    assert!(game.battle(RED).is_some());
}

// covers: GAM-BAT-001
#[test]
fn a_sides_event_goes_to_its_owner_alone() {
    use crate::state::seen_by;
    use h3_battle::Visibility;
    let owners = [Some(RED), Some(BLUE)];
    assert_eq!(
        seen_by(owners, Visibility::Public),
        Viewers::NONE.with(RED).with(BLUE)
    );
    assert_eq!(
        seen_by(owners, Visibility::Side(BattleSide::Attacker)),
        Viewers::NONE.with(RED)
    );
    assert_eq!(
        seen_by(owners, Visibility::Side(BattleSide::Defender)),
        Viewers::NONE.with(BLUE)
    );
    // An unowned side's events reach no player (monsters, E08 T20b).
    assert_eq!(
        seen_by([Some(RED), None], Visibility::Side(BattleSide::Defender)),
        Viewers::NONE
    );
}

#[test]
fn the_battle_errors_read_well() {
    for (error, text) in [
        (
            GameCommandError::BattleOpen,
            "an open battle waits for its commands",
        ),
        (GameCommandError::NoBattle, "no battle is open"),
        (
            GameCommandError::NotYourSide,
            "the side to act is not the player's",
        ),
        (
            GameCommandError::Battle(h3_battle::CommandError::BattleOver),
            "the battle is over",
        ),
        (
            GameCommandError::NotForSystem,
            "the system actor issues only an unowned side's and its own commands",
        ),
        (
            GameCommandError::SystemOnly,
            "only the system actor issues a system command",
        ),
    ] {
        assert_eq!(error.to_string(), text);
    }
}

// covers: GAM-BAT-001
#[test]
fn adv_quirk_92_a_computer_s_side_stands_loose_whatever_its_hero_s_formation() {
    // E12 T41: both heroes tight with two stacks each, AI-QUIRK-1's flag on and off, either seat a
    // computer's: only the computer's side with the flag on is loose, the human's as its hero.
    for slips in [true, false] {
        let mut pack = core_pack(false);
        pack.profiles[0].quirks = vec![("quirk.computer.original_ai_slips".into(), slips)];
        let core = Arc::new(Ruleset::compile(&[pack], "t:faithful").unwrap());
        let (part, battle) = (Arc::new(part(&core)), Arc::new(battle_part(&core, 7)));
        let towns = no_towns(&core);
        let rules = GameRuleset::new(core, part, battle, towns).unwrap();
        for human in [[true, false], [false, true], [true, true]] {
            let mut setup = three_players();
            for (i, human) in human.into_iter().enumerate() {
                setup.players[i].human = human;
                setup.heroes[i].formation = Formation::Tight;
                setup.heroes[i].army = HeroArmy::Custom(
                    [0, 1]
                        .map(|slot| ArmyStack {
                            slot,
                            creature: IMP,
                            count: 9,
                        })
                        .to_vec(),
                );
            }
            let mut game = GameState::new(&rules, &setup, 5).unwrap();
            let before = game.clone();
            let mut events = Vec::new();
            apply(&mut game, &rules, Actor::Player(RED), attack(), &mut events).unwrap();
            let mut stream = before.stream(RED);
            let (seed, obstacles) = (stream.next_u64(), stream.next_u64());
            let mut expected = expected_setup(&before, &rules, obstacles);
            let started = |setup: &BattleSetup| {
                BattleState::start(rules.battle(), setup, seed, &mut Vec::new()).unwrap()
            };
            expected.formations = human.map(|human| {
                if human || !slips {
                    Formation::Tight
                } else {
                    Formation::Loose
                }
            });
            let battle = game.battle(RED).unwrap().state();
            assert_eq!(battle, &started(&expected), "{slips} {human:?}");
            for side in 0..2 {
                let mut other = expected.clone();
                other.formations[side] = match other.formations[side] {
                    Formation::Loose => Formation::Tight,
                    Formation::Tight => Formation::Loose,
                };
                assert_ne!(battle, &started(&other), "{slips} {human:?} {side}");
            }
            // The heroes keep their formation on the map.
            let formation = |hero| game.adventure().hero(hero).unwrap().formation;
            assert_eq!(formation(RED_HERO), Formation::Tight);
        }
    }
}
