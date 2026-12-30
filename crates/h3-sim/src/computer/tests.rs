//! Tests of the computer player hosted (E31 T2a): whole games of the committed generated maps
//! (`fixtures/maps/`) with every player the original's computer, at every difficulty: every
//! command legal, each turn within its bound, each command the same on copies, the same game for
//! the same seed; the garrison steps on the original packs' values.

use std::sync::{Arc, LazyLock};

use h3_adventure::{AdventureCommand, Pos};
use h3_content::ResourceId;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::computer::{
    AnswerError, Census, Memory, OWN, PLACES, Reply, STAY, choose, choose_fair, choose_or_ask,
};
use h3_game::{
    Actor, GameCommand, GameRuleset, GameSetup, GameState, NoopSink, TimedEventSetup, apply,
};
use h3_kernel::{Rng, StreamId};
use h3_towns::{
    BuildingsSetup, GarrisonCreature, GarrisonStack, SlotSet, TownCommand, TownHeroChange,
};
use proptest::prelude::*;

use super::*;

pub(crate) const MAPS: [&[u8]; 5] = [
    include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m"),
    include_bytes!("../../../../fixtures/maps/e09-towns-36.h3m"),
    include_bytes!("../../../../fixtures/maps/e09-builds-36.h3m"),
    include_bytes!("../../../../fixtures/maps/e09-taverns-36.h3m"),
    include_bytes!("../../../../fixtures/maps/e09-guild-36.h3m"),
];

fn rules(profile: &str) -> GameRuleset {
    let (core, part) =
        h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, profile).unwrap();
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ],
        profile,
    )
    .unwrap();
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile).unwrap();
    GameRuleset::new(
        Arc::new(core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(towns),
    )
    .unwrap()
}

pub(crate) static FAITHFUL: LazyLock<GameRuleset> = LazyLock::new(|| rules("base:faithful"));

/// The setup of map `map` at `difficulty`.
pub(crate) fn setup(map: usize, difficulty: u8) -> GameSetup {
    let raw = h3_map::read(MAPS[map], &h3_map::Limits::default()).unwrap();
    let mut setup = h3_map::import(&raw, &FAITHFUL).unwrap();
    setup.difficulty = difficulty;
    setup
}

/// The game of `setup`, made endless (E10 decision 26, the fixtures' switch): the E08 duel's
/// players start without a town, and the plans play whole weeks on it.
fn game(setup: &GameSetup, seed: u64) -> GameState {
    GameState::new(&FAITHFUL, setup, seed).unwrap().endless()
}

// covers: CPU-TRN-001, CPU-TRN-002, CPU-TRN-004
#[test]
fn the_town_maps_computers_play_a_week_and_go_into_their_garrisons() {
    let setup = setup(1, 1);
    let played = play(&FAITHFUL, game(&setup, 1), 1, 7, true, Variant::Faithful).unwrap();
    assert_eq!(played.day, 8);
    // Blue's Yog stands on the Tower's entrance: done at once, it goes into the garrison.
    assert!(played.garrison_moves[0] > 0, "{played:?}");
    assert_eq!(played.turns, 14);
    // The same seed plays the same game; another seed's draws differ.
    assert_eq!(
        play(&FAITHFUL, game(&setup, 1), 1, 7, false, Variant::Faithful),
        Ok(played.clone())
    );
    assert_ne!(
        play(&FAITHFUL, game(&setup, 2), 2, 7, false, Variant::Faithful)
            .unwrap()
            .hash,
        played.hash
    );
}

/// The town map's blue Tower (TownId 6, entered on (29, 10)).
const TOWER: TownId = TownId::new(6);

// covers: CPU-TRN-003, CPU-TRN-004, CPU-WLK-001
#[test]
fn a_garrison_hero_done_swaps_back_with_a_weaker_visitor() {
    // Blue's Gurnisson placed below the Tower's entrance, both walled in by rock but where heroes
    // stand (T2j: the heroes walk, here nowhere but onto the entrance); on day 1 Yog goes into the
    // garrison.
    let mut setup = setup(1, 1);
    let gurnisson = 5;
    setup.heroes[gurnisson].pos = Pos::new(29, 11, 0);
    let width = usize::from(setup.map.width);
    for y in 8..=13_u16 {
        for x in 26..=32_u16 {
            let heroed = setup.heroes.iter().any(|h| h.pos == Pos::new(x, y, 0));
            if !heroed && (x != 29 || !(10..=11).contains(&y)) {
                let at = usize::from(y) * width + usize::from(x);
                setup.map.tiles[at].terrain = h3_content::TerrainId::from_raw(9);
            }
        }
    }
    let mut state = game(&setup, 3);
    let blue = PlayerId::new(1);
    let mut memories = [Memory::new(), Memory::new()];
    let mut rng = Rng::for_stream(3, StreamId::AGENT);
    let mut streams: Vec<Rng> = (0..2)
        .map(|i| Rng::for_stream(3, StreamId::seat(i)))
        .collect();
    let mut moves = Vec::new();
    let mut entered = false;
    while state.day() <= 2 {
        if let Some((actor, command)) = battle_command(&state, &FAITHFUL, &mut streams, &mut rng) {
            apply(&mut state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
            continue;
        }
        let acting = state.turn_group()[0];
        if state.day() == 2 && acting == blue && !entered {
            // Day 2: Gurnisson on the entrance, its garrison held by Yog.
            assert_eq!(
                state.adventure().town_hero(TOWER).map(|h| h.id),
                Some(HeroId::new(4))
            );
            if state.adventure().town_visitor(TOWER).is_none() {
                let step = GameCommand::Adventure(AdventureCommand::MoveHero {
                    hero: HeroId::new(5),
                    path: vec![Pos::new(29, 10, 0)],
                });
                apply(
                    &mut state,
                    &FAITHFUL,
                    Actor::Player(blue),
                    step,
                    &mut NoopSink,
                )
                .unwrap();
            }
            entered = true;
        }
        let memory = &mut memories[usize::from(acting.raw())];
        let command = choose(&state, &FAITHFUL, acting, memory, &mut rng).unwrap();
        // The garrison's moves (since E31 T3c the middle also builds).
        let heroes = matches!(command, GameCommand::Town(TownCommand::Heroes { .. }));
        if state.day() == 2 && acting == blue && heroes {
            moves.push(command.clone());
        }
        apply(
            &mut state,
            &FAITHFUL,
            Actor::Player(acting),
            command,
            &mut NoopSink,
        )
        .unwrap();
    }
    // Gurnisson, done on the entrance, swaps with Yog, awake in the garrison; Yog, done in its
    // turn, finds Gurnisson's weaker army in the garrison and the two change places again.
    let swap = GameCommand::Town(TownCommand::Heroes {
        town: TOWER,
        change: TownHeroChange::Swap,
    });
    assert_eq!(moves, [swap.clone(), swap]);
    assert_eq!(
        state.adventure().town_hero(TOWER).map(|h| h.id),
        Some(HeroId::new(4))
    );
}

/// A town map's setup (`map` from 1: the town maps) at `difficulty` with its towns made random
/// (E31 T3g, the property tests over the towns): town k's buildings the custom set of the bits
/// `built[k]` (the slots' bits, none forbidden), its garrison the stacks `garrisons[k]` (each a
/// level 1 to 7, its upgrade or not, a count; slots in order), and on day 1 each player's
/// treasury moved by `gifts[p]` (a timed event for every kind of player; an amount takes, never
/// below 0).
pub(crate) fn random_towns(
    map: usize,
    difficulty: u8,
    built: &[u64],
    garrisons: &[Vec<(u8, bool, u32)>],
    gifts: &[[i32; 7]],
) -> GameSetup {
    let mut setup = setup(map, difficulty);
    for (k, town) in setup.towns.iter_mut().enumerate() {
        town.buildings = BuildingsSetup::Custom {
            built: SlotSet::from_bits(built[k % built.len()]),
            forbidden: SlotSet::EMPTY,
        };
        let stacks = &garrisons[k % garrisons.len()];
        town.garrison = Some(
            (0..=u8::MAX)
                .zip(stacks)
                .map(|(slot, &(level, upgraded, count))| GarrisonStack {
                    slot,
                    creature: GarrisonCreature::Random { level, upgraded },
                    count,
                })
                .collect(),
        );
    }
    for (index, gift) in (0..=u8::MAX).zip(gifts).take(setup.players.len()) {
        let resources: Vec<(ResourceId, i32)> = (0..=u16::MAX)
            .zip(gift)
            .filter(|&(_, &amount)| amount != 0)
            .map(|(resource, &amount)| (ResourceId::from_raw(resource), amount))
            .collect();
        if !resources.is_empty() {
            let message = u16::try_from(setup.events.len()).unwrap();
            setup.events.push(TimedEventSetup {
                players: vec![PlayerId::new(index)],
                human: true,
                computer: true,
                first_day: 1,
                interval: 0,
                resources,
                message,
            });
        }
    }
    setup
}

/// A day's resources moved (E31 T3g): wood and ore, the rare four, gold.
pub(crate) fn gift() -> impl Strategy<Value = [i32; 7]> {
    (
        [-30_i32..40, -15..20, -30..40, -15..20, -15..20, -15..20],
        -20_000_i32..30_000,
    )
        .prop_map(|(some, gold)| [some[0], some[1], some[2], some[3], some[4], some[5], gold])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    // covers: CPU-TWN-006, CPU-TWN-010, CPU-TWN-013, CPU-TWN-016, CPU-TRD-005, CPU-TRN-006
    #[test]
    fn the_computer_plays_random_towns_legally_at_every_difficulty(
        map in 1..MAPS.len(),
        difficulty in 0_u8..5,
        seed in any::<u64>(),
        days in 1_u32..8,
        built in proptest::collection::vec(any::<u64>(), 1..6),
        garrisons in proptest::collection::vec(
            proptest::collection::vec((1_u8..=7, any::<bool>(), 1_u32..40), 0..5),
            1..6,
        ),
        gifts in proptest::collection::vec(gift(), 8),
    ) {
        // Whatever the towns hold, the treasuries and the difficulty: every command the
        // computer gives in its builds, trades, hires, recruits and visits is legal, the same on
        // copies, and each turn within its bound.
        let setup = random_towns(map, difficulty, &built, &garrisons, &gifts);
        let state = GameState::new(&FAITHFUL, &setup, seed);
        // A building set the build refuses (a slot the faction lacks, the Grail's): not a town.
        prop_assume!(state.is_ok());
        let state = state.unwrap().endless();
        let played = play(&FAITHFUL, state, seed, days, true, Variant::Faithful);
        prop_assert_eq!(played.map(|played| played.day), Ok(days + 1));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    // covers: CPU-TRN-001, CPU-TRN-002, CPU-TRN-003, CPU-TRN-004
    #[test]
    fn the_computer_plays_the_generated_maps_legally_at_every_difficulty(
        map in 0..MAPS.len(),
        difficulty in 0_u8..5,
        seed in any::<u64>(),
        days in 1_u32..8,
    ) {
        let played = play(&FAITHFUL, game(&setup(map, difficulty), seed), seed, days, true, Variant::Faithful);
        prop_assert_eq!(played.map(|played| played.day), Ok(days + 1));
    }
}

// covers: CPU-TRN-006
#[test]
fn a_level_up_a_build_opens_is_answered_before_the_builds_go_on() {
    // The property test's case (E31 T3g): on the guild map at Easy, red's Dungeon (T1) holds the
    // Academy of Battle Scholars, and its hero standing in it from the start has never visited
    // its buildings; the middle's build of the Harpy Loft visits them (TWN-ONC-001), the
    // Academy's 1 000 experience opens a level-up, which the computer answers before the next
    // build or recruit (the engine refuses every other command while it is open).
    let built = [17_110_907_095_845_246_543_u64];
    let garrisons = vec![vec![(1_u8, false, 2_u32), (3, true, 14), (5, false, 3)]];
    let gifts = [
        [20, 5, 1, 9, 8, -10, 13_870],
        [-26, -9, -28, 13, 0, 10, -13_205],
        [21, 19, 11, 19, 13, 4, 16_776],
        [28, 10, -19, 9, 15, -5, 16_539],
        [23, 7, 36, -7, -3, 12, -10_550],
        [18, -9, -18, 2, 1, 0, -16_507],
        [20, 19, -30, -7, 12, -12, -7_856],
        [-25, 18, 38, -5, -1, 7, 29_050],
    ];
    let setup = random_towns(4, 0, &built, &garrisons, &gifts);
    let state = GameState::new(&FAITHFUL, &setup, 0).unwrap().endless();
    let played = play(&FAITHFUL, state, 0, 1, true, Variant::Faithful).unwrap();
    assert_eq!(played.day, 2);
    assert!(played.answers > 0, "{played:?}");
}

#[test]
fn a_host_names_its_seats_and_restarts_fresh() {
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    // A player the game does not have is none of its seats.
    let host = Host::new(
        3,
        2,
        &[Seat::Player(blue), Seat::Player(PlayerId::new(5))],
        Variant::Faithful,
    );
    assert_eq!(host.seats().collect::<Vec<_>>(), [Seat::Player(blue)]);
    assert!(host.hosts(Seat::Player(blue)));
    assert!(!host.hosts(Seat::Player(red)) && !host.hosts(Seat::Neutral));
    assert_eq!(host.memory(blue), Some(&Memory::new()));
    assert_eq!(host.memory(red), None);
    // Its census (E31 T5e1) a hosted player's alone.
    let mut counted = host.clone();
    assert_eq!(counted.take_census(blue), Some(Census::default()));
    assert_eq!(counted.take_census(red), None);
    assert_eq!(counted.take_census(PlayerId::new(5)), None);
    let every = Host::every(3, 2, Variant::Faithful);
    let seats = [Seat::Player(red), Seat::Player(blue), Seat::Neutral];
    assert_eq!(every.seats().collect::<Vec<_>>(), seats);
    assert_eq!(every.restarted(3), every);
    assert_ne!(every.restarted(4), every);
    // The variant (E31 T6f2) is the host's for its life: a restart keeps it.
    let fair = Host::every(3, 2, Variant::Fair);
    assert!(seats.iter().all(|&seat| {
        (every.variant_of(seat), fair.variant_of(seat))
            == (Some(Variant::Faithful), Some(Variant::Fair))
    }));
    assert_eq!(host.variant_of(Seat::Player(red)), None);
    assert_eq!(host.variant_of(Seat::Neutral), None);
    assert_ne!(fair, every);
    assert_eq!(fair.restarted(4), Host::every(4, 2, Variant::Fair));
    // A host of the town map's game plays `play`'s commands in its variant: a battle's first, then
    // the players'.
    let setup = setup(1, 1);
    for variant in [Variant::Faithful, Variant::Fair] {
        let mut state = game(&setup, 1);
        let mut host = Host::every(1, 2, variant);
        while state.day() <= 2 {
            let (actor, command) = host.next(&state, &FAITHFUL).unwrap();
            apply(&mut state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
        }
        let played = play(&FAITHFUL, game(&setup, 1), 1, 2, false, variant).unwrap();
        assert_eq!(state.state_hash(), played.hash, "{variant:?}");
        assert_ne!(host, Host::every(1, 2, variant));
    }
}

/// E31 T7b1 (AI-Q95; ADR-0030 point 14): a host seats each seat in its own variant for its life,
/// a real game's host ([`Host::new`]) one for every seat.
#[test]
fn a_seated_host_keeps_each_seats_variant() {
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let (faithful, fair) = (Variant::Faithful, Variant::Fair);
    let seats = [Seat::Player(red), Seat::Player(blue), Seat::Neutral];
    // Every seat in one variant: the real game's host.
    for variant in [faithful, fair] {
        let alike: Vec<_> = seats.iter().map(|&seat| (seat, variant)).collect();
        assert_eq!(Host::seated(3, 2, &alike), Host::every(3, 2, variant));
        assert_eq!(Host::seated(3, 2, &alike), Host::new(3, 2, &seats, variant));
    }
    // The head to head's: a variant each player, a seat named twice its first, a player the game
    // does not have none of its seats.
    let duel = Host::seated(
        3,
        2,
        &[
            (Seat::Player(red), fair),
            (Seat::Player(blue), faithful),
            (Seat::Player(red), faithful),
            (Seat::Player(PlayerId::new(5)), fair),
            (Seat::Neutral, faithful),
        ],
    );
    assert_eq!(duel.seats().collect::<Vec<_>>(), seats);
    let variants = seats.map(|seat| duel.variant_of(seat));
    assert_eq!(variants, [Some(fair), Some(faithful), Some(faithful)]);
    // A restart keeps each seat's variant, with fresh memories and the new seed's streams.
    let restarted = duel.restarted(4);
    assert_eq!(seats.map(|seat| restarted.variant_of(seat)), variants);
    assert_ne!(restarted, duel);
    assert_eq!(restarted.restarted(3), duel);
    // The neutral seat's unowned sides: by the variant of the hosted player they fight, else
    // (an outside seat's, nobody's) the neutral seat's own; none without the neutral seat.
    let (attacker, defender) = (BattleSide::Attacker, BattleSide::Defender);
    assert_eq!(
        duel.unowned_variant([Some(red), None], defender),
        Some(fair)
    );
    assert_eq!(
        duel.unowned_variant([None, Some(blue)], attacker),
        Some(faithful)
    );
    let blue_alone = Host::seated(
        3,
        2,
        &[(Seat::Player(blue), faithful), (Seat::Neutral, fair)],
    );
    assert_eq!(
        blue_alone.unowned_variant([Some(red), None], defender),
        Some(fair)
    );
    assert_eq!(
        blue_alone.unowned_variant([Some(blue), None], defender),
        Some(faithful)
    );
    assert_eq!(
        blue_alone.unowned_variant([None, None], defender),
        Some(fair)
    );
    let no_neutral = Host::seated(3, 2, &[(Seat::Player(blue), faithful)]);
    assert_eq!(
        no_neutral.unowned_variant([Some(red), None], defender),
        None
    );
}

/// E31 T7b1 (AI-Q94, AI-Q95): a host with the fair variant on red and the faithful one on blue
/// plays the E08 duel (its wandering monsters fought from day 1): each player's commands are its
/// own variant's entry on its own memory and stream (red's differ from the faithful entry's on
/// the same memory and stream at least once), each unowned battle side the battle seat of its
/// foe's variant from the system's stream, every command applied; with the seats swapped the
/// game differs.
#[test]
fn a_duel_host_plays_each_player_and_its_neutrals_in_its_variant() {
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let (faithful, fair) = (Variant::Faithful, Variant::Fair);
    let setup = setup(0, 1);
    let duel = |red_variant: Variant, blue_variant: Variant| {
        let seats = [
            (Seat::Player(red), red_variant),
            (Seat::Player(blue), blue_variant),
            (Seat::Neutral, faithful),
        ];
        let mut state = game(&setup, 2);
        let mut host = Host::seated(2, state.players(), &seats);
        let (mut unowned, mut apart) = (0_u32, 0_u32);
        while state.day() <= 3 {
            let before = host.clone();
            let (actor, command) = host.next(&state, &FAITHFUL).unwrap();
            match (actor, &command) {
                (Actor::System, GameCommand::Battle(command)) => {
                    let battle = state.unowned_battle().unwrap();
                    let side = battle.state().side_to_act().unwrap();
                    let foe = battle.owners()[side.opponent().index()].unwrap();
                    let variant = before.variant_of(Seat::Player(foe)).unwrap();
                    let mut system = before.system.clone().unwrap().0;
                    let expected = fight(variant, battle.state(), &FAITHFUL, side, &mut system);
                    assert_eq!(command, &expected);
                    assert_eq!(host.system.as_ref().map(|s| &s.0), Some(&system));
                    unowned += 1;
                }
                (Actor::Player(player), command) if !matches!(command, GameCommand::Battle(_)) => {
                    let Computer {
                        memory,
                        stream,
                        variant,
                    } = before.players[player.index()].clone().unwrap();
                    let own = |entry: Variant| {
                        let (mut memory, mut stream) = (memory.clone(), stream.clone());
                        entry.choose(&state, &FAITHFUL, player, &mut memory, &mut stream)
                    };
                    assert_eq!(own(variant).as_ref(), Some(command), "{player:?}");
                    assert_eq!(
                        variant,
                        if player == red {
                            red_variant
                        } else {
                            blue_variant
                        }
                    );
                    if player == red && own(faithful) != own(fair) {
                        apart += 1;
                    }
                }
                _ => {}
            }
            apply(&mut state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
        }
        (state.state_hash(), unowned, apart)
    };
    let (hash, unowned, apart) = duel(fair, faithful);
    assert!(unowned > 0 && apart > 0, "{unowned} {apart}");
    let (swapped, ..) = duel(faithful, fair);
    assert_ne!(hash, swapped);
    // Every seat in one variant: `play`'s game.
    for variant in [faithful, fair] {
        let (alike, ..) = duel(variant, variant);
        let played = play(&FAITHFUL, game(&setup, 2), 2, 3, false, variant).unwrap();
        // The duel's neutral seat's own variant (the faithful) plays no side: every foe is hosted.
        assert_eq!(alike, played.hash, "{variant:?}");
    }
}

/// E31 T5e2's finding 1 (T5f1, AI-Q66): a Psychic Elemental against two stacks of Wights, each
/// side played by the original's battle AI. The Wights defend every turn, the elemental's halved
/// strike (the undead are immune to the mind) never kills a Wight, which regenerates: a battle
/// with a human side would never end. Hidden (no human side, GAM-BAT-016), the simulation ends it
/// at its 31st round (BAT-END-004).
// covers: BAT-END-004
#[test]
fn the_endless_battle_of_the_sweep_ends_at_round_31_when_hidden() {
    use h3_contracts::{Army, ArmyStack, BattleSetup};
    let r = FAITHFUL.battle();
    let creature = |key: &str| r.creature_by_key(key).unwrap();
    let army = |stacks: &[(&str, u32)]| Army {
        stacks: (0u8..)
            .zip(stacks)
            .map(|(slot, &(key, count))| ArmyStack {
                slot,
                creature: creature(key),
                count,
            })
            .collect(),
    };
    let setup = BattleSetup {
        attacker: army(&[("ab:psychic_elemental", 1)]),
        defender: army(&[("base:wight", 2), ("base:wight", 4)]),
        difficulty: 1,
        ..BattleSetup::default()
    };
    let fight = |hidden: bool, seed: u64| {
        let mut battle = BattleState::new(r, &setup, seed).unwrap();
        if hidden {
            battle.hide(&setup);
        }
        let mut streams = [Rng::from_seed(seed), Rng::from_seed(seed + 100)];
        while battle.result().is_none() && battle.round() <= 100 {
            let side = battle.side_to_act().unwrap();
            let command = h3_battle_ai::choose(&battle, r, side, &mut streams[side.index()]);
            h3_battle::apply(&mut battle, r, side, command, &mut h3_battle::NoopSink).unwrap();
        }
        battle
    };
    for seed in 1..=3 {
        let fought = fight(false, seed);
        assert_eq!(
            (fought.result(), fought.round()),
            (None, 101),
            "seed {seed}"
        );
        let hidden = fight(true, seed);
        assert!(hidden.result().is_some(), "seed {seed}");
        assert_eq!(hidden.round(), h3_battle::HIDDEN_ROUNDS + 1, "seed {seed}");
    }
}

/// `seen` with the gaps of property 1 the world states cleared (`h3_game`'s `state/world.rs`):
/// another player's town's garrison-hero mark at the popup's top level.
fn comparable(mut seen: h3_game::GameObservation) -> h3_game::GameObservation {
    let viewer = seen.viewer;
    for town in (seen.towns.iter_mut()).filter(|town| town.owner != Some(viewer)) {
        if let Some(facts) = &mut town.owner_facts {
            facts.garrison_hero = false;
        }
    }
    seen
}

/// Every player's world of `state` shows it the game (but for [`comparable`]'s gaps) and is its
/// own world (E31 T6e4a: properties 1 and 3); the commands played so far name the place.
fn worlds_hold(state: &GameState, seed: u64, place: (usize, u32, usize)) {
    for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
        let world = state.world(&FAITHFUL, player, seed);
        let seen = |state: &GameState| {
            comparable(h3_game::observe(
                state,
                &FAITHFUL,
                h3_game::Viewer::Player(player),
            ))
        };
        assert_eq!(seen(&world), seen(state), "{player:?}'s world at {place:?}");
        assert_eq!(
            world.world(&FAITHFUL, player, seed),
            world,
            "{player:?} at {place:?}"
        );
    }
}

// covers: CPU-TRN-001
#[test]
fn every_players_world_of_the_played_maps_shows_it_the_game_and_is_its_own() {
    for map in 0..MAPS.len() {
        let mut state = game(&setup(map, 1), 3);
        let mut host = Host::every(3, state.players(), Variant::Faithful);
        let mut commands = 0_usize;
        while state.day() <= 7 {
            let (actor, command) = host.battle(&state, &FAITHFUL).unwrap_or_else(|| {
                let players = (0..=u8::MAX).zip(&mut host.players);
                players
                    .filter_map(|(index, computer)| {
                        let Computer { memory, stream, .. } = computer.as_mut()?;
                        let player = PlayerId::new(index);
                        choose(&state, &FAITHFUL, player, memory, stream)
                            .map(|command| (Actor::Player(player), command))
                    })
                    .next()
                    .unwrap()
            });
            // Every open decision, and a command in 11 besides.
            if matches!(command, GameCommand::Answer(_)) || commands.is_multiple_of(11) {
                worlds_hold(&state, 0x5EED, (map, state.day(), commands));
            }
            apply(&mut state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
            commands += 1;
        }
    }
}

/// `state` played to day `days` with every player the fair variant (`choose_fair`, E31 T6f1) and
/// every battle side by a fair host's seat (`h3_battle_ai::choose_fair`, E31 T6f2; a game of
/// `seed`): every command applied (the game accepts each), and at each answer and every 7th
/// command the game's own world (another seed), which shows the player the game, gives the same
/// command, memory and stream (one projection, one command). `map` names the place in a failure.
/// Returns its final hash: the fair [`play`]'s game's (the first map's is checked against it).
fn fair_days(mut state: GameState, seed: u64, days: u32, map: usize) -> u64 {
    let mut host = Host::every(seed, state.players(), Variant::Fair);
    let mut commands = 0_usize;
    while state.day() <= days {
        let place = (map, state.day(), commands);
        let (actor, command) = host.battle(&state, &FAITHFUL).unwrap_or_else(|| {
            let players = (0..=u8::MAX).zip(&mut host.players);
            players
                .filter_map(|(index, computer)| {
                    let Computer { memory, stream, .. } = computer.as_mut()?;
                    let player = PlayerId::new(index);
                    let (before, drawn) = (memory.clone(), stream.clone());
                    let command = choose_fair(&state, &FAITHFUL, player, memory, stream)?;
                    if matches!(command, GameCommand::Answer(_)) || commands.is_multiple_of(7) {
                        let twin = state.world(&FAITHFUL, player, 0x5EED);
                        let (mut again, mut other) = (before, drawn);
                        let twice = choose_fair(&twin, &FAITHFUL, player, &mut again, &mut other);
                        assert_eq!(twice.as_ref(), Some(&command), "{player:?} at {place:?}");
                        assert_eq!((&again, &other), (&*memory, &*stream), "at {place:?}");
                    }
                    Some((Actor::Player(player), command))
                })
                .next()
                .unwrap_or_else(|| panic!("no command at {place:?}"))
        });
        apply(&mut state, &FAITHFUL, actor, command.clone(), &mut NoopSink)
            .unwrap_or_else(|e| panic!("{command:?} at {place:?}: {e:?}"));
        commands += 1;
    }
    state.state_hash()
}

// covers: CPU-TRN-007
#[test]
fn the_fair_variant_plays_the_played_maps_a_week_and_one_projection_gives_one_command() {
    for map in 0..MAPS.len() {
        let hash = fair_days(game(&setup(map, 1), 3), 3, 7, map);
        // The fair host's game (E31 T6f2): `play`'s in the fair variant.
        if map == 0 {
            let played = play(&FAITHFUL, game(&setup(0, 1), 3), 3, 7, false, Variant::Fair);
            assert_eq!(played.unwrap().hash, hash);
        }
    }
}

/// `state` played on by `host` to the end of day `day`, its streams begun anew under `seed` and
/// the commands accepted before each day (`accepted`, E24 L2: as the map client's host at each
/// point a human may save at).
fn days_reseeded(state: &mut GameState, host: &mut Host, (seed, accepted): (u64, &mut u64)) {
    let day = state.day();
    host.reseed(seed ^ *accepted);
    while state.day() == day {
        let (actor, command) = host.next(state, &FAITHFUL).unwrap();
        apply(state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
        *accepted += 1;
    }
}

// covers: CPU-TRN-007
#[test]
fn a_host_remade_from_its_memories_plays_on_as_the_one_it_was_saved_from() {
    // E24 L2: a save keeps the variant and each computer's memory; the streams begin anew at the
    // day by the commands accepted, so nothing else is kept.
    for variant in [Variant::Fair, Variant::Faithful] {
        let (seed, mut accepted) = (3, 0);
        let mut state = game(&setup(1, 1), seed);
        let mut host = Host::every(seed, state.players(), variant);
        // Its turns shown (E24 L6): the heroes selected are kept, by a memory remembered too.
        host.show(true);
        for _ in 0..3 {
            days_reseeded(&mut state, &mut host, (seed, &mut accepted));
        }
        let (mut loaded, mut again) = (state.clone(), accepted);
        let mut remade = Host::every(seed, state.players(), variant);
        remade.show(true);
        let players = || (0..2).map(PlayerId::new);
        let before: Vec<_> = players().map(|player| host.take_selected(player)).collect();
        assert!(before.iter().all(|heroes| !heroes.is_empty()), "{before:?}");
        for player in players() {
            let kept = host.memory(player).unwrap().encode();
            assert!(remade.remember(player, Memory::decode(&kept).unwrap()));
        }
        // A player the game does not have, or an outside seat, remembers nothing.
        assert!(!remade.remember(PlayerId::new(7), Memory::new()));
        for _ in 0..3 {
            days_reseeded(&mut state, &mut host, (seed, &mut accepted));
            days_reseeded(&mut loaded, &mut remade, (seed, &mut again));
        }
        assert_eq!((state.state_hash(), accepted), (loaded.state_hash(), again));
        assert_eq!(remade, host);
        for player in players() {
            let selected = host.take_selected(player);
            assert_eq!(remade.take_selected(player), selected);
            assert!(!selected.is_empty());
            assert_eq!(host.take_selected(player), []);
        }
        // An outside seat selects nobody.
        assert_eq!(host.take_selected(PlayerId::new(7)), []);
    }
    // An outside seat has no stream to begin anew, the neutral seat's begins with the others'.
    let seats = [Seat::Player(PlayerId::new(1)), Seat::Neutral];
    let mut one = Host::new(3, 2, &seats, Variant::Fair);
    one.reseed(4);
    assert_eq!(one, Host::new(4, 2, &seats, Variant::Fair));
    let mut alone = Host::new(3, 2, &seats[..1], Variant::Fair);
    alone.reseed(4);
    assert_eq!(alone, Host::new(4, 2, &seats[..1], Variant::Fair));
    assert!(!one.remember(PlayerId::new(0), Memory::new()));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    // covers: CPU-TRN-007
    #[test]
    fn the_fair_variant_plays_random_towns_legally_and_one_projection_gives_one_command(
        map in 1..MAPS.len(),
        difficulty in 0_u8..5,
        seed in any::<u64>(),
        days in 1_u32..8,
        built in proptest::collection::vec(any::<u64>(), 1..6),
        garrisons in proptest::collection::vec(
            proptest::collection::vec((1_u8..=7, any::<bool>(), 1_u32..40), 0..5),
            1..6,
        ),
        gifts in proptest::collection::vec(gift(), 8),
    ) {
        // As the faithful's random towns: whatever the towns, treasuries and difficulty.
        let setup = random_towns(map, difficulty, &built, &garrisons, &gifts);
        let state = GameState::new(&FAITHFUL, &setup, seed);
        prop_assume!(state.is_ok());
        fair_days(state.unwrap().endless(), seed, days, map);
    }
}

/// What [`asked_days`] saw of a game.
#[derive(Debug, Default)]
struct Questions {
    /// The questions asked.
    asked: usize,
    /// The most places one listed.
    most: usize,
    /// The places left out, over all of them.
    dropped: u32,
    /// The most commands of one player's turn.
    turn: u32,
}

/// `state` played to day `days` as [`fair_days`], every player by [`choose_or_ask`], each question
/// answered by `answer` with one of its rows (E13 T2, ADR-0034): every command applied (the game
/// accepts each), each turn within its bound ([`turn_bound`]). An open question stays the same without
/// an answer and is refused one past its rows, the memory and the stream unchanged; its memory
/// reads back from its encoding, and the world of the game asks the same. Where `own` the game is
/// [`choose_fair`]'s too: its command, memory and stream at each command.
fn asked_days(
    mut state: GameState,
    (seed, days, map): (u64, u32, usize),
    own: bool,
    mut answer: impl FnMut(usize) -> usize,
) -> (Questions, u64) {
    let mut host = Host::every(seed, state.players(), Variant::Fair);
    let mut seen = Questions::default();
    let (mut turn, mut bound) = (0, u32::MAX);
    while state.day() <= days {
        let place = (map, state.day(), turn);
        if turn == 0 {
            let mut players = (0..=u8::MAX).take(state.players()).map(PlayerId::new);
            let acting = players.find(|&player| state.is_acting(player));
            bound = acting.map_or(u32::MAX, |player| turn_bound(&state, player));
        }
        let (actor, command) = host.battle(&state, &FAITHFUL).unwrap_or_else(|| {
            let players = (0..=u8::MAX).zip(&mut host.players);
            players
                .filter_map(|(index, computer)| {
                    let Computer { memory, stream, .. } = computer.as_mut()?;
                    let player = PlayerId::new(index);
                    let mut fair = own.then(|| (memory.clone(), stream.clone()));
                    let mut row = None;
                    let command = loop {
                        let before =
                            (memory.question().is_none()).then(|| (memory.clone(), stream.clone()));
                        let reply =
                            choose_or_ask(&state, &FAITHFUL, player, memory, stream, row).unwrap();
                        match reply? {
                            Reply::Command(command) => break command,
                            Reply::Question => {}
                        }
                        let question = memory.question().unwrap().clone();
                        let rows = question.rows();
                        assert!((2..=128).contains(&rows), "{rows} rows at {place:?}");
                        assert!(question.own.is_some() || rows > PLACES);
                        let costs = question.places.iter().map(|goal| (goal.cost, goal.pos));
                        assert!(costs.is_sorted_by(|a, b| a < b), "{question:?}");
                        assert_eq!(Memory::decode(&memory.encode()).as_ref(), Ok(&*memory));
                        // Without an answer, and with one of no row: the same question.
                        let open = (memory.clone(), stream.clone());
                        let again = choose_or_ask(&state, &FAITHFUL, player, memory, stream, None);
                        assert_eq!(again, Ok(Some(Reply::Question)));
                        let past =
                            choose_or_ask(&state, &FAITHFUL, player, memory, stream, Some(rows));
                        assert_eq!(past, Err(AnswerError::NoSuchRow(rows)));
                        assert_eq!((&open.0, &open.1), (&*memory, &*stream));
                        if let Some((mut memory, mut stream)) =
                            before.filter(|_| seen.asked.is_multiple_of(7))
                        {
                            let twin = state.world(&FAITHFUL, player, 0x5EED);
                            let (memory, stream) = (&mut memory, &mut stream);
                            let twice =
                                choose_or_ask(&twin, &FAITHFUL, player, memory, stream, None);
                            assert_eq!(twice, Ok(Some(Reply::Question)));
                            assert_eq!((&open.0, &open.1), (&*memory, &*stream), "{place:?}");
                        }
                        seen.asked += 1;
                        seen.most = seen.most.max(question.places.len());
                        seen.dropped += question.dropped;
                        row = Some(answer(rows));
                    };
                    if let Some((fair, drawn)) = &mut fair {
                        let chosen = choose_fair(&state, &FAITHFUL, player, fair, drawn);
                        assert_eq!(chosen.as_ref(), Some(&command), "{player:?} at {place:?}");
                        assert_eq!((&*fair, &*drawn), (&*memory, &*stream), "at {place:?}");
                    }
                    Some((Actor::Player(player), command))
                })
                .next()
                .unwrap_or_else(|| panic!("no command at {place:?}"))
        });
        turn += 1;
        seen.turn = seen.turn.max(turn);
        assert!(turn <= bound, "a turn past {bound} at {place:?}");
        if command == GameCommand::EndTurn {
            turn = 0;
        }
        apply(&mut state, &FAITHFUL, actor, command.clone(), &mut NoopSink)
            .unwrap_or_else(|e| panic!("{command:?} at {place:?}: {e:?}"));
    }
    (seen, state.state_hash())
}

/// An agent's stream of `seed` as the answers' [`asked_days`]: any row.
pub(crate) fn any_row(seed: u64) -> impl FnMut(usize) -> usize {
    let mut rng = Rng::for_stream(seed, StreamId::AGENT);
    move |rows| {
        let last = u32::try_from(rows - 1).unwrap();
        usize::try_from(rng.range_inclusive(0, last)).unwrap()
    }
}

// covers: CPU-TRN-007
#[test]
fn an_agent_that_takes_the_first_row_plays_the_fair_player_s_game() {
    for map in 0..MAPS.len() {
        let start = || game(&setup(map, 1), 3);
        let (seen, hash) = asked_days(start(), (3, 7, map), true, |_| OWN);
        assert_eq!(hash, fair_days(start(), 3, 7, map), "map {map}");
        assert!(seen.asked > 0, "map {map}: {seen:?}");
    }
}

// covers: CPU-TRN-007
#[test]
fn an_agent_that_keeps_its_heroes_moves_none() {
    let start = game(&setup(1, 1), 3);
    let stood = |state: &GameState| -> Vec<(HeroId, Pos)> {
        let heroes = state.adventure().heroes().iter();
        heroes.map(|hero| (hero.id, hero.pos)).collect()
    };
    let before = stood(&start);
    let mut state = start;
    let mut host = Host::every(3, state.players(), Variant::Fair);
    let Computer { memory, stream, .. } = host.players[0].as_mut().unwrap();
    let mut row = None;
    let mut asked = Vec::new();
    loop {
        let reply = choose_or_ask(&state, &FAITHFUL, PlayerId::new(0), memory, stream, row);
        row = match reply.unwrap().unwrap() {
            Reply::Question => {
                asked.push(memory.question().unwrap().hero);
                Some(STAY)
            }
            Reply::Command(GameCommand::EndTurn) => break,
            Reply::Command(command) => {
                let actor = Actor::Player(PlayerId::new(0));
                apply(&mut state, &FAITHFUL, actor, command, &mut NoopSink).unwrap();
                None
            }
        };
    }
    assert!(!asked.is_empty());
    // Each hero is asked once a day; none left its tile but into its town's garrison.
    let mut once = asked.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), asked.len(), "{asked:?}");
    assert!(stood(&state).iter().all(|hero| before.contains(hero)));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    // covers: CPU-TRN-007
    #[test]
    fn an_agent_s_answers_play_random_towns_legally_and_the_first_row_the_fair_player_s_game(
        map in 1..MAPS.len(),
        difficulty in 0_u8..5,
        seed in any::<u64>(),
        days in 1_u32..8,
        own in any::<bool>(),
        built in proptest::collection::vec(any::<u64>(), 1..6),
        garrisons in proptest::collection::vec(
            proptest::collection::vec((1_u8..=7, any::<bool>(), 1_u32..40), 0..5),
            1..6,
        ),
        gifts in proptest::collection::vec(gift(), 8),
    ) {
        let setup = random_towns(map, difficulty, &built, &garrisons, &gifts);
        let state = GameState::new(&FAITHFUL, &setup, seed);
        prop_assume!(state.is_ok());
        let mut row = any_row(seed);
        let answer = |rows| if own { OWN } else { row(rows) };
        asked_days(state.unwrap().endless(), (seed, days, map), own, answer);
    }
}
