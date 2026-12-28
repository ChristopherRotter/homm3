//! The town screen's view (E24 M7 T2a; `docs/epics/E24-design-m7.md` §7.1, §7.2): the faction's
//! background and its buildings' pieces, drawn as `town_screen_proc`'s frame step draws them.
//!
//! [`Table`] is the view's table by faction (`clients/map/town/base.toml` and `ab.toml`, one per
//! rule pack, read from `Heroes3.exe`'s tables at M7 T1a1): the background, the display pieces,
//! the halls' companions and the pieces in the drawing order. [`View`] is a town's screen as
//! `town_screen_load` 0x5C6870 builds it: a piece per entry, shown while its building stands, its
//! frame counter from 0; [`View::step`] draws the view once with every counter stepped
//! (`town_screen_frame_step` 0x5D33B1 with `town_screen_piece_draw` 0x5C2FF0) and
//! [`step_index`] tells which step the opening's clock draws at a moment ([`View::step_outlined`]
//! with the hovered building's outline). The panel below the view is T2b's ([`panel`]), the
//! hover ([`hover`]) and the screen over time ([`sequence`]) T2c's. *Provisional* (M7's
//! review list): the table's format, kept beside the map's asset tables (`crate::tables`).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_assets::palette::Palette;
use h3_assets::pcx::Pcx;
use h3_ui::ui::Draw;
use serde::Deserialize;

/// The view's rectangle on the screen: the top 800 × 374 (§7.1); the panel lies below it.
pub const VIEW: [i32; 4] = [0, 0, 800, 374];

/// The Castle's faction, whose Shipyard and ship show the Citadel's moat (§7.2).
const CASTLE: u8 = 0;
/// The Dungeon's faction, whose Mana Vortex has frames of its own (§7.2, MCL-Q301).
const DUNGEON: u8 = 5;
/// The Shipyard (6) and the ship (20).
const SHIPYARD: [u8; 2] = [6, 20];
/// The Citadel: ever built, the Castle's Shipyard and ship draw their second frame.
const CITADEL: u8 = 8;
/// The Dungeon's Mana Vortex.
const VORTEX: u8 = 21;
/// The fifth Mage Guild: standing, the Mana Vortex loops on its frames 10 to 19.
const GUILD_5: u8 = 4;
/// The Mana Vortex's loop's first frame with the fifth guild; what its counter gains when that
/// guild is built beside it (0x5D6D72).
const VORTEX_LOOP: u32 = 10;

/// One table file as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableFile {
    /// The table's id (its pack's) and the tables it builds on.
    pub table: crate::tables::Header,
    /// Its factions' views.
    #[serde(default, rename = "faction")]
    pub factions: Vec<Faction>,
}

/// A faction's view.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Faction {
    /// The game's faction (0 to 8).
    pub index: u8,
    /// The view's picture, drawn at (0, 0) (`town_background_prefixes` 0x643040 with
    /// "%sBack.pcx").
    pub background: String,
    /// The track its screen asks for at each load (`town_music_names` 0x6436BC, the MP3's name
    /// without its extension; E24 M7 T2c3).
    pub music: String,
    /// The pieces each opening of the screen builds (`town_screen_pieces` 0x5C33F0): always
    /// standing.
    #[serde(default)]
    pub display: Vec<u8>,
    /// [hall, piece]: a piece standing once its hall was ever built (`hall_companions`).
    #[serde(default)]
    pub companions: Vec<[u8; 2]>,
    /// The pieces in the drawing order (`town_screen_draw_order` 0x642EB4): later ones draw over
    /// earlier ones.
    pub pieces: Vec<PieceArt>,
    /// The hall's slots and their chains (E24 M7 T4c1, [`hall`]), none for a faction without one.
    #[serde(default)]
    pub hall: Option<hall::HallArt>,
}

/// A piece's art (`town_building_defs` 0x643064, `town_building_positions` 0x68A9BC,
/// `town_building_outlines` 0x68A38C).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceArt {
    /// The building it shows.
    pub building: u8,
    /// Its DEF, without the extension.
    pub def: String,
    /// Its canvas's left edge on the screen.
    pub x: i32,
    /// Its canvas's top edge.
    pub y: i32,
    /// Its outline PCX, without the extension ("" none: no outline, no hit zone).
    pub outline: String,
}

/// Why the tables do not load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    /// A file is no table (its TOML's message).
    Parse(String),
    /// A table depends on one not loaded before it: (table, dependency).
    Depends(String, String),
    /// A faction is in two tables (or twice in one).
    Twice(u8),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "not a town table: {message}"),
            Self::Depends(table, on) => {
                write!(
                    f,
                    "the town table `{table}` depends on `{on}`, not loaded before it"
                )
            }
            Self::Twice(index) => write!(f, "the faction {index} is in two town tables"),
        }
    }
}

/// The view's table of every faction the loaded tables hold.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Table {
    factions: Vec<Faction>,
}

impl Table {
    /// The tables `texts` (each a file's text), dependencies first, merged.
    ///
    /// # Errors
    /// A file not a table, a dependency not loaded before its dependent, a faction twice.
    pub fn parse(texts: &[&str]) -> Result<Self, TableError> {
        let mut ids = BTreeSet::new();
        let mut factions: Vec<Faction> = Vec::new();
        for text in texts {
            let file: TableFile =
                toml::from_str(text).map_err(|e| TableError::Parse(format!("{e}")))?;
            if let Some(on) = file.table.depends.iter().find(|d| !ids.contains(*d)) {
                return Err(TableError::Depends(file.table.id, on.clone()));
            }
            for faction in file.factions {
                if factions.iter().any(|f| f.index == faction.index) {
                    return Err(TableError::Twice(faction.index));
                }
                factions.push(faction);
            }
            ids.insert(file.table.id);
        }
        Ok(Self { factions })
    }

    /// The view of the faction `index`, if a table holds it.
    #[must_use]
    pub fn faction(&self, index: u8) -> Option<&Faction> {
        self.factions.iter().find(|f| f.index == index)
    }
}

/// A piece on the screen (`town_screen_piece_create` 0x5C2EA0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// The building it shows.
    pub building: u8,
    /// Its DEF, without the extension.
    pub def: String,
    /// Its canvas's left edge on the screen.
    pub x: i32,
    /// Its canvas's top edge.
    pub y: i32,
    /// Shown (+0x18): its building stands. A hidden piece keeps its place and its counter.
    pub shown: bool,
    /// Its DEF's group 0's frame count.
    pub frames: u32,
    /// Its frame counter (+4), 0 at the load.
    pub counter: u32,
    /// Its outline PCX, without the extension ("" none: no outline, no hit zone).
    pub outline: String,
}

/// The town's buildings the view reads: what stands (the town's +0x150, the display pieces and
/// the companions among them once the screen is open) and what was ever built (+0x158).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Buildings<'a> {
    /// The buildings standing.
    pub standing: &'a [u8],
    /// The buildings ever built.
    pub every_built: &'a [u8],
}

/// Why a town has no view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewError {
    /// No table holds the faction.
    Faction(u8),
    /// A piece's DEF is not in the archives (its name).
    Def(String),
}

impl fmt::Display for ViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Faction(index) => write!(f, "no town table holds the faction {index}"),
            Self::Def(def) => write!(f, "the town piece's DEF {def}: not in the archives"),
        }
    }
}

/// A town's view on the screen: its faction's background and pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// The faction.
    pub faction: u8,
    /// The background picture.
    pub background: String,
    /// The pieces in the drawing order.
    pub pieces: Vec<Piece>,
}

impl View {
    /// The view `town_screen_load` builds for a town of `faction` with `town`'s buildings: a
    /// piece per entry, shown while its building stands, its counter 0; `frames` gives a DEF's
    /// group 0's frame count (`None`: not in the archives; a trait object, so that every caller
    /// runs this one instance: a generic one per caller counts its own regions).
    ///
    /// # Errors
    /// No table holds the faction, or a piece's DEF is missing.
    pub fn load(
        table: &Table,
        faction: u8,
        town: Buildings<'_>,
        frames: &dyn Fn(&str) -> Option<u32>,
    ) -> Result<Self, ViewError> {
        let art = table.faction(faction).ok_or(ViewError::Faction(faction))?;
        let pieces = art
            .pieces
            .iter()
            .map(|p| {
                Ok(Piece {
                    building: p.building,
                    def: p.def.clone(),
                    x: p.x,
                    y: p.y,
                    shown: town.standing.contains(&p.building),
                    frames: frames(&p.def).ok_or_else(|| ViewError::Def(p.def.clone()))?,
                    counter: 0,
                    outline: p.outline.clone(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            faction,
            background: art.background.clone(),
            pieces,
        })
    }

    /// The Dungeon's Mana Vortex's counter ten on where the fifth guild stands in `town` and the
    /// counter is not in that guild's loop yet (10 to 19), else nothing: `town_screen_show_build`'s
    /// (0x5D6D72) at the guild's build beside the Vortex, its counter 0 to 9 then; in the client's
    /// profile at every load too, from its 0 (MCL-Q301 (b), the user, 2026-12-23: the original
    /// draws the guildless frames over frame 10 for nine steps). A second call changes nothing.
    pub fn enter_vortex_loop(&mut self, town: Buildings<'_>) {
        if self.faction != DUNGEON || !town.standing.contains(&GUILD_5) {
            return;
        }
        for piece in &mut self.pieces {
            if piece.building == VORTEX && piece.counter < VORTEX_LOOP {
                piece.counter += VORTEX_LOOP;
            }
        }
    }

    /// The frame step's draw (`town_screen_frame_step` 0x5D33B1): the background at (0, 0), then
    /// each shown piece's frames in the drawing order (`town_screen_piece_draw` 0x5C2FF0 with
    /// its step), every counter stepped; the dialog's draws, the DEFs named with their
    /// extension. No building's outline: [`View::step_outlined`].
    pub fn step(&mut self, town: Buildings<'_>) -> Vec<Draw> {
        self.step_outlined(town, None)
    }

    /// [`View::step`] with the outline of the building `outlined` (the hovered one while the
    /// option Town Outlines is set: design §7.2, M7 T2c1): its outline PCX (index 0 transparent,
    /// in its own colours: `pcx8_draw_to_pcx16` 0x44FC70 with its last argument set) at its
    /// piece's place right after the piece's frames (0x5C328D), so pieces later in the order draw
    /// over it; none for a hidden piece or one without an outline.
    pub fn step_outlined(&mut self, town: Buildings<'_>, outlined: Option<u8>) -> Vec<Draw> {
        self.step_flashed(town, outlined, None)
    }

    /// [`View::step_outlined`] during a build's flash (E24 M7 T4c2, `town_screen_build_flash`
    /// 0x5D6910): the outline's [`OUTLINE_ENTRY`] the colour of `game.pal`'s entry `flash`, its
    /// picture named by [`flashed`].
    pub fn step_flashed(
        &mut self,
        town: Buildings<'_>,
        outlined: Option<u8>,
        flash: Option<u8>,
    ) -> Vec<Draw> {
        let mut draws = Vec::with_capacity(self.pieces.len() + 2);
        draws.push(Draw::Picture {
            picture: self.background.clone(),
            x: VIEW[0],
            y: VIEW[1],
            player: None,
            size: None,
        });
        let faction = self.faction;
        for piece in &mut self.pieces {
            let def = format!("{}.def", piece.def);
            draws.extend(
                piece_step(faction, piece, town)
                    .into_iter()
                    .map(|frame| Draw::Button {
                        def: def.clone(),
                        frame,
                        x: piece.x,
                        y: piece.y,
                        mirrored: false,
                        player: None,
                    }),
            );
            if piece.shown && outlined == Some(piece.building) && !piece.outline.is_empty() {
                draws.push(Draw::Picture {
                    picture: flash.map_or_else(
                        || format!("{}.pcx", piece.outline),
                        |entry| flashed(&piece.outline, entry),
                    ),
                    x: piece.x,
                    y: piece.y,
                    player: None,
                    size: None,
                });
            }
        }
        draws
    }
}

/// The outline PCX's palette entry a build's flash sets (`town_screen_build_flash` 0x5D6910: its
/// palette object's +0xDC, the entries from +0x1C: the entry every outline is drawn in).
pub const OUTLINE_ENTRY: usize = 96;

/// The marker of a flashed outline's picture name ([`flashed`]).
const FLASH_MARK: char = '@';

/// The picture name of the outline `outline` (without its extension) with its [`OUTLINE_ENTRY`]
/// the colour of `game.pal`'s entry `entry` (E24 M7 T4c2): "<outline>@<entry>.pcx", no name of
/// the archives'; [`flashed_of`] reads it back.
#[must_use]
pub fn flashed(outline: &str, entry: u8) -> String {
    format!("{outline}{FLASH_MARK}{entry}.pcx")
}

/// The outline's picture name (with its extension) and the entry of a [`flashed`] name, none for
/// another name.
#[must_use]
pub fn flashed_of(name: &str) -> Option<(String, u8)> {
    let (outline, rest) = name.split_once(FLASH_MARK)?;
    let (entry, extension) = rest.split_once('.')?;
    Some((format!("{outline}.{extension}"), entry.parse().ok()?))
}

/// The outline picture `outline` flashed (E24 M7 T4c2): its palette's [`OUTLINE_ENTRY`] the colour
/// of `game`'s (`game.pal`'s) entry `entry` (`game_palette16` 0x6AACB0's, the same colours turned
/// 16-bit); none for a picture without a palette.
#[must_use]
pub fn flash_picture(outline: &Pcx, game: &Palette, entry: u8) -> Option<Pcx> {
    let Pcx::Indexed(image) = outline else {
        return None;
    };
    let mut image = image.clone();
    image.palette.0[OUTLINE_ENTRY] = game.0[usize::from(entry)];
    Some(Pcx::Indexed(image))
}

/// One piece's frames drawn by `town_screen_piece_draw` 0x5C2FF0 with its step, in order, and its
/// counter stepped (§7.2): none while hidden; the Dungeon's Mana Vortex its frame 10 with the
/// fifth guild standing (else 0) and the counter's over it unless the same, stepping 0 to 19 back
/// to 10 (without the guild 0 to 9 back to 0; MCL-Q301's first nine steps the original's profile's
/// alone: [`View::enter_vortex_loop`]); the Castle's Shipyard and ship their counter 1 once the Citadel was ever built, else 0; then a DEF of more than two
/// frames its frame 0 and the counter's over it when not 0, stepping it round the count, and one of
/// one or two frames the counter's frame alone, never stepped.
fn piece_step(faction: u8, piece: &mut Piece, town: Buildings<'_>) -> Vec<u32> {
    if !piece.shown {
        return Vec::new();
    }
    if faction == DUNGEON && piece.building == VORTEX {
        let (base, last) = if town.standing.contains(&GUILD_5) {
            (VORTEX_LOOP, 19)
        } else {
            (0, 9)
        };
        let mut drawn = alloc::vec![base];
        if piece.counter != base {
            drawn.push(piece.counter);
        }
        piece.counter = if piece.counter >= last {
            base
        } else {
            piece.counter + 1
        };
        return drawn;
    }
    if faction == CASTLE && SHIPYARD.contains(&piece.building) {
        piece.counter = u32::from(town.every_built.contains(&CITADEL));
    }
    if piece.frames > 2 {
        let mut drawn = alloc::vec![0];
        if piece.counter != 0 {
            drawn.push(piece.counter);
        }
        piece.counter = (piece.counter + 1) % piece.frames;
        drawn
    } else {
        alloc::vec![piece.counter]
    }
}

/// The opening's first draw: the load's refresh, 150 ms after the click (§7.9, §7.13).
const FIRST_DRAW: u32 = 150;
/// The first frame step after it: the fades held the procedure, so 250 (§7.13).
const FIRST_STEP: u32 = 250;
/// The next step after it: the deadline 150 passed by 100, so 300; then every 150 ms (§7.2).
const SECOND_STEP: u32 = 300;
/// The frame step's period (`town_screen_frame_step` 0x5D33B1; VCMI's `BUILDING_FRAME_TIME`).
pub const STEP_MS: u32 = 150;

/// Which draw of the view the opening's clock makes at `at` ms after the click that opened it,
/// counting the load's at 150 as 0 (the steps at 250, then 300, 450, …: design §7.13, the
/// stills' 1 050 the eighth draw, 7); `None` when no draw is due then. *Provisional* (the
/// opening with no input after it, on the frozen clock of the recordings: T2c models the clock).
#[must_use]
pub fn step_index(at: u32) -> Option<u32> {
    match at {
        FIRST_DRAW => Some(0),
        FIRST_STEP => Some(1),
        _ if at >= SECOND_STEP && (at - SECOND_STEP).is_multiple_of(STEP_MS) => {
            Some(2 + (at - SECOND_STEP) / STEP_MS)
        }
        _ => None,
    }
}

pub mod build;
pub mod describe;
pub mod dwelling;
pub mod events;
pub mod fired;
pub mod fort;
pub mod gate;
pub mod growth;
pub mod guild;
pub mod hall;
pub mod hover;
pub mod panel;
pub mod played;
pub mod quick;
pub mod sequence;
pub mod shown;
pub mod smith;
pub mod still;
pub mod thieves;
pub mod transformer;
pub mod visit;

#[cfg(test)]
mod tests;
