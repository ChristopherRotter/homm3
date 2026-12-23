//! The tavern's rumour (GAM-RUM-001 to -005; E24 M6 T6c1a, design note `E24-design-m6.md` §6.33;
//! MCL-Q222, MCL-Q223; the original's `rumour_pick_text` 0x4CCF20, `rumour_pick_map` 0x4CCFB0 and
//! `rumour_pick_special` 0x4CD170): one rumour for the whole game, drawn when the game is built
//! and on every week's first day from the rumours' stream (`StreamId::RUMOURS`, server-only,
//! ADR-0017 point 5), by the adventure part's `[params.rumours]` (none: no rumour). The state keeps
//! the rumour as its kind and what it names, never text (a client reads `randtvrn.txt`'s row, the
//! map's own list and `GENRLTXT.TXT`'s lines from the user's install), beside the text rows' and
//! the map's rumours' used flags, in the taverns' block (the hero pool's, so that a fork costs
//! nothing more). A player is told it while its tavern may open ([`rumour`]).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Pos, RumourParams};
use h3_content::TerrainId;
use h3_contracts::PlayerId;
use h3_kernel::{CanonicalHash, Rng, StateHasher, StreamId};

use crate::town::thieves::{GuildRow, guild_level, value};
use crate::{GameRuleset, GameSetup, GameState};

/// The most of a roll in percent (the original's `random_between(1, 100)`).
const PERCENT: u32 = 100;

/// A statistic a leader's rumour names (GAM-RUM-003), in the order of the original's texts
/// (GENRLTXT 209 to 212): each ranked by its own Thieves' Guild row (MCL-Q223 (1): the original
/// ranks the row after it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaderStatistic {
    /// The most Obelisks found (GENRLTXT 209; the guild's Obelisks row).
    Obelisks,
    /// The most artifacts (GENRLTXT 210; the guild's artifacts row).
    Artifacts,
    /// The most powerful forces (GENRLTXT 211; the guild's army row).
    Army,
    /// The most gold earned (GENRLTXT 212; the guild's income row).
    Income,
}

impl LeaderStatistic {
    /// Every statistic, in the texts' order: a try draws one of them with equal chances.
    pub const ALL: [Self; 4] = [Self::Obelisks, Self::Artifacts, Self::Army, Self::Income];

    /// Its Thieves' Guild row (TWN-TAV-008).
    const fn row(self) -> GuildRow {
        match self {
            Self::Obelisks => GuildRow::Obelisks,
            Self::Artifacts => GuildRow::Artifacts,
            Self::Army => GuildRow::Army,
            Self::Income => GuildRow::Income,
        }
    }
}

/// A region of the map (GAM-RUM-004), in the order of the original's directions' names
/// (`direction_names` 0x6A5C48, ArrayTxt's records 148 to 156): the map's thirds by column and row
/// (MCL-Q223 (2): the original reads the column alone).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    /// The top third's middle.
    North,
    /// The top third's right.
    NorthEast,
    /// The middle third's right.
    East,
    /// The bottom third's right.
    SouthEast,
    /// The bottom third's middle.
    South,
    /// The bottom third's left.
    SouthWest,
    /// The middle third's left.
    West,
    /// The top third's left.
    NorthWest,
    /// The middle.
    Centre,
}

impl Region {
    /// Its place in the names' order, from 0 (ArrayTxt's record 148 + it).
    pub const fn index(self) -> u8 {
        self as u8
    }
}

/// The tavern's rumour (GAM-RUM-001): its kind and what it names, never text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rumour {
    /// A text rumour (GAM-RUM-002): `randtvrn.txt`'s row, from 0.
    Text {
        /// The row.
        row: u16,
    },
    /// One of the map's own rumours (GAM-RUM-002): its index in the map's list, from 0.
    Map {
        /// The index.
        index: u16,
    },
    /// The single leader of a statistic (GAM-RUM-003): GENRLTXT 209 to 212 with the player's
    /// name.
    Leader {
        /// The statistic.
        statistic: LeaderStatistic,
        /// The player leading it.
        player: PlayerId,
    },
    /// The buried Grail's region (GAM-RUM-004): GENRLTXT 264 (the surface) or 265 (the
    /// underground) with the region's name; never the tile.
    GrailRegion {
        /// The region of its level.
        region: Region,
        /// Whether it lies on a level below the surface.
        underground: bool,
    },
    /// The buried Grail's tile's terrain (GAM-RUM-004): GENRLTXT 213 with the terrain's rumour
    /// text (ArrayTxt's records 158 to 167 by the original's terrain); never the tile.
    GrailTerrain {
        /// The terrain.
        terrain: TerrainId,
    },
}

impl CanonicalHash for Rumour {
    /// Its tag (0 a text, 1 the map's, 2 a leader, 3 a region, 4 a terrain) and what it names.
    fn hash_into(&self, h: &mut StateHasher) {
        match *self {
            Self::Text { row } => {
                h.write_u8(0);
                h.write_u16(row);
            }
            Self::Map { index } => {
                h.write_u8(1);
                h.write_u16(index);
            }
            Self::Leader { statistic, player } => {
                h.write_u8(2);
                h.write_u8(statistic as u8);
                h.write_u8(player.raw());
            }
            Self::GrailRegion {
                region,
                underground,
            } => {
                h.write_u8(3);
                h.write_u8(region.index());
                h.write_bool(underground);
            }
            Self::GrailTerrain { terrain } => {
                h.write_u8(4);
                terrain.hash_into(h);
            }
        }
    }
}

/// The rumours' block (GAM-RUM-001, -002): the rumours' stream, the game's rumour, and the used
/// flags of the text rows and of the map's rumours (the original's game +0x4E546 and the map
/// rumours' entries' +0x10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rumours {
    /// The rumours' stream.
    draws: Rng,
    /// The game's rumour.
    rumour: Rumour,
    /// Each text row's flag, set once told since the flags were last cleared.
    texts: Vec<bool>,
    /// Each map rumour's flag.
    map: Vec<bool>,
}

impl Rumours {
    /// The game's rumour.
    pub(crate) const fn rumour(&self) -> Rumour {
        self.rumour
    }
}

impl CanonicalHash for Rumours {
    /// The stream, the rumour, then the text rows' and the map's rumours' flags, each as its length
    /// and its flags packed 64 to a word from the first's lowest bit.
    fn hash_into(&self, h: &mut StateHasher) {
        self.draws.hash_into(h);
        self.rumour.hash_into(h);
        for flags in [&self.texts, &self.map] {
            h.write_len(flags.len());
            for word in flags.chunks(64) {
                let bits = (word.iter().enumerate())
                    .fold(0u64, |bits, (bit, &set)| bits | u64::from(set) << bit);
                h.write_u64(bits);
            }
        }
    }
}

/// The game's first rumour (GAM-RUM-001; the original's `new_game_rumour_roll` 0x4C0451): with
/// the part's rumours' parameters, the rumours' block made (the stream from the master `seed`, no
/// flag set, one per text row and per map rumour of `setup`) and its first draw, on the build's
/// day (1: no leader's rumour). Nothing without the parameters.
// rule: GAM-RUM-001
pub(crate) fn at_start(state: &mut GameState, rules: &GameRuleset, setup: &GameSetup, seed: u64) {
    let Some(params) = rules.adventure().params().rumours() else {
        return;
    };
    let mut rumours = Rumours {
        draws: Rng::for_stream(seed, StreamId::RUMOURS),
        rumour: Rumour::Text { row: 0 },
        texts: vec![false; usize::from(params.texts.get())],
        map: vec![false; usize::from(setup.rumours)],
    };
    rumours.rumour = draw(state, rules, params, &mut rumours);
    state.set_rumours(rumours);
}

/// The week's rumour (GAM-RUM-001; the original's `week_rumour_roll` 0x4C8D48): drawn anew on
/// every week's first day after the adventure's week step, with the flags as they stand. Nothing
/// without the parameters.
// rule: GAM-RUM-001
pub(crate) fn weekly(state: &mut GameState, rules: &GameRuleset) {
    let (Some(params), Some(rumours)) = (rules.adventure().params().rumours(), state.rumours())
    else {
        return;
    };
    let mut rumours = rumours.clone();
    rumours.rumour = draw(state, rules, params, &mut rumours);
    state.set_rumours(rumours);
}

/// A rumour drawn (GAM-RUM-001): a roll of 1 to the odds' sum, a text rumour up to the first
/// weight, a map's rumour up to the second (a text rumour for a map without rumours), else a
/// special one (a text rumour when it tells none).
// rule: GAM-RUM-001
fn draw(
    state: &GameState,
    rules: &GameRuleset,
    params: RumourParams,
    rumours: &mut Rumours,
) -> Rumour {
    let Rumours {
        draws, texts, map, ..
    } = rumours;
    let [text, own, special] = params.odds.map(u32::from);
    let roll = draws.range_inclusive(1, text + own + special);
    let drawn = if roll > text + own {
        special_rumour(state, rules, params, draws)
    } else if roll > text {
        pick(map, draws).map(|index| Rumour::Map { index })
    } else {
        None
    };
    // The rows are never none (`RumourParams::texts` from 1).
    drawn.unwrap_or_else(|| Rumour::Text {
        row: pick(texts, draws).unwrap_or(0),
    })
}

/// The n-th unused of `used` for a draw n of 1 to their count, marked (GAM-RUM-002; the
/// original's `rumour_pick_text` and `rumour_pick_map`): every flag cleared first when none is
/// unused; none for no entries. The marked one is the one told (MCL-Q222: the original shows the
/// text row n, never row 0, and reads past its table with every row unused).
// rule: GAM-RUM-002
fn pick(used: &mut [bool], draws: &mut Rng) -> Option<u16> {
    if used.is_empty() {
        return None;
    }
    let mut unused = used.iter().filter(|&&set| !set).count();
    if unused == 0 {
        used.fill(false);
        unused = used.len();
    }
    let n = draws.range_inclusive(1, u32::try_from(unused).unwrap_or(u32::MAX));
    // The first entry where the count of unused ones so far reaches n is the n-th unused.
    let index = (used.iter())
        .scan(0u32, |seen, &set| {
            *seen += u32::from(!set);
            Some(*seen)
        })
        .position(|seen| seen == n)
        .unwrap_or(0);
    used[index] = true;
    u16::try_from(index).ok()
}

/// A special rumour (GAM-RUM-003, -004; the original's `rumour_pick_special`): a roll of 1 to 100
/// up to the leader's chance from the game's second day tries the leaders (GAM-RUM-003); else, or
/// when every try found none, the Grail's rumour ([`grail_rumour`]).
// rule: GAM-RUM-003, GAM-RUM-004
fn special_rumour(
    state: &GameState,
    rules: &GameRuleset,
    params: RumourParams,
    draws: &mut Rng,
) -> Option<Rumour> {
    let roll = draws.range_inclusive(1, PERCENT);
    // No try (and no draw) above the chance or on day 1.
    let tries = if roll <= u32::from(params.leader) && state.day() > 1 {
        params.leader_tries.get()
    } else {
        0
    };
    try_leaders(tries, draws, |s| leader(state, rules, s))
        .or_else(|| grail_rumour(state, params, draws))
}

/// The Grail's rumour (GAM-RUM-004): with the Grail buried a roll of 1 to 100 up to the
/// direction's chance tells its region, above it its tile's terrain; none without a buried Grail.
// rule: GAM-RUM-004
fn grail_rumour(state: &GameState, params: RumourParams, draws: &mut Rng) -> Option<Rumour> {
    let adventure = state.adventure();
    let map = adventure.map();
    let place = map.grail().filter(|_| adventure.grail_buried())?;
    let roll = draws.range_inclusive(1, PERCENT);
    if roll <= u32::from(params.direction) {
        Some(Rumour::GrailRegion {
            region: region(place, (map.width(), map.height()), params.regions),
            underground: place.level > 0,
        })
    } else {
        // The place is the map's (TWN-GRL-001).
        (map.tile(place)).map(|tile| Rumour::GrailTerrain {
            terrain: tile.terrain,
        })
    }
}

/// A leader's rumour after at most `tries` tries (GAM-RUM-003): each draws a statistic with equal
/// chances and tells its single leader (`leader_of`), each statistic's leader read once (no try
/// changes the state); none when every try found a tie.
// rule: GAM-RUM-003
fn try_leaders(
    tries: u8,
    draws: &mut Rng,
    mut leader_of: impl FnMut(LeaderStatistic) -> Option<PlayerId>,
) -> Option<Rumour> {
    let mut leaders = [None; LeaderStatistic::ALL.len()];
    for _ in 0..tries {
        let at = usize::try_from(draws.below(LeaderStatistic::ALL.len() as u32)).unwrap_or(0);
        let statistic = LeaderStatistic::ALL[at];
        if let Some(player) = *leaders[at].get_or_insert_with(|| leader_of(statistic)) {
            return Some(Rumour::Leader { statistic, player });
        }
    }
    None
}

/// The single leader of `statistic` (GAM-RUM-003): among the players still in the game, the one
/// whose Thieves' Guild value (TWN-TAV-008) is above every other's; none on a tie for the highest
/// (the original's sorted row whose first two values are equal).
// rule: GAM-RUM-003
pub(crate) fn leader(
    state: &GameState,
    rules: &GameRuleset,
    statistic: LeaderStatistic,
) -> Option<PlayerId> {
    let mut best: Option<(u64, PlayerId)> = None;
    let mut tied = false;
    let players = (0..=u8::MAX).take(state.players()).map(PlayerId::new);
    for player in players.filter(|&player| state.defeated(player).is_none()) {
        let at = value(state, rules, statistic.row(), player);
        match best {
            Some((top, _)) if at < top => {}
            Some((top, _)) if at == top => tied = true,
            _ => {
                best = Some((at, player));
                tied = false;
            }
        }
    }
    best.filter(|_| !tied).map(|(_, player)| player)
}

/// The region of `place` on a map of `(width, height)` (GAM-RUM-004): its column below
/// `regions[0]` hundredths of the width in the west, above `regions[1]` in the east, else the
/// middle; its row likewise in the north, the south or the middle (MCL-Q223 (2): the original's
/// 0.33 and 0.66 of its size, exact in integers on its sizes).
// rule: GAM-RUM-004
fn region(place: Pos, (width, height): (u16, u16), [low, high]: [u8; 2]) -> Region {
    let third = |at: u16, size: u16| {
        let (at, size) = (u32::from(at) * PERCENT, u32::from(size));
        if at < u32::from(low) * size {
            0
        } else if at > u32::from(high) * size {
            2
        } else {
            1
        }
    };
    match (third(place.y, height), third(place.x, width)) {
        (0, 0) => Region::NorthWest,
        (0, 1) => Region::North,
        (0, _) => Region::NorthEast,
        (1, 0) => Region::West,
        (1, 1) => Region::Centre,
        (1, _) => Region::East,
        (_, 0) => Region::SouthWest,
        (_, 1) => Region::South,
        _ => Region::SouthEast,
    }
}

/// The tavern's rumour as `viewer` is told it now (GAM-RUM-005; the original's `tavern_dialog`
/// 0x5D7EC0 shows it to a human, 0x5D7F7F): the game's rumour, the same for every player, while
/// `viewer` is a human player whose tavern may open (the Thieves' Guild's gate, TWN-TAV-007: its
/// turn runs and it or an ally owns a town with a standing Tavern, or its open decision is a map
/// Tavern's);
/// none otherwise, and none without the rumours' parameters. A query, as the guild: the state is
/// the same whether or how often a player asks.
// rule: GAM-RUM-005
pub fn rumour(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Option<Rumour> {
    let rumours = state.rumours()?;
    let open = state.human(viewer) == Some(true) && guild_level(state, rules, viewer).is_some();
    open.then(|| rumours.rumour())
}

#[cfg(test)]
mod tests;
