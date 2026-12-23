//! The Thieves' Guild (E09 T39b1, design note `E09-design.md` §73; TWN-TAV-007 to -009; survey
//! `E09-tavern.md` §6, §13): what the original's window (`thieves_guild_fill` 0x5DDA10) shows a
//! player of every player in the game: the rows its level shows, each ranking the players by a
//! value as places (never the values), and from its level each player's best hero, that hero's
//! primary skills, its kind (E31 T7f4) and its best creature. A query: nothing is stored, the window is a snapshot when
//! it opens. Its level is the viewer's towns with a Tavern ([`thieves_guild`]); a Den of Thieves'
//! visit shows everything ([`DEN_LEVEL`]), told to the visitor's owner in parts ([`tell_den`],
//! [`GuildPart`]; E09 T39b2, design note §74, §75).

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::ops::Bound::{Excluded, Unbounded};

use h3_adventure::HeroOnMap;
use h3_content::{CreatureTypeId, GUILD_ARTIFACTS_BY_BACKPACKS, HeroTypeId, Ruleset};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;

use super::view::{tavern_count, tells_buildings};
use crate::command::{GameEvent, Sink};
use crate::{GameRuleset, GameState};

/// The Thieves' Guild's highest level (TWN-TAV-007; `player_tavern_count` 0x4CCE30's count, whose
/// rows stop at five Taverns): the viewer's towns with a standing Tavern are counted to it.
pub const GUILD_LEVELS: u8 = 5;

/// The level a Den of Thieves' visit shows: everything (TWN-TAV-007; `visit_object`'s case 97
/// passes 99).
pub const DEN_LEVEL: u8 = GUILD_LEVELS;

/// The highest primary skill the guild shows (TWN-TAV-009): each shown clamped to 0–99.
const SKILL_SHOWN: u8 = 99;

/// A row of the Thieves' Guild (TWN-TAV-008), in the original's order (`thieves_guild_row_value`
/// 0x5DEE70's cases 0 to 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuildRow {
    /// The towns the player owns.
    Towns,
    /// Its heroes on the map (a garrison hero is not).
    Heroes,
    /// Its treasury's resources of the town part's first guild row (the original's gold).
    Gold,
    /// Those of the second (the original's wood and ore).
    Common,
    /// Those of the third (the original's mercury, sulfur, crystal and gems).
    Rare,
    /// The obelisks its team visited: the Obelisks' marks it holds (TWN-OBL-001, E09 T80a).
    Obelisks,
    /// Its heroes' artifacts on the map: the backpacks' alone under `TWN-QUIRK-13`.
    Artifacts,
    /// Its army strength: its heroes' powers and its towns' shown armies (TD-23).
    Army,
    /// Its gold of a day's start as it stands now.
    Income,
}

impl GuildRow {
    /// Every row, in the original's order.
    pub const ALL: [Self; 9] = [
        Self::Towns,
        Self::Heroes,
        Self::Gold,
        Self::Common,
        Self::Rare,
        Self::Obelisks,
        Self::Artifacts,
        Self::Army,
        Self::Income,
    ];
}

/// A row as the guild shows it (TWN-TAV-008): its kind and the players' places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildRanking {
    /// The row.
    pub row: GuildRow,
    /// Each player's place, by its place in the view's players ([`ThievesGuildView::of`]), 0 the
    /// first: the players by the row's value from the highest, equal values sharing one place,
    /// the next lower value the next place (the original's columns, 0x5DDE9F to 0x5DDEDF).
    pub places: Vec<u8>,
}

/// A player's best hero as the guild shows it (TWN-TAV-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuildHero {
    /// The hero, only where it has a look of its own in the game's looks (`HeroLooks::heroes`,
    /// GAM-HER-006: a map's hero or prisoner the map renames or repaints), so a viewer shows its
    /// own portrait and name as the original does; none for every other hero, whose look is its
    /// type's (E09 T92b, MCL-Q309 (b) narrowed: the id of a hero the looks do not name would tell
    /// when its record was made, a tavern's history the original hides).
    pub hero: Option<HeroId>,
    /// Its type (the original shows its portrait).
    pub hero_type: HeroTypeId,
    /// From level 2 its four primary skills (attack, defense, power, knowledge) as the adventure
    /// map reads them (`h3_heroes::primary_skills`), each clamped to 0–99; none below.
    pub skills: Option<[u8; 4]>,
}

/// A player's kind as the guild names it (TWN-TAV-009, GAM-SET-005; E31 T7f4): the original's line
/// of text by the player's record's +0x34 (`player_tactic_names` 0x6A7794, ArrayTxt 169 to 172).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerKind {
    /// A computer's kind 0.
    Warrior,
    /// A computer's kind 1.
    Builder,
    /// A computer's kind 2.
    Explorer,
    /// A human's, [`h3_adventure::HUMAN_KIND`].
    Human,
}

impl PlayerKind {
    /// Every kind, by its number ([`h3_adventure::AdventureState::kind`]).
    pub const ALL: [Self; 4] = [Self::Warrior, Self::Builder, Self::Explorer, Self::Human];
}

/// What the guild shows of one player beside the rows (TWN-TAV-009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuildPlayer {
    /// From level 1 its best hero: over its heroes on the map in the adventure's order the
    /// greatest power (as the army row's), a strictly greater one replacing; none below level 1,
    /// without a hero or with every power 0 (TD-23).
    pub hero: Option<GuildHero>,
    /// From level 3 its kind as the game's build gave it (GAM-SET-005), with or without a hero;
    /// none below.
    pub kind: Option<PlayerKind>,
    /// From level 4 its best creature: over the armies its towns show (in town order) and then
    /// its heroes' on the map (in the same order), the creature of the greatest AI value, a
    /// strictly greater one replacing; none below level 4, without a creature or with every value
    /// 0 (TD-23).
    pub creature: Option<CreatureTypeId>,
}

/// The Thieves' Guild as a viewer sees it (TWN-TAV-007 to -009): the same for every viewer of a
/// level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThievesGuildView {
    /// Its level, 0 to [`GUILD_LEVELS`].
    pub level: u8,
    /// The rows the level shows, in the original's order: 2 at 0 or 1, 4 at 2, 6 at 3, 8 at 4,
    /// all 9 from 5.
    pub rows: Vec<GuildRanking>,
    /// The players it shows, in id order: every player of the game but a defeated one (since E10
    /// T4 it leaves the rows, GAM-END-003: the original's `thieves_guild_fill` 0x5DDDB9 reads the
    /// defeated bytes). The rows' places and [`Self::players`] are by the place here.
    pub of: Vec<PlayerId>,
    /// Each player of [`Self::of`]'s parts beside the rows, in that order.
    pub players: Vec<GuildPlayer>,
}

/// A part of the Thieves' Guild as a Den of Thieves' visit tells it (TWN-TAV-008, -009; E09
/// T39b2, design note §75; `GameEvent` stays `Copy`): told after its
/// [`GameEvent::ThievesGuildSeen`], one per part in this order ([`ThievesGuildView::parts`]):
/// each shown row's places, the rows in order and each row's players by id, then each player's
/// parts beside the rows, by id: a place of a row other than the one before begins that row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuildPart {
    /// A player's place in a row (its [`GuildRanking::places`] entry).
    Place {
        /// The row.
        row: GuildRow,
        /// The player placed.
        of: PlayerId,
        /// Its place, 0 the first.
        place: u8,
    },
    /// What the guild shows of a player beside the rows (its [`ThievesGuildView::players`]
    /// entry).
    Player {
        /// The player.
        of: PlayerId,
        /// Its best hero, its kind and its best creature.
        shown: GuildPlayer,
    },
}

impl ThievesGuildView {
    /// The view's parts in [`GuildPart`]'s order: every row's places, then every player's parts.
    pub fn parts(&self) -> impl Iterator<Item = GuildPart> + '_ {
        let places = self.rows.iter().flat_map(move |ranking| {
            let row = ranking.row;
            (ranking.places.iter().zip(&self.of)).map(move |(&place, &of)| GuildPart::Place {
                row,
                of,
                place,
            })
        });
        let players = (self.players.iter().zip(&self.of))
            .map(|(&shown, &of)| GuildPart::Player { of, shown });
        places.chain(players)
    }
}

/// Tells `player` the Thieves' Guild at everything after its hero's visit of a Den of Thieves
/// (ADV-VIS-008, TWN-TAV-007; E09 T39b2, design note §74, §75; `visit_object`'s case 97):
/// [`GameEvent::ThievesGuildSeen`], then a [`GameEvent::GuildPartSeen`] per part of
/// [`thieves_guild_at`] at [`DEN_LEVEL`], every visit alike. Nothing for a sink that keeps nothing
/// ([`Sink::RECORDS`]): the guild is not stored, so the state is the same either way.
// rule: ADV-VIS-008
pub(crate) fn tell_den<S: Sink>(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    sink: &mut S,
) {
    if !S::RECORDS {
        return;
    }
    let view = thieves_guild_at(state, rules, DEN_LEVEL);
    sink.emit(GameEvent::ThievesGuildSeen {
        player,
        level: view.level,
    });
    for part in view.parts() {
        sink.emit(GameEvent::GuildPartSeen { player, part });
    }
}

/// The Thieves' Guild `viewer` may open now (TWN-TAV-007; E09 decision 119, design note §73):
/// while its turn runs and it owns a town with a standing Tavern (the original's tavern dialog's
/// button, 0x5D7BFF), an ally of its does (since E24 M8, MCL-Q195: it opens that town's screen from
/// the map) or its open decision is a map Tavern's (GAM-DEC-010); otherwise none. Its level is the
/// viewer's own towns with a standing Tavern, counted to [`GUILD_LEVELS`]: 0 at a map Tavern or an
/// ally's without one.
// rule: TWN-TAV-007
pub fn thieves_guild(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
) -> Option<ThievesGuildView> {
    guild_level(state, rules, viewer).map(|level| thieves_guild_at(state, rules, level))
}

/// The level of the Thieves' Guild `viewer` may open now (TWN-TAV-007; [`thieves_guild`]'s gate,
/// since E24 M6 T6c1a the tavern's rumour's too, GAM-RUM-005): while its turn runs, its towns with
/// a standing Tavern counted to [`GUILD_LEVELS`] when it owns one, 0 when its open decision is a
/// map Tavern's or it sees the buildings of an ally's town with one ([`tells_buildings`]); none
/// otherwise.
// rule: TWN-TAV-007
pub(crate) fn guild_level(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Option<u8> {
    if !state.is_acting(viewer) {
        return None;
    }
    let (adventure, towns) = (state.adventure(), state.towns());
    let level = tavern_count(adventure, towns, rules.towns(), viewer, GUILD_LEVELS);
    let allied = || {
        let mut every = (0..=u16::MAX).take(towns.len()).map(TownId::new);
        every.any(|town| {
            (towns.get(town)).is_some_and(|t| h3_towns::has_tavern(t, rules.towns()))
                && tells_buildings(state, viewer, town)
        })
    };
    (level > 0 || state.tavern(viewer).is_some() || allied()).then_some(level)
}

/// The Thieves' Guild at `level` (TWN-TAV-007 to -009; a Den of Thieves' at [`DEN_LEVEL`]): the
/// players it shows (every player but a defeated one, GAM-END-003), the rows the level shows, each
/// its places among them ([`GuildRanking`]), and each one's parts ([`GuildPlayer`]).
// rule: TWN-TAV-007, TWN-TAV-008, TWN-TAV-009, GAM-END-003
pub(crate) fn thieves_guild_at(
    state: &GameState,
    rules: &GameRuleset,
    level: u8,
) -> ThievesGuildView {
    let players: Vec<PlayerId> = (0..=u8::MAX)
        .take(state.players())
        .map(PlayerId::new)
        .filter(|&player| state.defeated(player).is_none())
        .collect();
    let shown = match level {
        0 | 1 => 2,
        2 => 4,
        3 => 6,
        4 => 8,
        _ => GuildRow::ALL.len(),
    };
    let rows = GuildRow::ALL[..shown]
        .iter()
        .map(|&row| {
            let values: Vec<u64> = (players.iter())
                .map(|&player| value(state, rules, row, player))
                .collect();
            GuildRanking {
                row,
                places: places(&values),
            }
        })
        .collect();
    let parts = (players.iter())
        .map(|&player| GuildPlayer {
            hero: if level >= 1 {
                best_hero(state, rules, player, level)
            } else {
                None
            },
            kind: if level >= 3 {
                kind(state, player)
            } else {
                None
            },
            creature: if level >= 4 {
                best_creature(state, rules, player)
            } else {
                None
            },
        })
        .collect();
    ThievesGuildView {
        level,
        rows,
        of: players,
        players: parts,
    }
}

/// Each value's place (TWN-TAV-008): the number of distinct values above it.
pub(super) fn places(values: &[u64]) -> Vec<u8> {
    let distinct: BTreeSet<u64> = values.iter().copied().collect();
    (values.iter())
        .map(|&value| {
            let above = distinct.range((Excluded(value), Unbounded)).count();
            u8::try_from(above).unwrap_or(u8::MAX)
        })
        .collect()
}

/// `player`'s heroes on the map, in the adventure's order, with their details.
fn heroes<'a>(
    state: &'a GameState,
    player: PlayerId,
) -> impl Iterator<Item = (&'a HeroOnMap, &'a HeroDetails)> + 'a {
    (state.adventure().heroes().iter())
        .filter(move |hero| hero.owner == player)
        .filter_map(|hero| state.hero(hero.id).map(|details| (hero, details)))
}

/// `player`'s heroes on the map in its hero list's order (`AdventureState::hero_list`, the
/// original's player record's list, E08 T141a), each with its details: the best hero's walk
/// (TWN-TAV-009's tie, E09 T67b; survey `E09-hero-buildings.md` §9).
fn listed<'a>(
    state: &'a GameState,
    player: PlayerId,
) -> impl Iterator<Item = (&'a HeroOnMap, &'a HeroDetails)> + 'a {
    let adventure = state.adventure();
    (adventure.hero_list(player).into_iter())
        .filter_map(move |id| adventure.hero(id).zip(state.hero(id)))
}

/// A hero's power on the map (ADV-MON-007's, `hero_army_power` 0x427650).
fn power(core: &Ruleset, (hero, details): (&HeroOnMap, &HeroDetails)) -> u64 {
    h3_adventure::power(core, &hero.army, Some(details))
}

/// `player`'s value in `row` (TWN-TAV-008; `thieves_guild_row_value` 0x5DEE70), each sum
/// saturating (the original's 32-bit sums, which no game reaches).
// rule: TWN-TAV-008
pub(crate) fn value(
    state: &GameState,
    rules: &GameRuleset,
    row: GuildRow,
    player: PlayerId,
) -> u64 {
    let (adventure, core) = (state.adventure(), rules.core());
    let params = rules.towns().params();
    let treasury = |index: usize| {
        let held = state.treasury(player).unwrap_or_default();
        let row = params.map_or(&[][..], |p| p.guild_resources[index].as_slice());
        (row.iter())
            .filter_map(|resource| held.get(resource.index()))
            .fold(0u64, |sum, &amount| sum.saturating_add(u64::from(amount)))
    };
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    match row {
        GuildRow::Towns => count(
            (adventure.map().towns().iter())
                .filter(|&&index| adventure.owner(index) == Some(player))
                .count(),
        ),
        GuildRow::Heroes => count(heroes(state, player).count()),
        GuildRow::Gold => treasury(0),
        GuildRow::Common => treasury(1),
        GuildRow::Rare => treasury(2),
        // E09 T80a: the team's marks (`player_obelisks_visited` 0x4BABA0; `TWN-STUB-17` lifted).
        GuildRow::Obelisks => u64::from(adventure.obelisks_visited(player)),
        // TWN-QUIRK-13: the backpacks alone with its flag on (`faithful`).
        GuildRow::Artifacts => {
            let backpacks = core.quirks().is_enabled(GUILD_ARTIFACTS_BY_BACKPACKS);
            heroes(state, player).fold(0u64, |sum, (_, details)| {
                let worn = if backpacks {
                    0
                } else {
                    details.worn.iter().flatten().count()
                };
                sum.saturating_add(count(details.backpack.len() + worn))
            })
        }
        GuildRow::Army => {
            let heroes = heroes(state, player).map(|hero| power(core, hero));
            let towns =
                (adventure.upper_bars(player)).map(|army| h3_adventure::army_value(core, army));
            heroes.chain(towns).fold(0u64, u64::saturating_add)
        }
        GuildRow::Income => params.map_or(0, |p| {
            let income = state.day_income(rules, player, false);
            income.get(p.gold.index()).copied().map_or(0, u64::from)
        }),
    }
}

/// `player`'s best hero at `level` (TWN-TAV-009, TD-23): the first of its heroes on the map in its
/// hero list's order ([`listed`]; since E09 T67b, by id before) of the greatest power above 0, with
/// its skills from level 2; its id only where the game's looks give it one of its own (E09 T92b).
// rule: TWN-TAV-009
fn best_hero(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    level: u8,
) -> Option<GuildHero> {
    let core = rules.core();
    let (best, _) = listed(state, player).fold((None, 0), |(best, most), hero| {
        let power = power(core, hero);
        if power > most {
            (Some(hero), power)
        } else {
            (best, most)
        }
    });
    let looks = state.hero_looks();
    best.map(|(hero, details)| GuildHero {
        hero: Some(hero.id).filter(|&id| looks.heroes.iter().any(|&(own, _)| own == id)),
        hero_type: details.hero_type,
        skills: (level >= 2)
            .then(|| h3_heroes::primary_skills(details, core).map(|skill| skill.min(SKILL_SHOWN))),
    })
}

/// `player`'s kind (TWN-TAV-009; `thieves_guild_fill` at 0x5DE77E, whatever part 1 found): the
/// adventure's (GAM-SET-005), which a hand-over or a take-over leaves.
// rule: TWN-TAV-009
fn kind(state: &GameState, player: PlayerId) -> Option<PlayerKind> {
    let kind = state.adventure().kind(player);
    kind.and_then(|kind| PlayerKind::ALL.get(usize::from(kind)).copied())
}

/// `player`'s best creature (TWN-TAV-009, TD-23): over its towns' shown armies, then its heroes'
/// on the map, the first stack's creature of the greatest AI value above 0.
// rule: TWN-TAV-009
fn best_creature(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Option<CreatureTypeId> {
    let core = rules.core();
    let towns = state.adventure().upper_bars(player);
    let armies = towns.chain(heroes(state, player).map(|(hero, _)| &hero.army[..]));
    let stacks = armies.flat_map(<[ArmyStack]>::iter).filter(|s| s.count > 0);
    let (best, _) = stacks.fold((None, 0), |(best, most), stack| {
        let value = core
            .creature(stack.creature)
            .map_or(0, |info| info.ai_value);
        if value > most {
            (Some(stack.creature), value)
        } else {
            (best, most)
        }
    });
    best
}
