//! The teams' draw (RMG-WRT-004): the header's colours from the start zones with towns, the human
//! starts beyond the players turned computer, the teams' clamps, the spread and the draws, the
//! fault of a colour in both groups. The corpus's write phase against the phase oracle is
//! `h3-pack-rmg`'s.

use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::generate::StepState;
use crate::tests::{settings, zone};

#[derive(Debug, Default)]
struct Log {
    draws: Vec<(u32, u32)>,
}

impl Trace for Log {
    fn draw(&mut self, site: u32, value: u32) {
        self.draws.push((site, value));
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}
}

const ANY: [i32; 2] = [0, 8];
const H: ZoneKind = ZoneKind::HumanStart;
const C: ZoneKind = ZoneKind::ComputerStart;

/// Zone generator `zone`'s, with a town or none.
fn generator(zone: usize, town: bool) -> ZoneGenerator {
    ZoneGenerator {
        zone,
        town_type: 0,
        town_type_2: -1,
        terrain: 0,
        position: [0; 3],
        size: 10,
        bounds: ZoneGenerator::NO_BOUNDS,
        town: town.then_some([1, 1, 0]),
    }
}

/// The flags of the colours `on`.
fn flags(on: &[usize]) -> [bool; COLOURS] {
    let mut out = [false; COLOURS];
    for &c in on {
        out[c] = true;
    }
    out
}

/// `teams` on a stream seeded with `seed`: the answer and the values drawn.
fn drawn(seed: u32, s: &Settings, c: &Colours) -> (Result<Teams, GenerateError>, Vec<u32>) {
    let mut log = Log::default();
    let out = teams(&mut Stream::new(seed, &mut log), s, c);
    assert!(log.draws.iter().all(|&(site, _)| site == SITE_TEAM));
    (out, log.draws.iter().map(|&(_, v)| v).collect())
}

// covers: RMG-WRT-004
#[test]
fn the_start_zones_with_towns_flag_their_positions_colours() {
    let zones = vec![
        zone(0, H, ANY, ANY, 1),
        zone(1, C, ANY, ANY, 2),
        zone(2, H, ANY, ANY, 3),
        zone(3, ZoneKind::Treasure, ANY, ANY, 4),
        zone(4, ZoneKind::Junction, ANY, ANY, 1),
        zone(5, H, ANY, ANY, 0),
        zone(6, C, ANY, ANY, 5),
    ];
    // Positions 0, 1, 2 and 3 have colours; 4 none.
    let positions = [Some(0), Some(3), Some(6), Some(1), None, None, None, None];
    let generators: Vec<ZoneGenerator> = [true, true, false, true, true, true, true]
        .iter()
        .enumerate()
        .map(|(k, &town)| generator(k, town))
        .collect();
    let s = Settings {
        players: 1,
        ..settings()
    };
    let input = TeamsInput {
        generators: &generators,
        zones: &zones,
        positions: &positions,
        settings: &s,
    };
    // Zone 2 has no town, zone 3 is a treasure zone, zone 4 a junction, zone 5's position is -1,
    // zone 6's has no colour.
    assert_eq!(
        colours(&input),
        Colours {
            human: flags(&[0]),
            computer: flags(&[3]),
        }
    );
}

// covers: RMG-WRT-004
#[test]
fn the_human_starts_beyond_the_players_turn_computer_from_colour_7_down() {
    let zones: Vec<Zone> = (1..=4).map(|o| zone(o - 1, H, ANY, ANY, o)).collect();
    let positions = [Some(0), Some(2), Some(5), Some(7), None, None, None, None];
    let generators: Vec<ZoneGenerator> = (0..4).map(|k| generator(k, true)).collect();
    // The setup marks red and pink (7) human: of the four playing human, two beyond the players.
    let s = Settings {
        humans: flags(&[0, 7]),
        players: 2,
        ..settings()
    };
    let input = TeamsInput {
        generators: &generators,
        zones: &zones,
        positions: &positions,
        settings: &s,
    };
    assert_eq!(
        colours(&input),
        Colours {
            human: flags(&[0, 7]),
            computer: flags(&[2, 5]),
        }
    );
    // As many players as humans playing: none turned.
    let s = Settings { players: 4, ..s };
    let input = TeamsInput {
        settings: &s,
        ..input
    };
    assert_eq!(colours(&input).human, flags(&[0, 2, 5, 7]));
}

// covers: RMG-WRT-004
#[test]
fn teams_covering_both_groups_draw_nothing() {
    let two = Colours {
        human: flags(&[0, 1]),
        computer: flags(&[]),
    };
    // No computers: one team becomes two, as many as the players.
    let s = Settings {
        teams: 1,
        computer_teams: 0,
        ..settings()
    };
    assert_eq!(drawn(7, &s, &two), (Ok(Teams::default()), vec![]));
    // A team count of 0 becomes the players.
    let three = Colours {
        human: flags(&[0, 1, 2]),
        ..two
    };
    let s = Settings { teams: 0, ..s };
    assert_eq!(drawn(7, &s, &three), (Ok(Teams::default()), vec![]));
    // A computer team count of 0 becomes the computers, recounted from the colours.
    let mixed = Colours {
        human: flags(&[0]),
        computer: flags(&[3, 4]),
    };
    let s = Settings {
        teams: 1,
        computer_teams: 0,
        ..s
    };
    assert_eq!(drawn(7, &s, &mixed), (Ok(Teams::default()), vec![]));
}

// covers: RMG-WRT-004
#[test]
fn each_flagged_colour_draws_among_its_groups_teams_with_room() {
    let c = Colours {
        human: flags(&[0, 1, 2]),
        computer: flags(&[4, 6]),
    };
    let s = Settings {
        teams: 2,
        computer_teams: 0,
        ..settings()
    };
    // Seed 7 draws 61, 17 422, 15 215, 7 040, 15 521: the players' rooms 2 and 1, 61 % 2 team 1,
    // then team 0 twice (one team with room: % 1); the computers' 1 and 1 from team 2, 7 040 % 2
    // team 2, then team 3.
    assert_eq!(
        drawn(7, &s, &c),
        (
            Ok(Teams {
                count: 4,
                of: [1, 0, 0, 0, 2, 0, 3, 0],
            }),
            vec![61, 17_422, 15_215, 7_040, 15_521]
        )
    );
    // The counts clamped to their group: 7 teams of 3 players are 3 (they cover the players,
    // the computers' 1 does not cover their 2), then 5 computer teams of 2 computers are 2.
    let s = Settings {
        teams: 7,
        computer_teams: 1,
        ..s
    };
    let (out, values) = drawn(7, &s, &c);
    assert_eq!(values.len(), 5);
    assert_eq!(
        out,
        Ok(Teams {
            count: 4,
            of: [1, 0, 2, 0, 3, 0, 3, 0],
        })
    );
    let s = Settings {
        teams: 1,
        computer_teams: 5,
        ..s
    };
    assert_eq!(drawn(7, &s, &c).0.map(|t| t.count), Ok(3));
    // No colour plays human: the players' group has no team, the computers' start at 0.
    let c = Colours {
        human: flags(&[]),
        ..c
    };
    let s = Settings {
        teams: 1,
        computer_teams: 1,
        ..s
    };
    assert_eq!(
        drawn(7, &s, &c).0,
        Ok(Teams {
            count: 1,
            of: [0; COLOURS],
        })
    );
}

// covers: RMG-WRT-004
#[test]
fn a_colour_in_both_groups_draws_past_the_computers_room() {
    // Red plays human and computer only: the players are red and blue (2), the computers green
    // alone (1, red counted a player), but the computers' draw runs for red and green.
    let c = Colours {
        human: flags(&[0, 2]),
        computer: flags(&[0, 1]),
    };
    let s = Settings {
        teams: 1,
        computer_teams: 1,
        ..settings()
    };
    let (out, values) = drawn(7, &s, &c);
    // Two draws for the players' one team, red's for the computers' one, then blue finds none.
    assert_eq!(values.len(), 4);
    let error = out.unwrap_err();
    assert_eq!(error, GenerateError::Teams { colour: 1 });
    assert_eq!(
        error.to_string(),
        "the teams: no team with room for colour 1"
    );
}
