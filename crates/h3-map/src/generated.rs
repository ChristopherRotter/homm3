//! The map generation context's generated map (`h3_rmg::GeneratedMap`) to the [`writer`]'s input,
//! so that the writer gives the original generator's uncompressed `.h3m` byte for byte (ADR-0029
//! point 2; E14 increment 7, T7c). The rmg lane's path (`lanes.toml`): its rules are the
//! generator's writer (`RMG-WRT-*`, `docs/rules/catalog/rmg.toml`; survey
//! `docs/rules/surveys/E14-generator.md` §2.5 "The file", §3.3.3).
//!
//! [`to_writer`] gives the header (RMG-WRT-001 to -003, -010: the name and description, the
//! colours' bools, allowed towns and main towns, the teams, the allowed heroes and the banned
//! artifacts) and the cells (RMG-WRT-005) as the original writes them (E14 T7c1), with the
//! objects the header names: the towns (a main town is one of them) and the prisons (their heroes
//! leave the allowed heroes). The other objects, the template table as given and the objects'
//! order come with E14 T7c2 (RMG-STUB-1).
//!
//! [`writer`]: crate::writer

use std::fmt;

use h3_content::Ruleset;
use h3_rmg::{
    Cell, Cells, Content, GeneratedMap, MapFormat, Object, ObjectTemplate as RmgTemplate,
    RmgRuleset, Shape, WriterTexts,
};

use crate::import::codes::ARTIFACTS;
use crate::writer::{
    AnyTown, Extras, Format, GivenMainTown, GivenTile, Hero, Layout, Map, MapObject, ObjectRef,
    ObjectTemplate, PLAYERS, Player, Prison, RiverKind, RoadKind, Teams, Terrain, TownBuildings,
    TownSpells, Underground, WriteError, write_laid_out,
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
/// The artifacts `rmg_write_header` bans besides the combinations, AB's two (0x54A78D, 0x54A790:
/// bits 127 and 128 set in the set's words; survey §2.5 "The file" 1). The writer's own layout,
/// as `h3_map::writer`'s defaults are (agent decision, E14 T7c1).
const WRITER_BANNED_ARTIFACTS: [u16; 2] = [127, 128];
/// The artifact codes `rmg_write_header` tests a combination for: its setup records' 144
/// (0x54A71B to 0x54A782).
const ARTIFACT_RECORDS: u16 = 144;

/// The generated map `generated` as the writer's input (RMG-WRT-001 to -003, -005, -010; E14
/// T7c1), `core` the ruleset it was generated on (the combinations' artifacts), `part` its rmg
/// part (the writer's texts, the object templates).
///
/// # Errors
/// [`GeneratedError`]: the part without the generator's tables; a cell, object or main town the
/// writer cannot hold.
// rule: RMG-WRT-001, RMG-WRT-002, RMG-WRT-003, RMG-WRT-005, RMG-WRT-010
pub fn to_writer(
    generated: &GeneratedMap,
    core: &Ruleset,
    part: &RmgRuleset,
) -> Result<Written, GeneratedError> {
    let texts = &part.generator().ok_or(GeneratedError::NoGenerator)?.texts;
    let format = match generated.settings.format {
        MapFormat::RoE => Format::RoE,
        MapFormat::AB => Format::Ab,
        MapFormat::SoD => Format::Sod,
    };
    let colours = &generated.colours;
    let mut players: [Option<Player>; PLAYERS] = Default::default();
    let mut unused_towns = [0; PLAYERS];
    for (c, player) in players.iter_mut().enumerate() {
        let (human, computer) = (colours.human[c], colours.computer[c]);
        if human || computer {
            *player = Some(Player {
                human,
                computer: true,
                towns: colours.towns[c],
            });
        } else {
            unused_towns[c] = colours.towns[c];
        }
    }
    // stub: RMG-STUB-1
    let (surface, below) = objects(generated, part)?;
    let side = generated.cells.size().0;
    let size = u8::try_from(side).map_err(|_| WriteError::OutOfRange {
        what: "map side",
        value: side.unsigned_abs().into(),
    })?;
    let map = Map {
        name: texts.map_name.clone(),
        description: description(generated, texts),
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
            ..Extras::default()
        },
        layout: Layout {
            banned_artifacts: (format != Format::RoE).then(|| banned_artifacts(core, format)),
            main_towns,
            unused_towns,
            ..Layout::default()
        },
        map,
        format,
    })
}

/// The generated map's uncompressed `.h3m` ([`to_writer`], then [`write_laid_out`]).
///
/// # Errors
/// As [`to_writer`] and [`write_laid_out`].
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
/// (RMG-QUIRK-21's fifth item, as read).
// rule: RMG-WRT-010
fn description(generated: &GeneratedMap, texts: &WriterTexts) -> String {
    let s = &generated.settings;
    let water = usize::try_from(s.water.value()).unwrap_or(usize::MAX);
    let numbers = [
        i64::from(generated.seed.cast_signed()),
        i64::from(s.size.side()),
        1 + i64::from(s.two_levels),
        i64::from(s.players),
        i64::from(s.computers),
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
        if s.towns[c].is_some() {
            out.push_str(&texts.separator);
            out.push_str(colour);
            out.push_str(&texts.town_choice);
            out.push_str(texts.towns.get(c).map_or("", String::as_str));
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

/// The towns (`AnyTown`: their owner, a fort for a castle; RMG-WRT-008's town) and the prisons
/// (their hero and experience) by level, in placing order: towns first, then prisons.
fn objects(
    generated: &GeneratedMap,
    part: &RmgRuleset,
) -> Result<(Vec<MapObject>, Vec<MapObject>), GeneratedError> {
    let placed = generated.objects.placed();
    let mut levels: [Vec<MapObject>; 2] = [Vec::new(), Vec::new()];
    let at = |index: usize| -> Result<(&Object, (u8, u8), usize), GeneratedError> {
        let object = placed.get(index).ok_or(GeneratedError::Object(index))?;
        let [x, y, z] = object.position;
        let tile = (u8::try_from(x).ok(), u8::try_from(y).ok());
        match (tile, usize::try_from(z)) {
            ((Some(x), Some(y)), Ok(z @ 0..=1)) => Ok((object, (x, y), z)),
            _ => Err(GeneratedError::Object(index)),
        }
    };
    for town in &generated.placed.towns {
        let (object, tile, z) = at(town.object)?;
        let template = part
            .object_templates()
            .get(object.template)
            .ok_or(GeneratedError::Object(town.object))?;
        levels[z].push(MapObject::AnyTown(AnyTown {
            tile,
            template: self::template(template),
            owner: u8::try_from(town.owner).ok(),
            alignment: None,
            main: None,
            name: None,
            garrison: None,
            tight_formation: false,
            buildings: TownBuildings::Standard { fort: town.castle },
            events: Vec::new(),
            spells: TownSpells::default(),
        }));
    }
    for treasure in &generated.treasured.treasures {
        if let Content::Prison {
            hero, experience, ..
        } = treasure.content
        {
            let (_, tile, z) = at(treasure.object)?;
            let hero_type =
                u8::try_from(hero).map_err(|_| GeneratedError::Object(treasure.object))?;
            levels[z].push(MapObject::Prison(Prison {
                tile,
                prisoner: Hero {
                    tile,
                    owner: 0,
                    hero_type,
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
            }));
        }
    }
    let [surface, below] = levels;
    Ok((surface, below))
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
