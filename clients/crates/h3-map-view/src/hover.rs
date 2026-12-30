//! What the mouse finds over the adventure screen (E24 M3 T6a1, *provisional*;
//! `docs/epics/E24-design.md` §4.10): the cursor over the map by the tile under the mouse and the
//! status bar's hint, over the map's tiles and over the panels' items.
//!
//! The original (`adventure_mouse_move` 0x40E360, on a human player's turn shown here): over the
//! view's item (8, 8, 592 × 544) the tile under the mouse is the view's corner plus the mouse's
//! screen point divided by a tile's side (`Rules::tile_at`: so the last 8 pixel rows of a drawn
//! row give the tile below, design §1.2), looked at only when the view's column or row under the
//! mouse changes (the manager's +0xEC, +0xF0; -1 after a walk's end and a key's step); then the
//! tile's hint (0x40B150) and the cursor by what the tile holds and whether and in how many days
//! the selected hero reaches it (the pathfinder's, run for it at every change: never the
//! client's, given). Elsewhere the panel's hint (0x403010): the item under the mouse, looked at
//! only when it differs from the last one looked at (a static, 0x65F228, which the map's hints
//! leave: MCL-Q17).
//!
//! What a tile holds is the map's ([`crate::record`]: the object a tile records, with the heroes
//! and boats standing on it); what only the game knows (a monster's count, a town's name, which
//! towns and garrisons hold an army, which tiles a monster guards, the selected hero's reach and
//! day points, the players' teams) is the live part's [`Facts`]: a comparison's from the
//! original's memory, the engine's from M4. Of the classes with a hint of their own
//! ([`OWN_CASES`]) those that show what was visited are T6a2a's ([`VISITS`]: what the viewer knows
//! of each object, the facts' [`Visit`]s; design §4.11), the owners' and contents' T6a2b's
//! ([`contents`]: the facts' [`Content`]s; design §4.12).

pub mod contents;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_ui::text::{Args, Catalogue};
use serde::Deserialize;

use crate::art::MapArt;
use crate::layout::AdventureLayout;
use crate::lists::SLOTS;
use crate::live::{Buttons, Explored, Kingdom, Live, LiveHero, Selected, TownName};
use crate::objects::{self, DrawLists, Entry};
use crate::panels::{self, id};
use crate::record::{Record, Records};
use crate::status::{hero_key, town_key};
use crate::timeline::{Added, Boats};
pub use contents::{BankMark, Content, Guards, Quest, SEVERAL, Teach};

/// The terrain code of water (8).
pub const WATER: u8 = crate::art::WATER;

/// The cursor's frames of `cradvntr.def` over the map (`adventure_mouse_move` 0x40E360, the
/// mouse manager's type 1).
pub mod frame {
    /// The arrow.
    pub const ARROW: u32 = 0;
    /// The selected hero, or one of the player's heroes without one selected.
    pub const HERO: u32 = 2;
    /// A town of the player's team.
    pub const TOWN: u32 = 3;
    /// A move: the first of the six kinds of a day's group (move, attack, board, disembark,
    /// exchange, visit); a further day's group six frames on, the fourth for four days or more.
    pub const MOVE: u32 = 4;
    /// An attack.
    pub const ATTACK: u32 = 5;
    /// A boat boarded, or a shipyard of the player's team.
    pub const BOARD: u32 = 6;
    /// Land a hero in a boat lands on.
    pub const DISEMBARK: u32 = 7;
    /// A hero of the player's team.
    pub const EXCHANGE: u32 = 8;
    /// An object visited.
    pub const VISIT: u32 = 9;
    /// A day's group's frames.
    pub const DAY: u32 = 6;
    /// An object visited from a boat (28 to 31 by the days, not by six).
    pub const SAIL_VISIT: u32 = 28;
}

/// What the click there would do (the manager's +0x40, which a click's handler reads: T6b's):
/// -1 nothing, 1 a move, 2 the selected hero, 3 a town selected, 5 a town entered, 8 a shipyard.
pub type Action = i32;

/// The game's facts the mouse-over reads that the map cannot give (the live part's `[hover]`;
/// design §4.10): a comparison reads them from the original's memory (`h3mem.py`), the engine
/// gives them from M4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// Per map object (the map's order), the word of its entrance tile as the game holds it with
    /// a hero standing there taken off (`hero_hide` 0x4D76E0): a monster's count in its low 12
    /// bits, a town's index among the game's towns; none for an object without an entrance on
    /// the map.
    pub words: Vec<Option<u32>>,
    /// Per map object, whether it holds an army that defends it: a town (`town_defended`
    /// 0x5BDFE0: a garrisoned or visiting hero's army, else its own) or a garrison (its army).
    pub armed: Vec<bool>,
    /// The game's towns by index: each one's name (a record of `TownName.txt`, the catalogue's
    /// `town-name` family; since E24 M4 T3b2 the map's own) and type.
    pub towns: Vec<(TownName, u8)>,
    /// Per hero of the live part's (`Live::heroes`, in its order), its record's index (its type,
    /// whose name is the `hero` family's) and whether its name is the map's own.
    pub heroes: Vec<(u8, bool)>,
    /// The viewing player's heroes in its list's order (the player record's +0x8): each one's
    /// record index, class and own name.
    pub hero_list: Vec<(u8, u8, bool)>,
    /// The viewing player's towns in its list's order (the player record's +0x40): each one's
    /// index among the game's towns.
    pub town_list: Vec<usize>,
    /// Each colour's team (the game's +0x1F879).
    pub teams: [u8; 8],
    /// The tiles a monster guards (the vision word's bit 8, `tile_vision_word` 0x4F79B0); in play
    /// the host's reach's instead (E24 M5 T11d: `crate::reach::Reach::guarded`), a record's start
    /// writing none (MCL-Q37).
    pub guarded: Explored,
    /// The selected hero's reach on its level (the pathfinder's nodes, 0x699284 +0x24, of the
    /// tiles it reaches: their +0x18, the movement points the path there costs), by tile.
    pub reach: BTreeMap<(i32, i32), u32>,
    /// The selected hero's movement points a day (its record's +0x49): the days a path takes.
    pub day_points: i32,
    /// Per map object, what the viewer knows of it (E24 M3 T6a2a, design §4.11): none known for
    /// a live part written before.
    pub visits: Vec<Visit>,
    /// Per map object, the objects its mark is shared with (E24 M5 T10d, `MCL-STUB-23` narrowed:
    /// [`Hover::mark`]); empty for a live part that writes none (a recording's, never marked).
    pub scopes: Vec<Scope>,
    /// The selected hero's level plus twice its Diplomacy's level (E24 M5 T9c1, design §5.43:
    /// the Library of Enlightenment's test, `visit_library_of_enlightenment` 0x4A32D7, the
    /// hero's u16 +0x55 and +0xCD); none without a hero selected or in a live part written
    /// before.
    pub standing: Option<i32>,
    /// The objects that refuse the selected hero for more than knowing what they teach, by the
    /// original's tests (E24 L1, E24-design-last.md §9.13; a recording's alone: play's refusals are
    /// the visit's own, `crate::engine::visits`): 1 a Shrine without a Spell Book worn, 2 one whose
    /// spell is above its Wisdom, 3 a Witch Hut with eight skills known
    /// ([`crate::finds::Find::refused`]); since E24 L5b 4 a Cartographer whose kind the player
    /// bought ([`Facts::bought`]).
    pub refused: BTreeMap<usize, u8>,
    /// The selected hero's backpack is full (`hero_backpack_count` 0x4D90C0 at 64; E24 L1, a
    /// recording's alone, [`crate::finds::Find::backpack`]).
    pub full_backpack: bool,
    /// The contents of the objects of the owners' and contents' hints (E24 M3 T6a2b, design
    /// §4.12), by object: a mine's, a creature bank's, a Shrine's, a Tree of Knowledge's, a Witch
    /// Hut's, a Seer's Hut's and a Quest Guard's; none for a live part written before.
    pub contents: BTreeMap<usize, Content>,
    /// The Seer's Huts' and Quest Guards' quests as the selected hero meets them (E24 L9b,
    /// E24-design-last.md §9.97; a recording's alone: play's visits are the engine's): whether it
    /// meets the quest, and the entries of its list it lacks, a bit each from the first.
    pub quest_checks: BTreeMap<usize, (bool, u32)>,
}

/// What the viewer knows of a map object (E24 M3 T6a2a, design §4.11): the hint's bonus and mark
/// of the classes of [`VISITS`], the original's by its rules (`h3mem.Mem.visits`), the engine's
/// from M4. The mark of a class kept by a hero is the selected hero's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Visit {
    /// The viewing player knows what its kind gives (the hint shows the bonus).
    pub known: bool,
    /// Visited or not; none when the hint shows no mark (no hero selected for a class a hero
    /// keeps, a Water Wheel or Windmill the player has not visited).
    pub visited: Option<bool>,
}

/// The objects a map object's visit mark is shared with (E24 M5 T10d, `MCL-STUB-23` narrowed): what
/// the engine keeps the mark by (`crate::engine`'s hover table, its `marked`), so that a visit in
/// the view marks each object whose hint it changes ([`Hover::mark`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// No mark the hint shows (or one this does not follow: a Keymaster's Tent's key).
    None,
    /// The object's own: a once-per-hero object's, a team's mark of a weekly object.
    Object,
    /// A once-mark of that number until the hero's next battle, shared by every kind holding it
    /// (the bonus visitables', the Fountain of Fortune's, the Sirens').
    Once(u8),
    /// A day's or a week's mark of that object type (a Magic Well's, the Stables').
    Timed(u16),
}

/// What a visit in the view tells the mouse-over (E24 M5 T10d, `MCL-STUB-23` narrowed: from its
/// events, `crate::engine::visits`), as its boxes close ([`Hover::mark`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    /// Its mark set: the visit gave, or an event says so (`ObjectMarked`, a once-mark or a timed
    /// mark gained); not a visit that gave nothing.
    pub visited: bool,
    /// Its kind learnt (`KindKnown`): every object of its class and subclass shows its bonus.
    pub known: bool,
}

/// What the hints read of the viewer's game with one of its heroes selected (E24 L1,
/// E24-design-last.md §9.15, `MCL-STUB-23` lifted): the marks and the contents the engine's view
/// holds as the hero stands ([`crate::engine::learnt`]), which come with the host's reach
/// ([`crate::reach::Hosted::hints`]); laid over the start's by [`Hover::learn`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Learnt {
    /// Per map object, as [`Facts::visits`].
    pub visits: Vec<Visit>,
    /// As [`Facts::contents`].
    pub contents: BTreeMap<usize, Content>,
}

/// The classes of [`VISITS`] whose mark the hint shows only with a hero selected (design §4.11).
pub(crate) const BY_HERO: [u32; 27] = [
    4, 11, 14, 22, 23, 28, 30, 31, 32, 38, 39, 41, 47, 48, 49, 51, 52, 56, 61, 63, 64, 92, 94, 96,
    100, 107, 110,
];

/// The live part's `[hover]` table as it is written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    words: Vec<i64>,
    armed: Vec<u8>,
    towns: Vec<(WrittenName, u8)>,
    hero_ids: Vec<(u8, u8)>,
    hero_list: Vec<(u8, u8, u8)>,
    town_list: Vec<usize>,
    teams: [u8; 8],
    guarded: Vec<String>,
    reach: Vec<(i32, i32, u32)>,
    day_points: i32,
    #[serde(default)]
    visits: Vec<(u8, i8)>,
    #[serde(default)]
    scopes: Vec<(u8, u16)>,
    #[serde(default)]
    standing: Option<i32>,
    #[serde(default)]
    quest_checks: Vec<(usize, u8, u32)>,
    #[serde(default)]
    refused: Vec<(usize, u8)>,
    #[serde(default)]
    full_backpack: u8,
    #[serde(flatten)]
    contents: contents::Written,
}

/// A town's record a capture writes for a name `TownName.txt` lacks: the name its map gives it
/// (E24 M3 T7a's mark; the viewer reads it from the map since E24 M4 T3b2,
/// [`Facts::name_towns`]).
pub const MAP_TOWN_NAME: u16 = u16::MAX;

/// A town's name as the `[hover]` table writes it: a record of `TownName.txt`, or the map's own
/// (E24 M4 T3b2: a situation's own text in a comparison's, as the status window's).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum WrittenName {
    /// A record.
    Record(u16),
    /// The map's own.
    Own(String),
}

/// A Cartographer's reason among [`Facts::refused`]: its kind bought.
const BOUGHT: u8 = 4;

impl Facts {
    /// Whether `object` is a Cartographer whose kind the player bought ([`Facts::refused`]'s 4; a
    /// recording's alone): no hint of the map tells it (0x4A8A2F).
    #[must_use]
    pub fn bought(&self, object: usize) -> bool {
        self.refused.get(&object) == Some(&BOUGHT)
    }

    /// The guards the contents of object `object` hold kind by kind (E24 L3: `army_add_stack`
    /// 0x44ACE0 brings a kind's stacks together at the first of them): each kind's creature and
    /// count, none for an object without guards.
    #[must_use]
    pub fn guards(&self, object: usize) -> Vec<(u32, u32)> {
        let (Some(Content::Mine { guards, .. }) | Some(Content::Bank { guards, .. })) =
            self.contents.get(&object)
        else {
            return Vec::new();
        };
        let mut kinds: Vec<(u32, u32)> = Vec::new();
        for &(creature, count) in guards {
            match kinds.iter_mut().find(|(kind, _)| *kind == creature) {
                Some((_, all)) => *all = all.saturating_add(count),
                None => kinds.push((creature, count)),
            }
        }
        kinds
    }

    /// Each town whose name is [`MAP_TOWN_NAME`] named as its map names it, `names` the map's in
    /// its order of towns (`MapArt::town_names`: the game's towns are the map's, E24 M4 T3b2);
    /// a town the map leaves unnamed keeps the mark (no text).
    pub fn name_towns(&mut self, names: &[Option<String>]) {
        for (town, (name, _)) in self.towns.iter_mut().enumerate() {
            if *name == TownName::Record(MAP_TOWN_NAME)
                && let Some(Some(own)) = names.get(town)
            {
                *name = TownName::Own(own.clone());
            }
        }
    }

    /// Objects told after the live part's added up to `objects` (E24 M8 T2b3b2: play's view, the
    /// objects its reveals told), each as the engine's table gives one the view does not show: no
    /// word, unarmed, its kind not known and no mark; the visits and scopes a live part wrote
    /// none of left so.
    pub fn tell(&mut self, objects: usize) {
        let grow = |len: usize| len.max(objects);
        self.words.resize(grow(self.words.len()), None);
        self.armed.resize(grow(self.armed.len()), false);
        if !self.visits.is_empty() {
            self.visits
                .resize(grow(self.visits.len()), Visit::default());
        }
        if !self.scopes.is_empty() {
            self.scopes.resize(grow(self.scopes.len()), Scope::None);
        }
    }

    /// The facts of the live part's `[hover]` table for a map of `size` and `levels` with
    /// `objects` objects and `heroes` heroes: `words` (one per object, -1 none), `armed` (one
    /// per object, 0 or 1), `towns` (`[[name, type], ...]` by the game's town index, a name a record or since E24 M4
    /// T3b2 the map's own text),
    /// `hero_ids` (`[[index, own name], ...]`, one per live hero), `hero_list` (`[[index,
    /// class, own name], ...]`), `town_list` (town indices), `teams` (eight), `guarded` (a
    /// string per row of every level in turn, `1` guarded), `reach` (`[[x, y, cost], ...]`
    /// of the selected hero's level) with `day_points` and `visits` (`[[known, mark], ...]`, one
    /// per object: known 0 or 1, the mark -1 none, 0 not visited, 1 visited; left out none
    /// known), since E24 M5 T10d `scopes` ([`Scope`]: `[[kind, key], ...]`, one per object: 0
    /// no mark, 1 the object's own, 2 the once-mark `key`'s, 3 the type `key`'s timed mark; left
    /// out, none), since E24 M5 T9c1 `standing` (left out, none), since E24 L1 `refused`
    /// (`[[object, reason], ...]`; left out, none) and `full_backpack` (1; left out, not), since
    /// E24 L9b `quest_checks` (`[[object, met, missing], ...]`; left out, none), since T6a2b the
    /// contents' lists ([`contents::Written`]; left out, none). None when
    /// a part is missing or wrong.
    #[must_use]
    pub fn read(
        value: &toml::Value,
        objects: usize,
        heroes: usize,
        size: usize,
        levels: usize,
    ) -> Option<Self> {
        let w: Written = value.clone().try_into().ok()?;
        let flag = |n: u8| (n < 2).then_some(n == 1);
        let fits = w.words.len() == objects
            && w.armed.len() == objects
            && (w.visits.is_empty() || w.visits.len() == objects)
            && (w.scopes.is_empty() || w.scopes.len() == objects)
            && w.hero_ids.len() == heroes
            && w.guarded.len() == size.saturating_mul(levels)
            && w.guarded.iter().all(|r| r.len() == size);
        if !fits {
            return None;
        }
        let contents = w.contents.contents(objects)?;
        let quest_checks = (w.quest_checks.into_iter())
            .map(|(o, met, missing)| Some((o, (flag(met)?, missing))))
            .collect::<Option<_>>()?;
        let mut guarded = Explored::all(size, levels, false);
        for (r, row) in w.guarded.iter().enumerate() {
            let (z, y) = (r / size.max(1), r % size.max(1));
            for (x, c) in row.bytes().enumerate() {
                let on = flag(c.wrapping_sub(b'0'))?;
                guarded.set(to_i32(x), to_i32(y), u8::try_from(z).unwrap_or(u8::MAX), on);
            }
        }
        Some(Self {
            words: w
                .words
                .iter()
                .map(|&n| {
                    if n == -1 {
                        Some(None)
                    } else {
                        u32::try_from(n).ok().map(Some)
                    }
                })
                .collect::<Option<_>>()?,
            armed: w.armed.into_iter().map(flag).collect::<Option<_>>()?,
            towns: w
                .towns
                .into_iter()
                .map(|(name, kind)| {
                    let name = match name {
                        WrittenName::Record(record) => TownName::Record(record),
                        WrittenName::Own(own) => TownName::Own(own),
                    };
                    (name, kind)
                })
                .collect(),
            heroes: w
                .hero_ids
                .into_iter()
                .map(|(id, own)| Some((id, flag(own)?)))
                .collect::<Option<_>>()?,
            hero_list: w
                .hero_list
                .into_iter()
                .map(|(id, class, own)| Some((id, class, flag(own)?)))
                .collect::<Option<_>>()?,
            town_list: w.town_list,
            teams: w.teams,
            guarded,
            reach: w.reach.into_iter().map(|(x, y, c)| ((x, y), c)).collect(),
            day_points: w.day_points,
            visits: w
                .visits
                .into_iter()
                .map(|(known, mark)| {
                    Some(Visit {
                        known: flag(known)?,
                        visited: match mark {
                            -1 => None,
                            m => Some(flag(u8::try_from(m).ok()?)?),
                        },
                    })
                })
                .collect::<Option<_>>()?,
            scopes: w
                .scopes
                .into_iter()
                .map(|(kind, key)| match kind {
                    0 => Some(Scope::None),
                    1 => Some(Scope::Object),
                    2 => u8::try_from(key).ok().map(Scope::Once),
                    3 => Some(Scope::Timed(key)),
                    _ => None,
                })
                .collect::<Option<_>>()?,
            standing: w.standing,
            refused: w.refused.into_iter().collect(),
            full_backpack: flag(w.full_backpack)?,
            contents,
            quest_checks,
        })
    }
}

/// What a tile holds as the mouse-over reads it, with no hero or boat standing on it (those are
/// [`Hover::current`]'s).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tile {
    /// The class it records (as the game loads it: [`crate::record::Record::class`]).
    pub class: u32,
    /// Its subclass.
    pub subclass: u32,
    /// The object it records (the map's order).
    pub object: Option<usize>,
    /// The object's entrance (+0xD bit 0x10).
    pub entrance: bool,
    /// An object blocks it (+0xD bit 0x01).
    pub blocked: bool,
    /// Water (its terrain 8).
    pub water: bool,
    /// The special ground under it (`tile_special_ground` 0x4FCE20: the class of the topmost of
    /// its objects among 21, 46, 222, 224 to 229 and 231), 0 none.
    pub ground: u32,
    /// The word: the object's entrance tile's ([`Facts::words`]), a hero's its record index.
    pub word: Option<u32>,
    /// The owner of its object as the cursor finds it (a town's, a shipyard's, a garrison's
    /// by its entrance tile: the view's owners, `Live::objects`), a hero's its own.
    pub owner: Option<u8>,
    /// A hero standing on it (its record index).
    pub hero: Option<u8>,
}

/// The special grounds a tile's hint names (`tile_special_ground` 0x4FCE20: not 223 and 230,
/// which the game loads as 21 and 46).
pub const GROUNDS: [u32; 10] = [21, 46, 222, 224, 225, 226, 227, 228, 229, 231];

/// The classes whose hint is a case of the original's own (0x40B150's switch, table 0x40D314):
/// every other class below 232 shows its name (`object_names` 0x6A79EC). T6a1 builds those of
/// 0, 3, 26 and 36 (the special ground), 34 (a hero), 54 (a monster) and 98 (a town), T6a2a
/// those of [`VISITS`], T6a2b the other 20 (owners and contents: [`contents`]).
pub const OWN_CASES: [u32; 62] = [
    0, 3, 4, 9, 10, 11, 14, 16, 17, 20, 22, 23, 24, 25, 26, 28, 30, 31, 32, 34, 35, 36, 38, 39, 41,
    42, 47, 48, 49, 51, 52, 53, 54, 55, 56, 57, 61, 63, 64, 79, 83, 84, 85, 88, 89, 90, 92, 94, 96,
    98, 100, 102, 104, 105, 107, 108, 109, 110, 112, 113, 212, 215,
];

/// The object classes the original names (`OBJNAMES.TXT`'s records).
pub const CLASSES: u32 = 232;

/// The classes whose hint on their entrance shows what the viewer knows of them (E24 M3 T6a2a,
/// design §4.11): the bonus of a kind the viewing player knows ([`BONUSES`]), then the mark,
/// visited or not ([`Visit`]).
pub const VISITS: [u32; 35] = [
    4, 11, 14, 22, 23, 28, 30, 31, 32, 35, 38, 39, 41, 47, 48, 49, 51, 52, 55, 56, 57, 61, 63, 64,
    92, 94, 96, 100, 104, 105, 107, 108, 109, 110, 112,
];

/// The bonus each class of [`VISITS`] that has one shows (XtraInfo.txt's record, `xtra_info`
/// 0x69127C: the catalogue's `map-bonus.<n>`).
pub const BONUSES: [(u32, u8); 23] = [
    (11, 0),
    (14, 1),
    (28, 2),
    (30, 3),
    (32, 4),
    (100, 5),
    (41, 6),
    (23, 7),
    (51, 8),
    (47, 9),
    (107, 10),
    (61, 11),
    (31, 13),
    (35, 14),
    (48, 15),
    (52, 16),
    (64, 17),
    (38, 22),
    (96, 23),
    (104, 24),
    (49, 25),
    (56, 26),
    (110, 27),
];

/// The status bar's hint: what its text shows, its words the catalogue's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Hint {
    /// Nothing.
    #[default]
    Empty,
    /// A panel item's (`map-hint.<n>`: Help.txt's record 291 + n).
    Panel(u8),
    /// A hero's name and its class's (`map.hint.hero`).
    Hero {
        /// Its record's index (its type).
        id: u8,
        /// Its class.
        class: u8,
        /// Its name is the map's own.
        own_name: bool,
    },
    /// A town's name and its type's (`map.hint.town`).
    Town {
        /// Its name (a record of `TownName.txt`, or the map's own).
        name: TownName,
        /// Its type.
        kind: u8,
    },
    /// An object class's name (`object.<class>`).
    Object(u32),
    /// A monster's size word and creature (`map.hint.monster`).
    Monster {
        /// Its creature (above 150 none).
        creature: u32,
        /// Its count.
        count: u32,
    },
    /// An object class's name with what the viewer knows of it (E24 M3 T6a2a): its bonus
    /// (`map-bonus.<n>`) and its mark (`map.hint.visited`, `map.hint.not-visited`), each after
    /// `map.hint.more`.
    Visits {
        /// Its class.
        class: u32,
        /// Its bonus's record, when the viewing player knows it.
        bonus: Option<u8>,
        /// Its mark.
        visited: Option<bool>,
    },
    /// A Border Guard's, a Border Gate's or a Keymaster's Tent's colour (`keymaster.<n>`) and
    /// name (`map.hint.keymaster`), a Tent's mark on its entrance (E24 M3 T6a2b, as each below).
    Keymaster {
        /// Its class.
        class: u32,
        /// Its colour (its subclass).
        colour: u32,
        /// A Tent's mark.
        visited: Option<bool>,
    },
    /// A dwelling's name (`dwelling1.<n>`, `dwelling4.<n>`) with its owner's (`map.hint.owned`).
    Dwelling {
        /// Its class (17 or 20).
        class: u32,
        /// Its kind (its subclass).
        kind: u32,
        /// Its owner.
        owner: Option<u8>,
    },
    /// A Lighthouse's name, on its entrance with its owner's (`map.hint.owner`).
    Lighthouse {
        /// Its owner.
        owner: Option<u8>,
    },
    /// A resource's name (`resource.<n>`).
    Resource(u32),
    /// A mine's name (`mine.<n>`), its owner's, what it produces where the viewer's team owns it
    /// and its guards.
    Mine {
        /// Its name's record (7 an abandoned mine's).
        name: u8,
        /// Its owner.
        owner: Option<u8>,
        /// The resource it produces.
        produces: Option<u8>,
        /// Its guards.
        guards: Option<Guards>,
    },
    /// A creature bank's name (`bank.<n>`) and its mark.
    Bank {
        /// Its kind.
        bank: u8,
        /// Its mark.
        mark: BankMark,
    },
    /// A Shrine's, a Tree of Knowledge's or a Witch Hut's name and on its entrance what it
    /// teaches once visited, else its bonus once its kind is known; a Tree's mark after.
    Teaches {
        /// Its class.
        class: u32,
        /// Its bonus's record (`map-bonus.<n>`).
        bonus: Option<u8>,
        /// What it teaches.
        teach: Option<Teach>,
        /// A Tree's mark.
        visited: Option<bool>,
    },
    /// A Seer's Hut's name (`map.hint.seer` once visited, its seer's) or a Quest Guard's, with
    /// its quest's text.
    Quest {
        /// Its class (83 or 215).
        class: u32,
        /// The seer's name, once visited.
        seer: Option<u8>,
        /// The quest shown.
        quest: Option<Arc<Quest>>,
    },
}

/// The catalogue's keys the hints show texts by (the families `map-hint`, `object`, `hero`,
/// `hero-class`, `town-name`, `town-type` and `creature` besides).
pub const KEYS: [&str; 15] = [
    "map.hint.hero",
    "map.hint.town",
    "map.hint.monster",
    "map.hint.more",
    "map.hint.visited",
    "map.hint.not-visited",
    "map.army.0",
    "map.army.1",
    "map.army.2",
    "map.army.3",
    "map.army.4",
    "map.army.5",
    "map.army.6",
    "map.army.7",
    "map.army.8",
];

/// The counts below which each size word but the last stands (`creature_quantity_word`
/// 0x44ADE0).
pub const SIZES: [u32; 8] = [5, 10, 20, 50, 100, 250, 500, 1000];

/// The last creature whose name a monster's hint shows (0x40C350).
pub const LAST_CREATURE: u32 = 150;

/// A count's size word (`creature_quantity_word` 0x44ADE0) in the form the keys `form` have:
/// `map.army` a monster's (form 1), `map.popup.word` the word alone (form 0).
pub(crate) fn size_word(texts: &Catalogue, form: &str, count: u32) -> String {
    let size = SIZES.iter().take_while(|&&s| count >= s).count();
    texts.text(&alloc::format!("{form}.{size}"), &Args::new())
}

/// A monster's size word and creature, the plural whatever the count (MCL-Q200): its hint and its
/// popup without Visions ([`crate::popup`]).
pub(crate) fn monster_text(texts: &Catalogue, creature: u32, count: u32) -> String {
    let creature = if creature <= LAST_CREATURE {
        let args = Args::new().count(2);
        texts
            .known(&alloc::format!("creature.{creature}"), &args)
            .unwrap_or_default()
    } else {
        String::new()
    };
    let args = Args::new()
        .text("size", &size_word(texts, "map.army", count))
        .text("creature", &creature);
    texts.text("map.hint.monster", &args)
}

impl Hint {
    /// The hint with no hero selected (E24 L1: a town chosen in the view): a mark a hero keeps not
    /// shown (design §4.11), the name alone where nothing else is known.
    #[must_use]
    pub fn unselected(self) -> Self {
        match self {
            Self::Visits { class, bonus, .. } if BY_HERO.contains(&class) => match bonus {
                None => Self::Object(class),
                bonus => Self::Visits {
                    class,
                    bonus,
                    visited: None,
                },
            },
            hint => hint,
        }
    }

    /// The hint's text by `texts`, a hero's own names `names` (the map's, by type).
    #[must_use]
    pub fn text(&self, names: &BTreeMap<u8, String>, texts: &Catalogue) -> String {
        let plain = |key: &str| texts.text(key, &Args::new());
        // A family's entry named by data: empty past the family (MCL-Q21 (a); T7b2, F3-3).
        let named = |key: &str| texts.known(key, &Args::new()).unwrap_or_default();
        match *self {
            Self::Empty => String::new(),
            Self::Panel(n) => plain(&alloc::format!("map-hint.{n}")),
            Self::Hero {
                id,
                class,
                own_name,
            } => {
                let name = match names.get(&id) {
                    Some(own) if own_name => own.clone(),
                    _ => named(&hero_key(id)),
                };
                let class = named(&alloc::format!("hero-class.{class}"));
                let args = Args::new().text("name", &name).text("class", &class);
                texts.text("map.hint.hero", &args)
            }
            Self::Town { ref name, kind } => {
                let name = match name {
                    TownName::Record(record) => named(&town_key(*record)),
                    TownName::Own(own) => own.clone(),
                };
                let args = Args::new()
                    .text("name", &name)
                    .text("type", &named(&alloc::format!("town-type.{kind}")));
                texts.text("map.hint.town", &args)
            }
            Self::Object(class) if class < CLASSES => plain(&alloc::format!("object.{class}")),
            Self::Object(_) => String::new(),
            Self::Monster { creature, count } => monster_text(texts, creature, count),
            Self::Visits {
                class,
                bonus,
                visited,
            } => {
                let more =
                    |text: String| texts.text("map.hint.more", &Args::new().text("text", &text));
                let mut hint = Self::Object(class).text(names, texts);
                if let Some(n) = bonus {
                    hint.push_str(&more(plain(&alloc::format!("map-bonus.{n}"))));
                }
                if let Some(visited) = visited {
                    let key = if visited {
                        "map.hint.visited"
                    } else {
                        "map.hint.not-visited"
                    };
                    hint.push_str(&more(plain(key)));
                }
                hint
            }
            _ => contents::text(self, names, texts),
        }
    }
}

/// A hero on the map as the mouse-over reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapHero {
    /// Its record's index.
    pub id: u8,
    /// Its tile.
    pub at: Pos,
    /// Its owner.
    pub owner: u8,
    /// Its class.
    pub class: u8,
    /// Its name is the map's own.
    pub own_name: bool,
    /// It sails a boat.
    pub boat: bool,
    /// Taken off the map (E24 M7 T3b2a: gone into a town's garrison, `hero_hide` 0x4D76E0): its
    /// tile hints and points as what lies under it ([`Hover::leave`]).
    pub off: bool,
}

/// The selected hero as the mouse-over reads it (the timeline's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// Its record's index.
    pub id: u8,
    /// Its tile.
    pub at: Pos,
    /// Lifted off its tile (the manager's +0x20C): the tile shows what lies under it, but at the
    /// view's middle, where the hint puts it back (0x40AFB0).
    pub lifted: bool,
    /// Its movement points.
    pub points: i32,
}

/// What a tile's cursor shows and a click there would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// The cursor's frame ([`frame`]).
    pub frame: u32,
    /// The action ([`Action`]): -1 at every change of the tile (0x40E41A) unless the tile sets
    /// one.
    pub action: Action,
}

/// The classes the game never lets a hero enter (`object_classes_not_entered` 0x63AA58, the
/// object settings' first byte, 0x41B500: a visit from the neighbouring tile): a guarded tile's
/// such object does not show the attack (0x40E2DA).
pub const NOT_ENTERED: [u32; 42] = [
    3, 5, 6, 8, 9, 11, 12, 22, 26, 29, 34, 36, 52, 54, 59, 62, 65, 66, 67, 68, 69, 70, 71, 72, 73,
    74, 75, 162, 163, 164, 76, 79, 81, 82, 85, 86, 92, 93, 95, 101, 214, 215,
];

/// The classes whose objects a hero steps to and from over the row above their entrance too
/// (`object_classes_from_above` 0x63AB00, the object settings' second byte): the others' entrance
/// no monster of that row guards (`find_guarding_monster` 0x41A460).
pub const FROM_ABOVE: [u32; 42] = [
    3, 5, 6, 8, 9, 11, 12, 22, 26, 29, 33, 34, 36, 54, 59, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74,
    75, 76, 79, 81, 82, 85, 86, 93, 101, 111, 162, 163, 164, 212, 214, 215, 219,
];

/// The mouse-over of a map: its tiles as the map's objects make them and the game's facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    size: usize,
    levels: usize,
    tiles: Vec<Tile>,
    /// Each tile that records an object as it records without that object (E24 M5 T8, R2-2: the
    /// object taken off the map, [`Hover::take`]), by the tile's place among `tiles`.
    under: Arc<BTreeMap<usize, Tile>>,
    entrances: BTreeMap<usize, (i32, i32)>,
    facts: Facts,
    heroes: Vec<MapHero>,
    boats: Vec<Pos>,
    explored: Explored,
    viewer: u8,
    owners: Vec<Option<u8>>,
    /// The objects taken off the map since the view's start (E24 M5 T8, [`Hover::take`]).
    gone: Vec<usize>,
    /// The objects added in play told by now ([`Hover::expect`]).
    expected: Vec<Added>,
}

/// The objects classes the cursor finds the owner of by the entrance tile: a garrison (33), a
/// shipyard (87), a town (98).
const OWNED_BY_ENTRANCE: [u32; 3] = [33, 87, 98];

/// A wandering monster's class.
const MONSTER_CLASS: u32 = 54;

/// The tile `tile` recording the object `added` as the map's objects' tiles are recorded
/// (`crate::record`; E24 M8 T9, R3-7): a monster its tile's entrance, a Hole (the records' last)
/// where nothing else lies; none where it does not, or records it already.
fn over(added: &Added, tile: &Tile) -> Option<Tile> {
    let monster = added.class == MONSTER_CLASS;
    let free = tile.object.is_none() && !tile.blocked;
    let new = tile.object != Some(added.object) && (monster || free);
    new.then_some(Tile {
        class: added.class,
        subclass: added.subclass,
        object: Some(added.object),
        entrance: monster,
        blocked: false,
        word: None,
        owner: None,
        ..*tile
    })
}

impl Hover {
    /// The mouse-over of `art` with `live`'s facts (none without them), the tiles as `records`
    /// takes them from each level's draw lists `lists` (level by level).
    #[must_use]
    pub fn new(
        art: &MapArt,
        live: &Live,
        records: &Records,
        lists: &[DrawLists],
    ) -> Option<Arc<Self>> {
        let facts = live.hover.clone()?;
        let size = art.size;
        let mut tiles = Vec::with_capacity(size.saturating_mul(size).saturating_mul(art.levels));
        let mut under = BTreeMap::new();
        let side = size.max(1);
        for (i, tile) in art.tiles.iter().enumerate() {
            let (x, y) = (to_i32(i % side), to_i32(i / side % side));
            let entries = lists
                .get(i / side / side)
                .map(|l| l.at(x, y))
                .unwrap_or_default();
            let ground = ground(records, art, live, entries);
            let made = |record: Record| Tile {
                class: record.class,
                subclass: record.subclass,
                object: record.object,
                entrance: record.entrance,
                blocked: record.blocked,
                water: tile.terrain.code == WATER,
                ground,
                word: record
                    .object
                    .and_then(|o| facts.words.get(o).copied().flatten()),
                owner: record
                    .object
                    .filter(|_| OWNED_BY_ENTRANCE.contains(&record.class))
                    .and_then(|o| live.objects.get(o))
                    .and_then(|o| o.owner),
                hero: None,
            };
            let record = records.record(art, live, tile, entries);
            if let Some(object) = record.object {
                let rest: Vec<Entry> = entries
                    .iter()
                    .filter(|e| e.object != object)
                    .copied()
                    .collect();
                under.insert(i, made(records.record(art, live, tile, &rest)));
            }
            tiles.push(made(record));
        }
        let heroes = live
            .heroes
            .iter()
            .zip(&facts.heroes)
            .map(|(h, &(id, own_name))| MapHero {
                id,
                at: h.at,
                owner: h.owner,
                class: h.class,
                own_name,
                boat: h.boat.is_some(),
                off: false,
            })
            .collect();
        Some(Arc::new(Self {
            size,
            levels: art.levels,
            tiles,
            under: Arc::new(under),
            entrances: entrances(art),
            heroes,
            boats: live.boats.iter().map(|b| b.at).collect(),
            explored: live.explored.clone(),
            viewer: live.viewer,
            owners: live.objects.iter().map(|o| o.owner).collect(),
            gone: Vec::new(),
            expected: Vec::new(),
            facts,
        }))
    }

    /// The objects play's view was told since this mouse-over's start grafted on (E24 M8 T2b3b2,
    /// *provisional*): `grown` the start's built again with them (`Hover::new` of the live part
    /// at 0 and the art grown). Every tile this one has not explored takes `grown`'s record and
    /// what lies under it (the objects told later lie on tiles explored after the start; an
    /// explored tile keeps what the view did to it); the new objects take `grown`'s entrances,
    /// owners and the facts of an object the view does not show ([`Facts::tell`]).
    pub fn graft(&mut self, grown: &Self) {
        let held = self.owners.len();
        let count = grown.owners.len();
        if count > held {
            self.owners.extend_from_slice(&grown.owners[held..]);
            let new = grown.entrances.range(held..).map(|(&i, &at)| (i, at));
            self.entrances.extend(new);
            self.facts.tell(count);
        }
        let side = self.size.max(1);
        let mut under = (*self.under).clone();
        for (i, (tile, theirs)) in self.tiles.iter_mut().zip(&grown.tiles).enumerate() {
            let (x, y, z) = (i % side, i / side % side, i / (side * side));
            let (x, y) = (to_i32(x), to_i32(y));
            if self
                .explored
                .explored(x, y, u8::try_from(z).unwrap_or(u8::MAX))
            {
                continue;
            }
            *tile = Tile {
                hero: tile.hero,
                ..*theirs
            };
            match grown.under.get(&i) {
                Some(&below) => under.insert(i, below),
                None => under.remove(&i),
            };
        }
        self.under = Arc::new(under);
        self.expected.clone_from(&grown.expected);
    }

    /// The game's facts.
    #[must_use]
    pub fn facts(&self) -> &Facts {
        &self.facts
    }

    /// The tiles `tiles` explored now (E24 M5 T8, R2-2: a walk's reveal, an answer's), the
    /// viewer's explored tiles read once at the view's start before.
    pub fn explore(&mut self, tiles: &[Pos]) {
        for p in tiles {
            self.explored.set(i32::from(p.x), i32::from(p.y), p.z, true);
        }
    }

    /// The tiles `tiles` hidden again (E24 M8 T9, R3-1: a Cover of Darkness's).
    pub fn hide(&mut self, tiles: &[Pos]) {
        for p in tiles {
            self.explored
                .set(i32::from(p.x), i32::from(p.y), p.z, false);
        }
    }

    /// The object `added` come onto the map (E24 M8 T9, R3-7): its tile records it, what the tile
    /// recorded under it. Not again for one that came already.
    pub fn come(&mut self, added: &Added) {
        let i = self.index(added.at);
        let Some(tile) = self.tiles.get_mut(i) else {
            return;
        };
        if let Some(over) = over(added, tile) {
            let under = Tile {
                hero: None,
                ..core::mem::replace(tile, over)
            };
            Arc::make_mut(&mut self.under).insert(i, under);
        }
    }

    /// The objects added in play the view was told by now (E24 M8 T9, R3-7), whether they came
    /// yet or not: what [`Hover::laid`] looks them up by.
    pub fn expect(&mut self, added: &[Added]) {
        self.expected = added.to_vec();
    }

    /// The tile `at` as [`Hover::base`] gives it, an object added in play on it, come yet or not
    /// (E24 M8 T9, R3-7): what a visit is laid out over, told before the view shows it.
    #[must_use]
    pub fn laid(&self, at: [i32; 3]) -> Option<Tile> {
        let base = self.base(at)?;
        let here = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)] == at;
        let last =
            (self.expected.iter().rev()).find(|a| here(a.at) && !self.gone.contains(&a.object));
        Some(last.and_then(|a| over(a, &base)).unwrap_or(base))
    }

    /// The place of the tile `at` among the tiles.
    fn index(&self, at: Pos) -> usize {
        (usize::from(at.z) * self.size + usize::from(at.y)) * self.size + usize::from(at.x)
    }

    /// The objects `taken` off the map (E24 M5 T8, R2-2: taken or beaten in the view, gone in a
    /// reveal; `remove_map_object` 0x4AABB0 leaves each of their tiles as the objects left there
    /// make it): each tile that records one of them records what lies under it, as the view's
    /// start found it; under it another object taken too, *provisional*: none (the land's class,
    /// not the coast's).
    pub fn take(&mut self, taken: &[usize]) {
        let under = Arc::clone(&self.under);
        for (&i, below) in under.iter() {
            // A tile's place among them, as `new` made them.
            let tile = &mut self.tiles[i];
            if !tile.object.is_some_and(|o| taken.contains(&o)) {
                continue;
            }
            *tile = match below.object {
                Some(o) if taken.contains(&o) || self.gone.contains(&o) => Tile {
                    class: crate::record::NO_CLASS,
                    subclass: 0,
                    object: None,
                    entrance: false,
                    blocked: false,
                    word: None,
                    owner: None,
                    ..*below
                },
                _ => *below,
            };
        }
        self.gone.extend(taken);
    }

    /// Object `object`'s owner now the player of `colour` (E24 M5 T8, R2-2: a flag raised in the
    /// view, an owner a reveal names; since E24 M8 T9, R3-2, none: freed), its tiles' owner where
    /// the cursor reads it there.
    pub fn own(&mut self, object: usize, colour: Option<u8>) {
        if let Some(owner) = self.owners.get_mut(object) {
            *owner = colour;
        }
        for tile in &mut self.tiles {
            if tile.object == Some(object) && OWNED_BY_ENTRANCE.contains(&tile.class) {
                tile.owner = colour;
            }
        }
    }

    /// Object `object` drawn as the class `class` and subclass `subclass` now (E24 M5 T9a,
    /// `MCL-STUB-18` lifted: a random object a reveal showed as what it became, a random monster
    /// a monster of its creature): each tile that records it records it so (a random object's
    /// tiles record it on top: its entrance, which no other object's shares). The classes it
    /// becomes the game loads as they are (54, 79; since E24 M6 T8 a random dwelling's 17 and 20,
    /// its random template's cells kept).
    pub fn became(&mut self, object: usize, class: u32, subclass: u32) {
        for tile in self.tiles.iter_mut().filter(|t| t.object == Some(object)) {
            tile.class = class;
            tile.subclass = subclass;
        }
    }

    /// Object `object`'s word `word` now (E24 M5 T9a: a monster a reveal showed, its count's
    /// first as the start's [`Facts::words`]), each tile that records it reading it.
    pub fn word(&mut self, object: usize, word: u32) {
        if let Some(w) = self.facts.words.get_mut(object) {
            *w = Some(word);
        }
        for tile in self.tiles.iter_mut().filter(|t| t.object == Some(object)) {
            tile.word = Some(word);
        }
    }

    /// What the engine's view holds of the objects with the selected hero as it stands (E24 L1,
    /// E24-design-last.md §9.15: [`Learnt`]) in place of what the hints read before: an asked
    /// object's mark, a Keymaster's Tent's, one a battle dropped, another hero's, a Shrine's spell
    /// and a mine's guards.
    pub fn learn(&mut self, learnt: &Learnt) {
        let held = self.facts.visits.len();
        self.facts.visits.clone_from(&learnt.visits);
        self.facts.visits.resize(held, Visit::default());
        self.facts.contents.clone_from(&learnt.contents);
    }

    /// Object `object`'s guards as they stand now (E24 L1, `MCL-STUB-25` lifted: `GuardsChanged`: a
    /// mine's or a bank's beaten, a mine's its owner left): none, or a stack of their creature with
    /// the first count of their word; an object of another kind as it is.
    pub fn guards(&mut self, object: usize, now: Option<(u32, u32)>) {
        if let Some(Content::Mine { guards, .. } | Content::Bank { guards, .. }) =
            self.facts.contents.get_mut(&object)
        {
            *guards = now.into_iter().collect();
        }
    }

    /// Object `object` visited in the view as `marks` tells (E24 M5 T10d: a find's visit, as its boxes close): marked, each object sharing its mark ([`Scope`])
    /// with it; its kind known, each object of its class and subclass with it. An object whose hint
    /// shows no mark gets none; without the scopes (a recording's live part) the object alone,
    /// where its hint shows a mark. Until the hero's next reach brings the engine's own
    /// ([`Hover::learn`]).
    pub fn mark(&mut self, object: usize, marks: Marks) {
        let kinds: BTreeMap<usize, (u32, u32)> = if marks.known {
            self.tiles
                .iter()
                .filter_map(|t| Some((t.object?, (t.class, t.subclass))))
                .collect()
        } else {
            BTreeMap::new()
        };
        let kind = kinds.get(&object);
        let scopes = &self.facts.scopes;
        let scope = scopes.get(object).copied();
        for (i, visit) in self.facts.visits.iter_mut().enumerate() {
            let shares = match scope {
                Some(Scope::None) => false,
                Some(Scope::Object) => i == object,
                Some(shared) => scopes.get(i) == Some(&shared),
                None => i == object && visit.visited.is_some(),
            };
            if marks.visited && shares {
                visit.visited = Some(true);
            }
            if kind.is_some() && kinds.get(&i) == kind {
                visit.known = true;
            }
        }
    }

    /// Object `object`'s owner's colour as the view knows it now (E24 M5 T8, F3, R3-3: the live
    /// part's, a flag raised in the view since; a mine's too, whose owner the cursor does not read
    /// by its tile, [`Tile::owner`]); none unowned or past the map's objects.
    #[must_use]
    pub fn owner(&self, object: usize) -> Option<u8> {
        self.owners.get(object).copied().flatten()
    }

    /// Whether the map's heroes stand on the tiles `at` gives them, in the live part's order (E24
    /// M5 T8, R2-2: [`Hover::place`]).
    #[must_use]
    pub fn placed(&self, at: impl IntoIterator<Item = Pos>) -> bool {
        self.heroes.iter().zip(at).all(|(h, at)| h.at == at)
    }

    /// Whether the mouse-over has the empty boats and each map hero in its boat or none as `boats`
    /// does (E24 M8 T9, R3-6: [`Hover::moor`]).
    #[must_use]
    pub fn moored(&self, boats: &Boats) -> bool {
        self.boats
            .iter()
            .copied()
            .eq(boats.empty.iter().map(|b| b.at))
            && (self.heroes.iter().zip(&boats.sailed)).all(|(h, b)| h.boat == b.is_some())
    }

    /// The empty boats and each map hero's own as `boats` has them now.
    pub fn moor(&mut self, boats: &Boats) {
        self.boats = boats.empty.iter().map(|b| b.at).collect();
        for (hero, boat) in self.heroes.iter_mut().zip(&boats.sailed) {
            hero.boat = boat.is_some();
        }
    }

    /// `hero` added after the map's heroes (E24 M5 T12a, MCL-Q94 (a): one a reveal brings into
    /// sight), its record's index `id` and whether its name is the map's own (`own_name`): its
    /// tile's hint and cursor a hero's from now.
    pub fn see(&mut self, hero: &LiveHero, id: u8, own_name: bool) {
        self.heroes.push(MapHero {
            id,
            at: hero.at,
            owner: hero.owner,
            class: hero.class,
            own_name,
            boat: hero.boat.is_some(),
            off: false,
        });
        self.facts.heroes.push((id, own_name));
    }

    /// The map's hero `index` (the live part's order) taken off the map (E24 M7 T3b2a, design-m7
    /// §7.23: gone into a town's garrison, `hero_hide` 0x4D76E0): its tile hints as what lies
    /// under it from now; it keeps its place, so that the heroes after it keep theirs.
    pub fn leave(&mut self, index: usize) {
        if let Some(hero) = self.heroes.get_mut(index) {
            hero.off = true;
        }
    }

    /// The hero at `slot` out of the viewing player's list, the slots after it closed up (a battle's
    /// loser, `hero_leave_game` 0x4D9EC0; E24's soak: until the next day each later slot named the hero
    /// before it, and the loser's opened no screen).
    pub fn unlist(&mut self, slot: usize) {
        if slot < self.facts.hero_list.len() {
            self.facts.hero_list.remove(slot);
        }
    }

    /// The viewing player's hero list now `list` (E24 M7 T3b2a: after a town screen's heroes'
    /// moves), each slot's record index and its map hero (the live part's order), whose class and
    /// own name the slot's hint shows ([`Facts::hero_list`]); one no map hero is known for its
    /// record index alone, class 0 (*provisional*: the engine's view lists the map's heroes).
    pub fn relist(&mut self, list: &[(u8, Option<usize>)]) {
        self.facts.hero_list = list
            .iter()
            .map(|&(id, index)| {
                index
                    .and_then(|i| self.heroes.get(i))
                    .map_or((id, 0, false), |h| (h.id, h.class, h.own_name))
            })
            .collect();
    }

    /// The map's heroes on the tiles `at` gives them, in the live part's order (E24 M5 T8, R2-2:
    /// a hero of the viewer's that walked and was chosen apart).
    pub fn place(&mut self, at: impl IntoIterator<Item = Pos>) {
        for (hero, at) in self.heroes.iter_mut().zip(at) {
            hero.at = at;
        }
    }

    /// The tile at `at` with no hero or boat on it; none off the map.
    #[must_use]
    pub fn base(&self, [x, y, z]: [i32; 3]) -> Option<Tile> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        let z = usize::try_from(z).ok()?;
        (x < self.size && y < self.size && z < self.levels)
            .then(|| self.tiles.get((z * self.size + y) * self.size + x).copied())
            .flatten()
    }

    /// The tile at `at` with the heroes and boats standing there (`hero_show` 0x4D75D0: class 34
    /// or 8 and the entrance bit; a hero's word its index): the selected hero `selected` on its
    /// tile there (none when lifted off it), the others where the live part has them.
    #[must_use]
    pub fn current(&self, at: [i32; 3], selected: Option<Selection>) -> Option<Tile> {
        let base = self.base(at)?;
        let here = |p: Pos| [i32::from(p.x), i32::from(p.y), i32::from(p.z)] == at;
        let standing = |h: &&MapHero| match selected.filter(|s| s.id == h.id && !h.off) {
            Some(s) => !s.lifted && here(s.at),
            None => !h.off && here(h.at),
        };
        if let Some(hero) = self.heroes.iter().find(standing) {
            return Some(Tile {
                class: crate::live::HERO_CLASS,
                entrance: true,
                word: Some(u32::from(hero.id)),
                owner: Some(hero.owner),
                hero: Some(hero.id),
                ..base
            });
        }
        if self.boats.iter().any(|&b| here(b)) {
            return Some(Tile {
                class: crate::live::BOAT_CLASS,
                entrance: true,
                ..base
            });
        }
        Some(base)
    }

    /// The tile whose hint the mouse at `at` shows (0x40AFB0), with the selected hero `selected`:
    /// at the view's `middle` a lifted hero is put back on its tile and the tile is the mouse's;
    /// else the entrance tile of its object when another, with a hero or boat standing there
    /// taken off, else its own.
    #[must_use]
    pub fn hint_tile(
        &self,
        at: [i32; 3],
        middle: bool,
        selected: Option<Selection>,
    ) -> Option<Tile> {
        self.hint_place(at, middle, selected).map(|(tile, _)| tile)
    }

    /// [`Hover::hint_tile`]'s tile with where it lies: `at`, or its object's entrance.
    #[must_use]
    pub fn hint_place(
        &self,
        at: [i32; 3],
        middle: bool,
        selected: Option<Selection>,
    ) -> Option<(Tile, [i32; 3])> {
        if middle && let Some(s) = selected.filter(|s| s.lifted) {
            let shown = Selection { lifted: false, ..s };
            return self.current(at, Some(shown)).map(|tile| (tile, at));
        }
        let tile = self.current(at, selected)?;
        let Some(door) = self.entrance(at, &tile) else {
            return Some((tile, at));
        };
        if door == at {
            return Some((tile, at));
        }
        let there = self.current(door, selected).unwrap_or(tile);
        if there.class == tile.class {
            return Some((there, door));
        }
        if there.class == crate::live::HERO_CLASS || there.class == crate::live::BOAT_CLASS {
            return self.base(door).map(|tile| (tile, door));
        }
        Some((there, door))
    }

    /// Whether `at` lies on the map and the viewer has explored it (`position_on_map` 0x4B1330,
    /// the vision word's bit of the player, 0x40E4BA).
    #[must_use]
    pub fn explored(&self, at: [i32; 3]) -> bool {
        let [x, y, z] = at;
        self.base(at).is_some()
            && self
                .explored
                .explored(x, y, u8::try_from(z).unwrap_or(u8::MAX))
    }

    /// The record index of the hero the live part has on `at`.
    #[must_use]
    pub fn hero_at(&self, at: Pos) -> Option<u8> {
        self.heroes
            .iter()
            .find(|h| h.at == at && !h.off)
            .map(|h| h.id)
    }

    /// The entrance tile of `tile`'s object (`tile_object_entrance` 0x4FCAA0): itself when it is
    /// an entrance; none for the classes 0, 3, 26 and 36 or without an object; else its object's
    /// first visitable cell on the map (`object_entrance_tile` 0x4FEC30), on its level.
    fn entrance(&self, at: [i32; 3], tile: &Tile) -> Option<[i32; 3]> {
        if tile.entrance {
            return Some(at);
        }
        if [0, 3, 26, 36].contains(&tile.class) {
            return None;
        }
        let (x, y) = tile.object.and_then(|o| self.entrances.get(&o)).copied()?;
        Some([x, y, at[2]])
    }

    /// The hint of the mouse at `at` over the map (0x40B150): the hint tile's by its class
    /// ([`Hover::hint_tile`]).
    #[must_use]
    pub fn hint(&self, at: [i32; 3], middle: bool, selected: Option<Selection>) -> Hint {
        self.hint_tile(at, middle, selected)
            .map_or(Hint::Empty, |tile| self.hint_of(&tile))
    }

    /// The hint of the hint tile `tile` by its class.
    #[must_use]
    pub fn hint_of(&self, tile: &Tile) -> Hint {
        match tile.class {
            0 | 3 | 26 | 36 => match tile.ground {
                0 => Hint::Empty,
                ground => Hint::Object(ground),
            },
            crate::live::HERO_CLASS => {
                tile.hero
                    .and_then(|id| self.hero(id))
                    .map_or(Hint::Empty, |h| Hint::Hero {
                        id: h.0,
                        class: h.1,
                        own_name: h.2,
                    })
            }
            crate::live::TOWN_CLASS => tile
                .word
                .and_then(|w| {
                    self.facts
                        .towns
                        .get(usize::try_from(w).unwrap_or(usize::MAX))
                })
                .map_or(Hint::Empty, |(name, kind)| Hint::Town {
                    name: name.clone(),
                    kind: *kind,
                }),
            MONSTER if tile.entrance => Hint::Monster {
                creature: tile.subclass,
                count: tile.word.unwrap_or(0) & COUNT,
            },
            // Off its entrance the original's case 54 jumps to the tail without writing the
            // message buffer (0x40C33E, 0x40C342), so its bar shows the buffer's last text; the
            // client's fix shows nothing (MCL-Q27 (a), as MCL-Q21's family; T7b2, F3-2).
            MONSTER => Hint::Empty,
            class if tile.entrance && VISITS.contains(&class) => self.visits(class, tile),
            class => self.contents(class, tile),
        }
    }

    /// This mouse-over with the game's facts `facts` in its own's place and object `object`'s owner
    /// `owner` (E24 L3: play's popup of a tile, from the view as it stands at the press).
    #[must_use]
    pub fn with_facts(&self, facts: Facts, (object, owner): (usize, Option<u8>)) -> Self {
        let mut fresh = Self {
            facts,
            ..self.clone()
        };
        fresh.own(object, owner);
        fresh
    }

    /// The hint of a class of the owners' and contents' cases (E24 M3 T6a2b, design §4.12): the
    /// name and what the map, the owners and the facts' [`Content`] give; any other class's name.
    fn contents(&self, class: u32, tile: &Tile) -> Hint {
        let owner = tile
            .object
            .and_then(|o| self.owners.get(o).copied())
            .flatten();
        let content = tile.object.and_then(|o| self.facts.contents.get(&o));
        let hint = match (class, content) {
            (9 | 212, _) => Hint::Keymaster {
                class,
                colour: tile.subclass,
                visited: None,
            },
            (10, _) => Hint::Keymaster {
                class,
                colour: tile.subclass,
                visited: tile
                    .object
                    .filter(|_| tile.entrance)
                    .and_then(|o| self.facts.visits.get(o))
                    .and_then(|v| v.visited),
            },
            (17 | 20, _) => Hint::Dwelling {
                class,
                kind: tile.subclass,
                owner,
            },
            (42, _) => Hint::Lighthouse {
                owner: owner.filter(|_| tile.entrance),
            },
            (79, _) => Hint::Resource(tile.subclass),
            (53, Some(Content::Mine { resource, guards })) => Hint::Mine {
                name: if tile.subclass == ABANDONED {
                    7
                } else {
                    *resource
                },
                owner,
                produces: self.allied(owner, self.viewer).then_some(*resource),
                guards: Guards::of(guards),
            },
            (16 | 24 | 25 | 84 | 85, Some(Content::Bank { visited, guards })) => Hint::Bank {
                bank: match class {
                    24 => 8,
                    84 => 9,
                    85 => 7,
                    25 => 10,
                    _ => u8::try_from(tile.subclass).unwrap_or(u8::MAX),
                },
                mark: match Guards::of(guards) {
                    _ if !visited => BankMark::NotVisited,
                    None => BankMark::Visited,
                    Some(g) => BankMark::Guarded(g),
                },
            },
            (88..=90, Some(&Content::Shrine { known, spell })) if tile.entrance => Hint::Teaches {
                class,
                bonus: (known && spell.is_none())
                    .then(|| u8::try_from(class - 88 + 19).unwrap_or(0)),
                teach: spell.map(|(s, k)| Teach::Spell(s, k)),
                visited: None,
            },
            (
                102,
                Some(&Content::Tree {
                    known,
                    price,
                    visited,
                }),
            ) if tile.entrance => Hint::Teaches {
                class,
                bonus: (known && price.is_none()).then_some(18),
                teach: price.map(Teach::Price),
                visited,
            },
            (113, Some(&Content::WitchHut { known, skill })) if tile.entrance => Hint::Teaches {
                class,
                bonus: (known && skill.is_none()).then_some(12),
                teach: skill.map(|(s, k)| Teach::Skill(s, k)),
                visited: None,
            },
            (
                83,
                Some(Content::Quest {
                    visited: true,
                    seer,
                    quest,
                }),
            ) => Hint::Quest {
                class,
                seer: Some(*seer),
                quest: quest.clone(),
            },
            (
                215,
                Some(Content::Quest {
                    visited: true,
                    quest: Some(quest),
                    ..
                }),
            ) => Hint::Quest {
                class,
                seer: None,
                quest: Some(quest.clone()),
            },
            _ => Hint::Object(class),
        };
        match hint {
            Hint::Teaches {
                class,
                bonus: None,
                teach: None,
                visited: None,
            } => Hint::Object(class),
            hint => hint,
        }
    }

    /// The hint of an entrance of a class of [`VISITS`] (design §4.11): its name, the bonus the
    /// viewer knows and the mark ([`Facts::visits`] of its object); its name alone with neither.
    fn visits(&self, class: u32, tile: &Tile) -> Hint {
        let visit = tile
            .object
            .and_then(|o| self.facts.visits.get(o))
            .copied()
            .unwrap_or_default();
        let bonus = BONUSES
            .iter()
            .find(|(c, _)| *c == class)
            .map(|&(_, n)| n)
            .filter(|_| visit.known);
        if bonus.is_none() && visit.visited.is_none() {
            return Hint::Object(class);
        }
        Hint::Visits {
            class,
            bonus,
            visited: visit.visited,
        }
    }

    /// A hero's index, class and own name, from the map's heroes or the viewer's list.
    fn hero(&self, id: u8) -> Option<(u8, u8, bool)> {
        self.heroes
            .iter()
            .find(|h| h.id == id)
            .map(|h| (h.id, h.class, h.own_name))
            .or_else(|| self.facts.hero_list.iter().copied().find(|h| h.0 == id))
    }

    /// Whether colours `a` and `b` share a team.
    fn allied(&self, a: Option<u8>, b: u8) -> bool {
        let team = |c: u8| self.facts.teams.get(usize::from(c)).copied();
        a.is_some_and(|a| team(a).is_some() && team(a) == team(b))
    }

    /// The cursor of the mouse at `at` over the map on the viewing player's turn
    /// (`adventure_mouse_move` 0x40E392 on), with the selected hero `selected` (none: a town or
    /// nothing selected); `reach`: the facts' reach is the selected hero's where it stands (none
    /// after it walked: the engine's from M4), else no tile is reached.
    #[must_use]
    pub fn cursor(&self, at: [i32; 3], selected: Option<Selection>, reach: bool) -> Cursor {
        let cost = self.facts.reach.get(&(at[0], at[1])).filter(|_| reach);
        let points = selected.map_or(0, |s| s.points);
        let days = cost.map(|&cost| days(cost, points, self.facts.day_points));
        let level = u8::try_from(at[2]).unwrap_or(u8::MAX);
        let guarded = self.facts.guarded.explored(at[0], at[1], level)
            || (self.current(at, selected)).is_some_and(|tile| self.armed(&tile));
        self.cursor_in(at, selected, days, guarded)
    }

    /// The cursor over `at` on another player's turn (`view_mouse_tile` 0x40DEB0, read whole; E24
    /// M8 T5b2c1, design-m8 §8.24), on a tile the viewer explored: a town of a human player here
    /// (the viewer's own: a server's game seats one human a machine) the town's, its action 3
    /// while `town_selected`, else 5; a hero only of a human player here who is the current
    /// player (never on another's turn: 0x40E1AD) the hero's; anything else the arrow.
    #[must_use]
    pub fn waiting_cursor(&self, at: [i32; 3], town_selected: bool) -> Cursor {
        match self.current(at, None).filter(|_| self.explored(at)) {
            Some(tile)
                if tile.class == crate::live::TOWN_CLASS && tile.owner == Some(self.viewer) =>
            {
                Cursor {
                    frame: frame::TOWN,
                    action: if town_selected { 3 } else { 5 },
                }
            }
            _ => Cursor {
                frame: frame::ARROW,
                action: -1,
            },
        }
    }

    /// The entrance of the town of `owner`'s that `at` shows, on a tile the viewer explored (E24
    /// M8 T5b2c1: a click on another player's turn selects it); none for any other tile.
    #[must_use]
    pub fn town_door(&self, at: [i32; 3], owner: u8) -> Option<[i32; 3]> {
        let tile = self
            .current(at, None)
            .filter(|t| self.explored(at) && t.class == crate::live::TOWN_CLASS)
            .filter(|t| t.owner == Some(owner))?;
        Some(self.entrance(at, &tile).unwrap_or(at))
    }

    /// The entrance of the Shipyard that `at` shows, on a tile the viewer explored (E24 M6 T9: a
    /// click on one of the team's uses it).
    #[must_use]
    pub fn shipyard_door(&self, at: [i32; 3]) -> Option<[i32; 3]> {
        self.current(at, None)
            .filter(|t| self.explored(at) && t.class == SHIPYARD)
            .and_then(|tile| self.entrance(at, &tile))
    }

    /// The entrance of the town of an ally of `owner`'s that `at` shows, on a tile the viewer
    /// explored (E24 M8 T10, design-m8 §8.57: `tile_click_path` 0x40AB2C takes the shown player's
    /// team's towns); none for one of its own or any other tile.
    #[must_use]
    pub fn ally_door(&self, at: [i32; 3], owner: u8) -> Option<Pos> {
        let tile = self
            .current(at, None)
            .filter(|t| self.explored(at) && t.class == crate::live::TOWN_CLASS)
            .filter(|t| t.owner != Some(owner) && self.allied(t.owner, owner))?;
        let [x, y, z] = self.entrance(at, &tile).unwrap_or(at);
        let byte = |v: i32| u8::try_from(v).unwrap_or(u8::MAX);
        Some(Pos {
            x: byte(x),
            y: byte(y),
            z: byte(z),
        })
    }

    /// [`Hover::cursor`] with the days the selected hero's path to the tile takes, 0 today (none: the
    /// tile not reached), and whether a monster guards it, or an army the town or garrison it is the
    /// entrance of (`guarded`: one kind, the attack; E24 L5): in play the host's (E24 M5
    /// T4a and T11d, `crate::reach`; past today's reach since E24 M8, design-m8 §8.62), else the
    /// facts'. The original's days end at 3 (0x40E9AF).
    #[must_use]
    pub fn cursor_in(
        &self,
        at: [i32; 3],
        selected: Option<Selection>,
        days: Option<u32>,
        guarded: bool,
    ) -> Cursor {
        let arrow = Cursor {
            frame: frame::ARROW,
            action: -1,
        };
        let Some(tile) = self.current(at, selected).filter(|_| self.explored(at)) else {
            return arrow;
        };
        let ours = |owner: Option<u8>| self.allied(owner, self.viewer);
        let Some(hero) = selected else {
            // No hero selected (0x40E570): a town of the team, a hero of the player's own, a
            // shipyard of the team.
            return match tile.class {
                crate::live::TOWN_CLASS if ours(tile.owner) => Cursor {
                    frame: frame::TOWN,
                    action: 3,
                },
                crate::live::HERO_CLASS if tile.owner == Some(self.viewer) => Cursor {
                    frame: frame::HERO,
                    action: 2,
                },
                SHIPYARD if tile.owner.is_some() && ours(tile.owner) => Cursor {
                    frame: frame::BOARD,
                    action: 8,
                },
                _ => arrow,
            };
        };
        let mine = [
            i32::from(hero.at.x),
            i32::from(hero.at.y),
            i32::from(hero.at.z),
        ];
        if mine[2] != at[2] {
            return arrow;
        }
        if mine == at {
            return Cursor {
                frame: frame::HERO,
                action: 2,
            };
        }
        let boat = self
            .heroes
            .iter()
            .find(|h| h.id == hero.id)
            .is_some_and(|h| h.boat);
        if tile.blocked {
            // 0x40E730: a town's or shipyard's body of the team; else the arrow.
            return match tile.class {
                crate::live::TOWN_CLASS if ours(tile.owner) => Cursor {
                    frame: frame::TOWN,
                    action: 5,
                },
                SHIPYARD if tile.owner.is_some() && ours(tile.owner) => Cursor {
                    frame: frame::BOARD,
                    action: 8,
                },
                _ => arrow,
            };
        }
        // 0x40E862: water from land only to a hero, a boat or a shipwreck there; from a boat
        // only water or the coast.
        let shore = [crate::live::HERO_CLASS, crate::live::BOAT_CLASS, SHIPWRECK];
        if !boat && tile.water && !(tile.entrance && shore.contains(&tile.class)) {
            return arrow;
        }
        if boat && !tile.water && tile.class != COAST {
            return arrow;
        }
        // 0x40E91B: the pathfinder's node of the tile; the days by the points left.
        let Some(days) = days.map(|d| d.min(LAST_DAY)) else {
            return arrow;
        };
        let mut action = 1;
        let kind = match tile.class {
            COAST if boat => frame::DISEMBARK,
            crate::live::BOAT_CLASS if !boat => frame::BOARD,
            crate::live::BOAT_CLASS => {
                action = -1;
                frame::ARROW
            }
            crate::live::HERO_CLASS if ours(tile.owner) => frame::EXCHANGE,
            crate::live::HERO_CLASS | MONSTER => frame::ATTACK,
            _ => kind(&tile, guarded, boat),
        };
        let frame = if boat && kind == frame::SAIL_VISIT {
            kind + days
        } else {
            kind + frame::DAY * days
        };
        Cursor { frame, action }
    }

    /// Whether a monster the map shows guards `at` (ADV-MON-005; `find_guarding_monster` 0x41A460): one on a
    /// tile around it, on water with the tile alone, not in the row above an entrance that is none
    /// from there ([`FROM_ABOVE`]). For the tiles past the host's reach, which names its own.
    #[must_use]
    pub fn guarded(&self, at: [i32; 3], selected: Option<Selection>) -> bool {
        let [x, y, z] = at;
        self.current(at, selected).is_some_and(|tile| {
            let closed = tile.entrance && !FROM_ABOVE.contains(&tile.class);
            (-1..=1)
                .flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
                .filter(|&(_, dy)| !(closed && dy == -1))
                .filter_map(|(dx, dy)| self.current([x + dx, y + dy, z], selected))
                .any(|t| t.entrance && t.class == MONSTER && t.water == tile.water)
        })
    }

    /// Whether `tile` is the entrance of a town or garrison of another team that holds an army by
    /// the facts (0x40EAD7, 0x40EB40: the attack's kind, as a guarded tile's).
    fn armed(&self, tile: &Tile) -> bool {
        let held = || tile.object.and_then(|o| self.facts.armed.get(o));
        [GARRISON, crate::live::TOWN_CLASS].contains(&tile.class)
            && tile.entrance
            && !self.allied(tile.owner, self.viewer)
            && held() == Some(&true)
    }
}

/// The kind of a tile without a case of its own (`tile_cursor_kind` 0x40E280): a `guarded`
/// tile the attack, but an entrance of an object entered from beside it; from a boat a visit on
/// water, else the sail; on land a visit of an entrance (on water a shipwreck's), else the move.
fn kind(tile: &Tile, guarded: bool, boat: bool) -> u32 {
    if guarded && !(tile.entrance && NOT_ENTERED.contains(&tile.class)) {
        return frame::ATTACK;
    }
    match (boat, tile.entrance, tile.water) {
        (true, true, true) => frame::SAIL_VISIT,
        (true, ..) => frame::BOARD,
        (false, true, false) => frame::VISIT,
        (false, true, true) if tile.class == SHIPWRECK => frame::VISIT,
        _ => frame::MOVE,
    }
}

/// The monsters' class (54).
pub const MONSTER: u32 = 54;
/// An abandoned mine's subclass of class 53 (7: the load makes class 220 one).
pub const ABANDONED: u32 = 7;
/// A monster's count's bits of its word.
pub const COUNT: u32 = 0xFFF;
/// The garrisons' class (33).
pub const GARRISON: u32 = 33;
/// The shipyards' class (87).
pub const SHIPYARD: u32 = 87;
/// The shipwrecks' class (85).
pub const SHIPWRECK: u32 = 85;
/// The coast's class (3).
pub const COAST: u32 = 3;

impl Hover {
    /// The selected hero at a still's start as `kingdom` gives it (E24 M4 T3b2): the hero list's
    /// selected one ([`Facts::hero_list`]) where the live part's heroes have it, with its points;
    /// none for a town, nothing or a hero the live part does not have.
    #[must_use]
    pub fn start_selection(&self, kingdom: &Kingdom) -> Option<Selection> {
        let Selected::Hero(i) = kingdom.selected else {
            return None;
        };
        let id = self.facts.hero_list.get(i)?.0;
        let at = self.heroes.iter().find(|h| h.id == id)?.at;
        Some(Selection {
            id,
            at,
            lifted: false,
            points: kingdom.heroes.get(i).map_or(0, |h| h.points),
        })
    }

    /// What differs between this mouse-over and `theirs` over every tile either has explored
    /// (E24 M4 T3b2: a record's start against a capture's): whether it is explored, the hint's
    /// text (by `names` and `texts`, the hero names the map gives) and the cursor's frame and
    /// action, each with its selected hero by its own `kingdom`. Each tile that differs in a
    /// hint is named with both texts, the first [`NAMED`]; the cursors that differ are counted.
    #[must_use]
    pub fn differences(
        &self,
        kingdom: &Kingdom,
        theirs: &Self,
        their_kingdom: &Kingdom,
        names: &BTreeMap<u8, String>,
        texts: &Catalogue,
    ) -> Vec<String> {
        let (ours_selected, theirs_selected) = (
            self.start_selection(kingdom),
            theirs.start_selection(their_kingdom),
        );
        let mut found = Vec::new();
        if ours_selected != theirs_selected {
            found.push(String::from("the selected hero differs"));
        }
        let (mut hints, mut cursors, mut explored) = (0usize, 0usize, 0usize);
        let side = to_i32(self.size);
        for z in 0..to_i32(self.levels) {
            for y in 0..side {
                for x in 0..side {
                    let at = [x, y, z];
                    let seen = self.explored(at);
                    if seen != theirs.explored(at) {
                        explored += 1;
                        continue;
                    }
                    if !seen {
                        continue;
                    }
                    let a = self.hint(at, false, ours_selected).text(names, texts);
                    let b = theirs.hint(at, false, theirs_selected).text(names, texts);
                    if a != b {
                        hints += 1;
                        if hints <= NAMED {
                            found.push(alloc::format!(
                                "the hint over ({x}, {y}, {z}) differs: {a:?}, not {b:?}"
                            ));
                        }
                    }
                    if self.cursor(at, ours_selected, true)
                        != theirs.cursor(at, theirs_selected, true)
                    {
                        cursors += 1;
                    }
                }
            }
        }
        if explored > 0 {
            found.push(alloc::format!("{explored} tiles' explored differ"));
        }
        if hints > NAMED {
            found.push(alloc::format!("{} more hints differ", hints - NAMED));
        }
        if cursors > 0 {
            found.push(alloc::format!("the cursor over {cursors} tiles differs"));
        }
        found
    }
}

/// How many tiles whose hints differ [`Hover::differences`] names.
pub const NAMED: usize = 5;

/// The most days the cursor shows (0x40E9AF).
const LAST_DAY: u32 = 3;

/// The days a path of `cost` takes beyond today with `points` left and `day` points a day
/// (0x40E98F): 0 within the points, else one more for each day's points beyond, at most 3.
#[must_use]
pub fn days(cost: u32, points: i32, day: i32) -> u32 {
    let cost = i64::from(cost);
    let points = i64::from(points);
    if cost <= points {
        return 0;
    }
    let more = (cost - points - 1)
        .checked_div(i64::from(day))
        .unwrap_or(0)
        .saturating_add(1);
    u32::try_from(more.clamp(0, i64::from(LAST_DAY))).unwrap_or(LAST_DAY)
}

/// The special ground of a tile whose draw list is `entries` (0x4FCE20): the class of the
/// topmost object among [`GROUNDS`], 0 none.
fn ground(records: &Records, art: &MapArt, live: &Live, entries: &[Entry]) -> u32 {
    entries
        .iter()
        .rev()
        .filter_map(|e| records.classes(art, live, e).map(|(class, _, _)| class))
        .find(|c| GROUNDS.contains(c))
        .unwrap_or(0)
}

fn to_i32(v: usize) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

/// The objects' entrance tiles (`object_entrance_tile` 0x4FEC30), by object.
fn entrances(art: &MapArt) -> BTreeMap<usize, (i32, i32)> {
    (0..art.objects.len())
        .filter_map(|i| objects::entrance(art, i).map(|at| (i, at)))
        .collect()
}

/// The panels' items as the mouse finds them (`dialog_item_at` 0x5FF3E0: the last in the dialog's
/// order whose box holds the point and whose state takes the mouse, bit 0x2 without 0x8 or
/// 0x1000): the adventure dialog's items in their order, then the chat's edit over the status
/// bar. The resource bar's and the status window's items are panels of their own, not searched
/// (observed, design §4.10: inside the status window the area under it, its hint).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PanelItems {
    /// The items' ids and boxes on the screen (left, top, right, bottom; the last two
    /// exclusive), in the order searched last to first.
    items: Vec<(u16, [i32; 4])>,
    /// The status window's box (its picture 2000's: E24 M3 T6b2, design §4.14): its items, the
    /// dialog's newest, take a press before every other.
    status: Option<[i32; 4]>,
    /// The resource bar's items that have a right-click text (E24 L3: the amounts, each one's
    /// picture's area and the date): their pair ([`bar_pair`]) and box, taking a press before the
    /// dialog's own items.
    bar: Vec<(u8, [i32; 4])>,
}

/// The resource bar's item `item`'s pair of texts (`panel_hint_index` 0x402C50: the amounts' and
/// their areas', gold's first, then the date's); none for its picture and the client's own.
const fn bar_pair(item: u16) -> Option<u8> {
    match item {
        1001..=1006 => Some((item - 1001) as u8 + 19),
        1009..=1014 => Some((item - 1009) as u8 + 19),
        1007 | 1015 => Some(18),
        1008 => Some(25),
        _ => None,
    }
}

impl PanelItems {
    /// The items of `layout`.
    #[must_use]
    pub fn new(layout: &AdventureLayout) -> Self {
        let [px, py] = layout.dialog.place;
        let mut items: Vec<(u16, [i32; 4])> = layout
            .dialog
            .items
            .iter()
            .filter_map(|item| {
                let ([x, y], [w, h]) = item.area()?;
                let (x, y) = (px.saturating_add(x), py.saturating_add(y));
                Some((item.id(), [x, y, x.saturating_add(w), y.saturating_add(h)]))
            })
            .collect();
        // The chat's edit 38, added after the status bar over its box (0x5541A0).
        if let Some(&(_, bar)) = items.iter().find(|(i, _)| *i == id::STATUS_BAR) {
            items.push((id::EDIT, bar));
        }
        let [sx, sy] = layout.status_hero.place;
        let status = layout
            .status_hero
            .items
            .iter()
            .find(|i| i.id() == STATUS_PICTURE)
            .and_then(|i| i.area())
            .map(|([x, y], [w, h])| {
                let (x, y) = (sx.saturating_add(x), sy.saturating_add(y));
                [x, y, x.saturating_add(w), y.saturating_add(h)]
            });
        let [bx, by] = layout.resource_bar.place;
        let bar = (layout.resource_bar.items.iter())
            .filter_map(|item| {
                let told = bar_pair(item.id()).zip(item.area());
                told.map(|(pair, ([x, y], [w, h]))| {
                    let (x, y) = (bx.saturating_add(x), by.saturating_add(y));
                    (pair, [x, y, x + w, y + h])
                })
            })
            .collect();
        Self { items, status, bar }
    }

    /// The pair of texts of the resource bar's item under `point`, if one with a text lies there.
    #[must_use]
    pub fn in_bar(&self, [x, y]: [i32; 2]) -> Option<u8> {
        (self.bar.iter())
            .find(|(_, [l, t, r, b])| (*l..*r).contains(&x) && (*t..*b).contains(&y))
            .map(|&(pair, _)| pair)
    }

    /// The box of item `id` (left, top, right, bottom; the last two exclusive), if the dialog
    /// has it.
    #[must_use]
    pub fn area(&self, id: u16) -> Option<[i32; 4]> {
        self.items.iter().find(|(i, _)| *i == id).map(|&(_, b)| b)
    }

    /// Whether the status window's box holds `point` (its items, ids 2000 to 2200, the dialog's
    /// newest: `dialog_send_to_items` 0x5FEDE0 gives them the press first; E24 M3 T6b2).
    #[must_use]
    pub fn in_status(&self, [x, y]: [i32; 2]) -> bool {
        self.status
            .is_some_and(|[l, t, r, b]| (l..r).contains(&x) && (t..b).contains(&y))
    }

    /// Whether the box of item `id` holds `point` (a button held down follows the mouse in and
    /// out of its own box: `def_button_message` 0x456356).
    #[must_use]
    pub fn holds(&self, id: u16, point: [i32; 2]) -> bool {
        self.items.iter().any(|&(i, [l, t, r, b])| {
            i == id && (l..r).contains(&point[0]) && (t..b).contains(&point[1])
        })
    }

    /// The item under the mouse at `point`: the last whose box holds it among those `takes` lets
    /// take the mouse; none over no item.
    #[must_use]
    pub fn at(&self, point: [i32; 2], takes: impl Fn(u16) -> bool) -> Option<u16> {
        let inside =
            |[l, t, r, b]: [i32; 4]| (l..r).contains(&point[0]) && (t..b).contains(&point[1]);
        self.items
            .iter()
            .rev()
            .find(|&&(i, b)| inside(b) && takes(i))
            .map(|&(i, _)| i)
    }
}

/// The status window's picture, which every kind's panel starts with at its place and size
/// (`AdStat*.pcx`, 0x5AA470: 176 × 166).
const STATUS_PICTURE: u16 = 2000;

/// Whether the adventure dialog's item `item` takes the mouse for `kingdom` with `buttons` on a
/// map of `levels` levels (its state's bit 0x2 without 0x8; read from the running original's
/// items, design §4.10): a disabled button not ([`panels::disabled`]), but the quest log (its
/// state 0x20, still taking it); a list's picture and bars only in a slot holding a hero or a
/// town; the hero list's selection frames always; every other item.
#[must_use]
pub fn takes(item: u16, kingdom: &Kingdom, buttons: Buttons, levels: usize) -> bool {
    let [heroes_top, towns_top] = kingdom.tops;
    let slot = |first: u16| usize::from(item.saturating_sub(first));
    match item {
        id::QUESTS => true,
        i if (id::PORTRAITS..id::PORTRAITS + 15).contains(&i) => {
            heroes_top.saturating_add(slot(id::PORTRAITS) % SLOTS) < kingdom.heroes.len()
        }
        i if (id::TOWN_PICTURES..id::TOWN_PICTURES + 5).contains(&i) => {
            towns_top.saturating_add(slot(id::TOWN_PICTURES)) < kingdom.towns.len()
        }
        i => !panels::disabled(kingdom, buttons, levels)
            .iter()
            .any(|&(d, off)| d == i && off),
    }
}

/// The status bar's hint over the panels' item `item` (`adventure_panel_hint` 0x403010; none:
/// no item): a hero list's slot its hero's (`map.hint.hero`), a town list's its town's
/// (`map.hint.town`), each by `facts` (none without them), nothing in an empty slot; another item
/// its pair of Help.txt's (0x402C50), if it has one.
#[must_use]
pub fn panel_hint(item: Option<u16>, kingdom: &Kingdom, facts: Option<&Facts>) -> Hint {
    let Some(item) = item else {
        return Hint::Empty;
    };
    let [heroes_top, towns_top] = kingdom.tops;
    let hero_slot = match item {
        15..=19 => Some(item - 15),
        20..=24 => Some(item - 20),
        25..=29 => Some(item - 25),
        39..=43 => Some(item - 39),
        _ => None,
    };
    if let Some(slot) = hero_slot {
        return facts
            .and_then(|f| {
                f.hero_list
                    .get(heroes_top.saturating_add(usize::from(slot)))
            })
            .map_or(Hint::Empty, |&(id, class, own_name)| Hint::Hero {
                id,
                class,
                own_name,
            });
    }
    if let 32..=36 = item {
        return facts
            .and_then(|f| {
                let town = f
                    .town_list
                    .get(towns_top.saturating_add(usize::from(item - 32)))?;
                f.towns.get(*town)
            })
            .map_or(Hint::Empty, |(name, kind)| Hint::Town {
                name: name.clone(),
                kind: *kind,
            });
    }
    match item {
        1..=14 => Hint::Panel(u8::try_from(item - 1).unwrap_or(0)),
        30 => Hint::Panel(15),
        31 => Hint::Panel(16),
        id::STATUS_BAR => Hint::Panel(26),
        _ => Hint::Empty,
    }
}

/// The status bar's hint of a still with the mouse parked at `point` (the staging's last move,
/// off the view): the panel's item's there ([`panel_hint`]).
#[must_use]
pub fn parked_hint(layout: &AdventureLayout, live: &Live, levels: usize, point: [i32; 2]) -> Hint {
    let panels = PanelItems::new(layout);
    let buttons = live
        .buttons
        .unwrap_or_else(|| Buttons::of(&live.kingdom, &live.path));
    let item = panels.at(point, |i| takes(i, &live.kingdom, buttons, levels));
    panel_hint(item, &live.kingdom, live.hover.as_ref())
}

#[cfg(test)]
pub(crate) mod tests;
