//! The map generation context's generated map (`h3_rmg::GeneratedMap`) to the [`writer`]'s input,
//! so that the writer gives the original generator's uncompressed `.h3m` byte for byte (ADR-0029
//! point 2; E14 increment 7, T7c). The rmg lane's path (`lanes.toml`): its rules are the
//! generator's writer (`RMG-WRT-*`, `docs/rules/catalog/rmg.toml`; survey
//! `docs/rules/surveys/E14-generator.md` §2.5 "The file", §3.3.3).
//!
//! [`to_writer`] gives the header (RMG-WRT-001 to -003, -010: the name and description, the
//! colours' bools, allowed towns and main towns, the teams, the allowed heroes and the banned
//! artifacts) and the cells (RMG-WRT-005) as the original writes them (E14 T7c1); the template
//! table as given (RMG-WRT-006), the objects in the original's order with the generator's serials
//! (RMG-WRT-007) and every object's body as its kind's writer writes it (RMG-WRT-008), so that the
//! whole uncompressed file is the original's (E14 T7c2).
//!
//! [`writer`]: crate::writer

use std::collections::BTreeMap;
use std::fmt;

use h3_content::{RMG_COSMETIC, RMG_FORMAT_CONTENT, RMG_WITCH_HUT_MASK, Ruleset};
use h3_rmg::{
    Cell, Cells, Content, GeneratedMap, GeneratorKind, GeneratorTables, MapFormat,
    Monster as Guard, OBJECT_TYPES, ObjectTemplate as RmgTemplate, Reward, RmgRuleset, Shape, Town,
    WriterTexts,
};

use crate::import::codes::ARTIFACTS;
use crate::model::{Mission, Reward as SeerReward, Rewards, Stack};
use crate::writer::{
    AnyObject, AnyTown, Extras, Format, GivenMainTown, GivenTile, Hero, Layout, Map, MapObject,
    Monster, ObjectRef, ObjectTemplate, PLAYERS, Player, Prison, RewardBody, RewardObject,
    RiverKind, RoadKind, Slot, Teams, Terrain, TownBuildings, TownSpells, Underground, WriteError,
    write_laid_out,
};

#[cfg(test)]
mod tests;

/// What the writer writes a generated map from ([`to_writer`]): [`write_laid_out`]'s arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// The map: its header's fields, its towns and prisons.
    pub map: Map,
    /// Its cells as given.
    pub extras: Extras,
    /// Its main towns, unused colours' allowed towns and banned artifacts as the generator lays
    /// them out.
    pub layout: Layout,
    /// The map's format.
    pub format: Format,
}

/// Why a generated map is not turned into the writer's input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratedError {
    /// The rmg part has no generator's tables, whose texts the header takes.
    NoGenerator,
    /// A cell whose land, river or road the writer cannot hold, or a river's or road's picture or
    /// mirror flags without its type: its level, column and row.
    Cell {
        /// The level.
        level: u8,
        /// The column.
        x: u8,
        /// The row.
        y: u8,
    },
    /// An object the writer cannot place: its index among the generator's placed objects.
    Object(usize),
    /// The template table cannot be written as the original writes it: the random monster's or
    /// the hole's class has no prototype, a prototype names no template, or two entries are equal
    /// (the writer names an object's template by the first equal entry).
    Templates,
    /// A colour's main town names no town's entrance.
    MainTown(u8),
    /// The writer refuses the map.
    Write(WriteError),
}

impl fmt::Display for GeneratedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoGenerator => write!(f, "the rmg part has no generator's tables"),
            Self::Cell { level, x, y } => {
                write!(
                    f,
                    "the cell ({x}, {y}) of level {level} does not fit a map file"
                )
            }
            Self::Object(index) => write!(f, "the placed object {index} does not fit a map file"),
            Self::Templates => write!(
                f,
                "the template table cannot be written as the original generator writes it"
            ),
            Self::MainTown(colour) => {
                write!(f, "colour {colour}'s main town names no town's entrance")
            }
            Self::Write(e) => write!(f, "the writer refuses the generated map: {e}"),
        }
    }
}

impl std::error::Error for GeneratedError {}

impl From<WriteError> for GeneratedError {
    fn from(e: WriteError) -> Self {
        Self::Write(e)
    }
}

/// The class of a town's objects (`Objects.txt`).
const TOWN_CLASS: u32 = 98;
/// The class of a resource pile: step 8's beside a mine (`rmg_resource_object_vtable`, no record
/// of its own).
const RESOURCE_CLASS: u32 = 79;
/// The class of a shipyard: step 6's (`rmg_dwelling_object_vtable`, no record of its own).
const SHIPYARD_CLASS: u32 = 87;
/// The classes whose first prototypes open the template table (`rmg_write_map` 0x54ACD0 and
/// 0x54ACE1: the vectors +0x4A8 and +0x7F8), the random monster's and the hole's; no object names
/// them.
const FIRST_TEMPLATES: [usize; 2] = [71, 124];
/// A guard monster's disposition (+0x24: 3, hostile, for every guard).
const GUARD_DISPOSITION: u8 = 3;
/// The skills a generated Witch Hut allows, written from AB on (`rmg_witch_hut_object_write`
/// 0x5340C0, the constant 0xEFDF at 0x534141: skills 0 to 15 but Navigation 5 and Necromancy 12):
/// RMG-QUIRK-16 as read (`quirk.rmg.witch_hut_mask` on).
const WITCH_HUT_SKILLS: [u8; 4] = [0xDF, 0xEF, 0, 0];
/// RMG-QUIRK-16 fixed (`quirk.rmg.witch_hut_mask` off, E14 T7c3): every skill of the format's 28
/// but Navigation 5 and Necromancy 12 (0x0FFFEFDF).
const WITCH_HUT_SKILLS_FIXED: [u8; 4] = [0xDF, 0xEF, 0xFF, 0x0F];
/// A seer hut's gold reward's resource (+0x24).
const GOLD: u8 = 6;
/// The artifacts `rmg_write_header` bans besides the combinations, AB's two (0x54A78D, 0x54A790:
/// bits 127 and 128 set in the set's words; survey §2.5 "The file" 1). The writer's own layout,
/// as `h3_map::writer`'s defaults are (agent decision, E14 T7c1).
const WRITER_BANNED_ARTIFACTS: [u16; 2] = [127, 128];
/// The artifact codes `rmg_write_header` tests a combination for: its setup records' 144
/// (0x54A71B to 0x54A782).
const ARTIFACT_RECORDS: u16 = 144;

/// The generated map `generated` as the writer's input (RMG-WRT-001 to -003, -005 to -010; E14
/// T7c1, T7c2), `core` the ruleset it was generated on (the combinations' artifacts), `part` its
/// rmg part (the writer's texts, the object templates and settings).
///
/// # Errors
/// [`GeneratedError`]: the part without the generator's tables; a cell, object, template table or
/// main town the writer cannot hold as the original writes it.
// rule: RMG-WRT-001, RMG-WRT-002, RMG-WRT-003, RMG-WRT-005, RMG-WRT-010
pub fn to_writer(
    generated: &GeneratedMap,
    core: &Ruleset,
    part: &RmgRuleset,
) -> Result<Written, GeneratedError> {
    let tables = part.generator().ok_or(GeneratedError::NoGenerator)?;
    let texts = &tables.texts;
    let format = match generated.settings.format {
        MapFormat::RoE => Format::RoE,
        MapFormat::AB => Format::Ab,
        MapFormat::SoD => Format::Sod,
    };
    let colours = &generated.colours;
    // RoE's header holds a colour's allowed towns in one byte: the original writes the mask's low
    // byte, so a Conflux (placed in RoE from a colour's town choice, RMG-QUIRK-32) is not among
    // them.
    let towns = |c: usize| {
        let mask = colours.towns[c];
        if format == Format::RoE {
            mask & 0xFF
        } else {
            mask
        }
    };
    let mut players: [Option<Player>; PLAYERS] = Default::default();
    let mut unused_towns = [0; PLAYERS];
    for (c, player) in players.iter_mut().enumerate() {
        let (human, computer) = (colours.human[c], colours.computer[c]);
        if human || computer {
            *player = Some(Player {
                human,
                computer: true,
                towns: towns(c),
            });
        } else {
            unused_towns[c] = towns(c);
        }
    }
    let quirks = core.quirks();
    let skills = if quirks.is_enabled(RMG_WITCH_HUT_MASK) {
        WITCH_HUT_SKILLS
    } else {
        WITCH_HUT_SKILLS_FIXED
    };
    let laid = objects(generated, part, tables, format, skills)?;
    let [surface, below] = laid.levels;
    let side = generated.cells.size().0;
    let size = u8::try_from(side).map_err(|_| WriteError::OutOfRange {
        what: "map side",
        value: side.unsigned_abs().into(),
    })?;
    let map = Map {
        name: texts.map_name.clone(),
        description: description(generated, texts, quirks.is_enabled(RMG_COSMETIC)),
        size,
        terrain: Terrain::Water,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects: surface,
        underground: generated.settings.two_levels.then(|| Underground {
            terrain: Terrain::Rock,
            patches: Vec::new(),
            objects: below,
        }),
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: (generated.teams.count > 0).then_some(Teams {
            count: generated.teams.count,
            of_player: generated.teams.of,
        }),
    };
    let mut main_towns = [None; PLAYERS];
    for (c, entrance) in colours.main_towns.iter().enumerate() {
        if let Some(entrance) = entrance {
            let colour = u8::try_from(c).unwrap_or(u8::MAX);
            let town = town_at(&map, *entrance).ok_or(GeneratedError::MainTown(colour))?;
            main_towns[c] = Some(GivenMainTown {
                town,
                generates_hero: true,
                town_type: 0xFF,
            });
        }
    }
    Ok(Written {
        extras: Extras {
            tiles: tiles(&generated.cells)?,
            objects: laid.extras,
            quests: laid.quests,
            biographies: BTreeMap::new(),
        },
        layout: Layout {
            order: laid.order,
            templates: laid.templates,
            rewards: laid.rewards,
            banned_artifacts: (format != Format::RoE).then(|| banned_artifacts(core, format)),
            main_towns,
            unused_towns,
            // RMG-QUIRK-32: the original writes a Conflux town in an RoE map as it is; with the
            // flag off the generation placed none, and the writer's RoE layout refuses one.
            roe_conflux: quirks.is_enabled(RMG_FORMAT_CONTENT),
        },
        map,
        format,
    })
}

/// The generated map's uncompressed `.h3m` ([`to_writer`], then [`write_laid_out`]): ending as
/// `rmg_write_map` ends it, with the timed events' count 0 and no padding (RMG-WRT-009).
///
/// # Errors
/// As [`to_writer`] and [`write_laid_out`].
// rule: RMG-WRT-009
pub fn write(
    generated: &GeneratedMap,
    core: &Ruleset,
    part: &RmgRuleset,
) -> Result<Vec<u8>, GeneratedError> {
    let w = to_writer(generated, core, part)?;
    Ok(write_laid_out(&w.map, &w.extras, &w.layout, w.format)?)
}

/// The description (`rmg_write_header` 0x549DF6 to 0x54A004; RMG-WRT-010): the format with the
/// template's name, the seed (signed), the width, the levels, the players (humans and computers,
/// the settings' as run, before the header recounts them), the computers, the water's name and
/// the monster strength; then the version's suffix; then per colour, red first, the separator,
/// its name and the human clause when the setup marks it human, and the separator, its name, the
/// town-choice clause and **the town type of the colour's index** when it has a town choice
/// (RMG-QUIRK-21's fifth item, as read: `cosmetic` on). With `cosmetic` off (E14 T7c3) the humans
/// are the colours the setup marks human, the computers the rest of the players and the computers
/// (the two adding up to the players and computers as run), and a town choice names the town
/// chosen.
// rule: RMG-WRT-010
fn description(generated: &GeneratedMap, texts: &WriterTexts, cosmetic: bool) -> String {
    let s = &generated.settings;
    let water = usize::try_from(s.water.value()).unwrap_or(usize::MAX);
    let (humans, computers) = if cosmetic {
        (s.players, s.computers)
    } else {
        let marked = s.humans.iter().filter(|&&h| h).count();
        let humans = u8::try_from(marked).unwrap_or(u8::MAX).min(s.players);
        (humans, s.players - humans + s.computers)
    };
    let numbers = [
        i64::from(generated.seed.cast_signed()),
        i64::from(s.size.side()),
        1 + i64::from(s.two_levels),
        i64::from(humans),
        i64::from(computers),
        i64::from(s.monsters.strength()),
    ];
    let words = [
        generated.template_name.as_str(),
        texts.waters.get(water).map_or("", String::as_str),
    ];
    let mut out = sprintf(&texts.description, &words, &numbers);
    let version = usize::try_from(s.format.version()).unwrap_or(usize::MAX);
    out.push_str(texts.versions.get(version).map_or("", String::as_str));
    for (c, colour) in texts.colours.iter().enumerate() {
        if s.humans[c] {
            out.push_str(&texts.separator);
            out.push_str(colour);
            out.push_str(&texts.human);
        }
        if let Some(chosen) = s.towns[c] {
            let town = if cosmetic { c } else { usize::from(chosen) };
            out.push_str(&texts.separator);
            out.push_str(colour);
            out.push_str(&texts.town_choice);
            out.push_str(texts.towns.get(town).map_or("", String::as_str));
        }
    }
    out
}

/// `c_sprintf` of `format`'s `%s` (the next of `words`), `%i` (the next of `numbers`) and `%%`
/// (`WriterTexts::fit` holds the part's to those); an argument missing is empty.
fn sprintf(format: &str, words: &[&str], numbers: &[i64]) -> String {
    let mut out = String::with_capacity(format.len() + 64);
    let (mut words, mut numbers) = (words.iter(), numbers.iter());
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push_str(words.next().copied().unwrap_or_default()),
            Some('i') => {
                if let Some(n) = numbers.next() {
                    out.push_str(&n.to_string());
                }
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// The banned artifacts as the generator sets them (`rmg_write_header` 0x54A6DE to 0x54A7FB;
/// RMG-WRT-003): of the 144 records each combination (the core's artifact of the code with parts;
/// a record without an artifact is none), and [`WRITER_BANNED_ARTIFACTS`]; AB's 129 codes, SoD's
/// 144.
// rule: RMG-WRT-003
fn banned_artifacts(core: &Ruleset, format: Format) -> Vec<u16> {
    let codes = if format == Format::Ab {
        129
    } else {
        ARTIFACT_RECORDS
    };
    let combination = |code: u16| {
        ARTIFACTS
            .get(usize::from(code))
            .and_then(|key| core.artifact_by_key(key))
            .and_then(|id| core.artifact(id))
            .is_some_and(|a| !a.parts.is_empty())
    };
    let mut banned: Vec<u16> = (0..ARTIFACT_RECORDS).filter(|&c| combination(c)).collect();
    banned.extend(WRITER_BANNED_ARTIFACTS);
    banned.sort_unstable();
    banned.dedup();
    banned.retain(|&c| c < codes);
    banned
}

/// The cells as the generator writes them (`rmg_write_cell` 0x532890; RMG-WRT-005), level by
/// level, row by row: the land (+0x24 bits 0-5), its picture (6-13), the river (14-17) and its
/// picture (18-25), the road (26-29) and its picture (+0x28 bits 0-7), the flags (+0x28 bits 15
/// to 20 the mirror pairs, bit 21 the shore as 0x40).
// rule: RMG-WRT-005
fn tiles(cells: &Cells) -> Result<Vec<GivenTile>, GeneratedError> {
    let (width, height, levels) = cells.size();
    let mut out = Vec::with_capacity(cells.cells().len());
    for z in 0..levels {
        for y in 0..height {
            for x in 0..width {
                let tile = cells
                    .get(x, y, z)
                    .and_then(|cell| tile(cell, [x, y, z]))
                    .ok_or(GeneratedError::Cell {
                        level: z.try_into().unwrap_or(u8::MAX),
                        x: x.try_into().unwrap_or(u8::MAX),
                        y: y.try_into().unwrap_or(u8::MAX),
                    })?;
                out.push(tile);
            }
        }
    }
    Ok(out)
}

/// One cell as [`tiles`] writes it; `None` where the writer cannot hold it.
fn tile(cell: &Cell, [x, y, z]: [i32; 3]) -> Option<GivenTile> {
    let field = |word: u32, shift: u32, bits: u32| (word >> shift) & ((1 << bits) - 1);
    let byte = |value: u32| u8::try_from(value).ok();
    let terrain = match cell.land() {
        0 => Terrain::Dirt,
        1 => Terrain::Sand,
        2 => Terrain::Grass,
        3 => Terrain::Snow,
        4 => Terrain::Swamp,
        5 => Terrain::Rough,
        6 => Terrain::Subterranean,
        7 => Terrain::Lava,
        8 => Terrain::Water,
        9 => Terrain::Rock,
        _ => return None,
    };
    let flags = byte(field(cell.tile_data, 15, 6) | field(cell.tile_data, 21, 1) << 6)?;
    let river_picture = byte(field(cell.tile, 18, 8))?;
    let river = match field(cell.tile, 14, 4) {
        0 if river_picture == 0 && flags & 0b1100 == 0 => None,
        1 => Some((RiverKind::Clear, river_picture)),
        2 => Some((RiverKind::Icy, river_picture)),
        3 => Some((RiverKind::Muddy, river_picture)),
        4 => Some((RiverKind::Lava, river_picture)),
        _ => return None,
    };
    let road_picture = byte(field(cell.tile_data, 0, 8))?;
    let road = match field(cell.tile, 26, 4) {
        0 if road_picture == 0 && flags & 0b11_0000 == 0 => None,
        1 => Some((RoadKind::Dirt, road_picture)),
        2 => Some((RoadKind::Gravel, road_picture)),
        3 => Some((RoadKind::Cobblestone, road_picture)),
        _ => return None,
    };
    Some(GivenTile {
        level: z.try_into().ok()?,
        tile: (x.try_into().ok()?, y.try_into().ok()?),
        terrain,
        picture: byte(field(cell.tile, 6, 8))?,
        river,
        road,
        flags,
    })
}

/// An object template of the rmg part as the writer writes it (`rmg_write_map`'s templates,
/// RMG-WRT-006's, catalogued with E14 T7c2): the prototype's masks (`Shape::of`: +0x4 the passable cells, +0xC the
/// entrances) repacked as a map file's bytes, the two terrain columns (the third first) as nine
/// bits each, terrain 0 the lowest, the class, subclass, group and the overlay byte as the
/// priority.
pub(crate) fn template(t: &RmgTemplate) -> ObjectTemplate {
    let shape = Shape::of(t);
    let mask = |bits: u64| {
        let mut out = [0u8; 6];
        for k in 0..48 {
            if bits >> k & 1 != 0 {
                let j = 47 - k;
                out[j / 8] |= 1 << (j % 8);
            }
        }
        out
    };
    // The character `k` of a terrain column is terrain 8 − `k`.
    let terrains = |bits: u16| (0..9).fold(0, |out, k| out | (bits >> k & 1) << (8 - k));
    ObjectTemplate {
        def: t.picture.clone(),
        passable: mask(shape.passable),
        visitable: mask(shape.entrances),
        terrains: terrains(t.editor_terrains),
        menu: terrains(t.terrains),
        class: t.class,
        subclass: t.subclass,
        group: t.group,
        priority: t.overlay,
    }
}

/// What the generator writes after a placed object's header: its object's kind, the vtable whose
/// slot 3 `rmg_write_map` calls (survey §2.5 "The file" 3; RMG-WRT-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Body<'g> {
    /// The header alone (`rmg_object_write` 0x533170): step 10's plain objects and Keymaster's
    /// Tents, the gates, monoliths and Border Guards, the obstacles, the river deltas.
    Header,
    /// A town (`rmg_town_object_write` 0x5332F0): its serial, owner and fort.
    Town(&'g Town),
    /// A guard monster (`rmg_monster_object_write` 0x5331F0): its serial and count.
    Guard(&'g Guard),
    /// A mine, a dwelling or a shipyard (`rmg_dwelling_object_write` 0x533460): owner 0xFF.
    Owned,
    /// A random or quest artifact (`rmg_artifact_object_write` 0x533500): no message.
    Artifact,
    /// A resource, random or not (`rmg_resource_object_write` 0x5335C0): no message, amount 0.
    Resource,
    /// A Pandora's Box (`rmg_pandora_object_write` 0x5336F0): its reward.
    Pandora(&'g Reward),
    /// A prison (`rmg_prison_object_write` 0x533C80): its hero, its serial and the hero's
    /// experience.
    Prison {
        hero: i32,
        serial: i32,
        experience: i32,
    },
    /// A Scholar (`rmg_scholar_object_write` 0x533E70): a random bonus.
    Scholar,
    /// A shrine (`rmg_shrine_object_write` 0x533F40): a random spell.
    Shrine,
    /// A spell scroll (`rmg_scroll_object_write` 0x533FF0): its spell.
    Scroll(i32),
    /// A Witch Hut (`rmg_witch_hut_object_write` 0x5340C0): [`WITCH_HUT_SKILLS`], or
    /// [`WITCH_HUT_SKILLS_FIXED`] with `quirk.rmg.witch_hut_mask` off.
    WitchHut,
    /// A seer hut (`rmg_seer_object_write` 0x533A90): its quest artifact and its reward.
    Seer { quest: u32, reward: &'g Reward },
}

/// Each placed object's [`Body`], by its index among the placed objects: as the steps' records
/// name it (the towns; the guard monsters of steps 6, 8 and 10; the mines; step 10's treasures,
/// a seer hut's quest artifact an artifact; the seer huts with their quest artifact's reward),
/// else by its class (step 6's shipyards, step 8's resources, the header alone). An object two
/// records name, or a record past the placed objects, is refused.
fn bodies(generated: &GeneratedMap) -> Result<Vec<Body<'_>>, GeneratedError> {
    let placed = generated.objects.placed();
    let treasured = &generated.treasured;
    let mut bodies: Vec<Option<Body<'_>>> = vec![None; placed.len()];
    for town in &generated.placed.towns {
        record(&mut bodies, town.object, Body::Town(town))?;
    }
    let guards = generated
        .connected
        .monsters
        .iter()
        .chain(&generated.mined.monsters)
        .chain(&treasured.monsters);
    for guard in guards {
        record(&mut bodies, guard.object, Body::Guard(guard))?;
    }
    for &mine in &generated.mined.mines {
        record(&mut bodies, mine, Body::Owned)?;
    }
    for treasure in &treasured.treasures {
        let body =
            treasure_body(&treasure.content).ok_or(GeneratedError::Object(treasure.object))?;
        record(&mut bodies, treasure.object, body)?;
    }
    for seer in &treasured.seers {
        let reward = treasured
            .treasures
            .iter()
            .find_map(|t| match &t.content {
                Content::Seer { reward, .. } if t.object == seer.artifact => Some(reward),
                _ => None,
            })
            .ok_or(GeneratedError::Object(seer.hut))?;
        let quest = seer.quest;
        record(&mut bodies, seer.hut, Body::Seer { quest, reward })?;
    }
    let by_class = |class| match class {
        SHIPYARD_CLASS => Body::Owned,
        RESOURCE_CLASS => Body::Resource,
        _ => Body::Header,
    };
    Ok(bodies
        .into_iter()
        .zip(placed)
        .map(|(body, object)| body.unwrap_or_else(|| by_class(object.class)))
        .collect())
}

/// `body` as the placed object `index`'s; refused when another record named it or past them.
fn record<'g>(
    bodies: &mut [Option<Body<'g>>],
    index: usize,
    body: Body<'g>,
) -> Result<(), GeneratedError> {
    let slot = bodies
        .get_mut(index)
        .filter(|slot| slot.is_none())
        .ok_or(GeneratedError::Object(index))?;
    *slot = Some(body);
    Ok(())
}

/// The body of step 10's treasure holding `content`, by its object's kind: a seer hut's quest
/// artifact is an artifact (its hut is [`Body::Seer`]); a plain kind that is none of the
/// generators' (a reward's or a looped kind's) none.
fn treasure_body(content: &Content) -> Option<Body<'_>> {
    Some(match content {
        Content::Plain(kind) => match kind {
            GeneratorKind::Plain => Body::Header,
            GeneratorKind::RandomArtifact => Body::Artifact,
            GeneratorKind::Resource => Body::Resource,
            GeneratorKind::Dwelling => Body::Owned,
            GeneratorKind::Scholar => Body::Scholar,
            GeneratorKind::Shrine => Body::Shrine,
            GeneratorKind::WitchHut => Body::WitchHut,
            _ => return None,
        },
        Content::Pandora(reward) => Body::Pandora(reward),
        Content::Tent { .. } => Body::Header,
        &Content::Prison {
            hero,
            serial,
            experience,
        } => Body::Prison {
            hero,
            serial,
            experience,
        },
        &Content::Scroll { spell } => Body::Scroll(spell),
        Content::Seer { .. } => Body::Artifact,
    })
}

/// The placed objects as the writer takes them (RMG-WRT-006 to -008).
struct Laid {
    /// The typed objects of each level, in placing order.
    levels: [Vec<MapObject>; 2],
    /// The other objects in placing order, whose map editor's default body is the generator's.
    extras: Vec<AnyObject>,
    /// The seer huts' quests, by their index among `extras`.
    quests: BTreeMap<usize, Mission>,
    /// The seer huts' rewards, alike.
    rewards: BTreeMap<usize, SeerReward>,
    /// Every object in the written order, with its serial where its body writes one.
    order: Vec<Slot>,
    /// The template table.
    templates: Vec<ObjectTemplate>,
}

/// An object for the writer: typed with its identifier, or an extra object of this template.
enum Typed {
    Typed(Box<MapObject>, Option<u32>),
    Extra(ObjectTemplate),
}

/// Where an object goes among the writer's input: a level's typed objects or the extra objects,
/// at an index there.
#[derive(Debug, Clone, Copy)]
enum At {
    Level(u8, usize),
    Extra(usize),
}

/// The placed objects as the writer's input (RMG-WRT-006 to -008; E14 T7c2): each with its
/// [`Body`] (a Witch Hut with `skills`, `format` RoE's without), a typed object where the generator's body is
/// not the map editor's default (a town, a guard monster, a prison, a Pandora's Box, a scroll, a
/// Witch Hut), an extra object where it is (checked by class: [`editor_body_fits`]); the
/// generator's serials as the towns', guards' and prisons' identifiers; the written order
/// ([`order`]) and the template table ([`template_table`]).
// rule: RMG-WRT-006, RMG-WRT-007, RMG-WRT-008
fn objects(
    generated: &GeneratedMap,
    part: &RmgRuleset,
    tables: &GeneratorTables,
    format: Format,
    skills: [u8; 4],
) -> Result<Laid, GeneratedError> {
    let placed = generated.objects.placed();
    let bodies = bodies(generated)?;
    let mut laid = Laid {
        levels: [Vec::new(), Vec::new()],
        extras: Vec::new(),
        quests: BTreeMap::new(),
        rewards: BTreeMap::new(),
        order: Vec::with_capacity(placed.len()),
        templates: template_table(generated, part)?,
    };
    let mut written = Vec::with_capacity(placed.len());
    for (index, (object, body)) in placed.iter().zip(bodies).enumerate() {
        let refused = || GeneratedError::Object(index);
        let [x, y, z] = object.position;
        let (tile, level) = match (u8::try_from(x), u8::try_from(y), u8::try_from(z)) {
            (Ok(x), Ok(y), Ok(z @ 0..=1)) => ((x, y), z),
            _ => return Err(refused()),
        };
        let template = part
            .object_templates()
            .get(object.template)
            .map(template)
            .ok_or_else(refused)?;
        let (class, subclass) = (template.class, template.subclass);
        let serial = |serial: i32| u32::try_from(serial).map_err(|_| refused());
        let reward = |template, body| {
            Box::new(MapObject::Reward(RewardObject {
                tile,
                template,
                body,
            }))
        };
        let typed = match body {
            Body::Town(town) => Typed::Typed(
                Box::new(MapObject::AnyTown(AnyTown {
                    tile,
                    template,
                    owner: u8::try_from(town.owner).ok(),
                    alignment: None,
                    main: None,
                    name: None,
                    garrison: None,
                    tight_formation: false,
                    buildings: TownBuildings::Standard { fort: town.castle },
                    events: Vec::new(),
                    spells: TownSpells::default(),
                })),
                Some(serial(town.serial)?),
            ),
            Body::Guard(guard) => Typed::Typed(
                Box::new(MapObject::Monster(Monster {
                    tile,
                    template,
                    count: low_word(guard.count),
                    disposition: GUARD_DISPOSITION,
                    never_flees: false,
                    fixed_count: false,
                    treasure: None,
                })),
                Some(serial(guard.serial)?),
            ),
            Body::Prison {
                hero,
                serial: prison,
                experience,
            } => Typed::Typed(
                Box::new(MapObject::Prison(Prison {
                    tile,
                    prisoner: Hero {
                        tile,
                        owner: 0,
                        hero_type: u8::try_from(hero).map_err(|_| refused())?,
                        class: 0,
                        name: None,
                        experience: u32::try_from(experience).ok().filter(|&e| e > 0),
                        skills: None,
                        army: None,
                        tight_formation: false,
                        artifacts: None,
                        spells: None,
                        primary: None,
                    },
                })),
                Some(serial(prison)?),
            ),
            Body::Pandora(rewards) => {
                let rewards = pandora(rewards).ok_or_else(refused)?;
                let body = RewardBody::Pandora {
                    message: None,
                    rewards,
                };
                Typed::Typed(reward(template, body), None)
            }
            Body::Scroll(spell) => {
                let spell = u8::try_from(spell).map_err(|_| refused())?;
                let body = RewardBody::Scroll {
                    message: None,
                    spell,
                };
                Typed::Typed(reward(template, body), None)
            }
            Body::WitchHut => {
                let skills = (format != Format::RoE).then_some(skills);
                Typed::Typed(reward(template, RewardBody::WitchHut(skills)), None)
            }
            Body::Header
            | Body::Owned
            | Body::Artifact
            | Body::Resource
            | Body::Scholar
            | Body::Shrine
            | Body::Seer { .. } => Typed::Extra(template),
        };
        let at = match typed {
            Typed::Typed(object, identifier) => {
                let objects = &mut laid.levels[usize::from(level)];
                objects.push(*object);
                (At::Level(level, objects.len() - 1), identifier)
            }
            Typed::Extra(template) => {
                if !editor_body_fits(body, class, subclass) {
                    return Err(refused());
                }
                let k = laid.extras.len();
                if let Body::Seer { quest, reward } = body {
                    let quest = u16::try_from(quest).map_err(|_| refused())?;
                    laid.quests.insert(k, Mission::Artifacts(vec![quest]));
                    laid.rewards
                        .insert(k, seer_reward(reward).ok_or_else(refused)?);
                }
                laid.extras.push(AnyObject {
                    level,
                    tile,
                    template,
                    owner: None,
                });
                (At::Extra(k), None)
            }
        };
        written.push(at);
    }
    laid.order = order(generated, tables, &written, laid.levels[0].len());
    Ok(laid)
}

/// The written order (`rmg_write_map` 0x54AD64 to 0x54ADEA; RMG-WRT-007): first the objects
/// whose template's own class is a decoration (the object settings' +0xC, `object_decoration`),
/// then the rest, each pass in placing order across both levels; `written` each placed object's
/// place among the writer's input and its serial, `surface` the surface's typed objects (the
/// underground's are counted after them).
// rule: RMG-WRT-007
fn order(
    generated: &GeneratedMap,
    tables: &GeneratorTables,
    written: &[(At, Option<u32>)],
    surface: usize,
) -> Vec<Slot> {
    let decoration = |class| {
        tables
            .object_settings_of(class)
            .is_some_and(|settings| settings.decoration)
    };
    let slot = |&(at, identifier): &(At, Option<u32>)| Slot {
        object: match at {
            At::Level(0, k) => ObjectRef::Placed(k),
            At::Level(_, k) => ObjectRef::Placed(surface + k),
            At::Extra(k) => ObjectRef::Extra(k),
        },
        identifier,
    };
    let placed = generated.objects.placed();
    let mut order = Vec::with_capacity(written.len());
    for first in [true, false] {
        for (object, at) in placed.iter().zip(written) {
            if decoration(object.class) == first {
                order.push(slot(at));
            }
        }
    }
    order
}

/// The template table as `rmg_write_map` writes it (0x54AC75 to 0x54AD33; RMG-WRT-006): the
/// first prototypes of the random monster's and the hole's classes ([`FIRST_TEMPLATES`]), then
/// every prototype in use (+0x8 above 0) by class group, each group in its order; an object
/// names its prototype's entry. The writer names an object's template by the first equal entry,
/// so two equal entries are refused (none in SoD's and AB's tables, whose lines all differ).
// rule: RMG-WRT-006
fn template_table(
    generated: &GeneratedMap,
    part: &RmgRuleset,
) -> Result<Vec<ObjectTemplate>, GeneratedError> {
    let objects = &generated.objects;
    let prototypes = objects.prototypes();
    let of = |prototype: &usize| {
        prototypes
            .get(*prototype)
            .and_then(|p| part.object_templates().get(p.template))
            .map(template)
            .ok_or(GeneratedError::Templates)
    };
    let mut table = Vec::new();
    for class in FIRST_TEMPLATES {
        let first = objects
            .group(class)
            .first()
            .ok_or(GeneratedError::Templates)?;
        table.push(of(first)?);
    }
    for class in 0..OBJECT_TYPES {
        for prototype in objects.group(class) {
            if prototypes.get(*prototype).is_some_and(|p| p.used > 0) {
                table.push(of(prototype)?);
            }
        }
    }
    for (k, entry) in table.iter().enumerate() {
        if table[..k].contains(entry) {
            return Err(GeneratedError::Templates);
        }
    }
    Ok(table)
}

/// Whether the map editor's default body of an extra object of `class` and `subclass` (the
/// writer's [`Extras`]) is the one the generator writes for `body`: none for the header alone;
/// owner 0xFF for a dwelling, a lighthouse, a shipyard or a mine (an abandoned mine's
/// resources not); no message for an artifact; no message and amount 0 for a resource; a random
/// bonus for a Scholar, a random spell for a shrine; the quest and reward given for a seer hut.
fn editor_body_fits(body: Body<'_>, class: u32, subclass: u32) -> bool {
    match body {
        Body::Header => !matches!(
            class,
            5 | 6
                | 17..=20
                | 26
                | 33
                | 34
                | 36
                | 42
                | 53
                | 54
                | 59
                | 62
                | 65..=77
                | 79
                | 81
                | 83
                | 87..=91
                | 93
                | 98
                | 113
                | 162..=164
                | 214..=220
        ),
        Body::Owned => {
            matches!(class, 17..=20 | 42 | 87) || matches!(class, 53 | 220) && subclass < 7
        }
        Body::Artifact => matches!(class, 5 | 65..=69),
        Body::Resource => matches!(class, 76 | 79),
        Body::Scholar => class == 81,
        Body::Shrine => matches!(class, 88..=90),
        Body::Seer { .. } => class == 83,
        Body::Town(_)
        | Body::Guard(_)
        | Body::Pandora(_)
        | Body::Prison { .. }
        | Body::Scroll(_)
        | Body::WitchHut => false,
    }
}

/// A Pandora's Box's rewards as `rmg_pandora_object_write` writes them: its experience, its gold
/// (the seventh resource), its spells in the generator's order or its one creature, nothing else.
/// `None` for a value the format cannot hold (a negative experience, a creature or spell past
/// its field).
fn pandora(reward: &Reward) -> Option<Rewards> {
    let mut rewards = Rewards::default();
    match reward {
        &Reward::Creature { creature, count } => rewards.creatures.push(Stack {
            creature: u16::try_from(creature).ok()?,
            count: u16::try_from(count).ok()?,
        }),
        &Reward::Experience(points) => rewards.experience = u32::try_from(points).ok()?,
        &Reward::Gold(gold) => rewards.resources[usize::from(GOLD)] = gold,
        Reward::Spells(spells) => {
            rewards.spells = spells
                .iter()
                .map(|&spell| u8::try_from(spell).ok())
                .collect::<Option<_>>()?;
        }
    }
    Some(rewards)
}

/// A seer hut's reward as `rmg_seer_object_write` writes it: experience when positive, else its
/// creature, else its gold as the seventh resource. `None` for what the generator never gives a
/// seer hut (spells, experience not positive) or a value past its field.
fn seer_reward(reward: &Reward) -> Option<SeerReward> {
    Some(match *reward {
        Reward::Experience(points) if points > 0 => SeerReward::Experience(points.unsigned_abs()),
        Reward::Creature { creature, count } => SeerReward::Creatures(Stack {
            creature: u16::try_from(creature).ok()?,
            count: u16::try_from(count).ok()?,
        }),
        Reward::Gold(gold) => SeerReward::Resource {
            resource: GOLD,
            amount: u32::try_from(gold).ok()?,
        },
        Reward::Experience(_) | Reward::Spells(_) => return None,
    })
}

/// The low 16 bits of `count`, as a guard's count is written (+0x20 as a u16).
fn low_word(count: i32) -> u16 {
    let [low, high, ..] = count.to_le_bytes();
    u16::from_le_bytes([low, high])
}

/// The town whose entrance is `entrance` among `map`'s placed objects, in the writer's order.
fn town_at(map: &Map, [x, y, z]: [i32; 3]) -> Option<ObjectRef> {
    let below = map.underground.iter().flat_map(|u| &u.objects);
    let levels = map
        .objects
        .iter()
        .map(|o| (0, o))
        .chain(below.map(|o| (1, o)));
    levels
        .enumerate()
        .find_map(|(index, (level, object))| match object {
            MapObject::AnyTown(town) if town.template.class == TOWN_CLASS && level == z => {
                let (column, row) = entrance(&town.template)?;
                let (tx, ty) = town.tile;
                (i32::from(tx) - column == x && i32::from(ty) - row == y)
                    .then_some(ObjectRef::Placed(index))
            }
            _ => None,
        })
}

/// The first visitable cell of `template` as columns left of and rows above its anchor.
fn entrance(template: &ObjectTemplate) -> Option<(i32, i32)> {
    (0..48).find_map(|k: usize| {
        let j = 47 - k;
        (template.visitable[j / 8] >> (j % 8) & 1 != 0).then_some(((k % 8) as i32, (k / 8) as i32))
    })
}
