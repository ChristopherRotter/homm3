//! The map's asset tables (E24 M1 T2; ADR-0020 points 5 and 6): `clients/map/assets/<id>.toml`,
//! one per rule pack, in the packs' dependency graph. They give the archive entries and the
//! numbers the view draws with: the terrains', rivers' and roads' DEFs by the `.h3m`'s codes and
//! their palette cycles, the map's edge, the unexplored tiles' pieces and their table, the
//! moment's steps (`docs/epics/E24-design.md` §1.3 to §1.6). Identifiers and numbers only
//! (ADR-0009). The format is described in `clients/README.md` ("The map's asset tables"); it is
//! *provisional* until the M1 review (keyed by the map's codes, not by the packs' keys: the
//! static art is the raw map's).
//!
//! [`parse`] reads one file; [`load`] takes an expansion selection (the topmost table's id) and
//! merges it with its dependencies, dependencies first. Unknown sections and fields, unknown or
//! circular dependencies, a code defined twice and a `[map]` in other than exactly one table of
//! the selection are errors.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use core::ops::Range;

use serde::Deserialize;

use crate::art::Layer;
use crate::asks::AskArt;
use crate::clock::ClockArt;
use crate::finds::FindArt;
use crate::levels::LevelArt;
use crate::lists::ListArt;
use crate::minimap::MinimapArt;
use crate::record::{RecordArt, Records};
use crate::sound::{SoundArt, SoundRules};
use crate::status::StatusArt;
use crate::turn::TurnArt;

/// One table file as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableFile {
    /// The table's id and dependencies.
    pub table: Header,
    /// The view's own art and numbers (one table of a selection holds them).
    #[serde(default)]
    pub map: Option<ViewArt>,
    /// The terrains, by code (0 dirt … 9 rock).
    #[serde(default)]
    pub terrain: Vec<LayerArt>,
    /// The rivers, by code (1 clear … 4 lava; 0 is none).
    #[serde(default)]
    pub river: Vec<LayerArt>,
    /// The roads, by code (1 dirt … 3 cobblestone; 0 is none).
    #[serde(default)]
    pub road: Vec<LayerArt>,
}

/// A table's id (its pack's) and the tables it builds on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    /// The table's id: its pack's.
    pub id: String,
    /// The ids of the tables it depends on (its pack's dependencies).
    pub depends: Vec<String>,
}

/// The view's own art and numbers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewArt {
    /// The map's edge, drawn on the view's tiles off the map (`edg.def`, design §1.4).
    pub edge: String,
    /// The path's arrows and their shadows (`adag.def`, the manager's +0xB0): a tile's arrow a
    /// draws frame a − 1, 1 to 25 green, 26 to 50 red (passes 6 and 8; E24 M1 T5b2, design
    /// §2.2, §2.10).
    pub path: String,
    /// How far below its tile a road's picture is drawn (16: its lower half reaches into the
    /// tile below, design §1.3).
    pub road_offset: i32,
    /// The palette cycles' step (200 ms: the tick 0x4ED490 on the map, design §1.6).
    pub cycle_ms: u32,
    /// The objects' frame step (180 ms: the manager's +0x100, design §1.6).
    pub frame_ms: u32,
    /// The tiles a scroll step moves the view at the scroll speeds 0 to 2 (1, 2, 3:
    /// `scroll_steps` 0x63A66C; E24 M2 T2, design §3.4).
    pub scroll_steps: Vec<i32>,
    /// The edge scroll's time from the last step, or the pointer's arrival, to the next (70 ms:
    /// `edge_scroll` 0x419820).
    pub scroll_ms: u32,
    /// The mouse poll's (33 ms: `mouse_poll` 0x50D680, its next time moved on by at least this):
    /// the cursor is drawn where the poll last read the mouse (E17 design §9.10).
    pub poll_ms: u32,
    /// The unexplored tiles' pieces (design §1.5).
    pub shroud: Shroud,
    /// The heroes' and boats' pictures (E24 M1 T5a; design §2.3, §2.8).
    pub heroes: HeroArt,
    /// The owned objects' colours (E24 M1 T5b1; design §2.9).
    pub owners: OwnerArt,
    /// The towns' pictures by their buildings (E24 M1 T5b1; design §2.9).
    pub towns: TownArt,
    /// The hero's walk (E24 M2 T3a; design §3.5).
    pub walk: WalkArt,
    /// What a tile records of its objects (E24 M2 T5, M3 T3a; [`crate::record`]).
    pub records: RecordArt,
    /// The minimap (E24 M3 T3a; design §4.4).
    pub minimap: MinimapArt,
    /// The hero and town lists (E24 M3 T4a; design §4.5).
    pub lists: ListArt,
    /// The status window (E24 M3 T5b1; design §4.8).
    pub status: StatusArt,
    /// The turn's change (E24 M4 T1a; design §5.1).
    pub turn: TurnArt,
    /// The finds told: the pictures' DEFs, the Learning Stone's experience (E24 M4 T2a2; design
    /// §5.3).
    pub finds: FindArt,
    /// The questions' numbers: the creatures' levels, a new game's dwelling guards, the Tree of
    /// Knowledge's prices, the Warrior's Tomb's morale (E24 M4 T2b2 part A1; design §5.4), a
    /// Cartographer's price and reveals, a visited monster's DEF (part A2): none, and no dwelling,
    /// Tree or Cartographer asks (*provisional*).
    #[serde(default)]
    pub asks: AskArt,
    /// A level-up's numbers: the experience each level starts at, the dialog's sound (E24 M4
    /// T2c; design §5.5): none, and no level is ever reached (*provisional*).
    #[serde(default)]
    pub level_up: LevelArt,
    /// A spell cast on the map (E24 M4 T2d3; design §5.8, *provisional*): Summon Boat's dissolves
    /// and sound. None: their steps take 1 ms over an empty box, with no sound.
    #[serde(default)]
    pub cast: CastArt,
    /// The map's sounds (E24 M2 T5; design §3.11): none, and the map plays none.
    #[serde(default)]
    pub sound: Option<SoundArt>,
    /// A timed turn's clock (E24 M5 T5 part five; design §5.32): the warnings' tick, a chat
    /// line's life, the chat's entries, the warning's sound and a box's deadline. None: a tick
    /// every millisecond, lines living for ever, no sound, no deadline (*provisional*).
    #[serde(default)]
    pub clock: ClockArt,
}

/// A spell cast on the map (E24 M4 T2d3; design §5.8, *provisional*, `summon_boat_cast` 0x41C8A0):
/// the time of each of a dissolve's eight steps, the box dissolved about a boat's tile, the clip it
/// is cut to, the view's tiles the boat's old tile must lie in for its box to dissolve, and Summon
/// Boat's sound; since E24 M6 T5d2b1 (design-m6 §6.25) the rectangle a relocation dissolves and
/// Town Portal's sound.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastArt {
    /// A dissolve's step, ms (`screen_dissolve` 0x602DC0 with −1: 33, 0x602E74).
    pub dissolve_ms: u32,
    /// The box about a boat's tile, in tiles from it: left, top, right, bottom (−1, −1, 3, 2:
    /// the pixels ((dx − 1) · 32, (dy − 1) · 32) to ((dx + 3) · 32, (dy + 2) · 32), dx and dy the
    /// tile's from the view's corner, both ends inclusive).
    pub boat_box: [i32; 4],
    /// The clip the box is cut to (`view_clip` 0x691250: (8, 8) to (615, 551), both ends
    /// inclusive).
    pub clip: [i32; 4],
    /// The view's columns and rows a boat's old tile must lie in, from the corner (19 × 17).
    pub view: [i32; 2],
    /// Summon Boat's sound (the spell table's +0x4: `SUMMBOAT`), played as its boat's box starts
    /// to dissolve.
    pub summon_boat: String,
    /// Fly's sound (`FLYSPELL`; E24 M6 T5d1, design-m6 §6.23), played as it is cast; none: none.
    #[serde(default)]
    pub fly: String,
    /// Water Walk's sound (`WATRWALK`; E24 M6 T5d1), played as it is cast; none: none.
    #[serde(default)]
    pub water_walk: String,
    /// The view's rectangle a relocation dissolves (`hero_relocate` 0x41D930's `screen_save_rect`
    /// and `screen_dissolve` with −1; E24 M6 T5d2b1, design-m6 §6.25): left, top, width, height
    /// (8, 8, 592, 544).
    pub relocate: [i32; 4],
    /// Town Portal's sound (the spell table's +0x4: `TELPTOUT`; E24 M6 T5d2b1), played as its
    /// landing starts; none: none.
    #[serde(default)]
    pub town_portal: String,
    /// Dimension Door's sound (the spell table's +0x4: `TELPTOUT` too; E24 M6 T5e, design-m6
    /// §6.27), played as its landing starts; none: none.
    #[serde(default)]
    pub dimension_door: String,
    /// Scuttle Boat's sound (`SCUTBOAT`; E24 M6 T5e), played as its boat's box starts to
    /// dissolve; none: none.
    #[serde(default)]
    pub scuttle_boat: String,
    /// Visions' sound (the spell table's +0x4: `VISIONS`; E24 M6 T5f1, design-m6 §6.29), played
    /// as it is cast, before its box; none: none.
    #[serde(default)]
    pub visions: String,
    /// Disguise's sound (`DISGUISE`; E24 M6 T5f1), played as it is cast; none: none.
    #[serde(default)]
    pub disguise: String,
    /// View Earth's and View Air's sound (`adventure_spell` 0x41C5D4, 0x41C685: `view.wav`; E24 M6
    /// T6g, design-m6 §6.46), played as the view of the world opens; none: none.
    #[serde(default)]
    pub view_world: String,
    /// The adventure cursor's frame over a tile Dimension Door's target dialog takes
    /// (`door_target_proc` 0x491900: `mouse_set_cursor` with 0x29 and type 1; E24 M6 T5e).
    #[serde(default)]
    pub door_cursor: u32,
    /// The adventure cursor's frame over an empty boat Scuttle Boat's target dialog takes
    /// (`scuttle_target_proc` 0x491D00: 0x2A; E24 M6 T5e).
    #[serde(default)]
    pub scuttle_cursor: u32,
}

/// The hero's walk (E24 M2 T3a; design §3.5, `hero_walk_animation` 0x480380): the group a step
/// draws, the frames' time and the pixels each frame slides the view by, at each hero speed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WalkArt {
    /// The walking group by the step's direction, 0 north to 7 north-west (the switch 0x4805BC;
    /// mirrored above 4 as the standing groups, [`HeroArt::groups`]).
    pub groups: Vec<u32>,
    /// The frames a walking group steps through (pass 9's +0x200 mod 8, 0x47FF74): one a frame
    /// drawn, carried from step to step.
    pub frames: u32,
    /// A frame's time at the hero speeds 1 to 3 (`walk_frame_times` 0x63D6DC: 50 ms).
    pub frame_ms: u32,
    /// The pixels each frame of a step slides the view by, at the hero speeds 1 to 4
    /// (`walk_frame_pixels` 0x63D6C8: a tile in 32 / that many frames; speed 2's middle frame 12,
    /// 0x480509): none at speed 4, one draw at the step's end place without a wait (0x480483).
    pub pixels: Vec<Vec<i32>>,
    /// A path's arrow on a tile it passes (`path_arrow_frames` 0x6782AC, read whole at E24 M4
    /// T4a1; design §5.12): 64, by the step into the tile's direction plus 8 × the step out's
    /// (0 north to 7 north-west), the arrow the number plus 2 (`crate::timeline::arrows`).
    pub arrows: Vec<u8>,
}

impl WalkArt {
    /// The groups a step draws, from the lowest to one past the highest (5 to 10); none without
    /// a group.
    #[must_use]
    pub fn drawn_groups(&self) -> Range<u32> {
        let low = self.groups.iter().min().copied().unwrap_or(0);
        low..self.groups.iter().max().map_or(0, |g| g + 1)
    }
}

/// The owned objects' colours (E24 M1 T5b1; design §2.9): the bodies of a few classes draw their
/// flag pixels (the runs of index 5) in an entry of a palette by the owner (passes 4 and 7,
/// tile_object_owner 0x40FD20); every other class's are skipped.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerArt {
    /// The palette (`game.pal`, as game_palette16 holds it: 0x4EE430).
    pub palette: String,
    /// The entry of an object without an owner (63); a colour's is the next but the colour (64
    /// Red … 71 Pink).
    pub neutral: u8,
    /// The classes whose flag pixels take the owner's colour (the view passes' jump tables:
    /// 0x41153C, 0x412470's), with the map's classes the game loads as one of them
    /// (object_class_values 0x63A6E4: 219 as 33, 220 as 53).
    pub classes: Vec<u32>,
}

impl OwnerArt {
    /// The palette entry a body of `class` with `owner` (a colour, `None` for no owner) draws its
    /// flag pixels in, `None` when its class's are skipped.
    #[must_use]
    pub fn entry(&self, class: u32, owner: Option<u8>) -> Option<u8> {
        self.classes.contains(&class).then(|| self.colour(owner))
    }

    /// The palette entry of `owner`'s colour (a colour, `None` for none): the neutral entry, a
    /// colour's the next but the colour (the minimap's too, E24 M3 T3a).
    #[must_use]
    pub fn colour(&self, owner: Option<u8>) -> u8 {
        self.neutral
            .saturating_add(owner.map_or(0, |c| c.saturating_add(1)))
    }
}

/// A town's picture by its buildings and faction (E24 M1 T5b1; design §2.9): a new game gives
/// every town the picture of its faction in one of three lists (object_template_redraw 0x4C9990,
/// from the towns' setup 0x4CAA70), each by faction (0 Castle … 8 Conflux).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownArt {
    /// A town without a Fort, Citadel or Castle (0x677A0C).
    pub village: Vec<String>,
    /// A town with a Fort, a Citadel or a Castle but no Capitol (0x677A30).
    pub fort: Vec<String>,
    /// A town with a Capitol (0x677A54).
    pub capitol: Vec<String>,
}

/// The towns' factions.
pub const FACTIONS: usize = 9;

impl TownArt {
    /// Every DEF it names with what it is, in its lists' order.
    #[must_use]
    pub fn defs(&self) -> Vec<(String, String)> {
        [
            ("village", &self.village),
            ("fort", &self.fort),
            ("capitol", &self.capitol),
        ]
        .into_iter()
        .flat_map(|(word, list)| {
            list.iter()
                .enumerate()
                .map(move |(i, name)| (name.clone(), format!("town {word} {i}")))
        })
        .collect()
    }

    /// The picture of a town of `faction` with `built` (its buildings by the game's ids, bit `i`
    /// building `i`: 7 Fort, 8 Citadel, 9 Castle, 13 Capitol), if the faction has one.
    #[must_use]
    pub fn picture(&self, faction: u32, built: u64) -> Option<&str> {
        let has = |id: u32| built >> id & 1 == 1;
        let list = if has(CAPITOL) {
            &self.capitol
        } else if has(FORT) || has(CITADEL) || has(CASTLE) {
            &self.fort
        } else {
            &self.village
        };
        list.get(usize::try_from(faction).unwrap_or(usize::MAX))
            .map(String::as_str)
    }
}

/// The game's ids of the buildings a town's picture depends on (`building_bits` 0x66CD98).
pub const FORT: u32 = 7;
/// The Citadel.
pub const CITADEL: u32 = 8;
/// The Castle.
pub const CASTLE: u32 = 9;
/// The Town Hall (E24 M3 T6b2: a hall of the kingdom's window, which tests the Capitol, the City
/// Hall and the Town Hall in that order, 0x452C2E).
pub const TOWN_HALL: u32 = 11;
/// The City Hall.
pub const CITY_HALL: u32 = 12;
/// The Capitol.
pub const CAPITOL: u32 = 13;

/// The heroes' and boats' pictures (E24 M1 T5a; design §2.3, §2.8): the adventure manager's DEFs
/// by their name tables, and the group each facing draws in all of them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroArt {
    /// A hero's map DEF by its class, 0–17 (hero_map_def_names 0x65F5A8).
    pub classes: Vec<String>,
    /// A hero's flag by its owner's colour, 0–7 (hero_flag_def_names 0x65F5F0).
    pub flags: Vec<String>,
    /// A boat by its type, 0–2 (boat_def_names 0x65F670).
    pub boats: Vec<String>,
    /// A boat's waves by its type (boat_wave_def_names 0x65F67C).
    pub waves: Vec<String>,
    /// A boat's flag by its type × 8 + its colour (boat_flag_def_names 0x65F610).
    pub boat_flags: Vec<String>,
    /// The group a facing (0–7) draws (hero_map_group 0x4D9110, boat_map_group 0x4D9160); the
    /// pictures are mirrored above facing 4.
    pub groups: Vec<u32>,
}

/// The hero classes (the map DEFs of [`HeroArt::classes`]).
pub const HERO_CLASSES: usize = 18;
/// The players' colours.
pub const COLOURS: usize = 8;
/// The boats' types.
pub const BOAT_TYPES: usize = 3;
/// The facings.
pub const FACINGS: usize = 8;

impl HeroArt {
    /// Every DEF it names with what it is, in its lists' order.
    #[must_use]
    pub fn defs(&self) -> Vec<(String, String)> {
        let lists = [
            ("hero", &self.classes),
            ("hero flag", &self.flags),
            ("boat", &self.boats),
            ("waves", &self.waves),
            ("boat flag", &self.boat_flags),
        ];
        lists
            .into_iter()
            .flat_map(|(word, list)| {
                list.iter()
                    .enumerate()
                    .map(move |(i, name)| (name.clone(), format!("{word} {i}")))
            })
            .collect()
    }

    /// The groups the facings draw: one past the highest.
    #[must_use]
    pub fn drawn_groups(&self) -> u32 {
        self.groups.iter().max().map_or(0, |g| g + 1)
    }
}

/// The unexplored tiles' pieces (design §1.5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shroud {
    /// A tile with no explored neighbour: frame ((85 x xor 85 y) div 64) and 3 (`tshrc.def`).
    pub full: String,
    /// A tile beside an explored one: the frame its mask's piece gives (`tshre.def`).
    pub edge: String,
    /// The piece of each mask (the table 0x65F694, 256 entries: a bit per unexplored neighbour,
    /// 1 north, 2 east, 4 south, 8 west, 0x10 north-east, 0x20 south-east, 0x40 south-west, 0x80
    /// north-west): v ≥ 100 is mirrored left to right and v − 100; v of 1 or 5 on an odd x takes
    /// v + 1, v of 3 on an odd y takes 4; the frame is v − 1.
    pub pieces: Vec<u8>,
}

/// The mask of a tile none of whose neighbours is explored (the original's table gives it 0, the
/// full piece; the only mask it gives 0).
pub const ALL_HIDDEN: u8 = 0xFF;

/// Which piece covers an unexplored tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShroudPiece {
    /// The full piece's frame.
    Full(u8),
    /// The edge piece's frame, mirrored left to right or not.
    Edge {
        /// The frame.
        frame: u8,
        /// Mirrored left to right.
        mirror: bool,
    },
    /// The mask's entry gives no frame (100: mirrored, frame −1; none in the original's table).
    None,
}

impl Shroud {
    /// The piece of the unexplored tile (x, y) whose unexplored neighbours make `mask` (0x40F8C0,
    /// 0x412220; design §1.5): the mask's entry, 0 the full piece (0x41237F: the pass draws
    /// `full` when 0x40F8C0 gives 0; E24 M1 T6b, the reviewer's R1-2).
    #[must_use]
    pub fn piece(&self, mask: u8, x: u8, y: u8) -> ShroudPiece {
        let entry = self.pieces.get(usize::from(mask)).copied().unwrap_or(0);
        if entry == 0 {
            let (x, y) = (u32::from(x) * 85, u32::from(y) * 85);
            return ShroudPiece::Full(u8::try_from(((x ^ y) / 64) & 3).unwrap_or(0));
        }
        let (base, mirror) = if entry >= 100 {
            (entry - 100, true)
        } else {
            (entry, false)
        };
        let base = match base {
            1 | 5 if x % 2 == 1 => base + 1,
            3 if y % 2 == 1 => 4,
            _ => base,
        };
        base.checked_sub(1)
            .map_or(ShroudPiece::None, |frame| ShroudPiece::Edge {
                frame,
                mirror,
            })
    }

    /// The frames the edge piece's DEF needs: one past the highest frame any mask gives, on an
    /// even or odd x and y.
    #[must_use]
    pub fn edge_frames(&self) -> usize {
        (0..ALL_HIDDEN)
            .flat_map(|mask| [(0, 0), (1, 0), (0, 1)].map(|(x, y)| self.piece(mask, x, y)))
            .filter_map(|p| match p {
                ShroudPiece::Edge { frame, .. } => Some(usize::from(frame) + 1),
                ShroudPiece::Full(_) | ShroudPiece::None => None,
            })
            .max()
            .unwrap_or(0)
    }
}

/// The frames of the full piece's DEF the view draws (0–3).
pub const FULL_FRAMES: usize = 4;

/// The resources' picture's frames a find draws (E24 M4 T6, R6-2: the resources' types 0 to 6,
/// the frame the type).
const RESOURCE_FRAMES: usize = 7;

/// The luck's and the morale's pictures' frames (frames 4, 3 and 2).
const BONUS_FRAMES: usize = 5;

/// The primary skills' picture's frames (the skills 0 to 3, the experience 4, the spell points
/// 5).
const SKILL_FRAMES: usize = 6;

/// Type 36's gold picture's frames (frame 6).
const GOLD_FRAMES: usize = 7;
/// The frames of the edge's DEF the view draws (0–15 further out, 16–19 the corners, 20–35 the
/// edges; design §1.4).
pub const EDGE_FRAMES: usize = 36;
/// The frames of the path's DEF a tile's arrow can name (arrows 1–50; design §2.10).
pub const PATH_FRAMES: usize = 50;
/// The entries of the shroud's table (one per mask).
pub const MASKS: usize = 256;
/// The scroll speeds (the options dialog's three, `option_scroll_speed` 0x69878C 0 to 2).
pub const SCROLL_SPEEDS: usize = 3;
/// The hero speeds (the options dialog's four, `option_walk_speed` 0x69875C 1 to 4).
pub const HERO_SPEEDS: usize = 4;

/// A terrain's, river's or road's art.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerArt {
    /// The `.h3m`'s code.
    pub code: u8,
    /// The DEF: group 0's frame number *picture* is a tile's (design §1.3).
    pub def: String,
    /// The ranges of the DEF's palette the tick rotates by one each step, first and last entry
    /// (each entry takes its lower neighbour's colour, the first the last's; design §1.6).
    #[serde(default)]
    pub cycles: Vec<[u8; 2]>,
    /// A terrain's music: the track's name (`mp3/<name>.mp3`; E24 M2 T5, `terrain_music_tracks`
    /// 0x678330), none where the music goes on (rock).
    #[serde(default)]
    pub music: Option<String>,
    /// A terrain's step sound (`horse00.wav` …, the manager's +0x360; E24 M2 T5).
    #[serde(default)]
    pub step: Option<String>,
    /// A terrain's step sound on a road (`horse20.wav` …; E24 L11, MCL-Q11 (c)): the player's
    /// option's alone ([`crate::sound::Sound::on_roads`]), the original loads none of them. None on
    /// water.
    #[serde(default)]
    pub road_step: Option<String>,
}

/// A selection's tables, merged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tables {
    /// The tables loaded, dependencies first.
    pub order: Vec<String>,
    /// The view's own art.
    pub map: ViewArt,
    /// The terrains, by code.
    pub terrains: BTreeMap<u8, LayerArt>,
    /// The rivers, by code.
    pub rivers: BTreeMap<u8, LayerArt>,
    /// The roads, by code.
    pub roads: BTreeMap<u8, LayerArt>,
    /// What a tile records of its objects, resolved (E24 M3 T3a).
    pub records: Records,
    /// The map's sounds resolved (E24 M2 T5), if the tables give them.
    pub sound: Option<SoundRules>,
    /// The texts the panels show (E24 M3 T5a, *provisional*): the string catalogue's packs by
    /// priority, none from the committed tables (a key no pack has shows as itself); the binary
    /// adds the original's from the user's text tables and executable.
    pub texts: h3_ui::text::Catalogue,
}

/// A DEF the tables name, the frames of its group 0 the view draws and the groups it draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefNeed {
    /// The entry's name, as written.
    pub name: String,
    /// What it is (`terrain 8`, `edge`, …).
    pub what: String,
    /// The layer and code it draws, for the terrains, rivers and roads (whose frames a map's
    /// pictures decide).
    pub layer: Option<(Layer, u8)>,
    /// The frames group 0 must hold at least.
    pub frames: usize,
    /// The groups the view draws (ids 0 to this, exclusive; 1 but the heroes' and boats'), each
    /// with group 0's frames at least: a hero's picture is its facing's group at a frame counted
    /// by group 0's frames (design §2.8).
    pub groups: u32,
    /// The walking groups the view draws (the heroes' and boats': 5 to 10, exclusive; E24 M2
    /// T3b), each with `walk_frames` frames at least: a step draws its group's frames 0 to the
    /// walk's frames less one, whatever group 0 holds (design §3.8). Empty for the rest.
    pub walking: Range<u32>,
    /// The frames each walking group holds at least.
    pub walk_frames: usize,
}

impl Tables {
    /// The layer's art by code.
    #[must_use]
    pub fn layer(&self, layer: Layer) -> &BTreeMap<u8, LayerArt> {
        match layer {
            Layer::Terrain => &self.terrains,
            Layer::River => &self.rivers,
            Layer::Road => &self.roads,
        }
    }

    /// Every DEF the tables name with the frames the view draws of it: the layers' at least one
    /// (a map's pictures decide the rest), the edge's, the shroud's pieces', the path's arrows.
    #[must_use]
    pub fn defs(&self) -> Vec<DefNeed> {
        let mut needs = Vec::new();
        for (layer, word) in [
            (Layer::Terrain, "terrain"),
            (Layer::River, "river"),
            (Layer::Road, "road"),
        ] {
            for (code, art) in self.layer(layer) {
                needs.push(DefNeed {
                    name: art.def.clone(),
                    what: format!("{word} {code}"),
                    layer: Some((layer, *code)),
                    frames: 1,
                    groups: 1,
                    walking: 0..0,
                    walk_frames: 0,
                });
            }
        }
        let map = &self.map;
        for (name, what, frames) in [
            (&map.edge, "edge", EDGE_FRAMES),
            (&map.shroud.full, "full shroud", FULL_FRAMES),
            (&map.shroud.edge, "edge shroud", map.shroud.edge_frames()),
            (&map.path, "path", PATH_FRAMES),
            (&map.minimap.radar, "minimap box", map.minimap.frames()),
        ] {
            needs.push(DefNeed {
                name: name.clone(),
                what: what.to_string(),
                layer: None,
                frames,
                groups: 1,
                walking: 0..0,
                walk_frames: 0,
            });
        }
        // The facings' standing groups, and a step's walking ones (E24 M2 T3b): the lifted hero
        // draws a walking group's frames 0 to the walk's frames less one, its flag too.
        let walk_frames = usize::try_from(map.walk.frames).unwrap_or(usize::MAX);
        for (name, what) in map.heroes.defs() {
            needs.push(DefNeed {
                name,
                what,
                layer: None,
                frames: 1,
                groups: map.heroes.drawn_groups(),
                walking: map.walk.drawn_groups(),
                walk_frames,
            });
        }
        for (name, what) in map.towns.defs() {
            needs.push(DefNeed {
                name,
                what,
                layer: None,
                frames: 1,
                groups: 1,
                walking: 0..0,
                walk_frames: 0,
            });
        }
        // The finds' pictures (E24 M4 T2a2, design §5.3: `message_box_picture` 0x4F4EB0 by the
        // picture's type) and a monster's while a hero visits it (T2b2), with the frames those
        // types draw (E24 M4 T6, the reviewer's R6-2): a resource's type 0 to 6 its frame (types
        // 7, 18 and 19 read as its frame too, past `resour82.def`'s seven: never met, MCL-Q56);
        // an artifact's its own (those the tables name); a crest the colour; luck and morale 4,
        // 3, 2; the primary skills 0 to 3, the experience 4, the spell points 5; type 36's gold
        // frame 6; a spell's, a secondary skill's, a creature's portrait and its attack by the
        // game's own numbers, which the tables do not hold (the asks' `levels` holds the war
        // machines and the numbers no creature has too): one at least.
        let finds = &map.finds;
        let artifacts = finds
            .artifact_skills
            .iter()
            .filter_map(|row| usize::try_from(row[0]).ok())
            .max()
            .map_or(1, |last| last + 1);
        for (name, what, frames) in [
            (&finds.resources, "find resources", RESOURCE_FRAMES),
            (&finds.artifacts, "find artifacts", artifacts),
            (&finds.spells, "find spells", 1),
            (&finds.crests, "find crests", COLOURS),
            (&finds.luck, "find luck", BONUS_FRAMES),
            (&finds.morale, "find morale", BONUS_FRAMES),
            (&finds.skills, "find skills", SKILL_FRAMES),
            (&finds.secondary, "find secondary", 1),
            (&finds.creatures, "find creatures", 1),
            (&finds.gold, "find gold", GOLD_FRAMES),
            (&map.asks.attacking, "attacking", 1),
        ]
        .into_iter()
        .filter(|(name, ..)| !name.is_empty())
        {
            needs.push(DefNeed {
                name: name.clone(),
                what: what.to_string(),
                layer: None,
                frames,
                groups: 1,
                walking: 0..0,
                walk_frames: 0,
            });
        }
        needs
    }

    /// Every archive entry name the tables mention, upper-cased, each once.
    #[must_use]
    pub fn names(&self) -> BTreeSet<String> {
        self.defs()
            .into_iter()
            .map(|n| n.name.to_ascii_uppercase())
            .collect()
    }

    /// Every sound archive entry the tables name (E24 M2 T5: the ambient loops, the step sounds),
    /// as the archives hold them: the stem, upper-cased, each once.
    #[must_use]
    pub fn sounds(&self) -> BTreeSet<String> {
        self.sound
            .iter()
            .flat_map(|rules| [rules.wavs(), rules.road_wavs()].concat())
            .map(|n| {
                let upper = n.to_ascii_uppercase();
                upper.strip_suffix(".WAV").unwrap_or(&upper).to_string()
            })
            .collect()
    }

    /// Every music track the tables name (`mp3/<name>.mp3`), each once: the terrains' and (E24
    /// M4 T6, the reviewer's R6-2) a computer player's turn's (`[map.turn] computer`), none
    /// without the map's sounds.
    #[must_use]
    pub fn tracks(&self) -> BTreeSet<String> {
        self.sound
            .iter()
            .flat_map(|s| s.music.values().cloned())
            .chain(
                self.sound
                    .iter()
                    .flat_map(|_| self.map.turn.computer.iter().cloned()),
            )
            .collect()
    }
}

/// Why tables do not load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    /// A file is not valid TOML or not in the format (the parser's message).
    Syntax(String),
    /// Two files have the same id.
    DuplicateTable(String),
    /// The selection or a dependency names no file.
    UnknownTable(String),
    /// The dependencies go round through this table.
    Cycle(String),
    /// No table of the selection holds `[map]`, or several do.
    Map(usize),
    /// A layer's code is defined twice (`river 2`).
    DuplicateCode(String),
    /// An entry breaks a rule: what it is and the rule.
    Entry(String, String),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(m) => write!(f, "not a table: {m}"),
            Self::DuplicateTable(id) => write!(f, "two tables have the id `{id}`"),
            Self::UnknownTable(id) => write!(f, "no table has the id `{id}`"),
            Self::Cycle(id) => write!(f, "the dependencies go round through `{id}`"),
            Self::Map(n) => write!(f, "{n} tables of the selection hold [map], not one"),
            Self::DuplicateCode(what) => write!(f, "`{what}` is defined twice"),
            Self::Entry(what, rule) => write!(f, "`{what}`: {rule}"),
        }
    }
}

/// Parses one table file.
///
/// # Errors
/// [`TableError::Syntax`]: not TOML, an unknown section or field, a missing or mistyped one.
pub fn parse(text: &str) -> Result<TableFile, TableError> {
    toml::from_str(text).map_err(|e| TableError::Syntax(e.to_string()))
}

/// Loads the selection `top` (a table id) and its dependencies from `files` into one [`Tables`].
///
/// # Errors
/// [`TableError`]: two files with one id, an unknown or circular dependency, `[map]` in no table
/// of the selection or in several, a code defined twice, a river or road of code 0, a name
/// without its extension, a cycle's range backwards, a shroud table not of 256 entries, a
/// heroes' or boats' list of another length than its classes, colours, types or facings.
pub fn load(files: &[TableFile], top: &str) -> Result<Tables, TableError> {
    let mut by_id = BTreeMap::new();
    for file in files {
        if by_id.insert(file.table.id.as_str(), file).is_some() {
            return Err(TableError::DuplicateTable(file.table.id.clone()));
        }
    }
    let mut order = Vec::new();
    visit(&by_id, top, &mut Vec::new(), &mut order)?;
    let selected: Vec<&TableFile> = order
        .iter()
        .filter_map(|id| by_id.get(id))
        .copied()
        .collect();
    let maps: Vec<&ViewArt> = selected.iter().filter_map(|f| f.map.as_ref()).collect();
    let [map] = maps[..] else {
        return Err(TableError::Map(maps.len()));
    };
    name("edge", &map.edge, ".DEF")?;
    name("full shroud", &map.shroud.full, ".DEF")?;
    name("edge shroud", &map.shroud.edge, ".DEF")?;
    name("path", &map.path, ".DEF")?;
    heroes(&map.heroes)?;
    owners_and_towns(map)?;
    if map.scroll_steps.len() != SCROLL_SPEEDS || map.scroll_steps.iter().any(|&s| s < 1) {
        return Err(entry(
            "scroll_steps",
            &format!("one step of at least a tile per scroll speed ({SCROLL_SPEEDS})"),
        ));
    }
    if map.poll_ms == 0 {
        return Err(entry("poll_ms", "a poll every 0 ms"));
    }
    walk(&map.walk)?;
    map.minimap
        .check()
        .map_err(|rule| entry("minimap", &rule))?;
    map.lists.check().map_err(|rule| entry("lists", &rule))?;
    map.status.check().map_err(|rule| entry("status", &rule))?;
    if map.shroud.pieces.len() != MASKS {
        return Err(entry(
            "shroud",
            &format!(
                "{} pieces, not one per mask ({MASKS})",
                map.shroud.pieces.len()
            ),
        ));
    }
    let mut tables = Tables {
        order: order.iter().map(|id| (*id).to_string()).collect(),
        map: map.clone(),
        terrains: BTreeMap::new(),
        rivers: BTreeMap::new(),
        roads: BTreeMap::new(),
        records: Records::new(&map.records),
        sound: None,
        texts: h3_ui::text::Catalogue::default(),
    };
    for file in selected {
        // `cycle`: whether the scene cycles the layer's palettes (the terrains' and the rivers',
        // design §1.6); a road's cycles would be ignored (E24 M1 T6b, the reviewer's R1-10).
        for (word, list, into, zero, cycle) in [
            ("terrain", &file.terrain, &mut tables.terrains, true, true),
            ("river", &file.river, &mut tables.rivers, false, true),
            ("road", &file.road, &mut tables.roads, false, false),
        ] {
            for art in list {
                let what = format!("{word} {}", art.code);
                if art.code == 0 && !zero {
                    return Err(entry(&what, "code 0 is none"));
                }
                name(&what, &art.def, ".DEF")?;
                if !cycle && !art.cycles.is_empty() {
                    return Err(entry(&what, "a road's palette does not cycle"));
                }
                if art.cycles.iter().any(|[first, last]| first > last) {
                    return Err(entry(&what, "a cycle's first entry is after its last"));
                }
                if !zero && (art.music.is_some() || art.step.is_some() || art.road_step.is_some())
                {
                    return Err(entry(&what, "only a terrain has music and a step sound"));
                }
                if into.insert(art.code, art.clone()).is_some() {
                    return Err(TableError::DuplicateCode(what));
                }
            }
        }
    }
    if let Some(sound) = &map.sound {
        let music = tables
            .terrains
            .iter()
            .filter_map(|(code, t)| t.music.clone().map(|m| (*code, m)))
            .collect();
        let steps = tables
            .terrains
            .iter()
            .filter_map(|(code, t)| t.step.clone().map(|m| (*code, m)))
            .collect();
        let roads = tables
            .terrains
            .iter()
            .filter_map(|(code, t)| t.road_step.clone().map(|m| (*code, m)))
            .collect();
        let mut rules = SoundRules::new(sound, tables.records.clone(), music, steps)
            .and_then(|rules| rules.with_roads(roads))
            .map_err(|rule| entry("sound", &rule))?;
        // The sounds played once (E24 M3 T5b2): the day's status window's; since E24 M4 T1a the
        // week's and the month's message's.
        rules.effects.push(map.status.date.sound.clone());
        rules
            .effects
            .extend([map.turn.week.clone(), map.turn.month.clone()]);
        // A hot seat's hand-over's (E24 M5 T5, design §5.31); a timed turn's warning's (part
        // five, §5.32), when the tables name it.
        rules.effects.push(map.turn.cover.clone());
        if !map.clock.sound.is_empty() {
            rules.effects.push(map.clock.sound.clone());
        }
        // The chat's lines' (E24 M8 T5b2c4b, design-m8 §8.30), when the tables name them.
        for sound in [&map.clock.chat, &map.clock.system, &map.clock.exit] {
            if !sound.is_empty() {
                rules.effects.push(sound.clone());
            }
        }
        // A level-up's dialog's (E24 M4 T2c), when the tables name it.
        if !map.level_up.sound.is_empty() {
            rules.effects.push(map.level_up.sound.clone());
        }
        // Summon Boat's (E24 M4 T2d3), when the tables name it.
        if !map.cast.summon_boat.is_empty() {
            rules.effects.push(map.cast.summon_boat.clone());
        }
        // Fly's and Water Walk's (E24 M6 T5d1), since E24 M6 T5d2b1 Town Portal's, since E24 M6
        // T5e Dimension Door's and Scuttle Boat's, since E24 M6 T5f1 Visions' and Disguise's,
        // when the tables name them.
        for sound in [
            &map.cast.fly,
            &map.cast.water_walk,
            &map.cast.town_portal,
            &map.cast.dimension_door,
            &map.cast.scuttle_boat,
            &map.cast.visions,
            &map.cast.disguise,
        ] {
            // Dimension Door's is Town Portal's (E24 M6 T5e): once.
            if !sound.is_empty() && !rules.effects.contains(sound) {
                rules.effects.push(sound.clone());
            }
        }
        // An object taken's (E24 M4 T4a, the inbox's of T2d3): the pickups' and a monster's
        // removal's, which the window decoded none of (`Loop::take` cues them).
        rules.effects.extend(map.finds.pickups.iter().cloned());
        if !map.finds.killfade.is_empty() {
            rules.effects.push(map.finds.killfade.clone());
        }
        // A human's visit's (E24 M5 T9b, design §5.42: `visit_sound` 0x4AB410).
        rules
            .effects
            .extend(sound.visits.iter().map(|v| v.sound.clone()));
        rules.effects.extend(sound.guarded_mine.iter().cloned());
        tables.sound = Some(rules);
    }
    Ok(tables)
}

/// The heroes' and boats' lists: one name per class, colour, type or type and colour, one group
/// per facing.
fn heroes(art: &HeroArt) -> Result<(), TableError> {
    let lists = [
        ("heroes", art.classes.len(), HERO_CLASSES),
        ("hero flags", art.flags.len(), COLOURS),
        ("boats", art.boats.len(), BOAT_TYPES),
        ("waves", art.waves.len(), BOAT_TYPES),
        ("boat flags", art.boat_flags.len(), BOAT_TYPES * COLOURS),
        ("groups", art.groups.len(), FACINGS),
    ];
    for (what, len, want) in lists {
        if len != want {
            return Err(entry(what, &format!("{len} entries, not {want}")));
        }
    }
    for (def, what) in art.defs() {
        name(&what, &def, ".DEF")?;
    }
    Ok(())
}

/// The walk's numbers: a group per direction, frames and their time, and per hero speed pixels
/// that each sum to a tile's (the same for every speed but the one-draw one).
fn walk(art: &WalkArt) -> Result<(), TableError> {
    if art.groups.len() != FACINGS {
        return Err(entry(
            "walk groups",
            &format!("{} entries, not {FACINGS}", art.groups.len()),
        ));
    }
    if art.frames == 0 || art.frame_ms == 0 {
        return Err(entry("walk", "no frames, or frames of 0 ms"));
    }
    let sums: BTreeSet<i32> = art
        .pixels
        .iter()
        .filter(|p| !p.is_empty())
        .map(|p| p.iter().sum())
        .collect();
    if art.pixels.len() != HERO_SPEEDS
        || sums.len() != 1
        || art.pixels.iter().flatten().any(|&p| p < 1)
    {
        return Err(entry(
            "walk pixels",
            &format!(
                "one list per hero speed ({HERO_SPEEDS}), each of positive pixels summing to one tile, or empty"
            ),
        ));
    }
    Ok(())
}

/// The owners' palette, one town picture per faction in each list.
fn owners_and_towns(map: &ViewArt) -> Result<(), TableError> {
    name("owners' palette", &map.owners.palette, ".PAL")?;
    // The neutral entry and the eight colours' after it lie in the palette's 256 (E24 M1 T6b, the
    // reviewer's R2-6).
    if map.owners.neutral > 255 - 8 {
        return Err(entry(
            "owners",
            &format!(
                "the neutral entry {} leaves no room for 8 colours",
                map.owners.neutral
            ),
        ));
    }
    let lists = [
        ("villages", map.towns.village.len()),
        ("forts", map.towns.fort.len()),
        ("capitols", map.towns.capitol.len()),
    ];
    for (what, len) in lists {
        if len != FACTIONS {
            return Err(entry(what, &format!("{len} entries, not {FACTIONS}")));
        }
    }
    for (def, what) in map.towns.defs() {
        name(&what, &def, ".DEF")?;
    }
    Ok(())
}

fn visit<'a>(
    by_id: &BTreeMap<&'a str, &'a TableFile>,
    id: &str,
    path: &mut Vec<&'a str>,
    order: &mut Vec<&'a str>,
) -> Result<(), TableError> {
    let Some((&key, file)) = by_id.get_key_value(id) else {
        return Err(TableError::UnknownTable(id.to_string()));
    };
    if order.contains(&key) {
        return Ok(());
    }
    if path.contains(&key) {
        return Err(TableError::Cycle(id.to_string()));
    }
    path.push(key);
    for dep in &file.table.depends {
        visit(by_id, dep, path, order)?;
    }
    path.pop();
    order.push(key);
    Ok(())
}

/// A name with its extension (`ext` upper case, with the dot) and something before it.
fn name(what: &str, name: &str, ext: &str) -> Result<(), TableError> {
    let upper = name.to_ascii_uppercase();
    if upper.len() <= ext.len() || !upper.ends_with(ext) {
        return Err(entry(what, &format!("`{name}` is not a {ext} name")));
    }
    Ok(())
}

fn entry(what: &str, rule: &str) -> TableError {
    TableError::Entry(what.to_string(), rule.to_string())
}

#[cfg(test)]
mod tests;
