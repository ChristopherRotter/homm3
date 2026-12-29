//! The game's begin (E27 M3 T6; `docs/epics/E27-design.md` §3.9, §3.17, §32; decision 4): the
//! scenario screen's choices ([`Begun`]) made into the engine's `GameSetup` through the engine's
//! own functions and validated by it: the map read and imported again (`h3_map::import`), each
//! colour's human flag, faction choice, starting hero's pick, starting bonus and handicap set
//! from its record, the difficulty. What the setup has no field for (the players' names, the
//! turn's duration, the hot seat's clock) is kept beside it ([`Game`]); the game is
//! handed to the map client's play ([`Game::for_play`]: E24 M5 T2b's API, E27's "Begin calls
//! play"), which hosts it.
//!
//! - **Who is human** (§3.9; ADV-Q27's default the import's): a colour a human record holds and
//!   the import lets a human play; the others the computer's (E13's turns: decision 6). A human
//!   record on a colour the import makes the computer's alone is refused (E27 M3 T7: the screen
//!   seats a human only where the map lets one play, so only a stale record reaches it).
//! - **The town** (TWN-SET-001): a record's town `FactionChoice::Fixed`; its Random the import's
//!   choice (`Random`, or `Fixed` where the map allows one faction: the original's offer, whose
//!   Random is that one's), drawn by the engine when the game is built (CLT-Q95, decision 13).
//! - **The hero** (TWN-SET-006): a human record's pick, by its hero type; Random none; a
//!   computer's always none.
//! - **The bonus and the handicap** (GAM-BON-001, GAM-HCP-001; E10 T15c, decision 59, lifting
//!   `CLT-STUB-9` and `-10`): every colour's record's, a computer's too (the original's
//!   `new_game_heroes` gives each colour its record's bonus, Random as the record starts, and
//!   its handicap); the engine draws a Random one and gives both when the game is built.
//!
//! The steps of the loading screen's bar are the client's own (§32): the map read, the setup
//! made, the setup validated ([`STEPS`]), then the bar filled (`h3_view::shell::play::Play`).

use std::fs;
use std::path::{Path, PathBuf};

use h3_content::{FactionId, HeroTypeId};
use h3_game::{BonusChoice, FactionChoice, GameRuleset, GameSetup, Handicap};
use h3_map::{Limits, RawMap};
use h3_map_client::computers::Computers;
use h3_view::shell::scenario::{Begun, Bonus};

/// The bar's steps the client takes as its work goes: the map read, the setup made, the setup
/// validated.
pub const STEPS: u8 = 3;

/// A game begun: the engine's validated setup and what it has no field for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    /// The map's file.
    pub file: String,
    /// The setup the engine validated.
    pub setup: GameSetup,
    /// Each colour's human's name, red first (the hot seat's names; the single player's edit).
    pub names: [Option<String>; 8],
    /// Each colour's starting bonus as its record chose it, red first: the setup's too
    /// ([`setup`]); kept for the save's table, which the load's screen shows.
    pub bonuses: [Bonus; 8],
    /// Each colour's handicap as its record chose it, red first: the setup's too ([`setup`]);
    /// kept for the save's table.
    pub handicaps: [u8; 8],
    /// The turn's duration (`turndur.txt`'s record): play's session's clock (`CLT-STUB-11`
    /// lifted with play's call).
    pub duration: u8,
    /// Who plays the colours no human holds (E24 L2): the settings file's choice as the game was
    /// begun ([`Computers::read_file`]; the fair computer player without one), a loaded game's its
    /// save's; a restart's the same. No memories: play's own ([`Computers::begun`]).
    pub computers: Computers,
}

impl Game {
    /// The game as play takes it (`h3_map_client::play::Game`, E24 M5 T2b's API): the map the
    /// installation copy `install` holds ([`map_path`]), the setup, the names by colour, the
    /// turn's duration and the game's `seed` (the shell's draw), no command played yet. The
    /// bonuses and the handicaps reach play in the setup (E10 T15c).
    #[must_use]
    pub fn for_play(&self, install: &Path, seed: u64) -> h3_map_client::play::Game {
        h3_map_client::play::Game {
            map: map_path(install, &self.file),
            setup: self.setup.clone(),
            names: self.names.clone(),
            duration: self.duration,
            seed,
            played: Vec::new(),
            goals: Vec::new(),
            computers: self.computers.begun(),
            loaded: false,
        }
    }
}

/// The path of the map file `file`: the installation copy's `Maps`' (E27 M3 T7: a replay builds
/// no setup, so no map of the harness's own reaches the begin).
#[must_use]
pub fn map_path(install: &Path, file: &str) -> PathBuf {
    install.join(h3_battle_client::maps::MAPS).join(file)
}

/// The map at `path`, read whole.
///
/// # Errors
/// The file does not read, or is not a map.
pub fn read(path: &Path) -> Result<RawMap, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    h3_map::read(&bytes, &Limits::default()).map_err(|e| format!("{}: {e}", path.display()))
}

/// The setup of `map` under `rules` with the choices `begun` (not validated: [`validated`]).
///
/// # Errors
/// The map does not import, or a human record holds a colour the import gives the computer
/// alone (E27 M3 T7: the import's `human` the only may-be-human mark, which the engine cannot
/// check again).
pub fn setup(map: &RawMap, begun: &Begun, rules: &GameRuleset) -> Result<GameSetup, String> {
    let mut setup = h3_map::import(map, rules).map_err(|e| format!("the import: {e}"))?;
    setup.difficulty = begun.difficulty;
    for player in &mut setup.players {
        let record = begun.records[usize::from(player.colour & 7)];
        if record.colour.is_some() && !player.human {
            return Err(format!(
                "a human holds colour {}, which the map gives the computer alone",
                player.colour
            ));
        }
        // The import's human flag cleared where no human record holds the colour.
        player.human &= record.colour.is_some();
        // rule: TWN-SET-001
        if let Some(faction) = record
            .town
            .and_then(|t| FactionId::from_index(usize::from(t)))
        {
            player.start.choice = Some(FactionChoice::Fixed(faction));
        }
        // rule: TWN-SET-006
        player.start.pick = record
            .hero
            .filter(|_| player.human)
            .and_then(|h| HeroTypeId::from_index(usize::from(h)));
        // rule: GAM-BON-001
        player.bonus = Some(bonus_choice(record.bonus));
        // rule: GAM-HCP-001
        player.handicap = handicap(record.handicap);
    }
    Ok(setup)
}

/// The engine's choice of a record's bonus (the record's +0x6C, the original's code order).
#[must_use]
pub const fn bonus_choice(bonus: Bonus) -> BonusChoice {
    match bonus {
        Bonus::Artifact => BonusChoice::Artifact,
        Bonus::Gold => BonusChoice::Gold,
        Bonus::Resource => BonusChoice::Resource,
        Bonus::Random => BonusChoice::Random,
    }
}

/// The engine's handicap of a record's (+0x78): 0 none, 1 mild, any other severe (the original's
/// `new_game_heroes` 0x4C03B1: 0.85 for 1, 0.7 for any other but 0).
#[must_use]
pub const fn handicap(record: u8) -> Handicap {
    match record {
        0 => Handicap::None,
        1 => Handicap::Mild,
        _ => Handicap::Severe,
    }
}

/// `setup` validated by the engine under `rules` (`GameSetup::validate`).
///
/// # Errors
/// The engine's refusal.
pub fn validated(setup: &GameSetup, rules: &GameRuleset) -> Result<(), String> {
    setup.validate(rules).map_err(|e| e.to_string())
}

/// The game begun of `setup` (validated) and `begun`'s choices it has no field for.
#[must_use]
pub fn game(setup: GameSetup, begun: &Begun) -> Game {
    Game {
        file: begun.file.clone(),
        setup,
        names: begun.names.clone(),
        bonuses: begun.records.map(|r| r.bonus),
        handicaps: begun.records.map(|r| r.handicap),
        duration: begun.duration,
        computers: Computers::default(),
    }
}

#[cfg(test)]
mod tests {
    use h3_view::shell::scenario::Record;

    use super::*;

    /// The staged installation copy, if the original data are staged (`H3_INSTALL` empty: the
    /// staged-data tests skip, as on CI).
    fn staged() -> Option<PathBuf> {
        let dir = std::env::var_os("H3_INSTALL").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../original-data/install"),
            PathBuf::from,
        );
        dir.join(h3_battle_client::maps::MAPS)
            .is_dir()
            .then_some(dir)
    }

    const NONE: Record = Record {
        colour: None,
        town: None,
        hero: None,
        bonus: Bonus::Random,
        handicap: 0,
    };

    #[test]
    fn a_map_is_found_in_the_installation_s_maps() {
        assert_eq!(
            map_path(Path::new("/install"), "Jihad.h3m"),
            PathBuf::from("/install/Maps/Jihad.h3m")
        );
        assert!(read(Path::new("/nonexistent-h3-map.h3m")).is_err());
    }

    /// A committed map of the repository's (`fixtures/maps`), read whole.
    fn fixture(file: &str) -> RawMap {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/maps")
            .join(file);
        read(&path).unwrap()
    }

    /// E27 M3 T7 (the review's C8): a colour no human record holds is the computer's, the
    /// import's human flag cleared; a human record on a colour the import gives the computer
    /// alone is refused, not made human.
    #[test]
    fn a_human_record_takes_only_a_colour_a_human_may_play() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let mut map = fixture("e08-duel-36.h3m");
        let imported = h3_map::import(&map, &rules).unwrap();
        let first = imported.players.iter().find(|p| p.human).unwrap().colour;
        let mut records = [NONE; 8];
        records[usize::from(first)].colour = Some(first);
        let begun = Begun {
            file: String::from("e08-duel-36.h3m"),
            difficulty: 2,
            records,
            names: Default::default(),
            duration: 10,
        };
        let made = setup(&map, &begun, &rules).unwrap();
        assert_eq!(made.difficulty, 2);
        for p in &made.players {
            assert_eq!(p.human, p.colour == first, "colour {}", p.colour);
        }
        // The same colour made the computer's alone in the map: the record refused.
        let player = &mut map.players[usize::from(first)];
        player.human = false;
        player.computer = true;
        let refused = setup(&map, &begun, &rules).unwrap_err();
        assert!(refused.contains("computer alone"), "{refused}");
    }

    /// E10 T15c (decision 59, `CLT-STUB-9` and `-10` lifted): every colour's record's bonus and
    /// handicap reach the setup, a computer's Random and none as its record starts; the engine
    /// gives them when the game is built.
    #[test]
    fn the_records_bonuses_and_handicaps_reach_the_setup() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let map = fixture("e08-duel-36.h3m");
        let imported = h3_map::import(&map, &rules).unwrap();
        let first = imported.players.iter().find(|p| p.human).unwrap().colour;
        let mut records = [NONE; 8];
        records[usize::from(first)] = Record {
            colour: Some(first),
            bonus: Bonus::Gold,
            handicap: 2,
            ..NONE
        };
        let begun = Begun {
            file: String::from("e08-duel-36.h3m"),
            difficulty: 1,
            records,
            names: Default::default(),
            duration: 10,
        };
        let made = setup(&map, &begun, &rules).unwrap();
        validated(&made, &rules).unwrap();
        for p in &made.players {
            let chosen = if p.colour == first {
                (Some(BonusChoice::Gold), Handicap::Severe)
            } else {
                (Some(BonusChoice::Random), Handicap::None)
            };
            assert_eq!((p.bonus, p.handicap), chosen, "colour {}", p.colour);
        }
        let state = h3_game::GameState::new(&rules, &made, 5).unwrap();
        let player = h3_contracts::PlayerId::new(
            made.players
                .iter()
                .position(|p| p.colour == first)
                .and_then(|i| u8::try_from(i).ok())
                .unwrap(),
        );
        assert_eq!(state.bonus(player), Some(h3_game::Bonus::Gold));
        assert_eq!(state.handicap(player), Some(Handicap::Severe));
        assert_eq!(
            [Bonus::Artifact, Bonus::Gold, Bonus::Resource, Bonus::Random].map(bonus_choice),
            [
                BonusChoice::Artifact,
                BonusChoice::Gold,
                BonusChoice::Resource,
                BonusChoice::Random
            ]
        );
        assert_eq!(
            [0, 1, 2, 3].map(handicap),
            [
                Handicap::None,
                Handicap::Mild,
                Handicap::Severe,
                Handicap::Severe
            ]
        );
    }

    /// E27, "Begin calls play": the game handed to play whole: the installation's map, the
    /// setup, the names by colour, the duration (`CLT-STUB-11` lifted) and the shell's seed.
    #[test]
    fn a_begun_game_is_handed_to_play_whole() {
        let rules = h3_battle_client::maps::rules().unwrap();
        let map = fixture("e08-duel-36.h3m");
        let imported = h3_map::import(&map, &rules).unwrap();
        let first = imported.players.iter().find(|p| p.human).unwrap().colour;
        let mut records = [NONE; 8];
        records[usize::from(first)].colour = Some(first);
        let mut names: [Option<String>; 8] = Default::default();
        names[usize::from(first)] = Some("A".into());
        let begun = Begun {
            file: String::from("e08-duel-36.h3m"),
            difficulty: 1,
            records,
            names: names.clone(),
            duration: 3,
        };
        let begun_game = game(setup(&map, &begun, &rules).unwrap(), &begun);
        let played = begun_game.for_play(Path::new("/install"), 0x1234);
        assert_eq!(
            played,
            h3_map_client::play::Game {
                map: PathBuf::from("/install/Maps/e08-duel-36.h3m"),
                setup: begun_game.setup.clone(),
                names,
                duration: 3,
                seed: 0x1234,
                played: Vec::new(),
                goals: Vec::new(),
                computers: Computers::default(),
                loaded: false,
            }
        );
    }

    /// `adv-begin`'s choices on Arrogance (red Castle, its first hero, gold; Normal) and
    /// `adv-hotseat-begin`'s on A Warm and Familiar Place (two humans): each setup validates, the
    /// humans the records' colours, the rest the computer's.
    #[test]
    fn the_recipes_begins_validate() {
        let Some(install) = staged() else {
            return;
        };
        let rules = h3_battle_client::maps::rules().unwrap();
        let map = read(&map_path(&install, "Arrogance.h3m")).unwrap();
        let mut records = [NONE; 8];
        records[0] = Record {
            colour: Some(0),
            town: Some(0),
            hero: Some(0),
            bonus: Bonus::Gold,
            handicap: 0,
        };
        let begun = Begun {
            file: String::from("Arrogance.h3m"),
            difficulty: 1,
            records,
            names: Default::default(),
            duration: 10,
        };
        let setup = setup(&map, &begun, &rules).unwrap();
        validated(&setup, &rules).unwrap();
        assert_eq!(setup.difficulty, 1);
        let red = &setup.players[0];
        assert!(red.human);
        assert_eq!(
            red.start.choice,
            FactionId::from_index(0).map(FactionChoice::Fixed)
        );
        assert_eq!(red.start.pick, HeroTypeId::from_index(0));
        assert!(
            setup.players[1..]
                .iter()
                .all(|p| !p.human && p.start.pick.is_none())
        );
        // E10 T15c: red's gold and the computers' Random in the setup, as in the records.
        assert_eq!(setup.players[0].bonus, Some(BonusChoice::Gold));
        assert!(
            setup.players[1..]
                .iter()
                .all(|p| p.bonus == Some(BonusChoice::Random))
        );
        let game = game(setup, &begun);
        assert_eq!(game.bonuses[0], Bonus::Gold);
        assert_eq!(game.file, "Arrogance.h3m");
        // Play's game: the installation's map, the same setup, the shell's seed.
        let played = game.for_play(&install, 7);
        assert_eq!(played.map, install.join("Maps/Arrogance.h3m"));
        assert_eq!(played.setup, game.setup);
        assert_eq!(played.seed, 7);
        // A pick of a computer's is none; a hero type no offer has is the engine's refusal.
        let mut computer = begun.clone();
        computer.records[0].colour = None;
        let made = super::setup(&map, &computer, &rules).unwrap();
        assert_eq!(made.players[0].start.pick, None);
        let mut wrong = begun.clone();
        wrong.records[0].hero = Some(16);
        let made = super::setup(&map, &wrong, &rules).unwrap();
        assert!(validated(&made, &rules).is_err());
        // The hot seat: red and green A's and B's (`adv-hotseat-begin`'s flags), Random towns.
        let map = read(&map_path(&install, "A Warm and Familiar Place.h3m")).unwrap();
        let mut records = [NONE; 8];
        records[0].colour = Some(0);
        records[3].colour = Some(3);
        let begun = Begun {
            file: String::from("A Warm and Familiar Place.h3m"),
            difficulty: 1,
            records,
            names: [
                Some("A".into()),
                None,
                None,
                Some("B".into()),
                None,
                None,
                None,
                None,
            ],
            duration: 10,
        };
        let setup = super::setup(&map, &begun, &rules).unwrap();
        validated(&setup, &rules).unwrap();
        let humans: Vec<u8> = setup
            .players
            .iter()
            .filter(|p| p.human)
            .map(|p| p.colour)
            .collect();
        assert_eq!(humans, [0, 3]);
    }
}
