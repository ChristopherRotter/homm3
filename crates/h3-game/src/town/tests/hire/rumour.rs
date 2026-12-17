//! Tests of the tavern's rumour in a game (E24 M6 T6c1a, design note `E24-design-m6.md` §6.33;
//! GAM-RUM-001 to -005; MCL-Q222, MCL-Q223): drawn at the build and on each week's first day from
//! its own stream, a map's rumours by index, the statistics' single leaders from day 2, the
//! buried Grail's region or its tile's terrain, and told to a human player while its tavern may
//! open. On the hire tests' game: red's T0 on (1, 1) and blue's T1 on (3, 0), each with a Tavern,
//! red's hero 0 on (0, 0) with 9 imps, on a 4 × 4 map whose tile (3, 3) is of terrain 1.

use alloc::collections::BTreeSet;
use core::num::{NonZeroU8, NonZeroU16};

use h3_adventure::{GrailSetup, RumourParams};
use h3_content::TerrainId;

use super::*;
use crate::rumour::leader;
use crate::{HeroArmy, LeaderStatistic, Region, Rumour, Viewer, rumour};

/// The base pack's parameters with four text rows and `odds`.
fn params(odds: [u8; 3]) -> RumourParams {
    RumourParams {
        texts: NonZeroU16::new(4).unwrap(),
        odds,
        leader: 79,
        leader_tries: NonZeroU8::new(200).unwrap(),
        direction: 50,
        regions: [33, 66],
    }
}

/// The hire tests' rules with the rumours' `params`, the imp worth 50 and the gog 100.
fn rumour_rules(params: RumourParams) -> GameRuleset {
    rules_in_parts(
        ("t:faithful", false),
        |core| {
            core.creatures[0].info.ai_value = 50;
            core.creatures[1].info.ai_value = 100;
        },
        |_| {},
        |part| part.params.as_mut().unwrap().rumours = Some(params),
    )
}

/// The hire tests' rules, without the rumours' parameters.
fn plain_rules() -> GameRuleset {
    rules()
}

/// The game's rumour as the engine keeps it.
fn kept(game: &GameState) -> Option<Rumour> {
    game.rumours().map(|rumours| rumours.rumour())
}

/// Red's turn and blue's: the next day.
fn next_day(rules: &GameRuleset, game: &mut GameState) {
    for player in [RED, BLUE] {
        run(rules, game, player, GameCommand::EndTurn).unwrap();
    }
}

/// Seven days on: the next week's first day.
fn next_week(rules: &GameRuleset, game: &mut GameState) {
    (0..7).for_each(|_| next_day(rules, game));
}

/// The text row of `rumour`, if it is a text rumour.
fn row(rumour: Option<Rumour>) -> Option<u16> {
    match rumour {
        Some(Rumour::Text { row }) => Some(row),
        _ => None,
    }
}

// covers: GAM-RUM-001, GAM-RUM-002
#[test]
fn the_rumour_is_drawn_at_the_build_and_anew_on_each_weeks_first_day() {
    let rules = rumour_rules(params([1, 0, 0]));
    let mut game = game(&rules, &towns_setup(&rules), 0);
    let mut rows = Vec::new();
    for week in 0..4 {
        let first = kept(&game);
        rows.extend(row(first));
        // The week's other days keep it.
        for _ in 0..6 {
            next_day(&rules, &mut game);
            assert_eq!(kept(&game), first, "{week}");
        }
        next_day(&rules, &mut game);
    }
    // Four weeks, four rows: each once (MCL-Q222: row 0 too), then a new round.
    let distinct: BTreeSet<u16> = rows.iter().copied().collect();
    assert_eq!((rows.len(), distinct), (4, (0..4).collect()));
    assert!(row(kept(&game)).is_some());
    // The same seed draws the same; the stream is the server's: a world has none.
    let again = self::game(&rules, &towns_setup(&rules), 0);
    let fresh = self::game(&rules, &towns_setup(&rules), 0);
    assert_eq!(kept(&again), kept(&fresh));
    assert_eq!(kept(&game.world(&rules, RED, 9)), None);
    // Without the parameters, no rumour.
    let plain = plain_rules();
    assert_eq!(kept(&self::game(&plain, &towns_setup(&plain), 0)), None);
}

// covers: GAM-RUM-001
#[test]
fn the_rumours_stream_moves_no_other_draw() {
    let (with, without) = (
        rumour_rules(params([32, 33, 35])),
        rumour_rules(params([1, 0, 0])),
    );
    let plain = plain_rules();
    let mut setup = towns_setup(&with);
    setup.rumours = 3;
    let mut games = [&with, &without, &plain].map(|rules| game(rules, &setup, 0));
    for _ in 0..15 {
        for (game, rules) in games.iter_mut().zip([&with, &without, &plain]) {
            next_day(rules, game);
        }
    }
    // What every player sees is the same whatever the rumours drew.
    for player in [RED, BLUE] {
        let seen = |at: usize, rules| observe(&games[at], rules, Viewer::Player(player));
        assert_eq!(seen(0, &with), seen(2, &plain));
        assert_eq!(seen(1, &without), seen(2, &plain));
    }
}

// covers: GAM-RUM-002
#[test]
fn a_maps_rumours_are_told_by_index_each_once_a_round() {
    let rules = rumour_rules(params([0, 1, 0]));
    let mut setup = towns_setup(&rules);
    setup.rumours = 2;
    let mut game = game(&rules, &setup, 0);
    let first = kept(&game);
    next_week(&rules, &mut game);
    let told = [first, kept(&game)];
    for index in 0..2 {
        assert!(told.contains(&Some(Rumour::Map { index })), "{told:?}");
    }
    // A map without rumours: a text rumour.
    setup.rumours = 0;
    assert!(row(kept(&self::game(&rules, &setup, 0))).is_some());
}

// covers: GAM-RUM-003
#[test]
fn a_statistics_leader_is_its_single_highest_player_none_on_a_tie() {
    let rules = rumour_rules(params([1, 0, 0]));
    let mut game = game(&rules, &towns_setup(&rules), 0);
    let gog = rules.core().creature_by_key("t:gog").unwrap();
    let garrison = |game: &mut GameState, town, count| {
        let army = vec![ArmyStack {
            slot: 0,
            creature: gog,
            count,
        }];
        game.adventure_with_heroes().0.set_town_garrison(town, army);
    };
    // No Obelisk visited: a tie at 0.
    assert_eq!(leader(&game, &rules, LeaderStatistic::Obelisks), None);
    // The army: red's with T0's gogs, then blue's with more in T1, then a tie.
    let army = |game: &GameState, player| {
        crate::town::thieves::value(game, &rules, crate::GuildRow::Army, player)
    };
    garrison(&mut game, T0, 50);
    assert!(army(&game, RED) > army(&game, BLUE));
    assert_eq!(leader(&game, &rules, LeaderStatistic::Army), Some(RED));
    garrison(&mut game, T1, 5_000);
    assert_eq!(leader(&game, &rules, LeaderStatistic::Army), Some(BLUE));
    // Each statistic by its own guild row (MCL-Q223 (1)).
    for statistic in LeaderStatistic::ALL {
        let row = match statistic {
            LeaderStatistic::Obelisks => crate::GuildRow::Obelisks,
            LeaderStatistic::Artifacts => crate::GuildRow::Artifacts,
            LeaderStatistic::Army => crate::GuildRow::Army,
            LeaderStatistic::Income => crate::GuildRow::Income,
        };
        let value = |player| crate::town::thieves::value(&game, &rules, row, player);
        let expected = match value(RED).cmp(&value(BLUE)) {
            core::cmp::Ordering::Greater => Some(RED),
            core::cmp::Ordering::Less => Some(BLUE),
            core::cmp::Ordering::Equal => None,
        };
        assert_eq!(leader(&game, &rules, statistic), expected, "{statistic:?}");
    }
}

// covers: GAM-RUM-003
#[test]
fn a_special_rumour_tells_a_leader_from_day_2_alone() {
    let mut special = params([0, 0, 1]);
    special.leader = 100;
    let rules = rumour_rules(special);
    let mut setup = towns_setup(&rules);
    setup.heroes[0].army = HeroArmy::Custom(vec![ArmyStack {
        slot: 0,
        creature: rules.core().creature_by_key("t:gog").unwrap(),
        count: 500,
    }]);
    let mut game = game(&rules, &setup, 0);
    // Day 1: no leader, and no Grail: a text rumour.
    assert!(row(kept(&game)).is_some());
    next_week(&rules, &mut game);
    let Some(Rumour::Leader { statistic, player }) = kept(&game) else {
        panic!("{:?}", kept(&game));
    };
    assert_eq!(leader(&game, &rules, statistic), Some(player));
}

/// The game of `rules` with the Grail buried on `anchor`.
fn grail_game(rules: &GameRuleset, anchor: Pos) -> GameState {
    let mut setup = towns_setup(rules);
    setup.map.grail = Some(GrailSetup { anchor, radius: 0 });
    game(rules, &setup, 0)
}

// covers: GAM-RUM-004
#[test]
fn the_grails_rumour_tells_its_region_or_its_terrain_never_its_tile() {
    let mut special = params([0, 0, 1]);
    special.leader = 0;
    special.direction = 100;
    let rules = rumour_rules(special);
    // Two places of one third tell one rumour (the 4 × 4 map's west and north: columns and rows
    // 0 and 1).
    let told = [Pos::new(0, 0, 0), Pos::new(1, 1, 0)].map(|at| kept(&grail_game(&rules, at)));
    let west = Some(Rumour::GrailRegion {
        region: Region::NorthWest,
        underground: false,
    });
    assert_eq!(told, [west, west]);
    let south = Some(Rumour::GrailRegion {
        region: Region::South,
        underground: false,
    });
    assert_eq!(kept(&grail_game(&rules, Pos::new(2, 3, 0))), south);
    // Its terrain: the tile's.
    special.direction = 0;
    let rules = rumour_rules(special);
    for (at, terrain) in [(Pos::new(3, 3, 0), 1), (Pos::new(2, 2, 0), 0)] {
        let terrain = TerrainId::from_raw(terrain);
        let told = kept(&grail_game(&rules, at));
        assert_eq!(told, Some(Rumour::GrailTerrain { terrain }), "{at:?}");
    }
    // Without a Grail: a text rumour.
    assert!(row(kept(&game(&rules, &towns_setup(&rules), 0))).is_some());
}

// covers: GAM-RUM-005
#[test]
fn a_human_player_is_told_the_rumour_while_its_tavern_may_open() {
    let rules = rumour_rules(params([1, 0, 0]));
    let mut game = game(&rules, &towns_setup(&rules), 0);
    let told = kept(&game);
    assert!(told.is_some());
    assert_eq!(rumour(&game, &rules, RED), told);
    // Outside its turn none, and none for a player outside the game.
    assert_eq!(rumour(&game, &rules, BLUE), None);
    assert_eq!(rumour(&game, &rules, PlayerId::new(5)), None);
    run(&rules, &mut game, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(rumour(&game, &rules, RED), None);
    // The same for every player.
    assert_eq!(rumour(&game, &rules, BLUE), told);
    // A computer player none (the original's dialog shows it to a human).
    let mut setup = towns_setup(&rules);
    setup.players[0].human = false;
    assert_eq!(rumour(&self::game(&rules, &setup, 0), &rules, RED), None);
    // Without a standing Tavern none; at a map Tavern's decision, told.
    let mut setup = map::inn_setup(&rules);
    setup.towns[0].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY,
        forbidden: SlotSet::EMPTY,
    };
    assert_eq!(rumour(&self::game(&rules, &setup, 0), &rules, RED), None);
    let (visiting, _) = map::visited(&rules, &setup, 0);
    assert!(visiting.tavern(RED).is_some());
    assert_eq!(rumour(&visiting, &rules, RED), kept(&visiting));
    // Without the parameters none.
    let plain = plain_rules();
    let game = self::game(&plain, &towns_setup(&plain), 0);
    assert_eq!(rumour(&game, &plain, RED), None);
}
