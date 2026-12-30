//! The map's sound (E24 M2 T5, *provisional*; `docs/epics/E24-design.md` §3.11): which sounds the
//! original plays on the adventure map and when, as cues for the window to play.
//!
//! Three kinds. **The terrain music**: the track of the terrain at the view's middle, asked for
//! when the map's screen starts, when `hero_select` centres the view on the selected hero and at a
//! step's end, each only when that terrain differs from the one asked for last (the manager's
//! +0x58); the window fades the old track out and the new one in (`music_stop_fade` 0x59B080,
//! `music_thread` 0x59A840). **The step sounds**: one looping sample from the path's walk's start
//! to its end, changed only where the music's terrain changes, at the lifted hero's frame 0
//! (`hero_move_step` 0x481344, pass 9's 0x47FF88). **The ambient sounds**: four slots of looping
//! samples, the nearest objects' within three tiles of the view's middle, each at a volume by its
//! distance (`ambient_sounds_at` 0x4183D0, `ambient_sound_visit` 0x418C10).
//!
//! [`SoundArt`] is the asset tables' `[map.sound]`, [`SoundRules`] the tables resolved,
//! [`TileSounds`] each tile's ambient sound and terrain (`tile_ambient_sound` 0x418620 on the
//! object a tile records, [`crate::record`]), [`Sound`] the original's state, driven by the
//! timeline's loop at the moments above and giving its [`Cue`]s. The effects' and the music's
//! settings are taken as on (nothing plays at 0 in the original). The client keeps a bit for each
//! ambient sound found, the comparisons the original's 32 (MCL-Q8, [`Bugs`]); the client's shore
//! is the coast's water, the comparisons' the original's one picture more (MCL-Q9).
//!
//! **Another player's turn is silent but for its tune** (E24 M8, design-m8 §8.53): the sound
//! manager's +0x84, cleared as another's turn starts (`next_player_turn` 0x4C754F, after one of
//! `AITheme0` to `AITheme2`), drops every request of music or a sample while it is 0
//! (`play_music` 0x59ACD6, `play_sample` 0x59A234, `play_sound_async` 0x59A5B7,
//! `ambient_sounds_at` 0x4183E0) but a button's press and the chat's, which set it for their own
//! sample. A human's own start sets it again (`player_turn_start` 0x4CC867) and enters the map's
//! screen anew (`adventure_view_enter`): the terrain's music asked, the ambient sounds restarted
//! ([`Sound::own_turn`]).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_render::Bugs;
use h3_ui::press;
use serde::Deserialize;

use crate::art::{MapArt, TileArt, WATER};
use crate::live::Live;
use crate::objects::{DrawLists, Entry};
use crate::record::{NO_CLASS, Records};

/// The ambient loops' slots (the manager's +0x228).
pub const SLOTS: usize = 4;
/// The rings the ambient scan visits around the view's middle: Chebyshev distance 1 to this.
pub const RINGS: i32 = 3;
/// A slot's distance when it is empty or its sound was not found (0x7F).
pub const FAR: u8 = 127;
/// A slot whose distance is above this after a scan is stopped (0x4185A9).
pub const KEPT: u8 = 5;
/// A hero's class: its tile sounds as nothing while it stands there.
pub const HERO_CLASS: u32 = 34;
/// The dwellings' class: their sound is their creature's.
pub const DWELLING: u32 = 17;
/// The mines' class.
pub const MINE: u32 = 53;
/// AB's abandoned mine as the map names it (the game loads it as a mine).
pub const AB_MINE: u32 = 220;
/// RoE's abandoned mine's subclass.
pub const ABANDONED: u32 = 7;
/// The x of a packed tile that names none (0x3FF in 10 bits: −1).
pub const NO_TILE: i32 = -1;

/// The asset tables' `[map.sound]` (E24 M2 T5): the ambient loops by the original's index, their
/// volumes by distance and the rules of `tile_ambient_sound` 0x418620 by class; the flying step
/// sound. The terrains' music and step sounds are on their `[[terrain]]` entries, the object a tile
/// records is `[map.records]`' ([`crate::record`]). Each loop is named by its WAV name, which
/// `loops` gives an index.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundArt {
    /// The step sound of a hero flying (`horse10.wav`, the manager's +0x388).
    pub flying: String,
    /// The ambient loops by index (`ambient_loop_names` 0x65F794).
    pub loops: Vec<String>,
    /// The loops' volume by distance 0 to [`RINGS`] (`ambient_volumes` 0x63A64C).
    pub volumes: Vec<u8>,
    /// The shore's loop, before any object: the coast's water (the client's, MCL-Q9), or water of
    /// a picture below `shore_pictures` (the original's).
    pub shore: String,
    /// The first water picture that is not the shore's in the original's test (21, one more than
    /// the coast's [`crate::art::SHORE_PICTURES`]: MCL-Q9, the comparisons' only).
    pub shore_pictures: u8,
    /// An entrance tile's loop by class, a subclass's entry for that subclass only; the first that
    /// matches.
    pub objects: Vec<ClassSound>,
    /// A dwelling's creature by subclass (`dwelling_creatures` 0x63D570).
    pub dwelling_creatures: Vec<u32>,
    /// A dwelling's loop by its creature.
    pub creatures: Vec<CreatureSound>,
    /// A dwelling's loop for a creature `creatures` lacks.
    pub creature_default: String,
    /// A mine's loop by its type (the subclass, 0 wood … 6 gold).
    pub mines: Vec<String>,
    /// An abandoned mine's loop.
    pub abandoned: String,
    /// A tile's loop without an entrance by the class it records (the volcano's).
    pub blocking: Vec<ClassSound>,
    /// The special grounds `tile_special_ground` 0x4FCE20 finds on a tile of no class, the first
    /// from the top.
    pub grounds: Vec<u32>,
    /// Their loops; a ground without one has none.
    pub ground_loops: Vec<ClassSound>,
    /// The panels' buttons' press (`button.wav`, loaded at 0x4EDA51 into 0x694DA4; E24 M3 T6b1),
    /// none: silent.
    #[serde(default)]
    pub button: Option<String>,
    /// A human's visit's sound by the visited tile's class (`visit_sound` 0x4AB410, E24 M5 T9b,
    /// design §5.42); a class none names has none.
    #[serde(default)]
    pub visits: Vec<VisitSound>,
    /// A mine's visit's sound while guards hold it (`visit_sound`'s class 53 with an army;
    /// without, the mine's entry in `visits`).
    #[serde(default)]
    pub guarded_mine: Option<String>,
}

/// A visit's sound and the classes (the game's) that play it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisitSound {
    /// The classes.
    pub classes: Vec<u32>,
    /// The sound's name.
    pub sound: String,
}

/// A loop by class (and subclass).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassSound {
    /// The class (the game's).
    pub class: u32,
    /// The subclass, if only that one.
    #[serde(default)]
    pub subclass: Option<u32>,
    /// The loop's name.
    #[serde(rename = "loop")]
    pub sound: String,
}

/// A loop by a dwelling's creatures.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureSound {
    /// The creatures.
    pub creatures: Vec<u32>,
    /// The loop's name.
    #[serde(rename = "loop")]
    pub sound: String,
}

/// The tables' sounds resolved: names by index and the rules by number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundRules {
    /// The ambient loops' names by index.
    pub loops: Vec<String>,
    /// The music's track name by terrain code (none: the music goes on).
    pub music: BTreeMap<u8, String>,
    /// The step sound's name by terrain code.
    pub steps: BTreeMap<u8, String>,
    /// The step sound's name on a road by terrain code ([`Sound::on_roads`]).
    pub roads: BTreeMap<u8, String>,
    /// The flying hero's step sound.
    pub flying: String,
    /// A panel's button's press (E24 M3 T6b1), if the tables name it.
    pub button: Option<String>,
    /// The sounds played once ([`Cue::Effect`]; E24 M3 T5b2: the day's status window's, the
    /// tables' `[map.status.date]`), which the window decodes with the rest.
    pub effects: Vec<String>,
    /// A visit's sound by class (E24 M5 T9b), and a guarded mine's.
    visits: BTreeMap<u32, String>,
    guarded_mine: Option<String>,
    volumes: Vec<u8>,
    shore: u8,
    shore_pictures: u8,
    /// What a tile records of its objects.
    pub records: Records,
    objects: Vec<(u32, Option<u32>, u8)>,
    dwelling_creatures: Vec<u32>,
    creatures: BTreeMap<u32, u8>,
    creature_default: u8,
    mines: Vec<u8>,
    abandoned: u8,
    blocking: BTreeMap<u32, u8>,
    grounds: Vec<u32>,
    ground_loops: BTreeMap<u32, u8>,
}

impl SoundRules {
    /// The rules of `art` with the tiles' records and the terrains' music and step sounds (by
    /// code).
    ///
    /// # Errors
    /// What breaks a rule: a WAV name without its extension, more than 256 loops or one named
    /// twice, a loop `loops` does not name, a volume for each distance 0 to [`RINGS`] missing.
    pub fn new(
        art: &SoundArt,
        records: Records,
        music: BTreeMap<u8, String>,
        steps: BTreeMap<u8, String>,
    ) -> Result<Self, String> {
        for name in art
            .loops
            .iter()
            .chain(steps.values())
            .chain([&art.flying])
            .chain(&art.button)
            .chain(art.visits.iter().map(|v| &v.sound))
            .chain(&art.guarded_mine)
        {
            wav(name)?;
        }
        if art.loops.len() > usize::from(u8::MAX) + 1 {
            return Err(format!("{} loops, more than 256", art.loops.len()));
        }
        let index = |name: &str| -> Result<u8, String> {
            let found: Vec<usize> = art
                .loops
                .iter()
                .enumerate()
                .filter(|(_, l)| l.eq_ignore_ascii_case(name))
                .map(|(i, _)| i)
                .collect();
            match found[..] {
                // At most 256 loops (above): every index fits.
                [i] => Ok(u8::try_from(i).unwrap_or(u8::MAX)),
                [] => Err(format!("`{name}` is not one of the loops")),
                _ => Err(format!("`{name}` is named twice among the loops")),
            }
        };
        let rings = usize::try_from(RINGS).unwrap_or(0);
        if art.volumes.len() <= rings {
            return Err(format!(
                "{} volumes, not one for each distance 0 to {RINGS}",
                art.volumes.len()
            ));
        }
        let by_class = |list: &[ClassSound]| -> Result<BTreeMap<u32, u8>, String> {
            list.iter()
                .map(|c| Ok((c.class, index(&c.sound)?)))
                .collect()
        };
        let mut creatures = BTreeMap::new();
        for c in &art.creatures {
            let sound = index(&c.sound)?;
            for &creature in &c.creatures {
                creatures.insert(creature, sound);
            }
        }
        // A class two entries name plays the first's.
        let mut visits = BTreeMap::new();
        for v in &art.visits {
            for &class in &v.classes {
                visits.entry(class).or_insert_with(|| v.sound.clone());
            }
        }
        Ok(Self {
            loops: art.loops.clone(),
            music,
            steps,
            roads: BTreeMap::new(),
            flying: art.flying.clone(),
            button: art.button.clone(),
            effects: art.button.iter().cloned().collect(),
            visits,
            guarded_mine: art.guarded_mine.clone(),
            volumes: art.volumes.clone(),
            shore: index(&art.shore)?,
            shore_pictures: art.shore_pictures,
            records,
            objects: art
                .objects
                .iter()
                .map(|c| Ok((c.class, c.subclass, index(&c.sound)?)))
                .collect::<Result<_, String>>()?,
            dwelling_creatures: art.dwelling_creatures.clone(),
            creatures,
            creature_default: index(&art.creature_default)?,
            mines: art
                .mines
                .iter()
                .map(|m| index(m))
                .collect::<Result<_, _>>()?,
            abandoned: index(&art.abandoned)?,
            blocking: by_class(&art.blocking)?,
            grounds: art.grounds.clone(),
            ground_loops: by_class(&art.ground_loops)?,
        })
    }

    /// These rules with the terrains' step sounds on a road `roads` (by code; E24 L11, MCL-Q11 (c)).
    ///
    /// # Errors
    /// A name without its extension.
    pub fn with_roads(mut self, roads: BTreeMap<u8, String>) -> Result<Self, String> {
        roads.values().try_for_each(|name| wav(name))?;
        self.roads = roads;
        Ok(self)
    }

    /// The step sounds on a road, as named: decoded only where the player's option plays them
    /// ([`Sound::on_roads`]).
    #[must_use]
    pub fn road_wavs(&self) -> Vec<String> {
        self.roads.values().cloned().collect()
    }

    /// Every WAV the rules name (the loops, the step sounds, since E24 M3 T5b2 the effects), as
    /// named, but [`SoundRules::road_wavs`].
    #[must_use]
    pub fn wavs(&self) -> Vec<String> {
        let mut all: Vec<String> = self.loops.clone();
        all.extend(self.steps.values().cloned());
        all.push(self.flying.clone());
        all.extend(self.effects.iter().cloned());
        all
    }

    /// A human's visit's sound of an object of the game's `class` (`visit_sound` 0x4AB410, E24
    /// M5 T9b, design §5.42), a mine's (53) the guarded one's while `guarded`; none for a class
    /// without one.
    #[must_use]
    pub fn visit(&self, class: u32, guarded: bool) -> Option<&str> {
        match self.guarded_mine.as_deref() {
            Some(name) if class == MINE && guarded => Some(name),
            _ => self.visits.get(&class).map(String::as_str),
        }
    }

    /// A loop's volume at `distance` (0 at a distance the table lacks).
    #[must_use]
    pub fn volume(&self, distance: u8) -> u8 {
        self.volumes
            .get(usize::from(distance))
            .copied()
            .unwrap_or(0)
    }

    /// An entrance tile's loop: by its object's game class, subclass and map class (an abandoned
    /// mine).
    fn entrance(&self, class: u32, subclass: u32, map_class: u32) -> Option<u8> {
        match class {
            DWELLING => {
                let creature = usize::try_from(subclass)
                    .ok()
                    .and_then(|s| self.dwelling_creatures.get(s));
                Some(
                    creature
                        .and_then(|c| self.creatures.get(c))
                        .copied()
                        .unwrap_or(self.creature_default),
                )
            }
            MINE if map_class == AB_MINE || subclass == ABANDONED => Some(self.abandoned),
            MINE => usize::try_from(subclass)
                .ok()
                .and_then(|s| self.mines.get(s))
                .copied(),
            _ => self
                .objects
                .iter()
                .find(|(c, s, _)| *c == class && s.is_none_or(|s| s == subclass))
                .map(|&(_, _, sound)| sound),
        }
    }
}

/// A WAV name: something before `.wav`.
fn wav(name: &str) -> Result<(), String> {
    let upper = name.to_ascii_uppercase();
    if upper.len() <= 4 || !upper.ends_with(".WAV") {
        return Err(format!("`{name}` is not a .WAV name"));
    }
    Ok(())
}

/// Each tile's terrain and ambient sound, as the game holds them after the load: the sound of the
/// object the tile records (0x505610's walks of its draw list from the top), heroes standing
/// aside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileSounds {
    size: i32,
    levels: i32,
    terrains: Vec<u8>,
    /// Whether a road runs over each (E24 L11, MCL-Q11 (c)).
    roads: Vec<bool>,
    sounds: Vec<Option<u8>>,
    /// The tiles where a hero stands (its class, 34, recorded there) but the selected hero's,
    /// which the timeline follows; sorted.
    heroes: Vec<[i32; 3]>,
}

impl TileSounds {
    /// The tiles of `art` with its live part, one draw list per level (`lists[z]`; a level
    /// without one sounds as its tiles' terrain alone), the hero `selected` left to the
    /// timeline; the shore as the client takes it or as the original does (`bugs`, MCL-Q9).
    #[must_use]
    pub fn build(
        art: &MapArt,
        live: &Live,
        lists: &[DrawLists],
        rules: &SoundRules,
        selected: Option<Pos>,
        bugs: Bugs,
    ) -> Self {
        let size = i32::try_from(art.size).unwrap_or(0);
        let levels = i32::try_from(art.levels).unwrap_or(0);
        let mut terrains = Vec::with_capacity(art.tiles.len());
        let mut sounds = Vec::with_capacity(art.tiles.len());
        let roads = art.tiles.iter().map(|tile| tile.road.is_some()).collect();
        // The tiles level by level, row by row (`MapArt::tile`'s order).
        let side = art.size.max(1);
        for (i, tile) in art.tiles.iter().enumerate() {
            let (x, y, z) = (i % side, i / side % side, i / (side * side));
            let entries = lists.get(z).map_or(&[][..], |l| {
                l.at(
                    i32::try_from(x).unwrap_or(-1),
                    i32::try_from(y).unwrap_or(-1),
                )
            });
            terrains.push(tile.terrain.code);
            sounds.push(tile_sound(art, live, rules, tile, entries, bugs));
        }
        let mut heroes: Vec<[i32; 3]> = live
            .heroes
            .iter()
            .filter(|h| Some(h.at) != selected)
            .map(|h| at(h.at))
            .collect();
        heroes.sort_unstable();
        Self {
            size,
            levels,
            terrains,
            roads,
            sounds,
            heroes,
        }
    }

    /// The index of tile `[x, y, z]`, if it lies on the map.
    fn index(&self, [x, y, z]: [i32; 3]) -> Option<usize> {
        let on = |v: i32, n: i32| (0..n).contains(&v);
        if !(on(x, self.size) && on(y, self.size) && on(z, self.levels)) {
            return None;
        }
        usize::try_from((z * self.size + y) * self.size + x).ok()
    }

    /// The terrain of a tile on the map.
    #[must_use]
    pub fn terrain(&self, tile: [i32; 3]) -> Option<u8> {
        self.index(tile).and_then(|i| self.terrains.get(i)).copied()
    }

    /// Whether a road runs over a tile on the map.
    #[must_use]
    pub fn road(&self, tile: [i32; 3]) -> bool {
        self.index(tile)
            .and_then(|i| self.roads.get(i))
            .is_some_and(|&road| road)
    }

    /// The ambient sound of a tile on the map: none where a hero stands (`standing`, the selected
    /// hero on its tile, not lifted; the others always).
    #[must_use]
    pub fn sound(&self, tile: [i32; 3], standing: Option<Pos>) -> Option<u8> {
        if standing.is_some_and(|p| at(p) == tile) || self.heroes.binary_search(&tile).is_ok() {
            return None;
        }
        self.index(tile).and_then(|i| self.sounds.get(i)).copied()?
    }
}

/// A position as a tile's coordinates.
fn at(p: Pos) -> [i32; 3] {
    [i32::from(p.x), i32::from(p.y), i32::from(p.z)]
}

/// A tile's ambient sound (`tile_ambient_sound` 0x418620) from its draw list, bottom to top.
fn tile_sound(
    art: &MapArt,
    live: &Live,
    rules: &SoundRules,
    tile: &TileArt,
    entries: &[Entry],
    bugs: Bugs,
) -> Option<u8> {
    // The shore (MCL-Q9): the client's the coast's water (below picture 20, as the map's load
    // takes it); the original's test one picture more (below the tables' 21, 0x41865A), so open
    // water's first variant sounded as the shore.
    let shore = match bugs {
        Bugs::Fixed => tile.coast(),
        Bugs::Original => tile.terrain.picture < rules.shore_pictures,
    };
    if tile.terrain.code == WATER && shore {
        return Some(rules.shore);
    }
    // The object a tile records (0x505610): an entrance's sound by its class, without one the
    // blocking object's or the special ground's.
    let record = rules.records.record(art, live, tile, entries);
    if record.entrance {
        return rules.entrance(record.class, record.subclass, record.map_class);
    }
    let class = record.class;
    if class == NO_CLASS {
        // The special ground (`tile_special_ground` 0x4FCE20): the first from the top.
        let ground = entries
            .iter()
            .rev()
            .filter_map(|e| rules.records.classes(art, live, e).map(|(c, _, _)| c))
            .find(|c| rules.grounds.contains(c))?;
        return rules.ground_loops.get(&ground).copied();
    }
    rules.blocking.get(&class).copied()
}

/// What the original's sound manager is asked to do (design §3.11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cue {
    /// `play_music` with a track's name: the one playing fades out over 900 ms (its place kept),
    /// then this one fades in where it last stopped.
    Music(String),
    /// `play_music` with the music's terrain's track at the walk's end after a battle (E24 M5
    /// T6a, design §5.33, MCL-Q47: [`Sound::again`]): the result's tune, if it still plays, fades
    /// out over 900 ms, then this track fades in where it last stopped (MCL-Q78). A request of
    /// the track playing or pending changes nothing, as [`Cue::Music`]'s.
    Again(String),
    /// A step sound starts looping (category 0's one sample: what played there stops).
    Step(String),
    /// The step sound stops.
    StepStop,
    /// A slot's loop starts at a volume (0 to 127).
    Loop {
        /// The slot (0 to [`SLOTS`] − 1).
        slot: usize,
        /// The WAV.
        name: String,
        /// The volume.
        volume: u8,
    },
    /// A slot's loop stops.
    LoopStop {
        /// The slot.
        slot: usize,
    },
    /// A slot's loop takes a volume.
    LoopVolume {
        /// The slot.
        slot: usize,
        /// The volume.
        volume: u8,
    },
    /// A sound played once on a channel of its own (`play_sound_async` 0x59A590, category 3; E24
    /// M3 T5b2: the day's status window's `newday.wav`, design §4.9).
    Effect {
        /// The WAV.
        name: String,
        /// Its own volume (0 to 127, its +0x2C; E24 M7 T9): a press's 64, every other's 127
        /// ([`Cue::effect`]).
        volume: u8,
    },
    /// The music faded out, its place kept (`music_fade_out` 0x59B010, a tenth of the volume less
    /// every 100 ms; E24 M5 T5, design §5.31: a hot seat's cover): the next track asked fades in
    /// where its fade began.
    Fade,
    /// A hot seat's cover's sound (`play_sound_file` 0x59A470, category 2; E24 M5 T5:
    /// `NewWeek.wav`), on a channel of its own beside the effects'.
    Cover(String),
    /// What is left of the cover's sound ended (E24 M5 T9b, design §5.42: `wait_for_sample`
    /// 0x59A4C0's `AIL_end_sample` after its wait, whether it waited or not): at the hand-over's
    /// start, at a defended battle's switch.
    CoverEnd,
    /// What is left of the sound played once of this name cut (`wait_for_sample` 0x59A4C0's end,
    /// AIL_end_sample; E24 M6 T9: a spell's when the focus went, or past the wait's most;
    /// `stop_sample` 0x599E80, E24 M7 T9: the Skeleton Transformer's conversions' at its dialog's
    /// end, 0x565FB7).
    EffectEnd(String),
    /// The volume settings changed (0 to 9; `music_volume_apply` 0x59A1B0, `effects_volume_apply`
    /// 0x59A0C0: the system options' bars at their press; E24 M8, design-m8 §8.53): what plays
    /// takes them at once.
    Volumes {
        /// Music Volume.
        music: u8,
        /// Sound Volume.
        effects: u8,
    },
}

impl Cue {
    /// The sound `name` played once at its own volume ([`press::volume`], E24 M7 T9).
    #[must_use]
    pub fn effect(name: impl Into<String>) -> Self {
        let name = name.into();
        let volume = press::volume(&name);
        Self::Effect { name, volume }
    }
}

/// An ambient slot (the manager's +0x228 entries): a sound and its distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Slot {
    sound: Option<u8>,
    distance: u8,
}

/// The original's sound state on the map and the cues given since they were last taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    rules: Arc<SoundRules>,
    tiles: Arc<TileSounds>,
    /// The terrain whose music was asked for last (+0x58).
    terrain: Option<u8>,
    /// The track asked for last.
    asked: Option<String>,
    /// Whether that track is a window's over the map (E24 M7 T8b: the town screen's,
    /// [`Sound::window_music`]): the walk's end then asks for the terrain's ([`Sound::walk_music`]).
    window: bool,
    slots: [Slot; SLOTS],
    /// The sounds found by the last scan (+0x224): a bit a sound, or with the original's bugs
    /// bit `1 << sound` of 32, the count mod 32 (x86's: MCL-Q8).
    found: u128,
    /// The original's shared bits or the client's set (MCL-Q8).
    bugs: Bugs,
    /// Whether what the map asks is played (the sound manager's +0x84): not on another's turn.
    heard: bool,
    /// The effects' volume setting above 0 ([`Sound::audible`]).
    audible: bool,
    /// The step sound playing (`step_sound_playing` 0x6968E0) and queued (0x6968E4).
    step: Option<String>,
    next: Option<String>,
    /// Whether the walking hero flies ([`Sound::fly`]).
    flying: bool,
    /// Whether a step on a road sounds as the road's ([`Sound::on_roads`]).
    on_roads: bool,
    /// The track a cover's fade closed ([`Sound::fade`]) until one is asked: a visit's end asks for
    /// it again ([`Sound::visit_end`]).
    closed: Option<String>,
    cues: Vec<(u32, Cue)>,
}

impl Sound {
    /// Silence, before the map's screen starts; the found sounds kept as the original keeps them
    /// or as the client does (`bugs`, MCL-Q8).
    #[must_use]
    pub fn new(rules: Arc<SoundRules>, tiles: Arc<TileSounds>, bugs: Bugs) -> Self {
        Self {
            rules,
            tiles,
            terrain: None,
            asked: None,
            window: false,
            slots: [Slot {
                sound: None,
                distance: FAR,
            }; SLOTS],
            found: 0,
            bugs,
            heard: true,
            audible: true,
            step: None,
            next: None,
            flying: false,
            on_roads: false,
            closed: None,
            cues: Vec::new(),
        }
    }

    /// Whether a walk's step onto a road sounds as the terrain's faster step sound
    /// ([`SoundRules::roads`]) from now (E24 L11, MCL-Q11 (c), the user, 2026-12-28): the player's
    /// option, off unless told, as the original, which plays the terrain's alone whatever the tile
    /// ([`SoundRules::steps`]), and as every comparison.
    pub const fn on_roads(&mut self, on: bool) {
        self.on_roads = on;
    }

    /// The tiles' ambient sounds `tiles` in place of these (E24 M8 T2b3b2: play's view told more
    /// objects, the start's built again with them).
    pub fn retile(&mut self, tiles: Arc<TileSounds>) {
        self.tiles = tiles;
    }

    /// The tiles' ambient sounds.
    #[must_use]
    pub fn tiles(&self) -> &Arc<TileSounds> {
        &self.tiles
    }

    /// A sound played once (`play_sound_async` 0x59A590; E24 M3 T5b2: the day's status window's,
    /// design §4.9); none on another's turn.
    pub fn effect(&mut self, t: u32, name: &str) {
        self.cue(t, Cue::effect(name));
    }

    /// A sound played once whoever's turn it is (E24 M8, design-m8 §8.53): the chat's
    /// (`chat_add_line` 0x55392B, `chat_message` 0x553B30) and a button's press (`button_press`
    /// 0x45687E), which set the sound manager's +0x84 for their own sample.
    pub fn always(&mut self, t: u32, name: &str) {
        self.cues.push((t, Cue::effect(name)));
    }

    /// What is left of the sound `name` played once cut (E24 M6 T9, [`Cue::EffectEnd`]).
    pub fn effect_end(&mut self, t: u32, name: &str) {
        self.cues.push((t, Cue::EffectEnd(name.into())));
    }

    /// Whether the map's sounds are heard: not on another player's turn (the sound manager's
    /// +0x84; E24 M8, design-m8 §8.53).
    #[must_use]
    pub const fn heard(&self) -> bool {
        self.heard
    }

    /// The effects' volume setting above 0 or not (E24 M8, design-m8 §8.53: 0x698764), as the map
    /// takes its settings ([`crate::timeline::Options`]). At 0 a scan finds nothing: a selection's
    /// ends the loops, a step's leaves them (silent) as they stand; raised again, the next scan
    /// finds the surroundings anew. Whether it changed.
    pub fn audible(&mut self, audible: bool) -> bool {
        core::mem::replace(&mut self.audible, audible) != audible
    }

    /// `cue` given where the map's sounds are heard.
    fn cue(&mut self, t: u32, cue: Cue) {
        if self.heard {
            self.cues.push((t, cue));
        }
    }

    /// A human's visit of an object of the game's `class` (`visit_and_update` 0x4AAAA0 before
    /// `visit_object`; E24 M5 T9b, design §5.42): its class's sound (`visit_sound` 0x4AB410,
    /// `play_sound_async` of category 3), a mine's by whether guards hold it; none for most.
    pub fn visit_object(&mut self, t: u32, class: u32, guarded: bool) {
        if let Some(name) = self.rules.visit(class, guarded).map(String::from) {
            self.effect(t, &name);
        }
    }

    /// A panel's button pressed (`def_button_message` 0x456860, E24 M3 T6b1): its sound, when
    /// the tables name it, at the press's own volume (E24 M7 T9).
    pub fn press(&mut self, t: u32) {
        if let Some(name) = self.rules.button.clone() {
            let volume = press::VOLUME;
            self.cues.push((t, Cue::Effect { name, volume }));
        }
    }

    /// A hot seat's cover (E24 M5 T5, design §5.31): the music faded, its terrain and track
    /// forgotten (the start asks its own again); heard whatever the turn before (0x4CA8C1).
    pub fn fade(&mut self, t: u32) {
        self.heard = true;
        self.terrain = None;
        self.closed = self.asked.take().or_else(|| self.closed.take());
        self.window = false;
        self.cues.push((t, Cue::Fade));
    }

    /// A human's visit's end (`visit_and_update` 0x4AAB66 to 0x4AAB70, after its redraws; E24 L11):
    /// where the music's stream stands closed (the sound manager's +0x8C, which a fade-out alone
    /// clears: `music_stop_fade` 0x59B27F; a track or a tune that ends leaves it) the track the
    /// music's thread opened last asked for again (`music_resume` 0x59AC00). On the map only a hot
    /// seat's cover's fade ([`Sound::fade`]) leaves it so with nothing asked after it, and the
    /// turn's start asks for its terrain's track, so usually nothing; a setting of 0 and a lost
    /// focus are the player's own (the window's, which asks again as they end).
    pub fn visit_end(&mut self, t: u32) {
        if self.heard
            && let Some(name) = self.closed.take()
        {
            self.asks(name.clone());
            self.cues.push((t, Cue::Music(name)));
        }
    }

    /// A hot seat's cover's sound `name` (E24 M5 T5).
    pub fn cover(&mut self, t: u32, name: &str) {
        self.cues.push((t, Cue::Cover(name.into())));
    }

    /// A hidden battle's result's tune `track` (E24 M8 T6c, design-m8 §8.39: `battle_end`'s
    /// `play_music` with the window over the map): asked as any track, the terrain's asked again
    /// at the walk's end ([`Sound::again`]).
    ///
    /// Heard on another's turn too (the viewer's defended battle: `adventure_battle` sets the
    /// sound manager's +0x84 before it, 0x4AE1BB).
    pub fn tune(&mut self, t: u32, track: &str) {
        self.asks(track.into());
        self.cues.push((t, Cue::Music(track.into())));
    }

    /// The cover's sound ended at its wait's end (E24 M5 T9b, design §5.42).
    pub fn cover_end(&mut self, t: u32) {
        self.cues.push((t, Cue::CoverEnd));
    }

    /// Whether a step sound loops (`step_sound_playing` 0x6968E0; E24 M5 T5 part five: the
    /// sample a warning's sound shares, design §5.32).
    #[must_use]
    pub const fn stepping(&self) -> bool {
        self.step.is_some()
    }

    /// The cues given since the last take, with their milliseconds, in order.
    pub fn take(&mut self) -> Vec<(u32, Cue)> {
        core::mem::take(&mut self.cues)
    }

    /// The map's screen starts (0x419B3F): the music of the terrain at the view's `middle` (tile
    /// 0's when off the map), the ambient sounds around it, every slot restarted.
    pub fn start(&mut self, t: u32, middle: [i32; 3], standing: Option<Pos>) {
        let terrain = self
            .tiles
            .terrain(middle)
            .or_else(|| self.tiles.terrain([0, 0, 0]));
        self.terrain = terrain;
        self.music(t, terrain);
        self.ambient(t, middle, true, standing);
    }

    /// `hero_select` (0x4180A0): the ambient sounds around the view's middle, every slot
    /// restarted; when it `centred` the view on the hero, the music of the hero's tile's terrain
    /// if it differs.
    pub fn select(&mut self, t: u32, middle: [i32; 3], hero: Pos, centred: bool) {
        self.ambient(t, middle, true, None);
        let terrain = self.tiles.terrain(at(hero));
        if centred && terrain != self.terrain {
            self.terrain = terrain;
            self.music(t, terrain);
        }
    }

    /// Another player's turn's start (`next_player_turn` 0x4C7542, E24 M4 T4c, design §5.1; a
    /// server's other human's too, whose record has +0xE1 clear; the map entered in one,
    /// `adventure_manager_start` 0x4074B7), or the map back in it after the viewer's defended
    /// battle (`computer_turn_music` 0x4AE8D8): its music `track`, every sample ended with the
    /// request (`play_music`'s third argument 1: the step sound, the ambient loops), then nothing
    /// heard until the viewer's own start (E24 M8, design-m8 §8.53: before, the steps, the
    /// selections and the terrains crossed on that turn sounded).
    pub fn others_turn(&mut self, t: u32, track: Option<&str>) {
        // Nothing the map asked in this millisecond was heard yet: a map entered in another's
        // turn asks for that turn's tune first, its own track and loops dropped (0x4074B7 before
        // 0x4075BB).
        self.cues
            .retain(|(at, cue)| *at != t || !matches!(cue, Cue::Music(_) | Cue::Loop { .. }));
        self.stop_step(t);
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.sound.take().is_some() {
                self.cues.push((t, Cue::LoopStop { slot: i }));
            }
            slot.distance = FAR;
        }
        // (A battle's tune may play since the last request: the music's own filter drops a
        // repeat.)
        if let Some(track) = track {
            self.asks(track.into());
            self.window = false;
            self.cues.push((t, Cue::Music(track.into())));
        }
        self.heard = false;
    }

    /// The viewer's battle on another's turn begins (`adventure_battle` 0x4AE1BB, the sound
    /// manager's +0x84 set before its cover; E24 M8, design-m8 §8.53): what it plays over the map
    /// is heard, until [`Sound::others_turn`] at the map's return.
    pub fn defended(&mut self) {
        self.heard = true;
    }

    /// A human's own turn's start (`player_turn_start` 0x4CC7D0; E24 M8, design-m8 §8.53): the
    /// map's sounds heard again (0x4CC867) and its screen entered anew (0x4CC88A,
    /// `adventure_view_enter`: [`Sound::start`]) around the view's `middle`, the terrain's track
    /// fading in for another's turn's.
    pub fn own_turn(&mut self, t: u32, middle: [i32; 3], standing: Option<Pos>) {
        self.heard = true;
        // (Asked with no condition: a battle's tune or a town's may play. The music's own filter
        // drops a repeat.)
        self.asked = None;
        self.start(t, middle, standing);
    }

    /// Another loop's sound played in this one's place up to `t` (E24 L8b: the others' turns the host
    /// shows again, a loop of their own, `crate::reach::Hosted::again`; the map's before it): what it
    /// left in the step's sample and in the ambient slots, which this one does not know, ends.
    pub fn handed(&mut self, t: u32) {
        (self.step, self.next) = (None, None);
        self.cues.push((t, Cue::StepStop));
        for (i, slot) in self.slots.iter_mut().enumerate() {
            (slot.sound, slot.distance) = (None, FAR);
            self.cues.push((t, Cue::LoopStop { slot: i }));
        }
    }

    /// A window over the map asked for `track` (E24 M7 T8b: the town screen's faction's at its
    /// loads, `play_music` 0x59ACB0, played by the window's host; no cue here): the track the
    /// map's requests compare with from now, as `play_music` drops only the name playing or
    /// pending. Its close asks none (`town_screen_done` 0x5C71B0, `manager_run` 0x4B0C70): the
    /// window's track plays on over the map until the map asks for its own (a selection's or a
    /// step's on another terrain, the walk's end's: [`Sound::walk_music`]).
    ///
    /// Nothing on another's turn (its request dropped there: E24 M8, design-m8 §8.53).
    pub fn window_music(&mut self, track: &str) {
        if self.heard {
            self.asks(track.into());
            self.window = true;
        }
    }

    /// The walk's end's request of the music's terrain's track (`hero_move_loop` 0x408141 to
    /// 0x408153 with no condition, after its last tile's visit; a key's step's 0x40908D, before
    /// it: E24 M7 T9) where a window's track plays since ([`Sound::window_music`], E24 M7 T8b): it
    /// takes ([`Sound::again`]), the window's track fading out for the terrain's; anywhere else a
    /// repeat the original drops (nothing told).
    pub fn walk_music(&mut self, t: u32) {
        if self.window {
            self.again(t);
        }
    }

    /// The walk's end's request of the music's terrain's track (+0x58's; E24 M5 T6a, design
    /// §5.33, MCL-Q47): `hero_move_loop` asks for it with no condition (0x408141 to 0x408153; a
    /// key's step after its step, 0x40908D), so after a battle, whose result's tune the music's
    /// thread plays then, the tune fades out and the terrain's track comes back where it stopped
    /// ([`Cue::Again`], MCL-Q78). Nothing without a track (rock, none asked yet).
    pub fn again(&mut self, t: u32) {
        let Some(name) = self.terrain.and_then(|c| self.rules.music.get(&c)).cloned() else {
            return;
        };
        if !self.heard {
            return;
        }
        self.asks(name.clone());
        self.window = false;
        self.cues.push((t, Cue::Again(name)));
    }

    /// `name` the track asked for last, the music's stream open with it.
    fn asks(&mut self, name: String) {
        self.asked = Some(name);
        self.closed = None;
    }

    /// The puzzle map's window opened at `t` (E24 L8, design-last §9.82: its constructor's end
    /// 0x52C4D9, `effects_stop_all` 0x599D90 with 1): every sample ended (a step's, the ambient
    /// loops), the music faded out, then its own sound `name`. Nothing on another's turn (the
    /// sound manager's +0x84 clear: no sample plays, the turn's tune goes on).
    pub fn puzzle(&mut self, t: u32, name: &str) {
        if !self.heard {
            return;
        }
        self.stop_step(t);
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.sound.take().is_some() {
                self.cues.push((t, Cue::LoopStop { slot: i }));
            }
            slot.distance = FAR;
        }
        self.asked = None;
        self.window = false;
        self.cues.push((t, Cue::Fade));
        self.effect(t, name);
    }

    /// The puzzle map closed at `t` (0x41AA69 to 0x41AAC8): what is left of its sound `name` cut,
    /// the track of the terrain asked for last asked again (it comes back where it faded), and
    /// `around` a middle, with the hero standing by it, the surroundings looked for anew; none
    /// over the view of the world.
    pub fn puzzle_over(&mut self, t: u32, name: &str, around: Option<([i32; 3], Option<Pos>)>) {
        if !self.heard {
            return;
        }
        self.effect_end(t, name);
        self.music(t, self.terrain);
        if let Some((middle, standing)) = around {
            self.ambient(t, middle, true, standing);
        }
    }

    /// Whether the hero of the walk to come flies (E24 M6 T8, R4-5, design-m6 §6.51: the
    /// manager's +0x388 in place of the terrain's, 0x407CCB and 0x481351), until told again.
    pub const fn fly(&mut self, flying: bool) {
        self.flying = flying;
    }

    /// The path's walk starts (0x407D03): the start tile's step sound.
    pub fn walk_start(&mut self, t: u32, hero: Pos) {
        let sound = self.step_sound(hero);
        self.play_step(t, sound);
    }

    /// A step's end (0x48117A to 0x48141B): the walk's `last` stops the step sound; where the
    /// terrain at the view's `middle` differs from the music's, its music and the `hero`'s tile's
    /// step sound, at once at the lifted hero's `frame` 0, else at its wrap; the ambient sounds
    /// around the middle, the slots kept. With the player's option ([`Sound::on_roads`]) the step
    /// sound turns the same way where a road begins or ends on the same terrain.
    pub fn step_end(&mut self, t: u32, middle: [i32; 3], hero: Pos, last: bool, frame: u32) {
        if last {
            self.stop_step(t);
        }
        let terrain = self.tiles.terrain(middle);
        let crossed = terrain != self.terrain;
        if crossed {
            self.terrain = terrain;
            self.music(t, terrain);
        }
        let sound = self.step_sound(hero);
        if crossed || self.turns(sound.as_ref()) {
            if frame == 0 {
                self.stop_step(t);
                self.play_step(t, sound);
            } else {
                self.next = sound;
            }
        }
        self.ambient(t, middle, false, None);
    }

    /// Pass 9 stepped the lifted hero's frame to 0 (0x47FF88): the queued step sound, the one
    /// playing stopped.
    pub fn wrap(&mut self, t: u32) {
        if let Some(sound) = self.next.take() {
            self.stop_step(t);
            self.play_step(t, Some(sound));
        }
    }

    /// `hero_walk_end` (0x47F825): the step sound stopped, none queued.
    pub fn walk_end(&mut self, t: u32) {
        self.stop_step(t);
    }

    /// A hero's step sound on `hero`'s tile: a flying one's its own ([`Sound::fly`]), else the
    /// terrain's, on a road with the player's option the road's there ([`Sound::on_roads`]).
    fn step_sound(&self, hero: Pos) -> Option<String> {
        if self.flying {
            return Some(self.rules.flying.clone());
        }
        let terrain = self.tiles.terrain(at(hero))?;
        let road = self.on_roads && self.tiles.road(at(hero));
        let faster = road.then(|| self.rules.roads.get(&terrain)).flatten();
        faster.or_else(|| self.rules.steps.get(&terrain)).cloned()
    }

    /// Whether the step sound playing (the one queued, if any) turns to `sound` on the same terrain:
    /// a road's begin or end, with the player's option alone ([`Sound::on_roads`]).
    fn turns(&self, sound: Option<&String>) -> bool {
        self.on_roads && self.step.is_some() && self.next.as_ref().or(self.step.as_ref()) != sound
    }

    fn play_step(&mut self, t: u32, sound: Option<String>) {
        let sound = sound.filter(|_| self.heard);
        if let Some(name) = &sound {
            self.cues.push((t, Cue::Step(name.clone())));
        }
        self.step = sound;
    }

    fn stop_step(&mut self, t: u32) {
        if self.step.take().is_some() {
            self.cues.push((t, Cue::StepStop));
        }
        self.next = None;
    }

    /// `music_track_play` of a terrain's track: nothing without one (rock) or when it is the one
    /// asked for last.
    fn music(&mut self, t: u32, terrain: Option<u8>) {
        let Some(name) = terrain.and_then(|c| self.rules.music.get(&c)) else {
            return;
        };
        if self.heard && self.asked.as_ref() != Some(name) {
            let name = name.clone();
            self.asks(name.clone());
            self.window = false;
            self.cues.push((t, Cue::Music(name)));
        }
    }

    /// `ambient_sounds_at` (0x4183D0) around `middle`, the slots restarted with `stop`.
    fn ambient(&mut self, t: u32, middle: [i32; 3], stop: bool, standing: Option<Pos>) {
        // (On another's turn its slots stand empty: 0x4183E0.)
        if !self.heard {
            return;
        }
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.sound.is_some() {
                if stop {
                    slot.sound = None;
                    self.cues.push((t, Cue::LoopStop { slot: i }));
                }
                slot.distance = FAR;
            }
        }
        let [x, y, z] = middle;
        // (At a setting of 0 nothing is looked for: 0x41844D.)
        if x == NO_TILE || !self.audible {
            return;
        }
        self.found = 0;
        for pass in 1..=2 {
            self.visit(t, middle, 0, pass, standing);
            for d in 1..=RINGS {
                let distance = u8::try_from(d).unwrap_or(FAR);
                for i in 0..2 * d {
                    for tile in [
                        [x - d + i, y - d, z],
                        [x + d, y - d + i, z],
                        [x + d - i, y + d, z],
                        [x - d, y + d - i, z],
                    ] {
                        self.visit(t, tile, distance, pass, standing);
                    }
                }
            }
        }
        let (rules, found, bugs, cues) = (&self.rules, self.found, self.bugs, &mut self.cues);
        for (i, slot) in self.slots.iter_mut().enumerate() {
            let Some(sound) = slot.sound else {
                continue;
            };
            if slot.distance > KEPT {
                slot.sound = None;
                cues.push((t, Cue::LoopStop { slot: i }));
            } else if found & bit(sound, bugs) != 0 {
                let volume = rules.volume(slot.distance);
                cues.push((t, Cue::LoopVolume { slot: i, volume }));
            }
        }
    }

    /// `ambient_sound_visit` (0x418C10): a tile at `distance` in `pass` 1 or 2.
    fn visit(&mut self, t: u32, tile: [i32; 3], distance: u8, pass: u8, standing: Option<Pos>) {
        let Some(sound) = self.tiles.sound(tile, standing) else {
            return;
        };
        if let Some(slot) = self.slots.iter_mut().find(|s| s.sound == Some(sound)) {
            if slot.distance > distance {
                slot.distance = distance;
                self.found |= bit(sound, self.bugs);
            }
            return;
        }
        if pass == 1 {
            return;
        }
        // The first slot of the greatest distance above this one.
        let mut taken = None;
        let mut most = distance;
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.distance > most {
                most = slot.distance;
                taken = Some(i);
            }
        }
        let Some((i, slot)) = taken.and_then(|i| self.slots.get_mut(i).map(|s| (i, s))) else {
            return;
        };
        if slot.sound.is_some() {
            self.cues.push((t, Cue::LoopStop { slot: i }));
        }
        *slot = Slot {
            sound: Some(sound),
            distance,
        };
        let name = self
            .rules
            .loops
            .get(usize::from(sound))
            .cloned()
            .unwrap_or_default();
        let volume = self.rules.volume(distance);
        self.cues.push((
            t,
            Cue::Loop {
                slot: i,
                name,
                volume,
            },
        ));
        self.found ^= bit(sound, self.bugs);
    }
}

/// A sound's bit in the found set: its own (the client's: the 70 loops in 128 bits, one past
/// them none), or as the original's `1 << sound` in 32 bits, where x86 takes the shift's count
/// mod 32 and sounds 32 apart share a bit (MCL-Q8: one's XOR clears the other's, which keeps its
/// earlier volume).
fn bit(sound: u8, bugs: Bugs) -> u128 {
    let at = match bugs {
        Bugs::Fixed => u32::from(sound),
        Bugs::Original => u32::from(sound) % 32,
    };
    1u128.checked_shl(at).unwrap_or(0)
}

/// A cue as a line of text (`h3-map-view`'s reports): the millisecond and what it asks (a sound
/// played once by its name alone: its volume is the name's, [`Cue::effect`]).
#[must_use]
pub fn line(t: u32, cue: &Cue) -> String {
    match cue {
        Cue::Music(name) => format!("{t} music {name}"),
        Cue::Again(name) => format!("{t} music-again {name}"),
        Cue::Step(name) => format!("{t} step {name}"),
        Cue::StepStop => format!("{t} step-stop"),
        Cue::Loop { slot, name, volume } => format!("{t} loop {slot} {name} {volume}"),
        Cue::LoopStop { slot } => format!("{t} loop-stop {slot}"),
        Cue::LoopVolume { slot, volume } => format!("{t} loop-volume {slot} {volume}"),
        Cue::Effect { name, .. } => format!("{t} effect {name}"),
        Cue::Fade => format!("{t} fade"),
        Cue::Cover(name) => format!("{t} cover {name}"),
        Cue::CoverEnd => format!("{t} cover-end"),
        Cue::EffectEnd(name) => format!("{t} effect-end {name}"),
        Cue::Volumes { music, effects } => format!("{t} volumes {music} {effects}"),
    }
}

#[cfg(test)]
pub(crate) mod tests;
