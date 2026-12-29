//! Adapter: the original's `.h3m` maps (ADR-0015 point 4, E08). *Parse* reads a map file's bytes
//! into a raw model faithful to its version (RoE, AB, SoD), within configured input bounds, with
//! typed errors and no panics; *import* maps the raw model onto content keys and handles and
//! builds `h3_game::GameSetup`, drawing nothing; `h3-game` and the contexts then validate it as
//! if commands had built it. Map files are untrusted input (`docs/06-security.md`): parse,
//! import and validation are property-tested together on arbitrary bytes (`cargo-fuzz` later).
//! Format notes: `docs/formats/h3m.md`. The [`writer`] writes the SoD subset that experiments in
//! the original game need (moved here from `h3-formats` with the content split, R01a).
//!
//! E08 T3: the reader ([`read`], [`parse`] into [`model::RawMap`]); T5a and T6a: the [`import`]
//! into `h3_game::GameSetup`. E14 T7c: [`generated`], the map generation context's generated map
//! to the writer (the rmg lane's). E24 M8 T2b1: [`pictures`], the picture layer beside the
//! import (what a client draws and the engine's state keeps none of; the map client lane's,
//! ADR-0020 point 8 and ADR-0018 point 8 as amended).
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cursor;
mod error;
pub mod generated;
mod gzip;
mod import;
mod limits;
pub mod model;
mod parse;
pub mod pictures;
pub mod texts;
pub mod writer;

#[cfg(test)]
mod tests;

pub use error::ReadError;
pub use gzip::{crc32, gunzip};
pub use import::{ImportError, Unsupported, import, import_map};
pub use limits::Limits;
pub use model::RawMap;
pub use parse::parse;
pub use pictures::{Pictures, PicturesError, pictures};
pub use texts::{Texts, texts};

/// Version of the import from a map file into the game's setup (ADR-0015, ADV-Q2): a replay names
/// its map by content hash and path plus this version, and verifying it re-imports the map. Bump
/// it with any change that alters an imported setup (`docs/08-work-process.md`, "Versions").
/// v2 (E08 T12a): object types and the piles' fixed amounts; guarded piles unsupported. v3 (E08
/// T13a): the setup's difficulty, normal (the map holds none). v4 (E08 T18b): the placed heroes'
/// formation and customised details; a hero with an experience of 1 000 or more unsupported. v5
/// (E08 T19a): each tile's coast flag. v6 (E08 T20a2a): the monsters with their data and the
/// special grounds with their tiles; a monster with an artifact unsupported. v7 (E08 T21a): the
/// piles' guards (guarded piles supported; a random stack among them unsupported). v8 (E08 T29):
/// the scenario's level limit and banned skills; a hero with an experience of 1 000 or more
/// supported (its levels at load are the game's). v9 (E08 T49a): a placed hero's worn artifacts
/// at the map's positions. v10 (E08 T49b): an equipped Titan's Thunder adds a Spell Book. v11
/// (E08 T54): each player's human flag from the map's player kinds, each object's scenery by its
/// class, a placed hero's sex. v12 (E08 T61a): increment 7's 31 classes typed with what the map
/// puts in them (a placed artifact, a scroll's spell, a Shrine's spell, a Witch Hut's mask, a
/// Scholar's gift, Pandora's Box's and an event's reward record and the event's flags), the
/// guards of artifacts, scrolls, boxes and events, a monster's treasure artifact (a monster with
/// one supported); a reward of more creature stacks than an army's slots unsupported (A-24). v13
/// (E08 T61b): the map's banned spells and artifacts into the game's setup (GAM-SET-003). v14
/// (E08 T72): the boats (class 8) as the map's boats, the sea's four pickups (29, 59, 82, 86), the
/// holes (124) and Favorable Winds (225) typed, the holes and the winds on their pictures' tiles;
/// a hero placed on water unsupported (D-44). v15 (E08 T83a): the mines (53), the abandoned mines
/// (53.7 and 220), the Lighthouses (42), the Shipyards (87), the Windmills (112), the Water Wheels
/// (109) and the Mystical Gardens (55) typed; an ownable object's owner, an abandoned mine's set
/// of resources; the map's timed events into the game's setup; an owner nobody plays, an
/// abandoned mine without a resource of the seven refused, an ownable object entered from water
/// unsupported. v16 (E08 T93b): the dwellings (17 and 20), the Refugee Camp (78) and the random
/// dwellings (216 to 218) typed, a dwelling's and a random dwelling's owner, a random dwelling's
/// faction set and level range, one tied to a town of the map a blocker; classes 18 and 19, a
/// dwelling's subclass past its table, a random dwelling's empty faction set, unknown town or bad
/// levels refused; the random dwellings ownable among a battle's surroundings. v17 (E09 T7a1):
/// the towns (77, 98), each player's start (its factions, choice, main town and random-hero flag)
/// and the hero pool's inputs (the allowed heroes, SoD's colour masks, the prisoners' types) into
/// the game's setup; a random hero (70) without its type and a main town generating a hero
/// supported; a placed hero right of a town's entrance moved onto it (TWN-SET-010), one on a
/// town's entrance supported; a main town that is no town's entrance and a random town's
/// alignment past the colours refused. v18 (E09 T8a1): the towns (77, 98) typed (the type `town`),
/// each with its owner (a colour nobody plays refused) and its garrison's formation. v19 (E08
/// T97b1): a dwelling or a random dwelling entered from water supported (the other ownable kinds
/// stay unsupported there); a random dwelling tied to a town of the map has its levels and owner
/// checked before it stays a blocker. v20 (E09 T11): a random dwelling tied to a town of the map
/// typed, holding its town (the last with its identifier) and its levels, which takes the town's
/// faction when the game is built. v21 (E08 T103b): the teleporters typed (the monoliths 43 to 45
/// by subclass, the channel; the Subterranean Gate 103 and the Whirlpool 111), a monolith subclass
/// past 7 refused (A-39); class 220 typed by the mines' subclasses as 53 (a crafted 220.0 a
/// Sawmill, 220.8 refused; every shipped one is 220.7). v22 (E08 T113b): the garrisons (33, 219)
/// typed by subclass, each with its owner (a colour nobody plays refused), its troops (a count of
/// 0 an empty slot) and its removable flag (true on an RoE map), a random stack in one refused for
/// good (`ImportError::RandomStack`), a subclass past 1 refused; the fifteen bonus visitables (11,
/// 14, 28, 30, 31, 38, 48, 49, 52, 56, 64, 92, 94, 96, 110) typed, a subclass past 0 refused; 219
/// ownable among a battle's surroundings. v23 (E09 T26a2): the setup's `roe`, the map's format
/// Restoration of Erathia's (`GameSetup::roe`: a creature's week names only RoE's town records'
/// creatures, TWN-GRO-002). v24 (E08 T123b): the creature banks typed, class 16 by subclass (the
/// seven land kinds, a subclass past 6 refused) and 85, 24, 84 and 25 each at subclass 0 (a
/// subclass past 0 refused), none with a body. v25 (E09 T37b): SoD's customised hero types into
/// the game's setup (`GameSetup::custom_types`: each entry that sets a field the game keeps, as a
/// placed hero's customisations; a type code past the table refused). v26 (E09 T39a): the map's
/// Tavern (class 95) and the Den of Thieves (97) typed, without a body. v27 (E08 T132b): the trades
/// and services typed at subclass 0, none with a body: the Altar of Sacrifice (2), the Black Market
/// (7), the Hill Fort (35), the Trading Post (99, and the snow one 221 as 99), the War Machine
/// Factory (106) and the Freelancer's Guild (213); a subclass past 0 refused. v28 (E09 T47a2): a
/// town's required and banned spells into its setup (`TownSetup::required_spells`,
/// `banned_spells`, TWN-SET-012: the spell of each set bit 0 to 69, bits 70 and 71 dropped; an RoE
/// map's required set empty).
/// v29 (E08 T141a, increment 15's design note §7): the Prisons (class 62) typed with their
/// prisoners' bodies read as placed heroes' (`GameSetup::prisoners`; a Prison entered from water
/// refused, `Unsupported::PrisonerOnWater`) and the Market of Time (class 50) typed.
/// v30 (E10 T3a, E10 design note §1): each player's team from the map's teams, else its own
/// (`PlayerSetup::team`, GAM-TEM-001).
/// v31 (E09 T67b, the town epic's design note §132): a placed hero on, or right of, the entrance
/// of a town a player of another team owns at the start refused
/// (`Unsupported::HeroAtEnemyTown`; TWN-SET-010 amended, T-29, `TWN-QUIRK-25`).
/// v32 (E10 T10a1, increment 2's design note §23): the scenario's victory and loss into the setup
/// (`GameSetup::victory`, `loss`, GAM-VIC-001): a town by its entrance (a tile naming none
/// refused), a hero by the placed hero on its tile, a monster by the wandering monster anchored
/// on it (either `None` when the tile names none), a negative count or amount refused.
/// v33 (E24 M6 T3a, the map-client sub-lane's, `cross-lane`; GAM-HER-006): the heroes' looks
/// (`HeroDetailsSetup::look`: a placed hero's and a prisoner's own name, an empty one none, and
/// portrait from its body; `GameSetup::hero_looks`: SoD's disposed heroes' by type, a portrait
/// `0xFF` none).
/// v34 (E09 T77b, the town epic's design note §143, `cross-lane`): the Grail (class 36) no object
/// but the setup's Grail (`MapSetup::grail`: its anchor and the low byte of its radius, the last
/// in the file winning; one from subclass 1000 refused), the Obelisks (class 57) typed (the type
/// `obelisk`, a subclass past 0 refused).
/// v35 (E12 T7, E12's increment 1 design note §1; ADV-OBJ-009): the Sign (class 91) typed (the
/// type `sign`, a subclass past 0 refused); its text stays the map's.
/// v36 (E12 T8c, E12's increment 1 design note §2; ADV-OBJ-010, -011): the Sanctuary (class 80)
/// typed (the type `sanctuary`, a subclass past 0 refused), no longer a blocker: its entrance is
/// visited.
/// v37 (E12 T9, E12's increment 1 design note §7 to §9; ADV-OBJ-012): the class rule: a class
/// without a type is a blocker only when the adventure part names it scenery or it is one of
/// E12's five listed classes (`ADV-STUB-24`); any other is refused (`ImportError::Class`).
/// v38 (E09 T87, the town epic's design note §163, decision 326, `cross-lane`): an RoE-format
/// map's player whose main town is a Conflux town has Conflux alone only when none of its eight
/// bits is set (E14 T7e's addition, RMG-QUIRK-32's generated maps, narrowed); a player with bits
/// keeps them, all eight also Conflux (E09 decision 14).
/// v39 (E12 T19, E12's increment 2 design note §28; ADV-QST-010, -012): the Seer's Hut (class 83)
/// and the Quest Guard (215) typed (`seer_hut`, `quest_guard`, subclass 0 alone), each holding its
/// quest (a hut its reward too), no longer blockers (E12's listed classes three); the forms no
/// shipped map holds refused (`ImportError::Quest`, E12 decision 47); a defeat-a-hero mission's
/// target a placed hero or a prisoner; the quests' artifacts banned from the random draws; the
/// reader takes a hut's reward by its kind without a quest too (dropped).
/// v40 (E12 T27, E12's increment 3 design note §36; ADV-INF-012): the Cover of Darkness (class 15),
/// the Eye of the Magi (27) and the Hut of the Magi (37) typed (`cover_of_darkness`,
/// `eye_of_the_magi`, `hut_of_the_magi`; subclass 0 alone, a subclass past 0 refused), no longer
/// blockers: E12's listed classes gone (`ADV-STUB-24` closed), a class neither typed nor scenery
/// refused.
/// v41 (E24 M6 T6c1a, the map-client sub-lane's, `cross-lane`; design note `E24-design-m6.md`
/// §6.33; GAM-RUM-002): the map's tavern rumours' count (`GameSetup::rumours`), each told by its
/// index (its name and text the client's).
/// v42 (E12 T40, E12's increment 4 design note §61; GAM-HER-007): a placed hero's, a random
/// hero's and a prisoner's patrol (`GameHeroSetup::patrol`, `GamePrisonerSetup::patrol`: the
/// body's radius around the tile the hero stands on when the game is built, none with the byte's
/// top bit set).
/// v43 (E31 T7f6, the ai lane's, `cross-lane`; GAM-SET-005, AI-Q104): each playing colour's AI
/// tactic into its start (`PlayerStart::kind`: 1 Warrior, 2 Builder, 3 Explorer, any other none),
/// the kind of a computer that plays it.
/// v44 (AI-STUB-41, AI-Q69; CPU-STA-009): each object's original class (`ObjectSetup::class`), in
/// no state's hash: a replay's import version moves, no checkpoint.
/// v45 (E24 L5, the map-client sub-lane's, `cross-lane`; GAM-HER-008): the heroes' biographies: a
/// placed hero's and a prisoner's own from its body (`HeroDetailsSetup::biography`), SoD's
/// customised types' from their entries (`GameSetup::biographies`).
pub const MAP_IMPORT_VERSION: u32 = 45;

/// Reads a map file as the game stores it (gzip-compressed) within `limits`.
///
/// # Errors
///
/// [`ReadError`]: a file over [`Limits::max_file_bytes`], a broken gzip stream, a map over
/// [`Limits::max_map_bytes`], or any error of [`parse`].
pub fn read(file: &[u8], limits: &Limits) -> Result<RawMap, ReadError> {
    if file.len() > limits.max_file_bytes {
        return Err(ReadError::FileTooLarge {
            size: file.len(),
            max: limits.max_file_bytes,
        });
    }
    parse(&gunzip(file, limits.max_map_bytes)?, limits)
}
