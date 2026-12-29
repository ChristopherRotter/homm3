//! The import (ADR-0015 point 4, E08 T5a, T6a and T12a): a raw map and the game's rules into
//! `h3_game::GameSetup`. It maps the format's codes to content keys and handles (the object
//! classes to object types, ADV-OBJ-002), draws nothing (a hero without its own army keeps the
//! starting-army placeholder, a pile without an amount draws it when the game is built) and
//! rejects what the current increment cannot represent with a typed [`Unsupported`] error. It checks no game
//! invariant: `GameSetup::validate` does, with the checks commands use. Notes:
//! `docs/formats/h3m.md`, "Import". The towns, the players' starts and the pool's inputs: `town`
//! (E09 T7a1).

pub(crate) mod codes;
mod conditions;
mod quest;
mod town;

pub(crate) use town::windows_1252;

use std::collections::BTreeMap;
use std::fmt;

use h3_adventure::{
    ArtifactInstance, BoatSetup, EventSetup, GrailSetup, Guards, HeroReward, Holds, MapSetup,
    MonsterSetup, ObjectSetup, Patrol, Pos, PrimarySkill, RewardRecord, ScholarGift, TileMask,
    TileSetup,
};
use h3_adventure::{DWELLING_LEVELS, ObjectKind, Passage};
use h3_content::{CreatureTypeId, FactionId, Formation, HeroTypeId, ResourceId, SkillId, SpellId};
use h3_contracts::{ArmyStack, HeroSex, PlayerId, TownId};
use h3_game::{
    DEFAULT_DIFFICULTY, GameHeroSetup, GamePrisonerSetup, GameRuleset, GameSetup, HeroArmy,
    HeroArtifactsSetup, HeroDetailsSetup, HeroLook, PlayerSetup, PlayerStart, TimedEventSetup,
};

use crate::model::{
    Army, Artifacts, Bits, Body, CustomHero, HeroBody, Message, MonsterBody, Object,
    RandomDwelling, RawMap, Rewards, Stack, Template, Version,
};

/// Object classes the import tells apart beside the typed ones (`codes::object_type`); every other
/// object is a blocker.
const HERO: u32 = 34;
const PRISON: u32 = 62;
const RANDOM_HERO: u32 = 70;
const RANDOM_TOWN: u32 = 77;
const TOWN: u32 = 98;
const HERO_PLACEHOLDER: u32 = 214;

/// Random stacks by level take the 14 codes below the format's "none" (VCMI 1.7.5
/// `MapReaderH3M::readCreature32`).
const RANDOM_STACK_CODES: u16 = 14;

/// The bit of a hero body's patrol byte that says none (its sign in the original, 0x4D8BAE; the
/// editor writes `0xFF`).
const NO_PATROL_BIT: u8 = 0x80;

/// What a map holds that the current increment cannot represent yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unsupported {
    /// The object at this index is a campaign hero placeholder.
    HeroPlaceholder(usize),
    /// The hero object at this index has a random stack in its army.
    RandomStack(usize),
    /// The hero object at this index stands on a blocked tile of a town that is not an entrance,
    /// once a hero right of an entrance has moved onto it (TWN-SET-010, E09 T7a1): the original
    /// leaves it there, VCMI 1.7.5 `CGameState::placeHeroesInTowns` moves it from any blocked tile
    /// of its own town (TD-6); none of the shipped maps has one.
    HeroInTown(usize),
    /// The Pandora's Box or event at this index gives more creature stacks than an army's slots
    /// (A-24, always fixed: E08 decision 133; T61a). Its static layer keeps it without its
    /// creatures.
    RewardArmy(usize),
    /// The hero object at this index stands on water (ADV-SEA-007, E08 T72; D-44, decisions 163
    /// and 178: batch E8's E8-5 showed the original keeping such a hero on foot without a boat,
    /// VCMI gives it one; none of the shipped maps has one).
    HeroOnWater(usize),
    /// The ownable object at this index, not a dwelling, has its entrance on water (E08 T83a;
    /// increment 9's design note §4: how a hero reaches such an object on water was not read,
    /// survey `E08-economy.md` §4; none of the shipped maps has one). A dwelling or a random
    /// dwelling entered from water is supported since E08 T97b1 (map import v19; ADV-OWN-002,
    /// ADV-DWL-004: a hero in a boat visits it as on land, survey `E08-dwellings.md` §17); until
    /// then four shipped maps were refused for one.
    OwnedOnWater(usize),
    /// The Prison at this index has its visitable tile on water (E08 T141a; increment 15's design
    /// note §7): its prisoner would be freed onto water without a boat; none of the shipped maps'
    /// 89 Prisons has one (survey `E08-spells.md` §1.1).
    PrisonerOnWater(usize),
    /// The hero object at this index stands on, or right of, the entrance of a town a player of
    /// another team owns at the start (TWN-SET-010 amended by E09 T67b, decision 240; T-29,
    /// `TWN-QUIRK-25`): the original makes it that town's visitor, which the town's owner can
    /// neither attack nor keep from the town screen's services (survey `E09-hero-buildings.md`
    /// §10, an exploit class); none of the shipped maps has one (§1.7). A hero on a neutral town's
    /// entrance or on its own team's stays supported.
    HeroAtEnemyTown(usize),
}

impl Unsupported {
    /// The reason without its position, for counting maps by reason.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::HeroPlaceholder(_) => "a campaign hero placeholder",
            Self::RandomStack(_) => {
                "a random stack in a hero's army, an object's guards or a reward's creatures"
            }
            Self::HeroInTown(_) => "a hero standing in a town",
            Self::RewardArmy(_) => "a reward of more creature stacks than an army's slots",
            Self::HeroOnWater(_) => "a hero placed on water",
            Self::OwnedOnWater(_) => "an ownable object other than a dwelling entered from water",
            Self::PrisonerOnWater(_) => "a prison entered from water",
            Self::HeroAtEnemyTown(_) => "a hero on the entrance of another team's town",
        }
    }
}

/// Why a raw map cannot be imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    /// The map holds what the current increment cannot represent.
    Unsupported(Unsupported),
    /// The map is larger than a setup can describe: the side and the levels.
    MapSize(usize, usize),
    /// A code the format does not define.
    UnknownCode {
        /// What it names: `terrain`, `road`, `river`, `creature`, `hero type` or (E08 T93b) a
        /// random dwelling's `faction`.
        what: &'static str,
        /// The code.
        code: u16,
    },
    /// The ruleset lacks the content a code stands for (an AB map with RoE's rules): its key.
    MissingContent(&'static str),
    /// The object at this index names a template the map does not have.
    Template(usize),
    /// The object at this index has a subclass its class does not define (a resource pile of
    /// resource 7; since E08 T93b a dwelling of class 17 past subclass 79 or of class 20 past 1,
    /// a random dwelling of class 217 past level 6 or of class 218 past faction 8: A-36's input
    /// bound, `ADV-QUIRK-38`, not reproduced; since E08 T103b a monolith of class 43 to 45 past
    /// channel 7: A-39's, `ADV-QUIRK-41`; since E08 T123b a creature bank of class 16 past 6,
    /// which the original indexes its kinds' table by without a test; since E08 T132b a trade or
    /// service of class 2, 7, 35, 99, 106, 213 or 221 past 0; since E09 T77b an Obelisk past 0
    /// and a Grail object from subclass 1000, without the Grail's body).
    Subclass(usize),
    /// The hero object at this index belongs to a colour nobody plays.
    HeroOwner(usize),
    /// The Prison at this index holds no hero's body (E08 T141a: the reader reads one for every
    /// object of class 62, so only a raw map built otherwise has none).
    PrisonBody(usize),
    /// The hero object at this index has a template without exactly one visitable tile on the
    /// map, the tile the hero stands on.
    HeroTile(usize),
    /// The boat object at this index has a template without exactly one visitable tile on the
    /// map, the tile the boat lies on (E08 T72).
    BoatTile(usize),
    /// The ownable object at this index belongs to a colour nobody plays (ADV-OWN-002, E08 T83a).
    ObjectOwner(usize),
    /// The abandoned mine at this index may draw no resource, or a resource past the seven (A-31's
    /// input bound, `ADV-QUIRK-33`; ADV-MIN-003, E08 T83a).
    MineResources(usize),
    /// The map holds more timed events than a setup names (E08 T83a); the number.
    Events(usize),
    /// The object at this index is of class 18 or 19, which no dwelling has (A-36's input bound,
    /// `ADV-QUIRK-38`: the original stops with an error box; E08 T93b).
    DwellingClass(usize),
    /// The random dwelling at this index may become no faction's (A-34's input bound,
    /// `ADV-QUIRK-36`; ADV-DWL-005, E08 T93b).
    DwellingFactions(usize),
    /// The random dwelling at this index takes its faction from a town identifier no town of the
    /// map has (A-35's input bound, `ADV-QUIRK-37`; ADV-DWL-005, E08 T93b).
    DwellingTown(usize),
    /// The random dwelling at this index has a level byte past 6 or its lowest level above its
    /// highest (A-36's input bound, `ADV-QUIRK-38`; ADV-DWL-005, E08 T93b).
    DwellingLevels(usize),
    /// The player of this colour has a main town whose position is no town's entrance (T-4,
    /// `TWN-QUIRK-4`; E09 T7a1).
    MainTown(u8),
    /// The random town at this index has an alignment byte from 8 to 254, past the colours (T-1,
    /// `TWN-QUIRK-1`; E09 T7a1).
    Alignment(usize),
    /// The garrison at this index has a random stack (ADV-GAR-001, E08 T113b; decision 299): the
    /// original resolves none, neither at the load nor at a new game's setup (survey
    /// `E08-garrisons-bonuses.md` §2, §9.2), so it is refused for good, unlike a placed hero's
    /// ([`Unsupported::RandomStack`]); none of the shipped maps has one.
    RandomStack(usize),
    /// The victory condition names a town by a tile that is no town's entrance: goals 3, 6 and
    /// 10, and 4 but for any town (GAM-VIC-001, E10 T10a1; increment 2's design note §23,
    /// *agent's call*: the original crashes on goal 6 and never meets 3 or 10 then); none of the
    /// shipped maps has one.
    VictoryTown,
    /// The victory condition's count (goal 1) or amount (goal 2) is negative: the file's `i32`,
    /// which the original reads as a `u32` that is never reached (GAM-VIC-001, E10 T10a1); none of
    /// the shipped maps has one.
    VictoryAmount,
    /// The loss condition names a town by a tile that is no town's entrance (loss 0; GAM-VIC-001,
    /// E10 T10a1: the original crashes); none of the shipped maps has one.
    LossTown,
    /// The object at this index is of a class this ruleset neither types nor knows as scenery
    /// (ADV-OBJ-012, E12 T9: the class rule; E18's O4, CT-60 amended): none of the shipped maps
    /// has one.
    Class(usize),
    /// The Seer's Hut or Quest Guard at this index holds a quest the original reads but no shipped
    /// map holds (ADV-QST-012, E12 T19; E12 decision 47): a list with a duplicate, a value past the
    /// original's signed reads, the Spell Scroll or a war machine asked, a content or a player
    /// not the game's, a reward or a count that gives nothing, an identifier two heroes or two
    /// monsters share (`quest`).
    Quest(usize),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(what) => write!(f, "not supported yet: {}", what.reason()),
            Self::MapSize(side, levels) => {
                write!(f, "a map of side {side} on {levels} levels is too large")
            }
            Self::UnknownCode { what, code } => write!(f, "unknown {what} code {code}"),
            Self::MissingContent(key) => write!(f, "the ruleset lacks `{key}`"),
            Self::Template(object) => write!(f, "object {object} has no template"),
            Self::Subclass(object) => {
                write!(
                    f,
                    "object {object} has a subclass its class does not define"
                )
            }
            Self::HeroOwner(object) => {
                write!(f, "hero object {object} belongs to a colour nobody plays")
            }
            Self::PrisonBody(object) => write!(f, "prison {object} holds no hero"),
            Self::HeroTile(object) => {
                write!(f, "hero object {object} does not name one tile to stand on")
            }
            Self::BoatTile(object) => {
                write!(f, "boat object {object} does not name one tile to lie on")
            }
            Self::ObjectOwner(object) => {
                write!(f, "object {object} belongs to a colour nobody plays")
            }
            Self::MineResources(object) => {
                write!(
                    f,
                    "abandoned mine {object} may draw no resource of the seven"
                )
            }
            Self::Events(n) => write!(f, "{n} timed events are too many"),
            Self::DwellingClass(object) => {
                write!(f, "object {object} is of a dwelling class no dwelling has")
            }
            Self::DwellingFactions(object) => {
                write!(f, "random dwelling {object} may become no faction's")
            }
            Self::DwellingTown(object) => {
                write!(
                    f,
                    "random dwelling {object} names a town the map does not have"
                )
            }
            Self::DwellingLevels(object) => {
                write!(
                    f,
                    "random dwelling {object} has levels past 7 or the wrong way round"
                )
            }
            Self::MainTown(colour) => {
                write!(f, "colour {colour}'s main town is no town's entrance")
            }
            Self::Alignment(object) => {
                write!(f, "random town {object} has an alignment past the colours")
            }
            Self::RandomStack(object) => {
                write!(f, "garrison {object} has a random stack")
            }
            Self::VictoryTown => write!(f, "the victory condition's town is no town's entrance"),
            Self::VictoryAmount => {
                write!(f, "the victory condition's count or amount is negative")
            }
            Self::LossTown => write!(f, "the loss condition's town is no town's entrance"),
            Self::Class(object) => {
                write!(
                    f,
                    "object {object} is of a class the ruleset neither types nor knows as scenery"
                )
            }
            Self::Quest(object) => {
                write!(f, "object {object} holds a quest the import refuses")
            }
        }
    }
}

impl std::error::Error for ImportError {}

impl From<Unsupported> for ImportError {
    fn from(what: Unsupported) -> Self {
        Self::Unsupported(what)
    }
}

/// Imports a raw map with the game's rules into a game setup: the players in colour order with
/// their starts, the static map ([`import_map`]), the towns, the heroes placed on it (a random
/// hero without its type, E09 T7a1), the hero pool's inputs, since E09 T26a2 whether the map is
/// RoE's (`GameSetup::roe`, TWN-GRO-002) and since E10 T10a1 the scenario's victory and loss
/// with their tiles resolved (`GameSetup::victory`, `loss`, GAM-VIC-001).
///
/// # Errors
///
/// The first [`ImportError`] found: the static map, its first object with guards or reward
/// creatures it cannot represent (or, since E08 T83a, an ownable object entered from water; since
/// E08 T97b1 not a dwelling), the players' main towns (E09 T7a1), the towns in the map's order, then the hero objects in the
/// map's order (since E09 T67b a hero on another team's town's entrance,
/// [`Unsupported::HeroAtEnemyTown`]), the banned sets, the timed events, the pool's inputs and
/// (E10 T10a1) the victory and loss conditions.
pub fn import(map: &RawMap, rules: &GameRuleset) -> Result<GameSetup, ImportError> {
    let (mut players, colours) = players(map);
    let (static_map, unsupported, missions) = static_layer(map, rules, &colours)?;
    if let Some(what) = unsupported {
        return Err(what.into());
    }
    let objects = objects(map)?;
    let town_objects: Vec<_> = objects
        .iter()
        .copied()
        .filter(|(_, _, template)| matches!(template.class, TOWN | RANDOM_TOWN))
        .collect();
    let towns: Vec<ObjectSetup> = town_objects
        .iter()
        .map(|(_, object, template)| footprint(object, template))
        .collect();
    town::starts(map, rules, &mut players, &towns, &town_objects)?;
    let town_setups = town::towns(map, rules, &colours, &town_objects)?;
    let town_owners = town::owners(&colours, &town_objects)?;
    let mut heroes = Vec::new();
    let mut prisoners = Vec::new();
    let mut named = quest::Heroes::default();
    for (index, object, template) in objects {
        match (template.class, &object.body) {
            (HERO | RANDOM_HERO, Body::Hero(body)) => {
                let random = template.class == RANDOM_HERO;
                let custom = map
                    .custom_heroes
                    .iter()
                    .find(|c| !random && c.hero_type == body.hero_type);
                let mut hero = hero(
                    map.header.version,
                    rules,
                    &colours,
                    (index, random),
                    &footprint(object, template),
                    (body, custom),
                )?;
                hero.pos = town::hero_tile(hero.pos, &towns);
                hero.patrol = patrol(body, hero.pos);
                if towns.iter().any(|town| town::in_town(town, hero.pos)) {
                    return Err(Unsupported::HeroInTown(index).into());
                }
                if town::at_enemy_town(&players, (&towns, &town_owners), (hero.owner, hero.pos)) {
                    return Err(Unsupported::HeroAtEnemyTown(index).into());
                }
                // rule: ADV-SEA-007
                if on_water(rules, &static_map, hero.pos) {
                    return Err(Unsupported::HeroOnWater(index).into());
                }
                named.placed(body.identifier, heroes.len());
                heroes.push(hero);
            }
            // rule: ADV-PRI-001
            (PRISON, Body::Hero(body)) => {
                let custom = map
                    .custom_heroes
                    .iter()
                    .find(|c| c.hero_type == body.hero_type);
                let entrance = stands_on(&footprint(object, template));
                if entrance.is_some_and(|pos| on_water(rules, &static_map, pos)) {
                    return Err(Unsupported::PrisonerOnWater(index).into());
                }
                named.prisoner(body.identifier, prisoners.len());
                let mut prisoner = prisoner(map.header.version, rules, index, (body, custom))?;
                prisoner.patrol = entrance.and_then(|pos| patrol(body, pos));
                prisoners.push(prisoner);
            }
            (PRISON, _) => return Err(ImportError::PrisonBody(index)),
            (HERO_PLACEHOLDER, _) => return Err(Unsupported::HeroPlaceholder(index).into()),
            _ => {}
        }
    }
    let banned_skills = banned_skills(map, rules)?;
    let banned_spells = spell_set(rules, &map.banned_spells)?;
    let mut banned_artifacts = banned_artifacts(map, rules)?;
    quest::ban_quest_artifacts(&static_map, &mut banned_artifacts);
    let events = timed_events(map, rules, &colours)?;
    let (allowed_heroes, hero_masks) = town::pool(map, rules)?;
    let custom_types = custom_types(map, rules)?;
    let hero_looks = hero_looks(map, rules)?;
    let biographies = biographies(map, rules)?;
    let places = conditions::Places {
        towns: &towns,
        heroes: &heroes,
        objects: &static_map.objects,
    };
    let victory = conditions::victory(map, rules, &places)?;
    let loss = conditions::loss(map, &places)?;
    let mut setup = GameSetup {
        players,
        difficulty: DEFAULT_DIFFICULTY,
        map: static_map,
        heroes,
        level_limit: map.header.level_limit,
        banned_skills,
        banned_spells,
        banned_artifacts,
        events,
        towns: town_setups,
        allowed_heroes,
        hero_masks,
        prisoners,
        custom_types,
        hero_looks,
        biographies,
        // rule: TWN-GRO-002
        roe: map.header.version == Version::RoE,
        victory,
        loss,
        // rule: GAM-RUM-002
        // E24 M6 T6c1a: the map's rumours by count (the reader keeps at most 256).
        rumours: u16::try_from(map.rumors.len()).unwrap_or(u16::MAX),
    };
    // rule: ADV-QST-009
    // E12 T19: a defeat-a-hero mission's target, a placed hero or a prisoner (§24).
    quest::resolve_heroes(&mut setup, &missions, &named)?;
    Ok(setup)
}

/// The map's timed events in the map's order (GAM-CAL-004, E08 T83a; increment 9's design note
/// §4; survey `E08-economy.md` §11): each with the players of its colours that play (a colour
/// nobody plays left out: such an event never fires), its flags as the reader gives them (before
/// SoD it fires for humans), the file's first day + 1 (the loader's, 0x4FC2E0), its interval, its
/// resources but the zeros and its index for its message. None is refused.
// rule: GAM-CAL-004
fn timed_events(
    map: &RawMap,
    rules: &GameRuleset,
    colours: &[Option<PlayerId>; 8],
) -> Result<Vec<TimedEventSetup>, ImportError> {
    map.events
        .iter()
        .enumerate()
        .map(|(index, event)| {
            let message =
                u16::try_from(index).map_err(|_| ImportError::Events(map.events.len()))?;
            let players = colours
                .iter()
                .zip(0u8..)
                .filter(|&(_, colour)| event.players >> colour & 1 == 1)
                .filter_map(|(id, _)| *id)
                .collect();
            let resources = codes::RESOURCES
                .iter()
                .zip(event.resources)
                .filter(|&(_, amount)| amount != 0)
                .map(|(&key, amount)| Ok((resource(rules, key)?, amount)))
                .collect::<Result<_, ImportError>>()?;
            Ok(TimedEventSetup {
                players,
                human: event.human,
                computer: event.computer,
                first_day: event.first_day.saturating_add(1),
                interval: event.interval,
                resources,
                message,
            })
        })
        .collect()
}

/// The secondary skills the map bans (SoD's set, `docs/formats/h3m.md`; E08 T29): the skill of
/// each set bit's code, the original's skill ids (the pack order, HER-LVL-003); a set bit past
/// them is an unknown code.
fn banned_skills(map: &RawMap, rules: &GameRuleset) -> Result<Vec<SkillId>, ImportError> {
    skill_set(rules, &map.banned_skills)
}

/// The skills of a stored set: the skill of each set bit's code; a set bit past them is an
/// unknown code.
fn skill_set(rules: &GameRuleset, bits: &Bits) -> Result<Vec<SkillId>, ImportError> {
    (0..bits.bytes().len().saturating_mul(8))
        .filter(|&code| bits.get(code))
        .map(|code| skill(rules, u8::try_from(code).unwrap_or(u8::MAX)))
        .collect()
}

/// Imports the static map (E08 T5a, T12a): the size, every tile's terrain, road and river, and
/// every object but the heroes with its footprint (ADV-OBJ-001) and, for the typed classes, its
/// object type and fixed amount (ADV-OBJ-002), a monster's data (ADV-MON-001, E08 T20a2a), a
/// special ground's tiles (ADV-GRD-001), a guarded object's guards (ADV-PIK-004, E08 T21a) and,
/// since E08 T61a, what increment 7's objects hold; every other object is a blocker (the whole
/// [`import`] refuses guards or reward creatures with a random stack and reward creatures beyond
/// an army's slots, which this leaves out). Since E08 T72 the boats (class 8) are no objects but
/// the map's boats, each on its template's visitable tile with its subclass as its type
/// (ADV-SEA-001), and a ground of the sea and a hole lie on their pictures' tiles. Since E08 T83a
/// the mines, abandoned mines, Lighthouses, Shipyards and weekly objects are typed, an ownable
/// object with its owner (the player of its colour; the whole [`import`] refuses one entered from
/// water) and an abandoned mine with its set of resources. Since E08 T93b the dwellings (17 and
/// 20), the Refugee Camp (78) and the random dwellings (216 to 218) are typed, a dwelling and a
/// random dwelling with its owner, a random dwelling with its faction set and level range
/// ([`Holds::RandomDwelling`]), since E09 T11 one tied to a town of the map with its town and
/// level range ([`Holds::LinkedDwelling`]; a blocker before, its levels and owner checked since
/// E08 T97b1), and classes 18 and 19 are refused. Since E09 T8a1
/// the towns (77 and 98) are typed, each with its owner and its garrison's formation
/// ([`Holds::Town`]). Since E08 T97b1 a dwelling or a random dwelling entered from water is no
/// longer refused (the whole [`import`] keeps refusing the other ownable kinds there). Since E08
/// T103b the teleporters are typed; since E08 T113b the garrisons (33 and 219), each with its
/// owner, troops and removable flag ([`Holds::Garrison`]), and the fifteen bonus visitables.
/// Since E12 T9 (ADV-OBJ-012, the class rule) an untyped object is a blocker only when its class
/// is the ruleset's scenery (since E12 T27: E12's listed classes all typed).
///
/// # Errors
///
/// The first [`ImportError`] found: the map's size, the tiles, then the objects' templates,
/// types, owners, sets and, since E08 T93b, random dwellings' factions and levels, since E08 T113b
/// a garrison's random stack ([`ImportError::RandomStack`]), since E12 T9 a class neither typed
/// nor scenery ([`ImportError::Class`]), and the boats' tiles and types in the map's
/// order.
pub fn import_map(map: &RawMap, rules: &GameRuleset) -> Result<MapSetup, ImportError> {
    static_layer(map, rules, &colours(map)).map(|(setup, _, _)| setup)
}

/// [`import_map`] with what the first object's guards or reward creatures with a random stack, or
/// reward creatures beyond an army's slots, make unsupported, and since E12 T19 its quests'
/// defeat-a-hero missions, whose targets [`import`] names once the heroes and the prisoners are
/// read (`quest::resolve_heroes`; [`import_map`] leaves them none).
fn static_layer(
    map: &RawMap,
    rules: &GameRuleset,
    colours: &[Option<PlayerId>; 8],
) -> Result<(MapSetup, Option<Unsupported>, Vec<quest::HeroMission>), ImportError> {
    let side = u16::try_from(map.terrain.size);
    let levels = u8::try_from(map.terrain.levels);
    let (Ok(side), Ok(levels)) = (side, levels) else {
        return Err(ImportError::MapSize(map.terrain.size, map.terrain.levels));
    };
    let tiles = tiles(map, rules)?;
    let mut unsupported = None;
    let mut placed = Vec::new();
    let mut boats = Vec::new();
    let mut grail = None;
    let objects = objects(map)?;
    let towns = town_identifiers(&objects);
    let monsters = quest::Monsters::of(&objects);
    let quests = quest::Quests {
        rules,
        colours,
        monsters: &monsters,
    };
    let mut missions = Vec::new();
    for (index, object, template) in objects {
        if !in_static_layer(template.class) {
            if template.class == codes::BOAT {
                boats.push(boat(index, (object, template))?);
            } else if template.class == codes::GRAIL {
                // rule: TWN-HBL-002
                // E09 T77b: the last Grail object in the file wins (`grail_object_read`).
                grail = Some(grail_of(index, object)?);
            }
            continue;
        }
        let (setup, what) = typed(
            (rules, &quests),
            map.header.version,
            (index, colours, &towns),
            (object, template),
        )?;
        unsupported = unsupported.or(what);
        // rule: ADV-OWN-002
        // E08 T97b1: a dwelling or a random dwelling entered from water is built (a hero in a
        // boat visits it as on land, survey `E08-dwellings.md` §17); the other ownable kinds keep
        // the refusal.
        let refused = setup
            .object_type
            .and_then(|id| rules.adventure().object_type(id))
            .is_some_and(|ty| {
                ty.kind.ownable()
                    && !matches!(
                        ty.kind,
                        ObjectKind::Dwelling { .. } | ObjectKind::RandomDwelling
                    )
            });
        if refused && entrances(&setup).any(|pos| water_at(rules, (side, &tiles), pos)) {
            unsupported = unsupported.or(Some(Unsupported::OwnedOnWater(index)));
        }
        missions.extend(quest::hero_mission(&object.body, placed.len(), index));
        placed.push(setup);
    }
    let setup = MapSetup {
        width: side,
        height: side,
        levels,
        tiles,
        objects: placed,
        boats,
        grail,
    };
    Ok((setup, unsupported, missions))
}

/// The class rule's last outcomes for a class [`codes::object_type`] does not type (ADV-OBJ-012,
/// E12 T9; E12's increment 1 design note §7): the ruleset's scenery stays a blocker (its
/// footprint, no type, never visited); any other class is refused ([`ImportError::Class`]). The
/// typed test comes first, so a flagged class with a type (the hole, 124) stays typed. E12's
/// listed classes, blockers until their increments typed them, are gone since E12 T27
/// (`ADV-STUB-24` closed: the Seer's Hut and the Quest Guard typed by T19; the Cover of Darkness,
/// the Eye and the Hut of the Magi by T27).
// rule: ADV-OBJ-012
fn untyped(rules: &GameRuleset, index: usize, class: u32) -> Result<(), ImportError> {
    if rules.adventure().scenery(class) {
        Ok(())
    } else {
        Err(ImportError::Class(index))
    }
}

/// Whether an object of this class is one of the static layer's objects (`MapSetup::objects`,
/// [`import_map`]): every object but the heroes, the hero placeholders and the boats, which the
/// setup places apart, and since E09 T77b the Grail, the setup's Grail (`MapSetup::grail`). The
/// picture layer pairs its objects with them by this ([`crate::pictures`], E24 M8 T2b1).
pub(crate) fn in_static_layer(class: u32) -> bool {
    !matches!(
        class,
        HERO | RANDOM_HERO | HERO_PLACEHOLDER | codes::BOAT | codes::GRAIL
    )
}

/// The Grail object at `index` as the setup's Grail (TWN-GRL-001; E09 T77b, the town epic's
/// design note §143): its anchor and the low byte of its body's radius, as the original's
/// `grail_object_read` (0x5030B3) keeps them; one without the Grail's body (a subclass from
/// 1000, outside the format's Grail) refused as a subclass its class does not define.
fn grail_of(index: usize, object: &Object) -> Result<GrailSetup, ImportError> {
    let Body::Grail { radius } = object.body else {
        return Err(ImportError::Subclass(index));
    };
    Ok(GrailSetup {
        anchor: Pos::new(
            u16::from(object.pos.x),
            u16::from(object.pos.y),
            object.pos.z,
        ),
        radius: radius.to_le_bytes()[0],
    })
}

/// An object with its footprint and, for a typed class, its object type and the amount the map
/// fixes (0 is none: drawn when the game is built), a monster's data, a special ground's tiles, a
/// guarded object's guards ([`message_guards`]) and, since E08 T61a, what the map puts in an
/// object of increment 7's kinds ([`Holds`]); what it makes unsupported: guards with a random
/// stack, kept unguarded, or a reward's creatures with a random stack or beyond an army's slots,
/// kept without them ([`record`]). Since E08 T93b classes 18 and 19 are refused; since E09 T11 a
/// random dwelling tied to a town of the map (`towns`, its identifiers' `TownId`s) holds its town
/// ([`random_dwelling`]); since E08 T113b a garrison holds its owner, troops and removable flag
/// ([`garrison`]); since E12 T9 an untyped class not scenery nor listed is refused
/// ([`untyped`]).
// rule: ADV-OBJ-002
fn typed(
    (rules, quests): (&GameRuleset, &quest::Quests<'_>),
    version: Version,
    (index, colours, towns): (usize, &[Option<PlayerId>; 8], &BTreeMap<u32, TownId>),
    (object, template): (&Object, &Template),
) -> Result<(ObjectSetup, Option<Unsupported>), ImportError> {
    let mut setup = footprint(object, template);
    // E08 T93b (increment 10's design note §4): no dwelling has class 18 or 19 (A-36).
    if matches!(template.class, 18 | 19) {
        return Err(ImportError::DwellingClass(index));
    }
    let Some(key) = codes::object_type(template.class, template.subclass) else {
        return untyped(rules, index, template.class).map(|()| (setup, None));
    };
    let key = key.ok_or(ImportError::Subclass(index))?;
    let dwelling = match &object.body {
        Body::RandomDwelling(body) => Some(random_dwelling(
            rules,
            (index, colours, towns),
            template.subclass,
            body,
        )?),
        _ => None,
    };
    let object_type = rules
        .adventure()
        .object_type_by_key(key)
        .ok_or(ImportError::MissingContent(key))?;
    let has_text = |m: &Message| !m.text.as_bytes().is_empty();
    let guarded = |message: Option<&Message>, ask: &dyn Fn(&Message) -> bool| {
        message_guards(rules, version, index, message, ask)
    };
    let mut unsupported = None;
    match &object.body {
        Body::Resource { message, amount } => {
            setup.amount = (*amount != 0).then_some(*amount);
            (setup.guards, unsupported) = guarded(message.as_ref(), &has_text)?;
        }
        Body::Monster(body) => setup.monster = Some(monster(rules, template, body)?),
        // E08 T61a (increment 7's design note §7): a placed artifact's is its subclass; a guarded
        // artifact always asks (D-29), a random one is drawn when the game is built.
        Body::Artifact(message) => {
            if template.class == codes::ARTIFACT {
                let code = u16::try_from(template.subclass).unwrap_or(u16::MAX);
                setup.holds = Holds::Artifact(artifact(rules, code)?.into());
            }
            (setup.guards, unsupported) = guarded(message.as_ref(), &|_| true)?;
        }
        // The spell is the format's u32's low byte (`load_scroll_body` 0x4FF2F0); its guards ask
        // only with a text (survey `E08-rewards.md` §4).
        Body::Scroll {
            message,
            spell: code,
        } => {
            let scroll = artifact(rules, codes::SPELL_SCROLL)?;
            let spell = spell(rules, code.to_le_bytes()[0])?;
            setup.holds = Holds::Artifact(ArtifactInstance::scroll(scroll, spell));
            (setup.guards, unsupported) = guarded(message.as_ref(), &has_text)?;
        }
        Body::Shrine { spell: code } => {
            setup.holds = Holds::Spell(
                (*code != u32::from(u8::MAX))
                    .then(|| spell(rules, u16::try_from(*code).unwrap_or(u16::MAX)))
                    .transpose()?,
            );
        }
        Body::WitchHut(mask) => setup.holds = Holds::Skills(witch_hut(version, rules, mask)?),
        Body::Scholar { kind, code } => setup.holds = Holds::Gift(scholar(rules, *kind, *code)?),
        // A box's and an event's guards are announced, never asked (survey §7.2, §7.3).
        Body::Pandora { message, rewards } => {
            let (record, what) = record(rules, version, index, rewards)?;
            setup.holds = Holds::Record(Box::new(record));
            (setup.guards, unsupported) = guarded(message.as_ref(), &|_| false)?;
            unsupported = unsupported.or(what);
        }
        Body::Event(event) => {
            let (record, what) = record(rules, version, index, &event.rewards)?;
            setup.holds = Holds::Event(Box::new(EventSetup {
                record,
                colours: event.players,
                computer: event.computer,
                remove: event.remove_after_visit,
            }));
            (setup.guards, unsupported) = guarded(event.message.as_ref(), &|_| false)?;
            unsupported = unsupported.or(what);
        }
        // E08 T83a (increment 9's design note §4): a mine's, a Lighthouse's and a Shipyard's
        // owner (since E08 T93b a dwelling's); an abandoned mine's set.
        Body::Mine { owner } | Body::Owned { owner } => {
            setup.owner = object_owner(colours, index, *owner)?;
        }
        Body::AbandonedMine(set) => {
            setup.holds = Holds::Resources(mine_resources(rules, index, set)?);
        }
        // E08 T113b (increment 12's design note §4): a garrison's owner, troops and removable
        // flag.
        Body::Garrison {
            owner,
            army,
            removable,
        } => {
            setup.owner = object_owner(colours, index, *owner)?;
            setup.holds = garrison(rules, version, index, army, *removable)?;
        }
        // E12 T19 (E12's increment 2 design note §28): a Seer's Hut's and a Quest Guard's quest.
        Body::SeerHut(task) => setup.holds = quests.seer_hut(index, task.as_ref())?,
        Body::QuestGuard(quest) => setup.holds = quests.quest_guard(index, quest.as_ref())?,
        _ => {}
    }
    if let Some((owner, holds)) = dwelling {
        setup.owner = owner;
        setup.holds = holds;
    }
    // E09 T8a1 (the town epic's design note §8): a town's owner and formation.
    if matches!(template.class, RANDOM_TOWN | TOWN) {
        (setup.owner, setup.holds) = town::object(colours, index, &object.body)?;
    }
    // E08 T72: a ground of the sea and a hole lie on their pictures' tiles too.
    if matches!(
        rules
            .adventure()
            .object_type(object_type)
            .map(|ty| &ty.kind),
        Some(ObjectKind::Ground { .. } | ObjectKind::SeaGround | ObjectKind::Hole)
    ) {
        setup.drawn = ground_tiles(codes::ground_size(template.def.as_bytes()));
    }
    setup.object_type = Some(object_type);
    Ok((setup, unsupported))
}

/// A garrison's troops and removable flag (ADV-GAR-001, E08 T113b; increment 12's design note §4;
/// survey `E08-garrisons-bonuses.md` §2): its stacks by slot, a count of 0 an empty slot as a
/// slot without a creature is (decision 299), the count's 16 bits read whole (the original
/// sign-extends them, `load_garrison_body` 0x502A00, as `ADV-QUIRK-19`'s; no shipped garrison
/// holds more than 200); the map's removable flag (the parser's, true on an RoE map). Then a
/// random stack is refused for good ([`ImportError::RandomStack`]: the original resolves none,
/// decision 299; a random code with a count of 0 is an empty slot like any other).
// rule: ADV-GAR-001
fn garrison(
    rules: &GameRuleset,
    version: Version,
    index: usize,
    army: &Army,
    removable: bool,
) -> Result<Holds, ImportError> {
    let troops: Vec<Option<Stack>> = army
        .iter()
        .map(|stack| stack.filter(|s| s.count != 0))
        .collect();
    if troops
        .iter()
        .flatten()
        .any(|s| random_stack(version, s.creature))
    {
        return Err(ImportError::RandomStack(index));
    }
    Ok(Holds::Garrison {
        army: stacks(rules, &troops)?,
        removable,
    })
}

/// A boat (ADV-SEA-001, E08 T72; survey `E08-sea.md` §2): its template's one visitable tile and
/// its subclass as its type (the original's loader reads no body for class 8 and creates the boat
/// on the object's entrance tile, 0x502F28); a subclass beyond the original's three is one the
/// class does not define.
// rule: ADV-SEA-001
fn boat(index: usize, (object, template): (&Object, &Template)) -> Result<BoatSetup, ImportError> {
    let tile = stands_on(&footprint(object, template)).ok_or(ImportError::BoatTile(index))?;
    let kind = (template.subclass < codes::BOAT_KINDS)
        .then(|| u8::try_from(template.subclass).unwrap_or(u8::MAX))
        .ok_or(ImportError::Subclass(index))?;
    Ok(BoatSetup { tile, kind })
}

/// Whether `pos` lies on water in the imported static map (a tile off it: no).
fn on_water(rules: &GameRuleset, map: &MapSetup, pos: Pos) -> bool {
    water_at(rules, (map.width, &map.tiles), pos)
}

/// Whether `pos` lies on water among the tiles of a square map of this side (a tile off it: no).
fn water_at(rules: &GameRuleset, (side, tiles): (u16, &[TileSetup]), pos: Pos) -> bool {
    let index = (usize::from(pos.level) * usize::from(side) + usize::from(pos.y))
        * usize::from(side)
        + usize::from(pos.x);
    (pos.x < side && pos.y < side)
        && tiles.get(index).is_some_and(|tile| {
            matches!(
                rules.adventure().passage(tile.terrain),
                Some(Passage::Water(_))
            )
        })
}

/// The tiles an object is visited from (its entrances), on the map's side of its anchor.
fn entrances(object: &ObjectSetup) -> impl Iterator<Item = Pos> + '_ {
    object.visitable.offsets().filter_map(|(column, row)| {
        Some(Pos::new(
            object.anchor.x.checked_sub(u16::from(column))?,
            object.anchor.y.checked_sub(u16::from(row))?,
            object.anchor.level,
        ))
    })
}

/// An ownable object's owner (ADV-OWN-002, E08 T83a): [`codes::NEUTRAL`] none, else the player of
/// that colour; a colour nobody plays, or past the eight, is refused.
fn object_owner(
    colours: &[Option<PlayerId>; 8],
    index: usize,
    owner: u32,
) -> Result<Option<PlayerId>, ImportError> {
    if owner == codes::NEUTRAL {
        return Ok(None);
    }
    usize::try_from(owner)
        .ok()
        .and_then(|colour| colours.get(colour).copied().flatten())
        .map(Some)
        .ok_or(ImportError::ObjectOwner(index))
}

/// An abandoned mine's resources (ADV-MIN-003, E08 T83a; survey `E08-economy.md` §3.4): the set's
/// first byte, a bit by resource code (`load_abandoned_mine_body` drops the other three bytes),
/// in the core's order; no bit, or bit 7 (resource 7, past the seven: A-31's input bound,
/// `ADV-QUIRK-33`, not reproduced), is refused.
// rule: ADV-MIN-003
fn mine_resources(
    rules: &GameRuleset,
    index: usize,
    set: &Bits,
) -> Result<Vec<ResourceId>, ImportError> {
    let byte = set.bytes().first().copied().unwrap_or(0);
    if byte == 0 || byte >> codes::RESOURCES.len() != 0 {
        return Err(ImportError::MineResources(index));
    }
    let mut resources = codes::RESOURCES
        .iter()
        .zip(0..)
        .filter(|&(_, code)| byte >> code & 1 == 1)
        .map(|(&key, _)| resource(rules, key))
        .collect::<Result<Vec<_>, _>>()?;
    resources.sort();
    Ok(resources)
}

/// The identifiers of the map's towns and random towns (E08 T93b), each with the `TownId` of the
/// last town that has it (E09 T11): its place among the towns (classes 77 and 98) in object order,
/// as the static map lists them, since the original searches its town list (in the objects' order)
/// from the end (`random_dwellings_resolve` 0x502B60; survey `E08-dwellings.md` §3.2). An RoE town
/// has none, and a town's object without a town's body names none; both take their places.
fn town_identifiers(objects: &[(usize, &Object, &Template)]) -> BTreeMap<u32, TownId> {
    objects
        .iter()
        .filter(|(_, _, template)| matches!(template.class, RANDOM_TOWN | TOWN))
        .zip((0..=u16::MAX).map(TownId::new))
        .filter_map(|((_, object, _), town)| match &object.body {
            Body::Town(body) => body.identifier.map(|identifier| (identifier, town)),
            _ => None,
        })
        .collect()
}

/// A random dwelling's owner and holds (ADV-DWL-005, E08 T93b; increment 10's design note §4):
/// since E09 T11 one tied to a town of the map (`towns`, the identifiers' `TownId`s) holds its town
/// ([`Holds::LinkedDwelling`]), whose faction it takes when the game is built, every other its
/// faction set ([`Holds::RandomDwelling`]); both their levels. The format gives 216 a town (or,
/// for none, a faction set) and levels, 217 a town (or set) and 218 levels: what the body lacks
/// the subclass gives, 217's level code and 218's faction code. The faction set is bit i for
/// faction code i ([`codes::FACTIONS`]), in the core's order; the level codes 0 to 6 are levels 1
/// to 7. Checked in this order: the subclass (a level code past 6 or a faction code past 8:
/// [`ImportError::Subclass`], A-36), the town (an identifier no town of the map has:
/// [`ImportError::DwellingTown`], A-35), the faction set but for one tied to a town (a bit past 8:
/// [`ImportError::UnknownCode`]; none: [`ImportError::DwellingFactions`], A-34; a faction the
/// ruleset lacks: [`ImportError::MissingContent`]), the levels (a code past 6 or the lowest above
/// the highest: [`ImportError::DwellingLevels`], A-36), the owner ([`object_owner`]; E08 T97b1:
/// the levels and owner of one tied to a town too).
// rule: ADV-DWL-005
fn random_dwelling(
    rules: &GameRuleset,
    (index, colours, towns): (usize, &[Option<PlayerId>; 8], &BTreeMap<u32, TownId>),
    subclass: u32,
    body: &RandomDwelling,
) -> Result<(Option<PlayerId>, Holds), ImportError> {
    let level_codes = u32::try_from(DWELLING_LEVELS).unwrap_or(u32::MAX);
    let faction_codes = u32::try_from(codes::FACTIONS.len()).unwrap_or(u32::MAX);
    if (body.levels.is_none() && subclass >= level_codes)
        || (body.faction.is_none() && subclass >= faction_codes)
    {
        return Err(ImportError::Subclass(index));
    }
    // Tied to a town of the map: its faction is the town's, taken at the build (E09 T11).
    let (numbers, town): (Vec<u32>, Option<TownId>) = match &body.faction {
        Some((0, set)) => (
            set.iter()
                .flat_map(Bits::bytes)
                .zip(0u32..)
                .flat_map(|(&byte, i)| {
                    (0..8)
                        .filter(move |b| byte >> b & 1 == 1)
                        .map(move |b| 8 * i + b)
                })
                .collect(),
            None,
        ),
        Some((identifier, _)) => match towns.get(identifier) {
            Some(&town) => (Vec::new(), Some(town)),
            None => return Err(ImportError::DwellingTown(index)),
        },
        None => (vec![subclass], None),
    };
    let factions = match town {
        Some(_) => Vec::new(),
        None => faction_set(rules, index, &numbers)?,
    };
    let levels = match body.levels {
        Some((low, high)) => {
            if low > high || u32::from(high) >= level_codes {
                return Err(ImportError::DwellingLevels(index));
            }
            (low + 1, high + 1)
        }
        None => {
            let level = u8::try_from(subclass + 1).unwrap_or(u8::MAX);
            (level, level)
        }
    };
    let owner = object_owner(colours, index, body.owner)?;
    let holds = match town {
        Some(town) => Holds::LinkedDwelling { town, levels },
        None => Holds::RandomDwelling { factions, levels },
    };
    Ok((owner, holds))
}

/// A random dwelling's factions from their codes, ascending (E08 T93b): a code past 8 is unknown,
/// none is refused (A-34), each a core faction of the ruleset, in the core's order.
fn faction_set(
    rules: &GameRuleset,
    index: usize,
    numbers: &[u32],
) -> Result<Vec<FactionId>, ImportError> {
    let keys = numbers
        .iter()
        .map(|&code| {
            usize::try_from(code)
                .ok()
                .and_then(|i| codes::FACTIONS.get(i))
                .copied()
                .ok_or(ImportError::UnknownCode {
                    what: "faction",
                    code: u16::try_from(code).unwrap_or(u16::MAX),
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if keys.is_empty() {
        return Err(ImportError::DwellingFactions(index));
    }
    let mut factions = keys
        .into_iter()
        .map(|key| {
            rules
                .core()
                .faction_by_key(key)
                .ok_or(ImportError::MissingContent(key))
        })
        .collect::<Result<Vec<_>, _>>()?;
    factions.sort();
    Ok(factions)
}

/// A wandering monster's data (ADV-MON-001, E08 T20a2a; `docs/formats/h3m.md`, "Import"): the
/// creature of class 54's subclass (a random monster's is drawn when the game is built), the count
/// (0 drawn), the disposition code, never flees, does not grow, and the treasure's resources that
/// are above 0 (its message is presentation) and, since E08 T61a, its artifact (ADV-MON-011).
// rule: ADV-MON-001
fn monster(
    rules: &GameRuleset,
    template: &Template,
    body: &MonsterBody,
) -> Result<MonsterSetup, ImportError> {
    let creature = (template.class == codes::MONSTER)
        .then(|| {
            let code = u16::try_from(template.subclass).unwrap_or(u16::MAX);
            creature(rules, code)
        })
        .transpose()?;
    let treasure = body.treasure.as_ref();
    let resources = treasure.map_or(Ok(Vec::new()), |t| {
        codes::RESOURCES
            .iter()
            .zip(t.resources)
            .filter_map(|(&key, amount)| {
                u32::try_from(amount)
                    .ok()
                    .filter(|&a| a > 0)
                    .map(|a| (key, a))
            })
            .map(|(key, amount)| Ok((resource(rules, key)?, amount)))
            .collect::<Result<_, ImportError>>()
    })?;
    Ok(MonsterSetup {
        creature,
        count: u32::from(body.count),
        disposition: body.disposition,
        never_flees: body.never_flees,
        no_growth: body.no_growth,
        treasure: resources,
        artifact: treasure
            .and_then(|t| t.artifact)
            .map(|code| artifact(rules, code))
            .transpose()?,
    })
}

/// The resource of a key of [`codes::RESOURCES`].
fn resource(rules: &GameRuleset, key: &'static str) -> Result<ResourceId, ImportError> {
    rules
        .core()
        .resources()
        .iter()
        .position(|r| r.key.as_str() == key)
        .and_then(ResourceId::from_index)
        .ok_or(ImportError::MissingContent(key))
}

/// A guarded object's guards from its message (ADV-PIK-004; E08 T61a beyond piles): none without
/// a message or stacks; whether they ask, `ask`'s answer for the message (a pile and a scroll:
/// it has a text; an artifact: always, D-29; a box and an event: never); with a random stack,
/// none, and the object unsupported.
fn message_guards(
    rules: &GameRuleset,
    version: Version,
    index: usize,
    message: Option<&Message>,
    ask: &dyn Fn(&Message) -> bool,
) -> Result<(Option<Guards>, Option<Unsupported>), ImportError> {
    let Some(message) = message else {
        return Ok((None, None));
    };
    let army = message.guards.as_deref().unwrap_or_default();
    if army
        .iter()
        .flatten()
        .any(|s| random_stack(version, s.creature))
    {
        return Ok((None, Some(Unsupported::RandomStack(index))));
    }
    Ok((guards(rules, army, ask(message))?, None))
}

/// A Pandora's Box's or an event's reward record (ADV-RWD-001, E08 T61a; survey `E08-rewards.md`
/// §7.1, `docs/formats/h3m.md`, "Import"): the map's values as they are (the experience's u32,
/// the primary skills' bytes as signed, the mana, morale and luck), its skills, artifacts and
/// spells by code, the resources that are not 0, the creatures by slot in the list's order. What
/// it makes unsupported, its creatures left out: a random stack among them, or more stacks than an
/// army's slots (A-24).
// rule: ADV-OBJ-002
fn record(
    rules: &GameRuleset,
    version: Version,
    index: usize,
    rewards: &Rewards,
) -> Result<(RewardRecord, Option<Unsupported>), ImportError> {
    let hero = HeroReward {
        experience: rewards.experience,
        primary: rewards.primary.map(|byte| i8::from_le_bytes([byte])),
        skills: rewards
            .skills
            .iter()
            .map(|&(code, level)| Ok((skill(rules, code)?, level)))
            .collect::<Result<_, ImportError>>()?,
        mana: rewards.mana,
        morale: rewards.morale,
        luck: rewards.luck,
        artifacts: rewards
            .artifacts
            .iter()
            .map(|&code| artifact(rules, code))
            .collect::<Result<_, _>>()?,
        spells: rewards
            .spells
            .iter()
            .map(|&code| spell(rules, code))
            .collect::<Result<_, _>>()?,
    };
    let resources = codes::RESOURCES
        .iter()
        .zip(rewards.resources)
        .filter(|&(_, amount)| amount != 0)
        .map(|(&key, amount)| Ok((resource(rules, key)?, amount)))
        .collect::<Result<_, ImportError>>()?;
    let slots = usize::from(rules.adventure().params().army_slots());
    let (creatures, unsupported) = if rewards
        .creatures
        .iter()
        .any(|s| random_stack(version, s.creature))
    {
        (Vec::new(), Some(Unsupported::RandomStack(index)))
    } else if rewards.creatures.len() > slots {
        (Vec::new(), Some(Unsupported::RewardArmy(index)))
    } else {
        let army: Army = rewards.creatures.iter().copied().map(Some).collect();
        (stacks(rules, &army)?, None)
    };
    Ok((
        RewardRecord {
            hero,
            resources,
            creatures,
        },
        unsupported,
    ))
}

/// A Witch Hut's skills (ADV-TCH-005, E08 T61a; survey `E08-rewards.md` §6.6): none on an RoE
/// map, which stores no mask (its type's skills by the profile, A-21); else the skill of each set
/// bit's code, and every skill for an empty mask (the original's new game draws among all 28
/// then, 0x4C207D).
fn witch_hut(
    version: Version,
    rules: &GameRuleset,
    mask: &Bits,
) -> Result<Option<Vec<SkillId>>, ImportError> {
    if version == Version::RoE {
        return Ok(None);
    }
    let skills = skill_set(rules, mask)?;
    if !skills.is_empty() {
        return Ok(Some(skills));
    }
    (0..codes::SKILLS.len())
        .map(|code| skill(rules, u8::try_from(code).unwrap_or(u8::MAX)))
        .collect::<Result<_, _>>()
        .map(Some)
}

/// A Scholar's gift (ADV-TCH-006, E08 T61a; survey `E08-rewards.md` §6.7): none for the kind
/// −1 (drawn when the game is built); kind 0 the primary skill of its code (0 to 3), 1 the
/// secondary skill, 2 the spell; another kind an unknown code.
fn scholar(rules: &GameRuleset, kind: i8, code: u8) -> Result<Option<ScholarGift>, ImportError> {
    let unknown = |what| ImportError::UnknownCode {
        what,
        code: code.into(),
    };
    Ok(Some(match kind {
        -1 => return Ok(None),
        0 => ScholarGift::Primary(
            *PrimarySkill::ALL
                .get(usize::from(code))
                .ok_or_else(|| unknown("primary skill"))?,
        ),
        1 => ScholarGift::Skill(skill(rules, code)?),
        2 => ScholarGift::Spell(spell(rules, code)?),
        _ => {
            return Err(ImportError::UnknownCode {
                what: "scholar kind",
                code: kind.to_le_bytes()[0].into(),
            });
        }
    }))
}

/// A pile's guards (ADV-PIK-004, E08 T21a; `docs/formats/h3m.md`, "Import"): the guards record's
/// stacks by slot, none random (the caller's check), and whether the message asks (it has a text;
/// the text itself is presentation). A record without stacks is a plain pile (survey
/// `E08-battles.md` §5.1: the original tests the stack count, 0x4A47E0), as one without a record.
// rule: ADV-PIK-004
fn guards(
    rules: &GameRuleset,
    army: &[Option<Stack>],
    question: bool,
) -> Result<Option<Guards>, ImportError> {
    let army = stacks(rules, army)?;
    Ok((!army.is_empty()).then_some(Guards { army, question }))
}

/// The tiles of a picture `width` columns wide and `height` rows high, its bottom right tile the
/// anchor (ADV-GRD-001).
fn ground_tiles((width, height): (u8, u8)) -> TileMask {
    let row = (1u64 << width.min(TileMask::COLUMNS)) - 1;
    TileMask::from_bits((0..height.min(TileMask::ROWS)).fold(0, |bits, r| {
        bits | row << (u32::from(r) * u32::from(TileMask::COLUMNS))
    }))
}

/// The objects with their index and template.
fn objects(map: &RawMap) -> Result<Vec<(usize, &Object, &Template)>, ImportError> {
    map.objects
        .iter()
        .enumerate()
        .map(|(index, object)| {
            usize::try_from(object.template)
                .ok()
                .and_then(|t| map.templates.get(t))
                .map(|template| (index, object, template))
                .ok_or(ImportError::Template(index))
        })
        .collect()
}

/// The player each colour that plays is (a colour a human or a computer may play), in colour
/// order: [`players`]' map without its refusals (E08 T83a: the static layer's owners).
fn colours(map: &RawMap) -> [Option<PlayerId>; 8] {
    let mut colours = [None; 8];
    let mut next = 0u8;
    for (player, id) in map.players.iter().zip(&mut colours) {
        if player.human || player.computer {
            *id = Some(PlayerId::new(next));
            next = next.saturating_add(1);
        }
    }
    colours
}

/// The colours that play, in colour order, and the player each colour is; a colour a human may
/// play counts as human (GAM-BAT-010, E08 T54: the map's player kinds; ADV-Q27). Their starts
/// are `town::starts`' (E09 T7a1). Each player's team is the map's code for its colour when the
/// map defines teams, else its own index (GAM-TEM-001, E10 T3a; E10 decision 2: every colour its
/// own team); the build refuses teams that are not dense (the shipped maps' are, survey
/// `E10-teams.md` §1).
fn players(map: &RawMap) -> (Vec<PlayerSetup>, [Option<PlayerId>; 8]) {
    let mut players = Vec::new();
    let mut colours = [None; 8];
    for ((player, colour), id) in map.players.iter().zip(0u8..).zip(&mut colours) {
        if !(player.human || player.computer) {
            continue;
        }
        let index = u8::try_from(players.len()).ok();
        *id = index.map(PlayerId::new);
        // rule: GAM-BAT-010, GAM-TEM-001
        players.push(PlayerSetup {
            colour,
            human: player.human,
            team: map
                .teams
                .as_ref()
                .map_or(index.unwrap_or(u8::MAX), |teams| {
                    teams.of_player[usize::from(colour)]
                }),
            start: PlayerStart::default(),
            // E10 T15a (decision 58): a map holds no bonus and no handicap; the host chooses.
            bonus: None,
            handicap: Default::default(),
        });
    }
    (players, colours)
}

/// Every tile's terrain, road and river as the ruleset's handles, and whether it is on the coast
/// (since v5).
fn tiles(map: &RawMap, rules: &GameRuleset) -> Result<Vec<TileSetup>, ImportError> {
    let (core, part) = (rules.core(), rules.adventure());
    let terrains = codes::TERRAINS.map(|key| (key, core.terrain_by_key(key)));
    let roads = codes::ROADS.map(|key| (key, part.road_by_key(key)));
    let rivers = codes::RIVERS.map(|key| (key, part.river_by_key(key)));
    map.terrain
        .tiles
        .iter()
        .map(|tile| {
            Ok(TileSetup {
                terrain: lookup(&terrains, "terrain", tile.terrain, 0)?,
                road: optional(&roads, "road", tile.road)?,
                river: optional(&rivers, "river", tile.river)?,
                coast: tile.flags & codes::COAST != 0,
            })
        })
        .collect()
}

/// The handle code `code` stands for in `table`, whose first entry is code `first`.
fn lookup<T: Copy>(
    table: &[(&'static str, Option<T>)],
    what: &'static str,
    code: u8,
    first: u8,
) -> Result<T, ImportError> {
    let (key, handle) = code
        .checked_sub(first)
        .and_then(|i| table.get(usize::from(i)))
        .ok_or(ImportError::UnknownCode {
            what,
            code: u16::from(code),
        })?;
    handle.ok_or(ImportError::MissingContent(key))
}

/// Like [`lookup`] for a table from code 1; code 0 is none.
fn optional<T: Copy>(
    table: &[(&'static str, Option<T>)],
    what: &'static str,
    code: u8,
) -> Result<Option<T>, ImportError> {
    (code != 0)
        .then(|| lookup(table, what, code, 1))
        .transpose()
}

/// An object's footprint from its template: blocked where the passability bit is clear,
/// visitable where the visitability bit is set (ADV-OBJ-001). The file's bit `j` of byte `i` is
/// `Objects.txt`'s character `47 − (8i + j)`, the tile `7 − j` columns left of and `5 − i` rows
/// above the anchor: [`TileMask`]'s bit `47 − (8i + j)`, the 48 bits in reverse order.
fn footprint(object: &Object, template: &Template) -> ObjectSetup {
    let reversed = |bytes: [u8; 6]| {
        let file = bytes
            .iter()
            .zip(0..)
            .fold(0u64, |acc, (&b, i)| acc | u64::from(b) << (8 * i));
        file.reverse_bits() >> 16
    };
    ObjectSetup {
        scenery: codes::scenery(template.class),
        class: codes::game_class(template.class),
        anchor: Pos::new(
            u16::from(object.pos.x),
            u16::from(object.pos.y),
            object.pos.z,
        ),
        blocked: TileMask::from_bits(!reversed(template.passable)),
        visitable: TileMask::from_bits(reversed(template.visitable)),
        object_type: None,
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    }
}

/// A placed hero: its owner, type (none for a random hero, E09 T7a1), tile, army, formation and
/// the customisations of its details (E08 T18b), the body's over its hero type's map-wide
/// entry's, field by field (VCMI 1.7.5 `CMapLoaderH3M::readHero`: "using the latter set").
fn hero(
    version: Version,
    rules: &GameRuleset,
    colours: &[Option<PlayerId>; 8],
    (index, random): (usize, bool),
    footprint: &ObjectSetup,
    (body, custom): (&HeroBody, Option<&CustomHero>),
) -> Result<GameHeroSetup, ImportError> {
    let owner = colours
        .get(usize::from(body.owner))
        .copied()
        .flatten()
        .ok_or(ImportError::HeroOwner(index))?;
    let hero_type = if random {
        None
    } else {
        Some(hero_type_of(rules, body.hero_type)?)
    };
    let details = details(version, rules, hero_type, (body, custom))?;
    Ok(GameHeroSetup {
        hero_type,
        owner,
        pos: stands_on(footprint).ok_or(ImportError::HeroTile(index))?,
        army: army(version, rules, index, body.army.as_ref())?,
        formation: if body.formation == 0 {
            Formation::Loose
        } else {
            Formation::Tight
        },
        details,
        // Its centre is the tile the hero ends on: [`patrol`], once a town has moved it.
        patrol: None,
    })
}

/// A placed hero's or a prisoner's patrol around `centre`, the tile it stands on when the game is
/// built (GAM-HER-007, E12 T40; E12's increment 4 design note §61): the body's radius, none with
/// its top bit set (`0xFF` in every map without one), as the original's `placed_hero_setup`
/// 0x4D8B30 tests the byte's sign (0x4D8BAE). A placed hero's tile after a town's entrance took it
/// (TWN-SET-010: the original moves the record first, 0x4CAE95); a prisoner's its Prison's
/// entrance (`load_hero_body` 0x5021C0 stores both alike, 0x502999).
// rule: GAM-HER-007
fn patrol(body: &HeroBody, centre: Pos) -> Option<Patrol> {
    (body.patrol & NO_PATROL_BIT == 0).then_some(Patrol {
        centre,
        radius: body.patrol,
    })
}

/// A prisoner (ADV-PRI-001; E08 T141a, increment 15's design note §7): a Prison's body read as a
/// placed hero's (its type, army, formation and the customisations of its details over its type's
/// map-wide entry; [`hero`]), without an owner or a tile: the original's `placed_heroes_setup`
/// 0x4CAE10 sets up a prisoner's record as a placed hero's (survey `E08-spells.md` §2.1). Its
/// name and portrait are its body's (GAM-HER-006, E24 M6 T3a).
fn prisoner(
    version: Version,
    rules: &GameRuleset,
    index: usize,
    (body, custom): (&HeroBody, Option<&CustomHero>),
) -> Result<GamePrisonerSetup, ImportError> {
    let hero_type = hero_type_of(rules, body.hero_type)?;
    Ok(GamePrisonerSetup {
        hero_type,
        army: army(version, rules, index, body.army.as_ref())?,
        formation: if body.formation == 0 {
            Formation::Loose
        } else {
            Formation::Tight
        },
        details: details(version, rules, Some(hero_type), (body, custom))?,
        // Its Prison's entrance is the caller's ([`patrol`]).
        patrol: None,
    })
}

/// The ruleset's hero type of a map's type code: a code past the table, or a type the ruleset
/// lacks, refused.
fn hero_type_of(rules: &GameRuleset, code: u8) -> Result<HeroTypeId, ImportError> {
    let key = codes::HERO_TYPES
        .get(usize::from(code))
        .ok_or(ImportError::UnknownCode {
            what: "hero type",
            code: u16::from(code),
        })?;
    rules
        .core()
        .hero_type_by_key(key)
        .ok_or(ImportError::MissingContent(key))
}

/// The map's customised hero types (SoD's map-wide entries, `map_custom_heroes_read` 0x4C2CE0;
/// E09 T37b, design note `E09-design.md` §70; TWN-SET-005, GAM-HER-001): each entry in the map's
/// order as a placed hero's customisations over a body that sets none ([`details`]), an entry
/// that sets nothing the entry keeps (the biography alone, [`biographies`]', or no field) left out. The game gives
/// every hero of the type the entry: the placed heroes' already have it, merged here.
// rule: GAM-HER-001
fn custom_types(
    map: &RawMap,
    rules: &GameRuleset,
) -> Result<Vec<(HeroTypeId, HeroDetailsSetup)>, ImportError> {
    let bare = HeroBody {
        sex: TYPE_SEX,
        ..HeroBody::default()
    };
    let mut types = Vec::new();
    for custom in &map.custom_heroes {
        let id = hero_type_of(rules, custom.hero_type)?;
        let entry = details(map.header.version, rules, Some(id), (&bare, Some(custom)))?;
        if entry != HeroDetailsSetup::default() {
            types.push((id, entry));
        }
    }
    Ok(types)
}

/// A body's or an entry's sex code for the hero type's own (`hero_sex`).
const TYPE_SEX: u8 = 0xFF;

/// AB's one spell byte: no spell (the spell book empty), or the hero type's own.
const NO_SPELL: u8 = 0xFF;
const TYPE_SPELL: u8 = 0xFE;

/// The customisations of a placed hero's details (E08 T18b; `docs/formats/h3m.md`, "Import"):
/// experience (before SoD 0 is the default; passed as it is since E08 T29, the game gives its
/// levels at load, GAM-SET-002), primary skills (clamped to the hero parameters' bounds, the
/// clamp of the original's carried-over hero, `carried_hero_setup` 0x486590, survey
/// `E08-battles.md` §6.3: the placed hero's are copied as they are, `placed_hero_setup` 0x4D8BF1,
/// survey `E08-progression.md` §3.1, and no shipped map has one above 9, §6.1), secondary skills,
/// artifacts worn and in the backpack, spells (SoD's set; AB's one spell beside the type's,
/// `0xFF` none, `0xFE` the type's; a random hero's type has none), since E08 T54 the sex
/// ([`hero_sex`]); the body's field over the map-wide entry's.
fn details(
    version: Version,
    rules: &GameRuleset,
    hero_type: Option<HeroTypeId>,
    (body, custom): (&HeroBody, Option<&CustomHero>),
) -> Result<HeroDetailsSetup, ImportError> {
    let experience = body
        .experience
        .filter(|&e| version == Version::Sod || e != 0)
        .or_else(|| custom.and_then(|c| c.experience));
    let params = rules.core().hero_params();
    let primary = body
        .primary_skills
        .or_else(|| custom.and_then(|c| c.primary_skills))
        .map(|skills| {
            let mut out = skills;
            for (i, value) in out.iter_mut().enumerate() {
                let (low, high) =
                    params.map_or((0, u8::MAX), |p| (p.primary_min[i], p.primary_max));
                *value = (*value).clamp(low, high);
            }
            out
        });
    let skills = body
        .secondary_skills
        .as_ref()
        .or_else(|| custom.and_then(|c| c.secondary_skills.as_ref()))
        .map(|list| {
            list.iter()
                .map(|&(code, level)| Ok((skill(rules, code)?, level)))
                .collect::<Result<Vec<_>, ImportError>>()
        })
        .transpose()?;
    let artifacts = body
        .artifacts
        .as_ref()
        .or_else(|| custom.and_then(|c| c.artifacts.as_ref()))
        .map(|a| hero_artifacts(rules, a))
        .transpose()?;
    let spells = match (body.spells.as_ref(), body.spell) {
        (Some(bits), _) => Some(spell_set(rules, bits)?),
        (None, Some(NO_SPELL)) => Some(Vec::new()),
        (None, Some(TYPE_SPELL)) | (None, None) => custom
            .and_then(|c| c.spells.as_ref())
            .map(|bits| spell_set(rules, bits))
            .transpose()?,
        (None, Some(code)) => {
            let mut own = hero_type
                .and_then(|t| rules.core().hero_type(t))
                .map(|t| t.spells.clone())
                .unwrap_or_default();
            let spell = spell(rules, code)?;
            if !own.contains(&spell) {
                own.push(spell);
            }
            Some(own)
        }
    };
    // rule: GAM-BAT-012
    let sex = hero_sex(body.sex).or_else(|| custom.and_then(|c| hero_sex(c.sex)));
    // rule: GAM-HER-006
    let look = HeroLook {
        name: body.name.as_ref().and_then(town::own_name),
        portrait: body.portrait,
    };
    Ok(HeroDetailsSetup {
        experience,
        primary,
        skills,
        artifacts,
        spells,
        sex,
        look,
        // rule: GAM-HER-008
        biography: body.biography.as_ref().map(windows_1252),
    })
}

/// The customised hero types' biographies (SoD's map-wide entries; GAM-HER-008, E24 L5), in the
/// map's order, an empty one too (the original's flag set, its text empty).
///
/// # Errors
///
/// [`ImportError::UnknownCode`], [`ImportError::MissingContent`]: an entry's hero type.
fn biographies(
    map: &RawMap,
    rules: &GameRuleset,
) -> Result<Vec<(HeroTypeId, String)>, ImportError> {
    // rule: GAM-HER-008
    (map.custom_heroes.iter())
        .filter_map(|custom| custom.biography.as_ref().map(|text| (custom, text)))
        .map(|(custom, text)| Ok((hero_type_of(rules, custom.hero_type)?, windows_1252(text))))
        .collect()
}

/// The disposed heroes' looks by hero type (SoD's header list; GAM-HER-006, E24 M6 T3a): each
/// one's name (an empty one the type's) and portrait (`0xFF` the type's), in the map's order; a
/// type the ruleset lacks left out, as the pool leaves it out ([`town::pool`]).
///
/// # Errors
///
/// [`ImportError::UnknownCode`]: a disposed hero's type past the format's.
fn hero_looks(
    map: &RawMap,
    rules: &GameRuleset,
) -> Result<Vec<(HeroTypeId, HeroLook)>, ImportError> {
    // rule: GAM-HER-006
    map.disposed_heroes
        .iter()
        .map(|hero| {
            let look = HeroLook {
                name: town::own_name(&hero.name),
                portrait: Some(hero.portrait).filter(|&code| code != NO_PORTRAIT),
            };
            Ok(town::pool_type(rules, hero.hero_type)?.map(|t| (t, look)))
        })
        .filter_map(Result::transpose)
        .collect()
}

/// A disposed hero's portrait code for its type's own (`docs/formats/h3m.md`).
const NO_PORTRAIT: u8 = 0xFF;

/// A hero's sex by the map's code (AB and SoD; E08 T54): 0 male, 1 female, any other (`0xFF`)
/// the hero type's own.
const fn hero_sex(code: u8) -> Option<HeroSex> {
    match code {
        0 => Some(HeroSex::Male),
        1 => Some(HeroSex::Female),
        _ => None,
    }
}

/// A hero's stored artifacts (since v9, E08 T49a): each worn entry's artifact equipped at its
/// position (ADR-0013 point 1: the map's entry `i` is [`codes::WORN`]'s slot and rank, the
/// content's position the rank-th of that slot's in `h3_game::positions`), in the map's order and
/// only where the position takes it (`h3_game::equip`: empty, of the artifact's slot, the locks
/// fitting), else left out: the original's loader equips entry by entry and drops what its
/// position refuses (`placed_hero_setup` 0x4D8D63 through `hero_equip_artifact` 0x4E2A00 and
/// `hero_can_place_artifact` 0x4E2550; the fifth misc refused before SoD), as VCMI's
/// (`loadArtifactToSlot`; the Tutorial's second hero's Shackles of War on the left hand). Since
/// v10 (E08 T49b) an equipped Titan's Thunder adds a Spell Book on the empty book position, as
/// the original's equip does (0x4E2A64, HER-ART-007): the map's own book entry, later in its
/// order, then finds the position taken. The backpack in order.
fn hero_artifacts(
    rules: &GameRuleset,
    stored: &Artifacts,
) -> Result<HeroArtifactsSetup, ImportError> {
    let core = rules.core();
    let positions = h3_game::positions(core);
    let mut worn = vec![None; positions.len()];
    for (&(key, rank), code) in codes::WORN.iter().zip(&stored.worn) {
        let Some(&code) = code.as_ref() else { continue };
        let id = artifact(rules, code)?;
        let slot = core.artifact_slot_by_key(key);
        let at = (0..positions.len())
            .filter(|&p| slot == positions.get(p).copied())
            .nth(rank);
        if let Some(at) = at {
            h3_game::equip(&mut worn, core, id.into(), h3_game::Position(at));
        }
    }
    let backpack = stored
        .backpack
        .iter()
        .flatten()
        .map(|&code| artifact(rules, code).map(Into::into))
        .collect::<Result<Vec<_>, ImportError>>()?;
    Ok(HeroArtifactsSetup { worn, backpack })
}

/// The spells of a stored set: bit `i` of byte `i / 8` is spell `i`.
fn spell_set(rules: &GameRuleset, bits: &Bits) -> Result<Vec<SpellId>, ImportError> {
    (0u16..)
        .zip(
            bits.0
                .iter()
                .flat_map(|&byte| (0..8).map(move |bit| byte & (1 << bit) != 0)),
        )
        .filter(|&(_, set)| set)
        .map(|(code, _)| spell(rules, code))
        .collect()
}

/// The artifacts the map bans (AB's and SoD's set, `docs/formats/h3m.md`; GAM-SET-003, E08
/// T61b): the artifact of each set bit's code among the map's edition's artifacts that the
/// codes name. The bits past them are the set's padding (an AB map's last 7) or the original's
/// three unused records 141 to 143, which the editor bans by default on a SoD map.
fn banned_artifacts(
    map: &RawMap,
    rules: &GameRuleset,
) -> Result<Vec<h3_content::ArtifactTypeId>, ImportError> {
    // rule: GAM-SET-003
    let codes = map.header.version.artifacts().min(codes::ARTIFACTS.len());
    (0..codes)
        .filter(|&code| map.banned_artifacts.get(code))
        .map(|code| artifact(rules, u16::try_from(code).unwrap_or(u16::MAX)))
        .collect()
}

/// A content handle by original id through a code table.
fn coded<T>(
    table: &[&'static str],
    what: &'static str,
    code: u16,
    by_key: impl FnOnce(&'static str) -> Option<T>,
) -> Result<T, ImportError> {
    let key = table
        .get(usize::from(code))
        .copied()
        .ok_or(ImportError::UnknownCode { what, code })?;
    by_key(key).ok_or(ImportError::MissingContent(key))
}

fn skill(rules: &GameRuleset, code: u8) -> Result<SkillId, ImportError> {
    coded(&codes::SKILLS, "secondary skill", code.into(), |k| {
        rules.core().skill_by_key(k)
    })
}

fn spell(rules: &GameRuleset, code: impl Into<u16>) -> Result<SpellId, ImportError> {
    coded(&codes::SPELLS, "spell", code.into(), |k| {
        rules.core().spell_by_key(k)
    })
}

fn artifact(rules: &GameRuleset, code: u16) -> Result<h3_content::ArtifactTypeId, ImportError> {
    coded(&codes::ARTIFACTS, "artifact", code, |k| {
        rules.core().artifact_by_key(k)
    })
}

/// Whether the object's footprint blocks `pos`.
fn blocks(object: &ObjectSetup, pos: Pos) -> bool {
    let column = object.anchor.x.checked_sub(pos.x).map(u8::try_from);
    let row = object.anchor.y.checked_sub(pos.y).map(u8::try_from);
    match (column, row) {
        (Some(Ok(column)), Some(Ok(row))) => {
            object.anchor.level == pos.level && object.blocked.contains(column, row)
        }
        _ => false,
    }
}

/// The tile a hero stands on: its template's one visitable tile.
fn stands_on(footprint: &ObjectSetup) -> Option<Pos> {
    let mut tiles = footprint.visitable.offsets();
    let (column, row) = tiles.next()?;
    if tiles.next().is_some() {
        return None;
    }
    let anchor = footprint.anchor;
    Some(Pos::new(
        anchor.x.checked_sub(u16::from(column))?,
        anchor.y.checked_sub(u16::from(row))?,
        anchor.level,
    ))
}

/// A hero's army: its own stacks, or its type's starting army when the map gives none or only
/// empty slots (VCMI 1.7.5 `CGHeroInstance::initHero`: no stacks, the starting army).
fn army(
    version: Version,
    rules: &GameRuleset,
    index: usize,
    army: Option<&Army>,
) -> Result<HeroArmy, ImportError> {
    let army = army.map(Vec::as_slice).unwrap_or_default();
    if army
        .iter()
        .flatten()
        .any(|s| random_stack(version, s.creature))
    {
        return Err(Unsupported::RandomStack(index).into());
    }
    let stacks = stacks(rules, army)?;
    Ok(if stacks.is_empty() {
        HeroArmy::Starting
    } else {
        HeroArmy::Custom(stacks)
    })
}

/// Whether `code` is a random stack's code in `version`'s files: one of the
/// [`RANDOM_STACK_CODES`] below the format's "none".
fn random_stack(version: Version, code: u16) -> bool {
    let none = if version == Version::RoE {
        u16::from(u8::MAX)
    } else {
        u16::MAX
    };
    (none - RANDOM_STACK_CODES..none).contains(&code)
}

/// An army's stacks as stored, by slot, its empty slots left out; none random (the callers'
/// check).
fn stacks(rules: &GameRuleset, army: &[Option<Stack>]) -> Result<Vec<ArmyStack>, ImportError> {
    army.iter()
        .zip(0u8..)
        .filter_map(|(stack, slot)| stack.map(|s| (s, slot)))
        .map(|(stack, slot)| {
            Ok(ArmyStack {
                slot,
                creature: creature(rules, stack.creature)?,
                count: u32::from(stack.count),
            })
        })
        .collect()
}

/// The creature type of an original creature id.
fn creature(rules: &GameRuleset, code: u16) -> Result<CreatureTypeId, ImportError> {
    let (_, key) = codes::CREATURES
        .binary_search_by_key(&code, |&(id, _)| id)
        .ok()
        .map(|i| codes::CREATURES[i])
        .ok_or(ImportError::UnknownCode {
            what: "creature",
            code,
        })?;
    rules
        .core()
        .creature_by_key(key)
        .ok_or(ImportError::MissingContent(key))
}
