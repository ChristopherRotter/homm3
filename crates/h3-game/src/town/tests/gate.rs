//! Tests of the Castle Gate through the game (E09 T79a; the town epic's design note §145;
//! TWN-CGT-001, `TWN-QUIRK-29`): the visitor of a town standing the gate sent to the entrance of
//! another town of the actor's own that ever built one, free, its arrival a teleporter's with the
//! target's learning and its buildings' visit for the visitor alone; each refusal in its order,
//! free; the listing; an ally's town's gate for the actor's own visitor; an ally's visitor at the
//! actor's own town by the flag. On the learning tests' game (`learn.rs`): T0 on (1, 1) and T1 on
//! (3, 0), red's hero on T0's entrance, blue's on (2, 2); `t:town`'s record with a Castle Gate
//! (map slot 22) and the Wall of Knowledge (slot 20, Knowledge +1 once).

use alloc::string::ToString;
use alloc::vec::Vec;

use h3_adventure::{AdventureEventKind, Pos};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::HeroChange;
use h3_towns::{
    BuildingDef, BuildingRoles, BuildingsSetup, PrimarySkill, SlotSet, TownCommand,
    TownCommandError, VisitPrimary,
};

use super::command::{BLUE, RED, T0, T1, run};
use super::learn::{
    BESIDE_T1, BLUE_HERO, ENTRANCE, GUILD_SLOT, RED_HERO, T1_ENTRANCE, game, level_1, rules_with,
    taught,
};
use crate::tests::key;
use crate::{Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameSetup, GameState};

/// The map slots of the Castle Gate and of the Wall of Knowledge.
const GATE_SLOT: u8 = 22;
const WALL_SLOT: u8 = 20;
/// The Wall's gain: Knowledge +1.
const KNOWLEDGE: HeroChange = HeroChange::GainPrimary([0, 0, 0, 1]);

/// The learning tests' rules with the Castle Gate and the Wall of Knowledge in `t:town`'s record,
/// `TWN-QUIRK-29`'s flag on in the test profile when `any_visitor`.
fn rules(any_visitor: bool) -> GameRuleset {
    let def = |k: &str, slot, roles| BuildingDef {
        key: k.into(),
        name: "Building".into(),
        slot: Some(slot),
        original_id: None,
        supersedes: Vec::new(),
        forbidden_with: None,
        auto_with: Vec::new(),
        requires: Vec::new(),
        cost: Vec::new(),
        roles,
        war_machine: None,
    };
    let gate = BuildingRoles {
        castle_gate: true,
        ..BuildingRoles::default()
    };
    let wall = BuildingRoles {
        visit_primary: Some(VisitPrimary {
            skill: PrimarySkill::Knowledge,
            amount: 1,
        }),
        ..BuildingRoles::default()
    };
    rules_with(
        |core| {
            if any_visitor {
                let profile = core
                    .profiles
                    .iter_mut()
                    .find(|p| p.key == key("t:faithful"));
                let quirk = ("quirk.town.castle_gate_any_visitor".to_string(), true);
                profile.unwrap().quirks.push(quirk);
            }
        },
        |buildings| buildings.extend([def("gate", GATE_SLOT, gate), def("wall", WALL_SLOT, wall)]),
        |_| {},
    )
}

/// A town built by `slots` alone.
fn built(slots: &[u8]) -> BuildingsSetup {
    BuildingsSetup::Custom {
        built: slots
            .iter()
            .fold(SlotSet::EMPTY, |set, &slot| set.with(slot)),
        forbidden: SlotSet::EMPTY,
    }
}

/// The learning tests' setup with T0 built by `t0` and T1 by `t1`, T1 owned by `owner`, blue on
/// red's team when `team`; red's hero on T0's entrance.
fn setup(rules: &GameRuleset, (t0, t1): (&[u8], &[u8]), owner: PlayerId, team: bool) -> GameSetup {
    let mut setup = super::learn::setup(rules, t0);
    setup.towns[1].buildings = built(t1);
    setup.map.objects[1].owner = Some(owner);
    if team {
        setup.players[1].team = 0;
    }
    setup
}

fn gate(town: TownId, target: TownId) -> GameCommand {
    GameCommand::Town(TownCommand::CastleGate { town, target })
}

/// `player`'s listed Castle Gates, in the listing's order.
fn listed(rules: &GameRuleset, game: &GameState, player: PlayerId) -> Vec<GameCommand> {
    crate::legal_commands(game, rules, Actor::Player(player))
        .into_iter()
        .filter(|c| matches!(c, GameCommand::Town(TownCommand::CastleGate { .. })))
        .collect()
}

fn refused(error: TownCommandError) -> Result<Vec<GameEvent>, GameCommandError> {
    Err(GameCommandError::Town(error))
}

/// The hero `events` tell teleported, with its two tiles, in order.
fn teleported(events: &[GameEvent]) -> Vec<(HeroId, Option<Pos>, Option<Pos>)> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Adventure(e) => match e.kind {
                AdventureEventKind::HeroTeleported { hero, from, to, .. } => Some((hero, from, to)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The place in `events` of the first one `find` matches.
fn place(events: &[GameEvent], find: impl Fn(&GameEvent) -> bool) -> usize {
    events.iter().position(find).unwrap()
}

// covers: TWN-CGT-001, TWN-GLD-005, TWN-ONC-001
#[test]
fn the_gate_sends_the_visitor_to_another_own_town_free_with_its_learning_and_visit() {
    let rules = rules(false);
    let both = setup(
        &rules,
        (&[GATE_SLOT], &[GATE_SLOT, GUILD_SLOT, WALL_SLOT]),
        RED,
        false,
    );
    let mut game = game(&rules, &both);
    let before = game.adventure().hero(RED_HERO).unwrap().clone();
    let knowledge = game.hero(RED_HERO).unwrap().primary[3];
    let mana = game.hero(RED_HERO).unwrap().mana;
    let [slot, _] = level_1(&game, T1);
    assert_eq!(listed(&rules, &game, RED), [gate(T0, T1)]);
    let events = run(&rules, &mut game, RED, gate(T0, T1)).unwrap();
    // The move a teleporter's arrival, first; then the target's learning, then the Wall's gain
    // for the visitor (its buildings' visit); no movement or spell point spent.
    assert_eq!(
        teleported(&events),
        [(RED_HERO, Some(ENTRANCE), Some(T1_ENTRANCE))]
    );
    assert_eq!(teleported(&events[..1]).len(), 1, "{events:?}");
    assert_eq!(taught(&events), [(RED, RED_HERO, slot)]);
    let learned = place(&events, |e| {
        matches!(
            e,
            GameEvent::HeroChanged {
                change: HeroChange::LearnSpell(_),
                ..
            }
        )
    });
    let gained = place(
        &events,
        |e| matches!(e, GameEvent::HeroChanged { change, .. } if *change == KNOWLEDGE),
    );
    assert!(learned < gained, "{events:?}");
    let on = game.adventure().hero(RED_HERO).unwrap();
    assert_eq!(on.pos, T1_ENTRANCE);
    assert_eq!(
        (on.movement, on.max_movement),
        (before.movement, before.max_movement)
    );
    let details = game.hero(RED_HERO).unwrap();
    assert_eq!((details.primary[3], details.mana), (knowledge + 1, mana));
    assert!(game.adventure().holds_town_mark(T1, RED_HERO));
    let adventure = game.adventure();
    assert_eq!(
        (adventure.town_visitor(T0), adventure.town_visitor(T1)),
        (None, Some(RED_HERO))
    );
    // Back through T1's gate to T0, which stands no guild and no Wall: the move alone.
    assert_eq!(listed(&rules, &game, RED), [gate(T1, T0)]);
    let events = run(&rules, &mut game, RED, gate(T1, T0)).unwrap();
    assert_eq!(
        teleported(&events),
        [(RED_HERO, Some(T1_ENTRANCE), Some(ENTRANCE))]
    );
    assert_eq!(events.len(), 1, "{events:?}");
}

// covers: TWN-CGT-001
#[test]
fn each_refusal_changes_nothing_in_its_order() {
    let rules = rules(false);
    let gates = (&[GATE_SLOT][..], &[GATE_SLOT][..]);
    let mut game = game(&rules, &setup(&rules, gates, RED, false));
    // 1. A town the store lacks.
    let unknown = TownId::new(5);
    assert_eq!(
        run(&rules, &mut game, RED, gate(unknown, T1)),
        refused(TownCommandError::UnknownTown)
    );
    // 2. Another player's town (blue's, red no ally), even with red's hero on its entrance.
    let mut blue = setup(&rules, gates, BLUE, false);
    blue.heroes[0].pos = T1_ENTRANCE;
    let mut other = self::game(&rules, &blue);
    assert_eq!(
        run(&rules, &mut other, RED, gate(T1, T0)),
        refused(TownCommandError::NotOwner)
    );
    // 3. No gate standing in the source (the target's is no matter).
    let mut bare = self::game(&rules, &setup(&rules, (&[], &[GATE_SLOT]), RED, false));
    assert_eq!(
        run(&rules, &mut bare, RED, gate(T0, T1)),
        refused(TownCommandError::NoGate)
    );
    // 4. No visitor (the hero off the entrance).
    let mut away = setup(&rules, gates, RED, false);
    away.heroes[0].pos = BESIDE_T1;
    let mut away = self::game(&rules, &away);
    assert_eq!(
        run(&rules, &mut away, RED, gate(T0, T1)),
        refused(TownCommandError::NoVisitor)
    );
    // 6. The target: the source itself, a town the store lacks, one that never built the gate,
    // an ally's town with the gate, an own town whose entrance a hero holds.
    for target in [T0, TownId::new(9)] {
        assert_eq!(
            run(&rules, &mut game, RED, gate(T0, target)),
            refused(TownCommandError::Target)
        );
    }
    let mut ungated = self::game(&rules, &setup(&rules, (&[GATE_SLOT], &[]), RED, false));
    let mut allied = self::game(&rules, &setup(&rules, gates, BLUE, true));
    let mut held = setup(&rules, gates, RED, true);
    held.heroes[1].pos = T1_ENTRANCE;
    let mut held = self::game(&rules, &held);
    for game in [&mut ungated, &mut allied, &mut held] {
        assert!(listed(&rules, game, RED).is_empty());
        assert_eq!(
            run(&rules, game, RED, gate(T0, T1)),
            refused(TownCommandError::Target)
        );
    }
    // Outside the actor's turn: the game's own refusal.
    assert_eq!(
        run(&rules, &mut game, BLUE, gate(T0, T1)),
        Err(GameCommandError::NotYourTurn(BLUE))
    );
    // Passed: accepted.
    assert!(run(&rules, &mut game, RED, gate(T0, T1)).is_ok());
}

// covers: TWN-CGT-001
#[test]
fn an_ally_s_gate_sends_the_actor_s_visitor_to_its_own_gated_towns() {
    // Red's hero on blue's (an ally's) T1, both towns standing the gate: red sends it to its own
    // T0, as the original's screen player at an ally's Inferno.
    let rules = rules(false);
    let mut allied = setup(&rules, (&[GATE_SLOT], &[GATE_SLOT]), BLUE, true);
    allied.heroes[0].pos = T1_ENTRANCE;
    let mut game = game(&rules, &allied);
    assert_eq!(listed(&rules, &game, RED), [gate(T1, T0)]);
    let events = run(&rules, &mut game, RED, gate(T1, T0)).unwrap();
    assert_eq!(
        teleported(&events),
        [(RED_HERO, Some(T1_ENTRANCE), Some(ENTRANCE))]
    );
    assert_eq!(game.adventure().town_visitor(T0), Some(RED_HERO));
}

// covers: TWN-CGT-001
#[test]
fn twn_quirk_29_an_ally_s_visitor_at_an_own_town_goes_only_with_the_flag() {
    // Blue (red's ally) visits red's T0; red owns both gated towns. With the flag on (the
    // original's), red sends blue's hero to T1; off, red's own visitor alone: refused, not listed.
    for any_visitor in [false, true] {
        let rules = rules(any_visitor);
        let mut visited = setup(&rules, (&[GATE_SLOT], &[GATE_SLOT]), RED, true);
        visited.heroes[0].pos = BESIDE_T1;
        visited.heroes[1].pos = ENTRANCE;
        let mut game = game(&rules, &visited);
        assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
        if any_visitor {
            assert_eq!(listed(&rules, &game, RED), [gate(T0, T1)]);
            let events = run(&rules, &mut game, RED, gate(T0, T1)).unwrap();
            assert_eq!(
                teleported(&events),
                [(BLUE_HERO, Some(ENTRANCE), Some(T1_ENTRANCE))]
            );
            assert_eq!(game.adventure().town_visitor(T1), Some(BLUE_HERO));
        } else {
            assert!(listed(&rules, &game, RED).is_empty());
            assert_eq!(
                run(&rules, &mut game, RED, gate(T0, T1)),
                refused(TownCommandError::NotOwner)
            );
        }
    }
}

// covers: TWN-CGT-001
#[test]
fn the_listing_s_iterator_ends_where_the_gate_does_not_open_and_after_its_last_target() {
    // `gate::Gates` read one by one (the listing folds it): T0's gate open for red's visitor,
    // its one destination T1, then nothing; a town without a visitor nothing at once.
    let rules = rules(false);
    let game = game(
        &rules,
        &setup(&rules, (&[GATE_SLOT], &[GATE_SLOT]), RED, false),
    );
    let record = game.towns().get(T0);
    let visitor = game.adventure().hero(RED_HERO);
    let mut open = crate::town::gate::listed(&game, &rules, (T0, RED, record), visitor);
    assert_eq!(
        open.next(),
        Some(TownCommand::CastleGate {
            town: T0,
            target: T1
        })
    );
    assert_eq!((open.next(), open.next()), (None, None));
    let mut closed =
        crate::town::gate::listed(&game, &rules, (T1, RED, game.towns().get(T1)), None);
    assert_eq!(closed.next(), None);
}
