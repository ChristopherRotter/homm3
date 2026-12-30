//! The live part of a map (E24 M1 T2, *provisional*: T4 and T5 settle what the drawing needs):
//! what changes in play and what the map file leaves to the game's start. Which objects stand,
//! what a random object became (the original draws them at the game's start, and the harness saw
//! the draws differ from run to run: E17 design §6.3), the owners, the heroes and the boats
//! (they have no draw lists, E24 design §2.3), the viewer and the tiles it has explored (§1.5),
//! the path shown (§2.10) and the moment (§1.6). In M1 a comparison fills it from the original's
//! memory (`h3mem.py`); [`Live::at_start`] gives what a map's start holds without a draw; from M4
//! on the engine fills it.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_map::RawMap;
use h3_map::model::{Body, Buildings, Pos};

use crate::art::{CELLS, MapArt, TemplateArt};
use crate::hover::{Facts, Hint};
use crate::levels::LevelUp;
use crate::minimap::Shown;
use crate::tables::{self, TownArt};
use crate::timeline::CastSeen;

/// The live part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    /// One per map object, in the map's order ([`MapArt::objects`]).
    pub objects: Vec<LiveObject>,
    /// The heroes on the map.
    pub heroes: Vec<LiveHero>,
    /// The boats without a hero.
    pub boats: Vec<LiveBoat>,
    /// The viewing player's colour (0–7): the explored tiles' bit, the corner gems' frame, the
    /// frame picture's colours (E24 design §1.1, §1.5, §1.9).
    pub viewer: u8,
    /// The tiles the viewer has explored.
    pub explored: Explored,
    /// The path shown, its arrows by tile (E24 M1 T5b2, design §2.10); empty when none is shown.
    pub path: Vec<Arrow>,
    /// The moment drawn.
    pub moment: Moment,
    /// The walk's part of the draw (E24 M2 T3b, design §3.5, §3.8): the view's pixel offset and
    /// the selected hero lifted off its tile; none in a still (`Walking::default`).
    pub walking: Walking,
    /// The heroes off the map (E24 M4 T5b2: a battle lost; since E24 M4 T6, R1-5, another
    /// player's hero lost in sight), by their indexes in [`Live::heroes`]: drawn nowhere, on the
    /// view or the minimap; none in a still.
    pub left: Vec<usize>,
    /// What the adventure screen's panels show of the viewer's kingdom (E24 M3 T2a, design
    /// §4.1).
    pub kingdom: Kingdom,
    /// Move hero's and next hero's states as a timeline last set them (E24 M3 T2a: a walk
    /// changes them at its own moments, `h3_map_view::timeline`); none: as the kingdom and the
    /// path give them ([`Buttons::of`]).
    pub buttons: Option<Buttons>,
    /// The minimap as a timeline last drew it (E24 M3 T3b, design §4.4: a scroll, a hero's
    /// selection and each step's end draw it again, a step's frames do not); none: at the view
    /// and with the heroes where they stand (a still).
    pub minimap: Option<Shown>,
    /// The game's facts the mouse-over reads (E24 M3 T6a1, design §4.10: the `[hover]` table of
    /// a comparison's live part, from the original's memory; the engine's from M4); none: the
    /// cursor over the map is the arrow and the hints of the map and of the lists' slots empty.
    pub hover: Option<Facts>,
    /// The status bar's hint as a timeline last set it (E24 M3 T6a1); none: the panels' hint at
    /// the pointer (a still).
    pub hint: Option<Hint>,
    /// What choosing each of the kingdom's heroes and towns shows (E24 M3 T6b1): a comparison's
    /// `[chosen]` table, empty for a live part written before.
    pub chosen: Chosen,
    /// The panels' buttons shown pressed, in their click frames (E24 M3 T6b1: a press held by the
    /// mouse or by a hotkey), by id in order; none in a still.
    pub pressed: Vec<u16>,
    /// The turns' starts a recording reaches, in order (E24 M4 T1a, design §5.1: a comparison's
    /// `[[turn]]` tables; the engine's events from Part B): what the next day shows.
    pub turns: Vec<Turn>,
    /// A computer player's turn shown (E24 M4 T1b2, design §5.2, *provisional*: from its start,
    /// `covered_view_redraw` 0x4CA5B0, to the next human's, `adventure_full_update` 0x417478):
    /// sleep, move hero, cast a spell and End Turn disabled (the layout's `[panels]` `computer`)
    /// and the shield (`aishield.pcx`, `ai_shield_draw` 0x4CA780) in the minimap's place.
    pub computer: bool,
    /// Another player's turn taking the map's input (E24 M8 T5b2c1, design-m8 §8.24, a server's
    /// view): as [`Live::computer`]'s four buttons disabled, but no shield: the minimap drawn,
    /// scrolled and clicked as on the viewer's own turn, whoever plays (§8.57, MCL-Q194 (b)).
    pub waiting: bool,
    /// An uncovered human's start shown before its redraw (E24 M7 T6c3b, design-m7 §7.48: the
    /// boxes of `player_turn_start` 0x4CC7D0's events open before `adventure_full_update`): as
    /// [`Live::computer`]'s four buttons still drawn disabled, but no shield (the human's start
    /// drew the minimap over it, 0x413790 at 0x4C786C).
    pub started: bool,
    /// The level-ups a recording reaches, in order (E24 M4 T2c, design §5.5, *provisional*: a
    /// comparison's `[[level_up]]` tables, the original's random draws; the engine's from Part
    /// B): what each level's dialog shows.
    pub level_ups: Vec<LevelUp>,
    /// The spells a recording casts on the map, in order (E24 M4 T2d3, design §5.8,
    /// *provisional*: a comparison's `[[cast]]` tables, what the original's memory showed of each;
    /// the engine's from Part B).
    pub casts: Vec<Cast>,
    /// The popups a recording's right presses on the map show, in order (E24 M6 T9, design-m6
    /// §6.58: a comparison's `[[popup]]` tables; play's the host's).
    pub popups: Vec<crate::popup::Told>,
    /// A hot seat's hand-overs a recording reaches, in order (E24 M5 T5, design §5.31,
    /// *provisional*: a comparison's `[[seat]]` tables): each new human's view as its start shows
    /// it.
    pub seats: Vec<Seat>,
    /// A hot seat's covered view drawn (E24 M5 T5, design §5.31); none: the view as it is.
    pub covered: Option<Covered>,
    /// The screen chat's lines over the view, oldest first (E24 M5 T5 part five, design §5.32:
    /// a timeline's turn's warnings; since E24 M8 T5b2c4b every line, `crate::clock::Said`); none
    /// in a still.
    pub chat: Vec<crate::clock::Said>,
    /// The chat edit over the status bar while a line is typed (E24 M8 T5b2c4b, design-m8 §8.30);
    /// none in a still.
    pub edit: Option<h3_ui::edit::Edit>,
}

/// A hot seat's hand-over (E24 M5 T5, design §5.31, *provisional*): a comparison's `[[seat]]`
/// table, read in the millisecond the colour shown changed (`h3map.py`'s `seat_toml`): what the
/// new human's start shows after its cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// The recording's millisecond.
    pub at: u32,
    /// The colour shown from then (`shown_player` 0x69778C), the new current player's.
    pub shown: u8,
    /// The humans the game was begun with (`begin_humans` 0x699274).
    pub humans: u8,
    /// Its kingdom as memory holds it then (no selection yet: its start chooses one).
    pub kingdom: Kingdom,
    /// The tiles it has explored.
    pub explored: Explored,
    /// Its selection's window as its start's date window first gives way to it (the table's
    /// `selection`, E24 M5 T5 part three); none: not shown in the recording.
    pub selection: Option<Status>,
}

/// A hot seat's covered view as the screen shows it (E24 M5 T5, design §5.31,
/// `covered_view_new_week` 0x4CA840, *provisional*): every tile drawn unexplored from the map's
/// corner, the lists' slots empty, the resource bar blank but the date, the shield in the
/// minimap's place; the buttons as the last draw left them in the new viewer's colours
/// ([`Live::viewer`]), the frame's picture in the colours it was last drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Covered {
    /// The colour the frame's picture was last drawn in (the cover draws no frame).
    pub frame: u8,
    /// The resource bar's date (the new turn's).
    pub date: Date,
    /// The quest log's button's state by the new viewer (`quest_log_state` 0x4039B0).
    pub quests: bool,
    /// The resource bar drawn with these amounts (a timed event's resources at the start,
    /// MCL-Q71: recorded, `seat-timed-event`); none: blank.
    pub resources: Option<[i32; 7]>,
    /// The start's first steps done (`minimap_redraw` 0x4C786C over the shield, sleep, cast and
    /// End Turn enabled 0x4C787C, move hero as it stood): what a start's box shows over the cover.
    pub started: bool,
    /// The lists drawn over it (E24 M5 T6c, design §5.34: a computer's attack's cover after its
    /// box and the wait, `covered_view_new_week` 0x4CA9A4 to 0x4CA9D0, recorded reaching the
    /// screen): the kingdom's slots, not empty.
    pub lists: bool,
    /// What the boxes over a hand-over's cover after its wait showed of the lists drawn there
    /// again (E24 M7 T6c3, design-m7 §7.47: `covered_view_new_week` 0x4CA9A4 to 0x4CA9D0 draws
    /// both lists after the wait but shows nothing; a box's place and shadow, shown as it opens and
    /// closes, show what lies under them): the rectangle (left, top, right, bottom, the last two
    /// exclusive) holding every box's so far, each slot of the lists meeting it the kingdom's.
    pub shown: Option<[i32; 4]>,
}

/// A spell cast on the map through the spell book (E24 M4 T2d3, design §5.8, *provisional*): a
/// comparison's `[[cast]]` table, as the harness reads memory from the book's close to the
/// millisecond the hero's mana changed (`h3map.py`'s `cast_toml`); from Part B the engine's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cast {
    /// The book's close: the click on the spell's place.
    pub at: u32,
    /// The spell the book answered (0 to 69: 0 Summon Boat); since E24 M6 T5f1 (design-m6
    /// §6.29) [`crate::casts::CLOSED`] for the book closed with no spell (the harness's −1:
    /// Escape, Enter or its close button), at the key's press or the click.
    pub spell: u8,
    /// The millisecond the hero's mana changed, the cost spent; none: it never did. In play
    /// ([`Cast::played`]) only whether it was spent: at the millisecond the drawing reaches.
    pub spent: Option<u32>,
    /// The hero's mana then (at the end when it never changed).
    pub mana: i32,
    /// The boats moved or made since the book opened, in the harness's order.
    pub boats: Vec<Summoned>,
    /// The GENRLTXT record of the box the cast showed from the book's close on (E24 M6 T5d1,
    /// design-m6 §6.23: a refusal's or a failure's, `crate::casts::CastBox`); none: none (a table
    /// recorded before T5d1 has no `told`).
    pub told: Option<u16>,
    /// The selected hero's tile at the cost's millisecond (at the end when it was never spent;
    /// E24 M6 T5d2b1, design-m6 §6.25: Town Portal's landing, the town's entrance); none without
    /// a hero selected (a table recorded before T5d2b1 has no `to`).
    pub to: Option<Pos>,
    /// The tiles the current player explored since the book opened (E24 M6 T5d2b1: the landing's
    /// `reveal_disk` 0x49D160), by level, row and column; none in a table recorded before.
    pub revealed: Vec<Pos>,
    /// The boats in use as the book opened and no longer (E24 M6 T5e, design-m6 §6.27: Scuttle
    /// Boat's), their tiles; none in a table recorded before.
    pub scuttled: Vec<Pos>,
    /// Town Portal's town list from Advanced as it opened (E24 M6 T5e part B, design-m6 §6.28:
    /// `town_gate_dialog_create` 0x5C1AB0), its towns in its order; none: no list opened.
    pub gate: Option<Vec<GateTown>>,
    /// The engine's answer in play (E24 M6 T5f1, design-m6 §6.29, *provisional*:
    /// `crate::casts::played`): [`Cast::spent`] says only whether the cost was spent, the
    /// drawing spending it at its own millisecond; a recording's table (false) names it.
    pub played: bool,
    /// The selected hero's movement points after the cast as the engine's view gives them in
    /// play (E24 M6 T5f1: Town Portal's landing; since E24 M6 T5f2 Dimension Door's landing and
    /// its failure); none: as memory holds them (a recording's `points`).
    pub points: Option<u32>,
    /// Whether the hero can still move with [`Cast::points`] (E24 M6 T9, ADV-MOV-018: the view's
    /// `OwnMapHero::can_move`); without points unread.
    pub can_move: bool,
    /// Play's cast with a target (E24 M6 T5f2, design-m6 §6.30, *provisional*): the engine's
    /// targets of Dimension Door's or Scuttle Boat's dialog (`GameQuery::CastTargets`), the tiles
    /// its cursor takes; none: a recording's (the map's test) or another spell's.
    pub targets: Option<Vec<Pos>>,
    /// Play's cast with a target answered by the host (E24 M6 T5f2): its facts the engine's
    /// answer to the target chosen in its dialog or Town Portal's list (`crate::casts::answered`);
    /// false while the dialog waits for them ([`crate::timeline::Loop::target_asked`]), and for
    /// every other cast.
    pub answered: bool,
    /// What its reveal told of the map beside [`Cast::revealed`] (E24 M6 T8, R4-3, design-m6
    /// §6.51): play's, from the session's record; nothing in a recording.
    pub seen: CastSeen,
    /// How long the spell's sound plays, ms (E24 M6 T9, design-m6 §6.58), which the cast waits for
    /// (`wait_for_sample` 0x59A4C0): the host's, as it plays it; none without sound (the effects at
    /// volume 0, a silent recording).
    pub sample: Option<u32>,
}

/// A town of Town Portal's list (E24 M6 T5e part B, design-m6 §6.28): its entrance (the landing's
/// tile) and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateTown {
    /// Its entrance.
    pub entrance: Pos,
    /// Its name.
    pub name: TownName,
}

/// A boat a cast moved or made (E24 M4 T2d3): the tile it left (none: made) and the boat where it
/// lies now, its type and facing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summoned {
    /// The tile it was taken off; none for a boat made (`create_boat`).
    pub from: Option<Pos>,
    /// The boat on its new tile.
    pub to: LiveBoat,
}

impl Cast {
    /// A live part's `[[cast]]` table as the harness writes it: `at = <ms>`, `spell = <0 to 69>`,
    /// `spent = <ms, -1 none>`, `mana = <the hero's>` and `boats = [[from x, y, level, to x, y,
    /// level, type, facing], ...]` (from −1, −1, −1 for one made; [`Summoned`]); since E24 M6
    /// T5d1 `told = <GENRLTXT record, -1 none>` (absent: none); since E24 M6 T5d2b1 `to = [x, y,
    /// level]` (−1, −1, −1 or absent: none) and `revealed = [[x, y, level], ...]` (absent:
    /// none); since E24 M6 T5e `scuttled = [[x, y, level], ...]` (absent: none); since T5e part B
    /// `gate = [[x, y, level, name], ...]` (the name `TownName.txt`'s record or the situation's
    /// own text; absent: none); since E24 M6 T5f1 `spell = -1` the book closed with no spell
    /// ([`crate::casts::CLOSED`]); none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let table = value.as_table()?;
        let int = |key: &str| table.get(key)?.as_integer();
        let spent = match int("spent")? {
            -1 => None,
            ms => Some(u32::try_from(ms).ok()?),
        };
        let told = match table.get("told").map(toml::Value::as_integer) {
            None | Some(Some(-1)) => None,
            Some(record) => Some(u16::try_from(record?).ok()?),
        };
        let boats = table
            .get("boats")?
            .as_array()?
            .iter()
            .map(Summoned::read)
            .collect::<Option<_>>()?;
        let to = match table.get("to").map(row) {
            None | Some(Some([-1, -1, -1])) => None,
            Some(tile) => Some(tile.and_then(tile_at)?),
        };
        let tiles = |key: &str| match table.get(key) {
            None => Some(Vec::new()),
            Some(tiles) => tiles
                .as_array()?
                .iter()
                .map(|tile| row(tile).and_then(tile_at))
                .collect::<Option<_>>(),
        };
        let revealed = tiles("revealed")?;
        let scuttled = tiles("scuttled")?;
        let gate = match table.get("gate") {
            None => None,
            Some(towns) => Some(
                towns
                    .as_array()?
                    .iter()
                    .map(GateTown::read)
                    .collect::<Option<_>>()?,
            ),
        };
        let spell = match int("spell")? {
            -1 => crate::casts::CLOSED,
            spell => byte(spell).filter(|&s| s < 70)?,
        };
        Some(Self {
            at: u32::try_from(int("at")?).ok()?,
            spell,
            spent,
            mana: i32::try_from(int("mana")?).ok().filter(|&m| m >= 0)?,
            boats,
            told,
            to,
            revealed,
            scuttled,
            gate,
            played: false,
            points: None,
            can_move: false,
            targets: None,
            answered: false,
            seen: CastSeen::default(),
            sample: None,
        })
    }

    /// Play's book closed at `at` with no spell cast (E24 M6 T5f1, design-m6 §6.29: its close,
    /// Escape or Enter; a spell play does not cast), as a recording's table with `spell = -1`.
    #[must_use]
    pub fn closed(at: u32) -> Self {
        Self {
            at,
            spell: crate::casts::CLOSED,
            spent: None,
            mana: 0,
            boats: Vec::new(),
            told: None,
            to: None,
            revealed: Vec::new(),
            scuttled: Vec::new(),
            gate: None,
            played: true,
            points: None,
            can_move: false,
            targets: None,
            answered: false,
            seen: CastSeen::default(),
            sample: None,
        }
    }

    /// The plain view of the world closed at `at` (E24 M6 T9, design-m6 §6.58: the map's V, no
    /// spell cast): the close's drawing is View Earth's ([`crate::casts::VIEW_EARTH`]) with no
    /// cost spent.
    #[must_use]
    pub fn world(at: u32) -> Self {
        Self {
            spell: crate::casts::VIEW_EARTH,
            ..Self::closed(at)
        }
    }

    /// Whether the cost is spent at `t`: a recording's at its table's millisecond, play's
    /// ([`Cast::played`]) at the one its drawing reaches when the engine spent it.
    #[must_use]
    pub fn spends_at(&self, t: u32) -> bool {
        self.spent.is_some_and(|spent| spent == t || self.played)
    }

    /// A live part's `[[cast]]` tables, each by [`Cast::read`].
    #[must_use]
    pub fn read_all(value: &toml::Value) -> Option<Vec<Self>> {
        value.as_array()?.iter().map(Self::read).collect()
    }
}

impl GateTown {
    /// A row of a `[[cast]]` table's `gate`: `[x, y, level, name]`, the name `TownName.txt`'s
    /// record or a string; none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let [x, y, z, name] = <&[toml::Value; 4]>::try_from(value.as_array()?.as_slice()).ok()?;
        let at = |v: &toml::Value| v.as_integer();
        let entrance = tile_at([at(x)?, at(y)?, at(z)?])?;
        let name = match name {
            toml::Value::String(own) => TownName::Own(own.clone()),
            record => TownName::Record(u16::try_from(record.as_integer()?).ok()?),
        };
        Some(Self { entrance, name })
    }
}

impl Summoned {
    /// A row of a `[[cast]]` table's `boats`: `[from x, y, level, to x, y, level, type, facing]`,
    /// from −1, −1, −1 for one made; none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let [fx, fy, fz, x, y, z, kind, facing] = row(value)?;
        let from = match [fx, fy, fz] {
            [-1, -1, -1] => None,
            _ => Some(Pos {
                x: byte(fx)?,
                y: byte(fy)?,
                z: byte(fz)?,
            }),
        };
        let to = LiveBoat::read(&toml::Value::Array(
            [x, y, z, kind, facing]
                .map(toml::Value::Integer)
                .into_iter()
                .collect(),
        ))?;
        Some(Self { from, to })
    }
}

/// A turn's start (E24 M4 T1a, design §5.1, *provisional*): a comparison's `[[turn]]` table, as the
/// harness reads memory in the millisecond the current player or the date changed (`h3map.py`'s
/// `turn_toml`); from Part B the engine's events. The viewer's next day is drawn from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    /// The recording's millisecond.
    pub at: u32,
    /// The current player's colour.
    pub player: u8,
    /// Its kingdom as the panels show it then (the date, the resources, the heroes' rows with
    /// their points, the towns, the selection, the lists' first slots).
    pub kingdom: Kingdom,
    /// The status window shown then (the date's at its first frame).
    pub status: Status,
    /// The week's kind and name (`week_kind` 0x697750, `week_creature` 0x6983FC).
    pub week: Calendar,
    /// The month's (`month_kind` 0x698834, `month_creature` 0x697748).
    pub month: Calendar,
    /// The heroes standing on the view's level then (E24 M4 T1b1's tables; the current player's
    /// selected hero, lifted, is not among them): where a computer player's moves left them.
    /// None in a table written before (T1a's: no hero moved).
    pub heroes: Option<Vec<LiveHero>>,
    /// The boats without a hero then, as [`Turn::heroes`].
    pub boats: Option<Vec<LiveBoat>>,
}

/// A week's or a month's kind and what names it (`Mem.calendar`'s `[kind, name or creature]`;
/// design §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    /// Kind 0, a normal week or month: its name's number (ArrayTxt's record 43 + n for a week,
    /// 32 + n for a month).
    Named(u16),
    /// Kind 1: a creature's, the creature.
    Creature(u16),
    /// Kind 2: the week of the Deity (the Imp's and the Familiar's), the month of the Plague; a
    /// recording's week of the Deity names its creatures and growth by the client's tables (test
    /// tooling's: `[map.turn] deity`, the original's creature table).
    Special,
    /// Kind 2, a record's week of a building (the Deity of Fire's; E24 M5 T4c, design §5.29): its
    /// level's creature and its upgrade's (none: no such) and what each such dwelling grows more,
    /// the engine's (`Week::Of`), `[2, creature, upgrade, bonus]` (−1 none).
    Deity {
        /// The creatures.
        creatures: [Option<u16>; 2],
        /// The growth more.
        bonus: u16,
    },
}

impl Calendar {
    /// `[kind, n]` as the harness writes it (since E24 M5 T4c a record's week of a building
    /// `[2, creature, upgrade, bonus]`, [`Calendar::Deity`]); none for another kind or a number out
    /// of range.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let numbers: Vec<i64> = value
            .as_array()?
            .iter()
            .map(toml::Value::as_integer)
            .collect::<Option<_>>()?;
        let n = |v: i64| u16::try_from(v).ok();
        match numbers.as_slice() {
            [0, v] => Some(Self::Named(n(*v)?)),
            [1, v] => Some(Self::Creature(n(*v)?)),
            [2, _] => Some(Self::Special),
            [2, first, second, bonus] => Some(Self::Deity {
                creatures: [*first, *second].map(n),
                bonus: n(*bonus)?,
            }),
            _ => None,
        }
    }
}

impl Turn {
    /// A live part's `[[turn]]` table as the harness writes it: `at = <ms>`, `player = <colour>`,
    /// `kingdom = <a kingdom>` ([`Kingdom::read`]), `status = <a status>` ([`Status::read`]),
    /// `week = [kind, name or creature]` and `month = [kind, name or creature]`
    /// ([`Calendar::read`]), since E24 M4 T1b1 `heroes` and `boats` as the live part's
    /// ([`LiveHero::read`], [`LiveBoat::read`]; each optional); none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let table = value.as_table()?;
        let int = |key: &str| table.get(key)?.as_integer();
        let heroes = match table.get("heroes") {
            Some(rows) => Some(LiveHero::read_all(rows)?),
            None => None,
        };
        let boats = match table.get("boats") {
            Some(rows) => Some(LiveBoat::read_all(rows)?),
            None => None,
        };
        Some(Self {
            at: u32::try_from(int("at")?).ok()?,
            player: u8::try_from(int("player")?).ok().filter(|&c| c < 8)?,
            kingdom: Kingdom::read(table.get("kingdom")?)?,
            status: Status::read(table.get("status")?)?,
            week: Calendar::read(table.get("week")?)?,
            month: Calendar::read(table.get("month")?)?,
            heroes,
            boats,
        })
    }
}

/// What choosing each hero and town of the kingdom's lists shows (E24 M3 T6b1, design §4.13,
/// *provisional*): the hero's place among the map's heroes, its status window and the path its
/// selection shows; the town's place and its status window. A comparison reads them from the
/// original's memory, each one chosen in turn before the sequence's 0 (`h3map.py`'s
/// `choose_each`); [`Live::at_start`] what a map gives; from M4 on the engine. None for one not
/// read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chosen {
    /// By the hero list's order.
    pub heroes: Vec<Option<ChosenHero>>,
    /// By the town list's order.
    pub towns: Vec<Option<ChosenTown>>,
}

/// A hero of the kingdom's as its choice shows it (`hero_select` 0x417B20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenHero {
    /// Its index among the live part's [`Live::heroes`] (its tile and facing there).
    pub hero: usize,
    /// Its status window.
    pub status: HeroStatus,
    /// The path its selection shows (`make_hero_path` 0x418DD0 to its destination, its record's
    /// +0x35), each arrow by tile; empty without one.
    pub path: Vec<Arrow>,
}

/// A town of the kingdom's as its choice shows it (`town_select` 0x417830).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenTown {
    /// Its place (the town record's +5 to +7): the view's middle once chosen.
    pub at: Pos,
    /// Its status window.
    pub status: TownStatus,
}

/// A town as the lists and its choice show it (E24 M8 T10, design-m8 §8.57): its list's row and
/// what its choice shows. One the viewer took ([`crate::timeline::Start::took`]), or an ally's
/// the viewer selects ([`Selected::Ally`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownListed {
    /// Its row in its owner's list.
    pub row: KingdomTown,
    /// What its choice shows.
    pub chosen: ChosenTown,
}

impl Chosen {
    /// A live part's `[chosen]` table as the harness writes it (`h3map.py`'s `chosen_toml`):
    /// `heroes = [{ hero = <index among the heroes>, status = <a hero's status>, path = [[x, y,
    /// level, arrow], ...] }, ...]` and `towns = [{ at = [x, y, level], status = <a town's
    /// status> }, ...]` in their lists' orders, `{}` for one not read; none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let table = value.as_table()?;
        let list = |key: &str| table.get(key)?.as_array();
        let int = |v: &toml::Value| v.as_integer();
        let byte = |v: &toml::Value| int(v).and_then(|n| u8::try_from(n).ok());
        let at = |x: &toml::Value, y: &toml::Value, z: &toml::Value| {
            Some(Pos {
                x: byte(x)?,
                y: byte(y)?,
                z: byte(z)?,
            })
        };
        let pos = |v: &toml::Value| -> Option<Pos> {
            match v.as_array()?.as_slice() {
                [x, y, z] => at(x, y, z),
                _ => None,
            }
        };
        let heroes = list("heroes")?
            .iter()
            .map(|h| {
                let h = h.as_table()?;
                if h.is_empty() {
                    return Some(None);
                }
                let Status::Hero(status) = Status::read(h.get("status")?)? else {
                    return None;
                };
                let path = h
                    .get("path")?
                    .as_array()?
                    .iter()
                    .map(|a| match a.as_array()?.as_slice() {
                        [x, y, z, arrow] => Some(Arrow {
                            at: at(x, y, z)?,
                            arrow: u16::try_from(int(arrow)?).ok()?,
                        }),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(Some(ChosenHero {
                    hero: usize::try_from(int(h.get("hero")?)?).ok()?,
                    status,
                    path,
                }))
            })
            .collect::<Option<Vec<_>>>()?;
        let towns = list("towns")?
            .iter()
            .map(|t| {
                let t = t.as_table()?;
                if t.is_empty() {
                    return Some(None);
                }
                let Status::Town(status) = Status::read(t.get("status")?)? else {
                    return None;
                };
                Some(Some(ChosenTown {
                    at: pos(t.get("at")?)?,
                    status,
                }))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self { heroes, towns })
    }
}

/// What the adventure screen's panels show of the viewing player's kingdom (E24 M3 T2a, design
/// §4.1; *provisional*: T4a added the lists' contents, T5a the resources and the date): its
/// heroes and towns in their lists' order, the one selected, the lists' first slots, whether its
/// quest log holds a quest, its resources and the game's date. A comparison reads them from the
/// original's memory (`h3mem.py`); [`Live::at_start`] gives a map's start; from M4 on the engine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kingdom {
    /// The heroes, in the hero list's order (the player's +0x8).
    pub heroes: Vec<KingdomHero>,
    /// The towns, in the town list's order (the player's +0x40, +0x3E of them).
    pub towns: Vec<KingdomTown>,
    /// The hero or town selected (the player's +0x4, +0x3F).
    pub selected: Selected,
    /// The first hero and the first town the lists show (the dialog's +0x64, +0x68).
    pub tops: [usize; 2],
    /// A seer hut's or quest guard's quest the player visited (`quest_log_state` 0x4039B0).
    pub quests: bool,
    /// The amounts of the seven resources in the original's order, wood, mercury, ore, sulfur,
    /// crystal, gems and gold (the player's +0x9C; E24 M3 T5a, design §4.7).
    pub resources: [i32; 7],
    /// The game's date (E24 M3 T5a), which the resource bar shows beside the amounts.
    pub date: Date,
    /// What the status window shows (E24 M3 T5b1, design §4.8): a live part's `status`; none:
    /// nothing drawn there (the frame's picture shows).
    pub status: Option<Status>,
    /// The selection's window (E24 M3 T5b2, design §4.9): what the status window shows again
    /// once a kind asked for a time ends (the chooser's kind 0), when it shows another; a live
    /// part's `selection`. None: the selection's is the one shown, or none is known (a still).
    pub selection: Option<Status>,
    /// The kingdom's window as the original would build it now (E24 M3 T6b2, design §4.14: what a
    /// click on the status window shows; a live part's `realm`, [`Live::at_start`]'s from the
    /// map). None: unknown (a live part written before), so only one the status window shows is.
    pub realm: Option<KingdomStatus>,
}

/// What the status window shows (E24 M3 T5b1, design §4.8; *provisional*): the window the
/// original built last (`status_window_choose` 0x415DE0, the manager's +0x394) with what it read
/// of the game for it. A comparison reads it from the original's memory (`h3mem.py`'s
/// `Mem.status`: the morale, luck, silo and income as the window's items hold them, the original's
/// rules computed); [`Live::at_start`] the selected hero's or town's with what a map gives; from
/// M4 on the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// The date's (the kind 1, `AdStatOt.pcx`: 0x450DD0; E24 M3 T5b2, design §4.9): the game's
    /// date ([`Kingdom::date`]) gives its picture and text.
    Date(DateStatus),
    /// The kingdom's (the kind 2, `AdStatin.pcx`: 0x452B80; E24 M3 T5b2).
    Kingdom(KingdomStatus),
    /// The selected hero's (the kind 3, `AdStatHr.pcx`: 0x451AB0).
    Hero(HeroStatus),
    /// The selected town's (the kind 4, `AdStatCs.pcx`: 0x4521F0).
    Town(TownStatus),
    /// Another player's turn (the kind 5, `AdStatNx.pcx`: 0x453250; E24 M4 T1b2, design §5.2):
    /// a computer player's.
    Turn(TurnStatus),
    /// A resource found (the kind 6, `AdStatOt.pcx`: `status_resource_create` 0x451220; E24 M4
    /// T2a2, design §5.3): a pile's, asked by its visit.
    Found(FoundStatus),
    /// Another kind, not drawn: a live part's kind 6 (its facts not read) and kind 7 (a network
    /// game's text).
    Other(u8),
}

/// A resource found's window (the kind 6, E24 M4 T2a2, design §5.3: the adventure manager's
/// +0x3A0 to +0x3A8 as `status_resource_set` 0x416060 writes them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundStatus {
    /// The resource (none below 0: the text alone).
    pub resource: i32,
    /// The amount.
    pub amount: i32,
    /// The text.
    pub text: String,
}

impl Status {
    /// The original's number of the kind (the manager's +0x394).
    #[must_use]
    pub fn kind(&self) -> u8 {
        match self {
            Self::Date(_) => 1,
            Self::Kingdom(_) => 2,
            Self::Hero(_) => 3,
            Self::Town(_) => 4,
            Self::Turn(_) => 5,
            Self::Found(_) => 6,
            Self::Other(kind) => *kind,
        }
    }
}

/// The date's status window (E24 M3 T5b2, design §4.9): built with its picture's first frame, it
/// steps a frame at a view's draw at least the tables' step after the last, up to the picture's
/// last (`status_date_update` 0x4511A0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateStatus {
    /// The picture's frame shown (the panel's +0x3C).
    pub frame: u32,
}

/// Another player's turn's status window (E24 M4 T1b2, design §5.1, §5.2: 0x453250, its step
/// `status_other_turn_step` 0x4536F0): the crest's, the sand's and the glass's frames, and the
/// panel's value for the current player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnStatus {
    /// The crest's frame (`crest58.def`): the current player's colour.
    pub crest: u32,
    /// The sand's frame (`HourSand.def`, the panel's +0x68).
    pub sand: u32,
    /// The glass's frame (`HourGlas.def`, +0x70).
    pub glass: u32,
    /// The panel's value for the current player (its +0x44's entry, filled at the panel's
    /// build: 1 000 plus the sum of the colour's heroes' maximum movement points, 0 for a human).
    pub value: i32,
}

/// The kingdom's status window (E24 M3 T5b2, design §4.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KingdomStatus {
    /// The viewer's towns by their halls: villages, Town Halls, City Halls and Capitols (the
    /// every-built set's Capitol, City Hall and Town Hall, tested in that order).
    pub halls: [i32; 4],
    /// The players in the game of the viewer's team, the viewer among them, by colour in order.
    pub allies: Vec<u8>,
    /// The other players in the game, by colour in order.
    pub enemies: Vec<u8>,
}

/// A hero's status window: its portrait and spell points are the selected [`KingdomHero`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroStatus {
    /// Its type (the record's index, `HOTRAITS.TXT`'s order), which names it.
    pub hero: u8,
    /// It has a name of its own, the map's ([`crate::art::MapArt::hero_names`]; in play since E24
    /// M6 T3a the view's looks', `crate::engine::hero_names`): its record's name is not its
    /// type's.
    pub own_name: bool,
    /// Its attack, defense, power and knowledge as stored (i8 +0x476).
    pub skills: [i8; 4],
    /// Its morale (`H3Hero::GetMoraleBonus` 0x4E39B0: −3 to 3).
    pub morale: i8,
    /// Its luck (`H3Hero::GetLuckBonus` 0x4E36C0: −3 to 3).
    pub luck: i8,
    /// Its army's seven slots (+0x91 the types, +0xAD the counts).
    pub army: [Option<Stack>; 7],
    /// The spell points it shows when not its kingdom's hero's as the hero list shows them (E24
    /// M4 T2d3, design §5.8, MCL-Q14: a cast's end builds the window with the hero's mana then,
    /// the list's slot showing the mana bar as last shown); none: the kingdom's (a live part's).
    pub mana: Option<i32>,
}

/// A town's status window: its picture is the selected [`KingdomTown`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownStatus {
    /// Its name: a record of `TownName.txt`, or the map's own (E24 M4 T3b1).
    pub name: TownName,
    /// The buildings standing (+0x150's bits by the game's ids: an upgrade clears the building
    /// it replaces).
    pub buildings: u64,
    /// A hero is in its garrison (+0xC): the window marks it and shows that hero's army.
    pub garrison: bool,
    /// The army the window shows (0x5C1460: the garrison hero's, else the town's own +0xE0).
    pub army: [Option<Stack>; 7],
    /// The resources its Resource Silo yields, in the window's order (0x5C1280's non-zero ones;
    /// none without a silo).
    pub silo: Vec<u8>,
    /// Its gold income (0x5BF600 with the silo).
    pub income: i32,
}

/// A town's name as its status window shows it (E24 M4 T3b1, design §5.10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TownName {
    /// A record of `TownName.txt` (the catalogue's `town-name` family): the new game's draw for a
    /// town the map leaves unnamed.
    Record(u16),
    /// The name the map gives it (`h3_protocol`'s `Town::name`; a situation's own text in a
    /// comparison's live part, never the original's: ADR-0009).
    Own(String),
}

/// An army slot's creatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stack {
    /// The creature's type (the executable's number).
    pub creature: u16,
    /// How many.
    pub count: i32,
}

impl Status {
    /// A live part's `status` as the harness writes it (`h3map.py`'s `status_toml`): `{ kind =
    /// 3, hero = <type>, own_name = <0 or 1>, skills = [a, d, p, k], morale = m, luck = l, army =
    /// [[type, count], ...7] }`, `{ kind = 4, name = <TownName.txt's record, or the map's own name
    /// as a string (E24 M4 T3b1)>, buildings = [<ids
    /// standing>], garrison = <0 or 1>, army = [[type, count], ...7], silo = [<resources>],
    /// income = n }`, since E24 M3 T5b2 `{ kind = 1, frame = n }` and `{ kind = 2, halls = [4
    /// counts], allies = [colours], enemies = [colours] }`, since E24 M4 T1b2 `{ kind = 5, crest
    /// = c, sand = s, glass = g, value = v }` (a `[[turn]]` table's), or `{ kind = n }` for
    /// another kind but 5 (an empty slot's type −1); none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let table = value.as_table()?;
        let get = |key: &str| table.get(key);
        let int = |v: &toml::Value| v.as_integer();
        let small = |v: &toml::Value| int(v).and_then(|n| i8::try_from(n).ok());
        let flag = |v: &toml::Value| match int(v)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        };
        let army = |v: &toml::Value| -> Option<[Option<Stack>; 7]> {
            let slots = v
                .as_array()?
                .iter()
                .map(|slot| match slot.as_array()?.as_slice() {
                    [creature, count] => match int(creature)? {
                        -1 => Some(None),
                        c => Some(Some(Stack {
                            creature: u16::try_from(c).ok()?,
                            count: i32::try_from(int(count)?).ok()?,
                        })),
                    },
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            slots.try_into().ok()
        };
        let colours = |v: &toml::Value| -> Option<Vec<u8>> {
            v.as_array()?
                .iter()
                .map(|c| int(c).and_then(|n| u8::try_from(n).ok()).filter(|&c| c < 8))
                .collect()
        };
        let kind = u8::try_from(int(get("kind")?)?).ok()?;
        match kind {
            1 => Some(Self::Date(DateStatus {
                frame: u32::try_from(int(get("frame")?)?).ok()?,
            })),
            2 => {
                let halls = get("halls")?
                    .as_array()?
                    .iter()
                    .map(|n| int(n).and_then(|n| i32::try_from(n).ok()))
                    .collect::<Option<Vec<_>>>()?;
                Some(Self::Kingdom(KingdomStatus {
                    halls: halls.try_into().ok()?,
                    allies: colours(get("allies")?)?,
                    enemies: colours(get("enemies")?)?,
                }))
            }
            3 => {
                let skills = get("skills")?
                    .as_array()?
                    .iter()
                    .map(small)
                    .collect::<Option<Vec<_>>>()?;
                Some(Self::Hero(HeroStatus {
                    hero: u8::try_from(int(get("hero")?)?).ok()?,
                    own_name: flag(get("own_name")?)?,
                    skills: skills.try_into().ok()?,
                    morale: small(get("morale")?)?,
                    luck: small(get("luck")?)?,
                    army: army(get("army")?)?,
                    mana: None,
                }))
            }
            4 => {
                let buildings = get("buildings")?
                    .as_array()?
                    .iter()
                    .map(|b| {
                        int(b)
                            .and_then(|n| u32::try_from(n).ok())
                            .filter(|&n| n < 64)
                    })
                    .try_fold(0u64, |set, id| Some(set | 1 << id?))?;
                let silo = get("silo")?
                    .as_array()?
                    .iter()
                    .map(|r| int(r).and_then(|n| u8::try_from(n).ok()))
                    .collect::<Option<Vec<_>>>()?;
                let name = get("name")?;
                let name = match name.as_str() {
                    Some(own) => TownName::Own(own.into()),
                    None => TownName::Record(u16::try_from(int(name)?).ok()?),
                };
                Some(Self::Town(TownStatus {
                    name,
                    buildings,
                    garrison: flag(get("garrison")?)?,
                    army: army(get("army")?)?,
                    silo,
                    income: i32::try_from(int(get("income")?)?).ok()?,
                }))
            }
            5 => {
                let frame = |key: &str| u32::try_from(int(get(key)?)?).ok();
                Some(Self::Turn(TurnStatus {
                    crest: frame("crest")?,
                    sand: frame("sand")?,
                    glass: frame("glass")?,
                    value: i32::try_from(int(get("value")?)?).ok()?,
                }))
            }
            _ => Some(Self::Other(kind)),
        }
    }
}

/// The game's date (E24 M3 T5a, design §4.7): the month, the week of the month and the day of the
/// week, each from 1 (the game's +0x1F642, +0x1F640, +0x1F63E); a map's start the first of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    /// The month.
    pub month: u16,
    /// The week of the month.
    pub week: u16,
    /// The day of the week.
    pub day: u16,
}

impl Default for Date {
    fn default() -> Self {
        Self {
            month: 1,
            week: 1,
            day: 1,
        }
    }
}

/// A hero of the kingdom's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KingdomHero {
    /// Asleep (its +0x11C).
    pub asleep: bool,
    /// It can still move today: its points at least the cheapest step from its tile
    /// (`hero_can_move` 0x4E5F30).
    pub movable: bool,
    /// Its portrait (+0x34), an index into the tables' portraits (E24 M3 T4a).
    pub portrait: u8,
    /// Its movement points left (+0x4D).
    pub points: i32,
    /// Its mana (+0x18).
    pub mana: i32,
}

/// A town of the kingdom's, as the town list shows it (E24 M3 T4a, design §4.5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KingdomTown {
    /// Its faction (+0x4: 0 Castle … 8 Conflux).
    pub faction: u8,
    /// It has a Fort (or a Citadel or Castle: its every-built set +0x158 keeps the Fort's bit).
    pub fort: bool,
    /// A building was built in it today (+0x2).
    pub built: bool,
}

/// What the player has selected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Selected {
    /// Nothing.
    #[default]
    None,
    /// The hero at this place of the hero list.
    Hero(usize),
    /// The town at this place of the town list.
    Town(usize),
    /// An ally's town (E24 M8 T10, design-m8 §8.57: `town_select` 0x417830 takes any town by its
    /// number, the player's +0x3F), which the player's list does not hold: its row and its
    /// entrance. No slot shows it.
    Ally(KingdomTown, Pos),
}

impl Selected {
    /// As a live part's kingdom's `selected` writes it ([`Kingdom::read`]): `[<0 none, 1 a hero,
    /// 2 a town>, <its place in its list>]`; an ally's town, in no list of its, as none.
    #[must_use]
    pub const fn row(self) -> [usize; 2] {
        match self {
            Self::None | Self::Ally(..) => [0, 0],
            Self::Hero(i) => [1, i],
            Self::Town(i) => [2, i],
        }
    }
}

/// The two buttons a walk changes (design §4.1): move hero and next hero, enabled or not; since
/// E24 M5 T1a whether sleep and cast a spell still show a hero's selection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Buttons {
    /// Move hero (0x4191A2, 0x407E2C).
    pub move_hero: bool,
    /// Next hero (`next_hero_button_state` 0x419450).
    pub next_hero: bool,
    /// Sleep and cast a spell drawn enabled with no hero selected (E24 M5 T1a, design §5.22): the
    /// selected hero left the game (`hero_leave_game` 0x4D9EC0 redraws neither) and nothing was
    /// chosen since (recorded, `battle-retreat` 810 to 1265; the town chosen at 1330 disables
    /// them); since E24 M7 T3b2a also the selected visitor gone into a town's garrison (read, not
    /// recorded: `town_visitor_to_garrison` redraws neither), until the next choice. Never in a
    /// still or a timeline line.
    pub left: bool,
    /// Sleep and cast a spell drawn disabled with a hero selected (E24 M7 T9, design-m7 §7.98): a
    /// town's Castle Gate selected it with no button drawn (`hero_select` 0x417B20 with its last
    /// flag clear) where none was selected as the town opened, until the next choice. Never in a
    /// still or a timeline line.
    pub off: bool,
    /// Sleep alone drawn enabled with a town chosen (E24 L4, design-last §9.40): the visit in which the
    /// selected hero left the game ends with its button's state (`visit_and_update` 0x4AAB3F, any hero
    /// given; cast a spell's 0x403BF0 leaves an ownerless one's as it was; recorded,
    /// `after-draw` at 2350), until the next choice. The original's slip alone (MCL-QUIRK-116): play
    /// draws it disabled. Never in a still or a timeline line.
    pub sleep: bool,
}

impl Kingdom {
    /// Whether a hero is awake and can still move (`next_hero_exists` 0x4BAB90).
    #[must_use]
    pub fn next_hero(&self) -> bool {
        self.heroes.iter().any(|h| h.movable && !h.asleep)
    }

    /// The selection a human player's later turn starts with (`player_turn_start` 0x4CCA94 to
    /// 0x4CCAD5, E24 M7 T8b): whatever was selected cleared (`hero_deselect`), then
    /// `next_hero_find` 0x4BAA40 from the list's first, the first hero awake that can move; none
    /// found, the first town (`town_select` of the list's first); else nothing (the player's town
    /// byte as it was, of no town of its). The game's start selects its first hero alone
    /// (0x40778C, no test).
    #[must_use]
    pub fn turn_selection(&self) -> Selected {
        match self.heroes.iter().position(|h| h.movable && !h.asleep) {
            Some(i) => Selected::Hero(i),
            None if !self.towns.is_empty() => Selected::Town(0),
            None => Selected::None,
        }
    }

    /// A live part's `kingdom` as the harness writes it (`h3mem.py`'s `Mem.kingdom`): `{ heroes =
    /// [[asleep, movable, portrait, points, mana], ...], towns = [[faction, fort, built], ...],
    /// selected = [<0 none, 1 a hero, 2 a town>, <its place in its list>], tops = [<heroes>,
    /// <towns>], quests = <0 or 1>, resources = [<7 amounts>], date = [<month>, <week>, <day>]
    /// }`, each flag 0 or 1; none for anything else (a selection past its list among them).
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        fn pair(v: &toml::Value) -> Option<[&toml::Value; 2]> {
            match v.as_array()?.as_slice() {
                [a, b] => Some([a, b]),
                _ => None,
            }
        }
        let table = value.as_table()?;
        let number = |v: &toml::Value| v.as_integer().and_then(|n| usize::try_from(n).ok());
        let int = |v: &toml::Value| v.as_integer().and_then(|n| i32::try_from(n).ok());
        let byte = |v: &toml::Value| v.as_integer().and_then(|n| u8::try_from(n).ok());
        let flag = |v: &toml::Value| match v.as_integer()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        };
        let heroes = table
            .get("heroes")?
            .as_array()?
            .iter()
            .map(|h| match h.as_array()?.as_slice() {
                [asleep, movable, portrait, points, mana] => Some(KingdomHero {
                    asleep: flag(asleep)?,
                    movable: flag(movable)?,
                    portrait: byte(portrait)?,
                    points: int(points)?,
                    mana: int(mana)?,
                }),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let towns = table
            .get("towns")?
            .as_array()?
            .iter()
            .map(|t| match t.as_array()?.as_slice() {
                [faction, fort, built] => Some(KingdomTown {
                    faction: byte(faction)?,
                    fort: flag(fort)?,
                    built: flag(built)?,
                }),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let [kind, at] = pair(table.get("selected")?)?;
        let at = number(at)?;
        let selected = match number(kind)? {
            0 => Selected::None,
            1 if at < heroes.len() => Selected::Hero(at),
            2 if at < towns.len() => Selected::Town(at),
            _ => return None,
        };
        let [heroes_top, towns_top] = pair(table.get("tops")?)?;
        let resources = table
            .get("resources")?
            .as_array()?
            .iter()
            .map(int)
            .collect::<Option<Vec<_>>>()?;
        let word = |v: &toml::Value| v.as_integer().and_then(|n| u16::try_from(n).ok());
        let date = match table.get("date")?.as_array()?.as_slice() {
            [month, week, day] => Date {
                month: word(month)?,
                week: word(week)?,
                day: word(day)?,
            },
            _ => return None,
        };
        Some(Self {
            heroes,
            towns,
            selected,
            tops: [number(heroes_top)?, number(towns_top)?],
            quests: flag(table.get("quests")?)?,
            resources: resources.try_into().ok()?,
            date,
            status: None,
            selection: None,
            realm: None,
        })
    }
}

impl Buttons {
    /// As a still shows them: move hero with a hero selected and its path holding a green arrow
    /// (a step it pays today: `make_hero_path` 0x418DD0 at 0x4191A2), next hero with a hero awake
    /// and able to move.
    #[must_use]
    pub fn of(kingdom: &Kingdom, path: &[Arrow]) -> Self {
        let selected = matches!(kingdom.selected, Selected::Hero(_));
        Self {
            move_hero: selected && path.iter().any(|a| (1..=GREEN).contains(&a.arrow)),
            next_hero: kingdom.next_hero(),
            left: false,
            off: false,
            sleep: false,
        }
    }
}

/// The last green arrow (1 to 25 a step the hero pays today, 26 to 50 one it does not: design
/// §2.10).
pub const GREEN: u16 = 25;

/// The walk's part of a draw (the adventure manager's +0xF4, +0xF8, +0x1EC, +0x1FC, +0x200;
/// design §3.5): what the timeline's draws give (`h3_map_view::timeline::Draw`), from M4 the
/// engine's walk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Walking {
    /// The view's pixel offset, x and y: every pass adds it to every tile's place (a walk's frames
    /// slide the map under the lifted hero); the lifted hero's places and the corner gems keep
    /// theirs.
    pub offset: [i32; 2],
    /// The view stands and the lifted hero walks in it (E24 M8, design-m8 §8.69: another's walk while
    /// the viewer waits; not the original's): its picture on its own tile less the offset, not at the
    /// view's middle, and the offset moves nothing else.
    pub aside: bool,
    /// The hero lifted off its tile, drawn at the view's middle (passes 5, 7 and 9); none while
    /// every hero stands on its tile.
    pub lifted: Option<Lifted>,
    /// The monster a hero visits (E24 M4 T2b2 part A2), drawn as its attack in passes 5 and 7;
    /// none else.
    pub attacking: Option<Attacking>,
    /// The hero off its tile but not lifted (E24 M4 T2d2, design §5.7: `hero_select` took it off,
    /// +0x1EC 0; a boarding's dissolve and step, a landing's step), by its index in
    /// [`Live::heroes`]: drawn nowhere; none else.
    pub hidden: Option<usize>,
}

/// A monster a hero visits (the adventure manager's +0x218, its object, from `visit_object`
/// 0x4A97B9 to `monster_visit_decision`'s return; E24 M4 T2b2 part A2): passes 5 and 7 draw its
/// cells from the tables' attack DEF (+0xE0, `avwattak.def`) at frame +0x220 + 2 × +0x21C (its
/// creature twice, plus 1 with the hero left of it), not its own (`view_objects_pass` 0x4110EA,
/// `view_objects_shadow_pass` 0x4118E2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attacking {
    /// The object, by its index in the map's order.
    pub object: usize,
    /// The frame.
    pub frame: u32,
}

/// The hero lifted off its tile (+0x1EC; design §3.5): the selected hero of a human player from
/// its first step until a scroll puts it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lifted {
    /// The hero, by its index in [`Live::heroes`] (its tile is the view's middle, its facing
    /// mirrors its pictures).
    pub hero: usize,
    /// Its group (+0x1FC): a walking one (5 to 9) during a step, its standing one (0 to 4) else.
    pub group: u32,
    /// Its frame in the group (+0x200), counted on by every draw of a step.
    pub frame: u32,
}

/// One arrow of the path shown (E24 M1 T5b2; design §2.2, §2.10): the adventure manager's
/// +0x48 by tile while its +0x4C shows a path, the selected hero's to the tile clicked. Passes 6
/// and 8 draw frame `arrow` − 1 of the tables' `path` DEF: its shadow under the bodies, its
/// pixels over them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrow {
    /// The tile.
    pub at: Pos,
    /// The arrow (1–50; 1 to 25 green, a tile the hero reaches this turn, 26 to 50 red).
    pub arrow: u16,
}

/// One object's live state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveObject {
    /// Still on the map (a picked-up pile or a beaten monster is not).
    pub standing: bool,
    /// What a random object became (`None`: not random, or not drawn yet).
    pub drawn: Option<Drawn>,
    /// The owner's colour (0–7), `None` for no owner.
    pub owner: Option<u8>,
    /// The object's animation phase (the 12-byte object record's +0xA, random at load; §1.6).
    pub phase: u8,
}

/// What a random object became (E24 M1 T4b; design §2.7). A new game copies the object's
/// template and gives the copy this DEF, class and subclass (0x4C9990), keeping the template's
/// size, masks, passability and priority; the object keeps the entries it was placed with. The
/// original draws `def`'s frames with the random template's masks, and names an artifact's DEF by
/// its id, which from 128 on is the picture of the artifact before it (MCL-Q3): the client draws
/// `own` with its own masks, the comparisons the original's (`h3_render::Bugs::Original`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    /// The DEF the copy names.
    pub def: String,
    /// The DEF of the game's template for the class and subclass it became (`Objects.txt`'s last
    /// such, as 0x505EA0 finds a monster's), if the game has one.
    pub own: Option<String>,
    /// The class it became (an artifact 5, a monster 54, a resource pile 79, a town 98, …).
    pub class: u32,
    /// Its subclass.
    pub subclass: u32,
}

/// A hero on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveHero {
    /// The tile it stands on (its template's visitable cell, not the anchor).
    pub at: Pos,
    /// Its class (0–17: its map DEF `ah00_` … `ah17_`; the hero record's +0x30, design §2.3).
    pub class: u8,
    /// Its owner's colour (0–7): its flag.
    pub owner: u8,
    /// Where it faces.
    pub facing: Facing,
    /// The boat it sails, if it is in one.
    pub boat: Option<Boat>,
}

impl LiveHero {
    /// A row of a live part's `heroes`: `[x, y, level, class, facing, owner, boat, colour]` (its
    /// class below 18, a colour 0–7, a boat's type 0–2 and its flag's colour, or -1 and -1);
    /// none for anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let [x, y, z, class, facing, owner, kind, colour] = row(value)?;
        let boat = match (kind, colour) {
            (-1, -1) => None,
            _ => Some(Boat {
                kind: byte(kind).filter(|&k| k < 3)?,
                colour: byte(colour).filter(|&c| c < 8)?,
            }),
        };
        Some(Self {
            at: Pos {
                x: byte(x)?,
                y: byte(y)?,
                z: byte(z)?,
            },
            class: byte(class).filter(|&c| c < 18)?,
            owner: byte(owner).filter(|&c| c < 8)?,
            facing: Facing::from_number(byte(facing)?)?,
            boat,
        })
    }

    /// A live part's `heroes`, each row by [`LiveHero::read`].
    #[must_use]
    pub fn read_all(value: &toml::Value) -> Option<Vec<Self>> {
        value.as_array()?.iter().map(Self::read).collect()
    }
}

impl LiveBoat {
    /// A row of a live part's `boats`: `[x, y, level, type, facing]` (a type 0–2); none for
    /// anything else.
    #[must_use]
    pub fn read(value: &toml::Value) -> Option<Self> {
        let [x, y, z, kind, facing] = row(value)?;
        Some(Self {
            at: Pos {
                x: byte(x)?,
                y: byte(y)?,
                z: byte(z)?,
            },
            kind: byte(kind).filter(|&k| k < 3)?,
            facing: Facing::from_number(byte(facing)?)?,
        })
    }

    /// A live part's `boats`, each row by [`LiveBoat::read`].
    #[must_use]
    pub fn read_all(value: &toml::Value) -> Option<Vec<Self>> {
        value.as_array()?.iter().map(Self::read).collect()
    }
}

/// A TOML list of `N` integers.
fn row<const N: usize>(value: &toml::Value) -> Option<[i64; N]> {
    let row: Option<Vec<i64>> = value
        .as_array()?
        .iter()
        .map(toml::Value::as_integer)
        .collect();
    <[i64; N]>::try_from(row?).ok()
}

/// A byte of a live part's row.
fn byte(n: i64) -> Option<u8> {
    u8::try_from(n).ok()
}

/// A tile of a live part's row `[x, y, level]`.
fn tile_at([x, y, z]: [i64; 3]) -> Option<Pos> {
    match (byte(x), byte(y), byte(z)) {
        (Some(x), Some(y), Some(z)) => Some(Pos { x, y, z }),
        _ => None,
    }
}

/// A boat's pictures (design §2.3: the waves, the flag, the boat by its type).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Boat {
    /// Its type (0–2: `ab01_` … `ab03_`).
    pub kind: u8,
    /// Its flag's colour (0–7).
    pub colour: u8,
}

/// A boat without a hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveBoat {
    /// The tile it lies on.
    pub at: Pos,
    /// Its type (0–2).
    pub kind: u8,
    /// Where it faces.
    pub facing: Facing,
}

/// Where a hero or boat faces, in the original's numbering (the hero record's +0x47, the boat
/// record's +0x1B; design §2.3, §2.8): each draws its group of the tables' `groups` (0x4D9110,
/// 0x4D9160: up 0, up-right 1, right 2, down-right 3, down 4, the left ones those of the right
/// ones), mirrored above 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Facing {
    /// 0.
    Up,
    /// 1.
    UpRight,
    /// 2.
    Right,
    /// 3.
    DownRight,
    /// 4.
    Down,
    /// 5.
    DownLeft,
    /// 6.
    Left,
    /// 7.
    UpLeft,
}

impl Facing {
    /// Every facing, in the original's order.
    pub const ALL: [Self; 8] = [
        Self::Up,
        Self::UpRight,
        Self::Right,
        Self::DownRight,
        Self::Down,
        Self::DownLeft,
        Self::Left,
        Self::UpLeft,
    ];

    /// The original's number.
    #[must_use]
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The facing of the original's number, if it is one.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// Drawn mirrored (the number above 4).
    #[must_use]
    pub fn mirrored(self) -> bool {
        self.number() > 4
    }
}

/// The tiles the viewer has explored (its bit of each tile's vision word, design §1.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explored {
    size: usize,
    levels: usize,
    tiles: Vec<bool>,
}

impl Explored {
    /// Every tile of a map of `size` and `levels` explored, or none.
    #[must_use]
    pub fn all(size: usize, levels: usize, explored: bool) -> Self {
        Self {
            size,
            levels,
            tiles: vec![explored; size.saturating_mul(size).saturating_mul(levels)],
        }
    }

    /// The map's size and levels it is of.
    #[must_use]
    pub fn size(&self) -> (usize, usize) {
        (self.size, self.levels)
    }

    fn index(&self, x: i32, y: i32, z: u8) -> Option<usize> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        let z = usize::from(z);
        (x < self.size && y < self.size && z < self.levels)
            .then(|| (z * self.size + y) * self.size + x)
    }

    /// Whether the viewer has explored (x, y, z); a tile off the map has not been (the
    /// unexplored tiles' mask counts it so, design §1.5).
    #[must_use]
    pub fn explored(&self, x: i32, y: i32, z: u8) -> bool {
        self.index(x, y, z)
            .and_then(|i| self.tiles.get(i).copied())
            .unwrap_or(false)
    }

    /// Marks (x, y, z) explored or not; a tile off the map is left alone.
    pub fn set(&mut self, x: i32, y: i32, z: u8, explored: bool) {
        if let Some(tile) = self.index(x, y, z).and_then(|i| self.tiles.get_mut(i)) {
            *tile = explored;
        }
    }
}

/// The moment a still shows (design §1.6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Moment {
    /// The palette cycles' steps since the terrains' DEFs were loaded (k: one step rotates every
    /// animated terrain's and river's ranges by one).
    pub cycles: u32,
    /// The rivers' palette steps: the terrains' on a clock of the viewer's; in the original one
    /// fewer when a tick came between the terrains' load and the rivers' (the load's progress
    /// bar runs the tick, design §1.6; E24 M1 T6a), for the whole game.
    pub river_cycles: u32,
    /// The objects' frame steps at the draw (the manager's +0x100): an object's frame is its
    /// phase plus this, modulo its group's frames; a hero's this alone.
    pub frames: u32,
}

impl Moment {
    /// The moment `ms` after the DEFs were loaded on a clock that never runs late: a cycle step
    /// every `cycle_ms`, a frame step every `frame_ms` (the tables' `[map]`; a step of 0 never
    /// comes). The original polls both and catches no late step up (design §1.6), so its moment
    /// at a time is at most this; a comparison reads the original's from memory (M1 T3b2).
    #[must_use]
    pub fn at(ms: u32, cycle_ms: u32, frame_ms: u32) -> Self {
        let cycles = ms.checked_div(cycle_ms).unwrap_or(0);
        Self {
            cycles,
            river_cycles: cycles,
            frames: ms.checked_div(frame_ms).unwrap_or(0),
        }
    }
}

/// The hero objects' class (34; design §2.1).
pub const HERO_CLASS: u32 = 34;
/// The boats' class (8).
pub const BOAT_CLASS: u32 = 8;
/// The towns' class (98; a random town is 77).
pub const TOWN_CLASS: u32 = 98;
/// The names of a faction in `TownName.txt` (16 records each, in the factions' order).
pub const TOWN_NAMES: u16 = 16;

impl Live {
    /// The live part at a map's start, as far as it needs no draw: every object standing and
    /// undrawn, phase 0 (the original's are random: a comparison reads them), the owners the map
    /// gives (a colour above 7, `0xFF` among them, is no owner); the heroes placed with an owner
    /// and a class (a random hero, class 70, needs a draw and is left out), facing right, on land
    /// (as the original's new game has them, a hero on water too: E24 M1 T5a, design §2.8); the
    /// boats of the map, facing right; every town (not a random one) with its picture by its
    /// buildings at the start (`towns`; E24 M1 T5b1, design §2.9: a new game redraws every town
    /// so, as a copy of its template); every tile explored (*provisional*: what a start reveals
    /// is the engine's, a comparison reads it); no path shown; the moment 0; no walk. Without the
    /// map's file `raw` (E24 M8 T2b3b2: play's art its frames told, the record's start laid over
    /// it) every object of `art` standing, undrawn and unowned, no hero, boat or town, no player.
    #[must_use]
    pub fn at_start(raw: Option<&RawMap>, art: &MapArt, viewer: u8, towns: &TownArt) -> Self {
        let mut heroes = Vec::new();
        let mut boats = Vec::new();
        // The viewer's heroes' portraits and towns, in the map's order (the kingdom below).
        let mut portraits = Vec::new();
        let mut types = Vec::new();
        // Each one's place among the map's heroes and the town's (E24 M3 T6b1: their choice).
        let mut places = Vec::new();
        let mut town_places = Vec::new();
        let mut towns_kept = Vec::new();
        let mut towns_built = Vec::new();
        let mut objects = Vec::with_capacity(art.objects.len());
        for (index, object) in art.objects.iter().enumerate() {
            let body = raw.and_then(|r| r.objects.get(index)).map(|o| &o.body);
            let template = art.templates.get(object.template);
            let at = template.and_then(|t| entrance(object.anchor, t));
            let class = template.map(|t| (t.class, t.subclass));
            match (class, at, body) {
                (Some((HERO_CLASS, subclass)), Some(at), Some(Body::Hero(hero))) => {
                    if let (Ok(class), Some(owner)) = (u8::try_from(subclass), colour(hero.owner)) {
                        if owner == viewer {
                            portraits.push(hero.portrait.unwrap_or(hero.hero_type));
                            types.push(hero.hero_type);
                            places.push(heroes.len());
                        }
                        heroes.push(LiveHero {
                            at,
                            class,
                            owner,
                            facing: Facing::Right,
                            boat: None,
                        });
                    }
                }
                (Some((BOAT_CLASS, subclass)), Some(at), _) => {
                    if let Ok(kind) = u8::try_from(subclass) {
                        boats.push(LiveBoat {
                            at,
                            kind,
                            facing: Facing::Right,
                        });
                    }
                }
                _ => {}
            }
            if let (Some(t), Some(Body::Town(town))) = (template, body)
                && t.class == TOWN_CLASS
                && colour(town.owner) == Some(viewer)
            {
                let built = built_at_start(&town.buildings);
                towns_built.push(built);
                // Its record's place, the entrance (design §4.5).
                town_places.push(at.unwrap_or(object.anchor));
                towns_kept.push(KingdomTown {
                    faction: u8::try_from(t.subclass).unwrap_or(u8::MAX),
                    fort: [tables::FORT, tables::CITADEL, tables::CASTLE]
                        .iter()
                        .any(|&id| built >> id & 1 == 1),
                    built: false,
                });
            }
            let drawn = match (template, body) {
                (Some(t), Some(Body::Town(town))) if t.class == TOWN_CLASS => towns
                    .picture(t.subclass, built_at_start(&town.buildings))
                    .filter(|def| !def.eq_ignore_ascii_case(&t.def))
                    .map(|def| Drawn {
                        def: def.into(),
                        own: None,
                        class: TOWN_CLASS,
                        subclass: t.subclass,
                    }),
                _ => None,
            };
            objects.push(LiveObject {
                standing: true,
                drawn,
                owner: body.and_then(owner),
                phase: 0,
            });
        }
        // The viewer's kingdom (*provisional*, the engine's from M4): its heroes in the map's
        // order, awake and able to move, each with its portrait (the map's or its type's; a random
        // hero's type 0xFF until the engine draws it) and no points or mana known; its towns in
        // the map's order, none built in today; the first hero selected, else the first town; no
        // resources (the difficulty's starting ones are the engine's rule) on the first day. The
        // status window the selection's (E24 M3 T5b1, design §4.8): the hero named by the map or
        // its type, its skills, morale, luck and army the engine's (none known: 0, empty); the
        // town named by its faction's first name (its name is the new game's draw), its buildings
        // at the start standing, no garrison, silo or income known; without a selection the
        // date's (the chooser's kind 0, E24 M3 T5b2, design §4.9) at its first frame.
        let selected = match (portraits.len(), towns_kept.len()) {
            (0, 0) => Selected::None,
            (0, _) => Selected::Town(0),
            _ => Selected::Hero(0),
        };
        // Each hero's and town's status window, and so each one's choice (E24 M3 T6b1): no path.
        let hero_status = |hero: u8| HeroStatus {
            hero,
            own_name: art.hero_names.contains_key(&hero),
            skills: [0; 4],
            morale: 0,
            luck: 0,
            army: [None; 7],
            mana: None,
        };
        let town_status = |town: &KingdomTown, buildings: u64| TownStatus {
            name: TownName::Record(u16::from(town.faction).saturating_mul(TOWN_NAMES)),
            buildings,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        };
        let chosen = Chosen {
            heroes: types
                .iter()
                .zip(&places)
                .map(|(&hero, &place)| {
                    Some(ChosenHero {
                        hero: place,
                        status: hero_status(hero),
                        path: Vec::new(),
                    })
                })
                .collect(),
            towns: towns_kept
                .iter()
                .zip(&towns_built)
                .zip(&town_places)
                .map(|((town, &built), &at)| {
                    Some(ChosenTown {
                        at,
                        status: town_status(town, built),
                    })
                })
                .collect(),
        };
        let status = match selected {
            Selected::None | Selected::Ally(..) => Some(Status::Date(DateStatus { frame: 0 })),
            Selected::Hero(_) => chosen
                .heroes
                .first()
                .cloned()
                .flatten()
                .map(|h| Status::Hero(h.status)),
            Selected::Town(_) => chosen
                .towns
                .first()
                .cloned()
                .flatten()
                .map(|t| Status::Town(t.status)),
        };
        // The kingdom's window (E24 M3 T6b2, design §4.9): the viewer's towns by their halls at
        // the start, the players a human or the computer may play by the map's teams (each its
        // own without them), the viewer's among the allies.
        let mut halls = [0; 4];
        for built in &towns_built {
            let hall = [tables::CAPITOL, tables::CITY_HALL, tables::TOWN_HALL]
                .iter()
                .position(|&id| built >> id & 1 == 1)
                .map_or(0, |i| 3 - i);
            // 0 to 3: the three halls tested, else a village.
            halls[hall] += 1;
        }
        let team = |colour: usize| {
            raw.and_then(|r| r.teams.as_ref())
                .and_then(|t| t.of_player.get(colour))
                .map_or(colour, |&code| usize::from(code))
        };
        let playing = (0..8u8).filter(|&c| {
            raw.and_then(|r| r.players.get(usize::from(c)))
                .is_some_and(|p| p.human || p.computer)
        });
        let (allies, enemies): (Vec<u8>, Vec<u8>) =
            playing.partition(|&c| team(usize::from(c)) == team(usize::from(viewer)));
        let realm = KingdomStatus {
            halls,
            allies,
            enemies,
        };
        let kingdom = Kingdom {
            heroes: portraits
                .into_iter()
                .map(|portrait| KingdomHero {
                    asleep: false,
                    movable: true,
                    portrait,
                    points: 0,
                    mana: 0,
                })
                .collect(),
            towns: towns_kept,
            selected,
            tops: [0, 0],
            quests: false,
            resources: [0; 7],
            date: Date::default(),
            status,
            selection: None,
            realm: Some(realm),
        };
        Self {
            objects,
            heroes,
            boats,
            viewer,
            explored: Explored::all(art.size, art.levels, true),
            path: Vec::new(),
            moment: Moment::default(),
            walking: Walking::default(),
            left: Vec::new(),
            kingdom,
            buttons: None,
            minimap: None,
            hover: None,
            hint: None,
            chosen,
            pressed: Vec::new(),
            turns: Vec::new(),
            level_ups: Vec::new(),
            casts: Vec::new(),
            popups: Vec::new(),
            computer: false,
            waiting: false,
            started: false,
            seats: Vec::new(),
            covered: None,
            chat: Vec::new(),
            edit: None,
        }
    }
}

/// The tile of a template's first visitable cell (cells by row from the anchor's, each row from
/// the anchor's column leftwards), if it has one on the map's coordinates.
fn entrance(anchor: Pos, template: &TemplateArt) -> Option<Pos> {
    (0..CELLS.1)
        .flat_map(|dy| (0..CELLS.0).map(move |dx| (dx, dy)))
        .find(|&(dx, dy)| template.visitable(dx, dy))
        .and_then(|(dx, dy)| {
            Some(Pos {
                x: anchor.x.checked_sub(dx)?,
                y: anchor.y.checked_sub(dy)?,
                z: anchor.z,
            })
        })
}

/// The buildings of a town's picture it has at a new game, by the game's ids (bit `i` building
/// `i`; design §2.9): the standard set's Fort if it has one (0x5C0C0F); the chosen ones' Capitol,
/// Fort, Citadel and Castle, the map's buildings 2 to 5 (the map-to-game table 0x6888C0, the same
/// for every faction).
pub(crate) fn built_at_start(buildings: &Buildings) -> u64 {
    let bit = |id: u32| 1u64 << id;
    match buildings {
        Buildings::Standard { fort } => u64::from(*fort) * bit(tables::FORT),
        Buildings::Custom { built, .. } => [
            (0, tables::TOWN_HALL),
            (1, tables::CITY_HALL),
            (2, tables::CAPITOL),
            (3, tables::FORT),
            (4, tables::CITADEL),
            (5, tables::CASTLE),
        ]
        .into_iter()
        .filter(|&(map, _)| built[0] >> map & 1 == 1)
        .fold(0, |set, (_, id)| set | bit(id)),
    }
}

/// An owner as the map stores it: 0–7 a colour, anything else none.
fn colour(owner: impl Into<u32>) -> Option<u8> {
    u8::try_from(owner.into()).ok().filter(|&c| c < 8)
}

/// The owner a map object's body gives.
pub(crate) fn owner(body: &Body) -> Option<u8> {
    match body {
        Body::Town(town) => colour(town.owner),
        Body::Hero(hero) => colour(hero.owner),
        Body::Mine { owner } | Body::Owned { owner } | Body::Garrison { owner, .. } => {
            colour(*owner)
        }
        Body::RandomDwelling(dwelling) => colour(dwelling.owner),
        Body::HeroPlaceholder { owner, .. } => colour(*owner),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
