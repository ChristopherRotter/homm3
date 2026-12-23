//! A game in setup begun (E24 M8 T7b2a; `docs/epics/E24-design-m8.md` §8.43): what Begin takes of
//! the setup's state ([`Choices`]) made the engine's `GameSetup` over the selected file's import,
//! on the server (the steps of the client's `begin.rs`, E27 M3 T6).
//!
//! - **The file is the map the guests saw** (MCL-Q113 (a)): the host's summary was its word until
//!   now; the file's own must equal it ([`read`]), or the game does not begin.
//! - **Who is human** (ADV-Q27): a colour a slot holds, which the map must let a human play; every
//!   other colour is the computer's.
//! - **The records**: the town (TWN-SET-001; Random the import's choice, drawn by the engine), a
//!   human's hero (TWN-SET-006; a computer's always the draw's), the starting bonus (GAM-BON-001)
//!   and the handicap (GAM-HCP-001), a computer's too. The engine judges them when the game is
//!   built: a pick it does not offer or another player's too refuses the whole.
//! - **The difficulty and the turn's duration** are the setup's in place of the rules'; the rest
//!   of the clock (a level-up's time, the battles') stays the rules'.
//!
//! The journal's first line keeps the players' choices, the difficulty and the clock, so a
//! restored game is the one that began (`whole::Prepared`).
//!
//! *Provisional* (T7b2a): the selected map's heroes (`SetupHeroes`) are not compared: they only
//! show the guests what the engine judges here; a name or a description is compared by the bytes
//! every code page shares ([`reads`]).

use h3_content::{FactionId, HeroTypeId};
use h3_game::{BonusChoice, FactionChoice, GameSetup, Handicap};
use h3_map::RawMap;
use h3_map::model::{Loss, Player, Version, Victory, VictoryGoal};
use h3_protocol::wire::setup::{
    DESCRIPTION_BYTES, MainHero, MapFormat, MapSummary, SLOTS, SUMMARY_NAME_BYTES, SetupBonus,
    SetupRecord, SummarySeat,
};

use super::Failed;
use crate::config::TURN_MINUTES;

/// What Begin takes of a game in setup's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Choices {
    /// The host's summary of the selected map, as the guests saw it.
    pub summary: MapSummary,
    /// The records by colour, red first.
    pub records: [SetupRecord; SLOTS],
    /// The colours the slots hold, red first.
    pub humans: [bool; SLOTS],
    /// The game's difficulty.
    pub difficulty: u8,
    /// The turn's duration: a record of `turndur.txt`.
    pub duration: u8,
}

impl Choices {
    /// The turn's duration in minutes, `None` unlimited (`turndur.txt`'s last record).
    pub(super) fn turn_minutes(&self) -> Option<u8> {
        TURN_MINUTES.get(usize::from(self.duration)).copied()
    }

    /// Sets the choices over `setup`, the import of `raw`: `raw` must be the map the summary
    /// shows, each held colour a human's.
    pub(super) fn seat(&self, raw: &RawMap, setup: &mut GameSetup) -> Result<(), Failed> {
        if !shows(&self.summary, raw) {
            return Err(Failed::OtherMap);
        }
        let mut seats = self.humans.iter().zip(&raw.players);
        if seats.any(|(&held, player)| held && !player.human) {
            let why = "a slot holds a colour no human may play";
            return Err(Failed::Start(String::from(why)));
        }
        for player in &mut setup.players {
            let colour = usize::from(player.colour) % SLOTS;
            let record = self.records[colour];
            player.human = self.humans[colour];
            // rule: TWN-SET-001
            let town = record.town.map(usize::from).and_then(FactionId::from_index);
            if let Some(faction) = town {
                player.start.choice = Some(FactionChoice::Fixed(faction));
            }
            // rule: TWN-SET-006
            let hero = record.hero.filter(|_| player.human).map(usize::from);
            player.start.pick = hero.and_then(HeroTypeId::from_index);
            // rule: GAM-BON-001
            player.bonus = Some(match record.bonus {
                SetupBonus::Random => BonusChoice::Random,
                SetupBonus::Artifact => BonusChoice::Artifact,
                SetupBonus::Gold => BonusChoice::Gold,
                SetupBonus::Resource => BonusChoice::Resource,
            });
            // rule: GAM-HCP-001
            player.handicap = match record.handicap {
                0 => Handicap::None,
                1 => Handicap::Mild,
                _ => Handicap::Severe,
            };
        }
        Ok(())
    }
}

/// Whether `summary` is `raw`'s ([`read`]), its texts whole or cut to the summary's bounds.
fn shows(summary: &MapSummary, raw: &RawMap) -> bool {
    let untexted = MapSummary {
        name: String::new(),
        description: String::new(),
        ..summary.clone()
    };
    let (name, description) = (&raw.header.name, &raw.header.description);
    untexted == read(raw)
        && reads(name.as_bytes(), &summary.name, SUMMARY_NAME_BYTES)
        && reads(
            description.as_bytes(),
            &summary.description,
            DESCRIPTION_BYTES,
        )
}

/// `raw`'s summary but its texts, as the host's client reads the file for the scenario list
/// (`h3-battle-client`'s `maps::entry`).
pub(crate) fn read(raw: &RawMap) -> MapSummary {
    let header = &raw.header;
    let (victory, standard) = match &raw.victory {
        Victory::Standard => (None, false),
        Victory::Special {
            allow_standard,
            goal,
            ..
        } => {
            let code = goal_code(goal);
            let always = STANDARD_ALWAYS.contains(&code);
            (Some(code), *allow_standard || always)
        }
    };
    MapSummary {
        name: String::new(),
        description: String::new(),
        size: header.size,
        levels: if header.two_levels { 2 } else { 1 },
        format: Some(match header.version {
            Version::RoE => MapFormat::RoE,
            Version::Ab => MapFormat::Ab,
            Version::Sod => MapFormat::SoD,
        }),
        difficulty: header.difficulty,
        victory,
        standard,
        loss: match &raw.loss {
            Loss::Standard => None,
            Loss::LoseTown { .. } => Some(0),
            Loss::LoseHero { .. } => Some(1),
            Loss::TimeExpires { .. } => Some(2),
        },
        seats: raw.players.each_ref().map(seat),
        teams: (raw.teams.as_ref()).map_or([0, 1, 2, 3, 4, 5, 6, 7], |t| t.of_player),
        save: None,
    }
}

/// A colour's seat as the summary has it.
fn seat(player: &Player) -> SummarySeat {
    let details = player.details.as_ref();
    let main_hero = details.and_then(|d| d.main_hero.as_ref());
    SummarySeat {
        human: player.human,
        computer: player.computer,
        factions: details.map_or(0, |d| d.allowed_towns),
        random_town: details.is_some_and(|d| d.random_town),
        generates: details
            .and_then(|d| d.main_town.as_ref())
            .is_some_and(|t| t.generate_hero),
        random_hero: details.is_some_and(|d| d.random_hero),
        main_hero: main_hero.map(|h| MainHero {
            hero_type: h.hero_type,
            // The file's 0xFF is its type's own.
            portrait: (h.portrait != 0xFF).then_some(h.portrait),
        }),
    }
}

/// Whether `text` is the map's `bytes` decoded, whole or, past `bound` bytes of UTF-8, their most
/// that fit. The map does not say its code page: the client reads Windows-1252, whose bytes 0x80
/// to 0x9F alone differ from Latin-1's; there any character counts.
fn reads(bytes: &[u8], text: &str, bound: usize) -> bool {
    let count = text.chars().count();
    // A character of the code page is at most three bytes of UTF-8.
    let whole = count == bytes.len() || (count < bytes.len() && text.len() + 3 > bound);
    let same = |(&b, c): (&u8, char)| matches!(b, 0x80..=0x9F) || char::from(b) == c;
    whole && bytes.iter().zip(text.chars()).all(same)
}

/// The special goals whose standard victory the header's read always allows (E27 M3 T2a,
/// `docs/epics/E27-design.md` §21.1; `h3-battle-client`'s `maps`).
const STANDARD_ALWAYS: [u8; 4] = [0, 4, 5, 10];

/// A special goal's code in the format (0 to 10).
const fn goal_code(goal: &VictoryGoal) -> u8 {
    match goal {
        VictoryGoal::AcquireArtifact { .. } => 0,
        VictoryGoal::AccumulateCreatures { .. } => 1,
        VictoryGoal::AccumulateResources { .. } => 2,
        VictoryGoal::UpgradeTown { .. } => 3,
        VictoryGoal::BuildGrail { .. } => 4,
        VictoryGoal::DefeatHero { .. } => 5,
        VictoryGoal::CaptureTown { .. } => 6,
        VictoryGoal::DefeatMonster { .. } => 7,
        VictoryGoal::FlagDwellings => 8,
        VictoryGoal::FlagMines => 9,
        VictoryGoal::TransportArtifact { .. } => 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_reads_whole_or_cut_to_its_bound() {
        assert!(reads(b"Jihad", "Jihad", 60));
        assert!(!reads(b"Jihad", "Jihae", 60));
        assert!(!reads(b"Jihad", "Jihads", 60));
        assert!(!reads(b"Jihad", "Jiha", 60), "cut before its bound");
        assert!(reads(b"Jihads", "Jiha", 5), "cut at its bound");
        // Latin-1's bytes are the character's; the code page's own any.
        assert!(reads(b"Erf\xfcllt", "Erf\u{fc}llt", 60));
        assert!(!reads(b"Erf\xfcllt", "Erfullt", 60));
        assert!(reads(b"Adela\x92s", "Adela\u{2019}s", 60));
    }
}
