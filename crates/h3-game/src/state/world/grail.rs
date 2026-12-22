//! The Grail in a player's world (E31 T6e4b2, AI-Q88; survey §5.2 rows 4 and 19,
//! `docs/epics/E31-design.md` §5): its place and its presence from what the viewer is shown,
//! never from the game's own (decision 284: the place is in no view). The adventure part keeps
//! them as the caller's guess ([`h3_adventure::WorldShown::grail`]).
//!
//! **The place.** Where the viewer's puzzle shows a view (TWN-PUZ-002: the map numbered an
//! Obelisk and the Grail has a place), each tile of the map, level by level, row by row, column
//! by column, *fits* when the view laid where that tile would lay it (the tile less the view's
//! Grail place, shifted by the tile's own draws: `h3_towns::PuzzleParams::origin`) agrees with
//! the tiles the view shows: each shown off the map lies off it, each shown with a terrain lies on
//! the map and, where the viewer knows the terrain there (an explored tile or one of its fringe:
//! its observation's `TileView`), has that terrain. When every fitting tile lays the view at one
//! place, the world's Grail lies on the first of them. When they lay it at several, it lies on
//! the first fitting tile whose view shows no tile whose terrain the viewer knows, else on the
//! first fitting tile (AI-Q88: the Obelisks keep their value to the computer, and its pick in the
//! world, whose view then shows the deep fog alone, finds no tile to dig until the puzzle singles
//! one placement out). No view (no Obelisk numbered, no place, a viewer the game does not have):
//! no Grail. The game's Grail always fits, so a view always gives a place.
//!
//! **The world of a world** keeps it: the world's view shows the terrain the viewer knows where
//! the world's Grail lays it and the deep fog elsewhere (no known tile has it), so every tile that
//! fits the world's view fits the game's view, the world's Grail among them, and the rule picks it
//! again.
//!
//! **The presence** (AI-Q88): buried, but where the viewer is shown the Grail as its own: a hero
//! whose details it is shown (its own, on the map or in a garrison; an ally's in its open meeting)
//! carries the Grail's artifact, or a town of its own has a building of the Grail's role. A dig tells `found` to the digger's team alone
//! (`docs/06-security.md`) and the game records no finding team, so another team's find is never
//! in the world, nor one of the viewer's that no longer shows.

use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, Pos, StaticMap};
use h3_content::TerrainId;
use h3_contracts::{PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_towns::BuildingId;

use crate::{GameRuleset, GameState, PuzzleOrigin, PuzzleTile, puzzle};

/// `viewer`'s world's Grail (the module's documentation): its place and whether it lies buried
/// there, from its puzzle and what it is shown; none without a view.
// rule: TWN-PUZ-002
pub(super) fn grail(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
) -> Option<(Pos, bool)> {
    let view = puzzle(state, rules, viewer).filter(|view| !view.tiles.is_empty());
    let params = rules.towns().params().map(|params| &params.puzzle);
    let (view, params) = view.zip(params)?;
    let map = state.adventure().map();
    let known = state.adventure().ground_known(viewer);
    let columns = usize::from(view.columns.max(1));
    // The tiles the view shows, by their place in it: off the map (none) or a terrain.
    let shown: Vec<(usize, Option<TerrainId>)> = (view.tiles.iter().enumerate())
        .filter_map(|(at, &tile)| match tile {
            PuzzleTile::Covered => None,
            PuzzleTile::Outside => Some((at, None)),
            PuzzleTile::Terrain(terrain) => Some((at, Some(terrain))),
        })
        .collect();
    let mut first: Option<(Pos, PuzzleOrigin)> = None;
    let mut several = false;
    let mut unknown = None;
    // Once the fits lay the view at several places, only a fit that shows nothing known can still
    // change the place; and at the first of those the scan stops.
    'scan: for level in 0..map.levels() {
        for y in 0..map.height() {
            for x in 0..map.width() {
                let (column, row) = params.origin((x, y));
                let origin = PuzzleOrigin { column, row, level };
                let Some(blind) = fits((map, &known), &shown, (origin, columns), several) else {
                    continue;
                };
                let pos = Pos::new(x, y, level);
                let (_, placed) = *first.get_or_insert((pos, origin));
                several |= placed != origin;
                if blind && unknown.is_none() {
                    unknown = Some(pos);
                }
                if several && unknown.is_some() {
                    break 'scan;
                }
            }
        }
    }
    let first = first.map(|(pos, _)| pos);
    let place = if several { unknown.or(first) } else { first };
    place.map(|place| (place, !owned(state, rules, viewer)))
}

/// Whether the view laid at `origin` fits the tiles it shows (`shown`, the view `columns` wide)
/// on the map `map` as its viewer sees it (`known`: whether it knows a tile's terrain, the
/// adventure state's `ground_known`): `Some(true)` when no tile it shows with a terrain lies where
/// the viewer knows the terrain, `Some(false)` when every such one has its terrain there, none
/// when a tile lies on the wrong side of the map's edge or shows another terrain. With `blind`
/// only a view that shows nothing known is asked for: none at the first known tile too.
fn fits(
    (map, known): (&StaticMap, &impl Fn(Pos) -> bool),
    shown: &[(usize, Option<TerrainId>)],
    (origin, columns): (PuzzleOrigin, usize),
    blind: bool,
) -> Option<bool> {
    shown.iter().try_fold(true, |unknown, &(at, terrain)| {
        let tile = (origin.tile(at, columns))
            .map(|(x, y)| Pos::new(x, y, origin.level))
            .and_then(|pos| map.tile(pos).map(|tile| (pos, tile)));
        match (tile, terrain) {
            (None, None) => Some(unknown),
            (Some((pos, _)), Some(_)) if !known(pos) => Some(unknown),
            (Some((_, tile)), Some(terrain)) => {
                (!blind && tile.terrain == terrain).then_some(false)
            }
            (Some(_), None) | (None, Some(_)) => None,
        }
    })
}

/// Whether `viewer` is shown the Grail as its own (the module's documentation): a hero whose
/// details it is shown (its own on the map and in its garrisons, an ally's in its open
/// meeting) carries the core's Grail artifact, or a town of its own has a building of the Grail's
/// role.
fn owned(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> bool {
    let artifact = rules.core().grail_artifact();
    let carries = |details: &HeroDetails| {
        (details.worn.iter().flatten())
            .chain(&details.backpack)
            .any(|item| Some(item.artifact) == artifact)
    };
    let adventure = state.adventure();
    let held = adventure.town_heroes().iter().map(|(_, hero)| hero);
    let met = state.meeting_ally_of(viewer);
    let shown = |hero: &&HeroOnMap| {
        hero.owner == viewer || (met == Some(hero.id) && adventure.is_explored(viewer, hero.pos))
    };
    let carried = (adventure.heroes().iter().chain(held))
        .filter(shown)
        .filter_map(|hero| state.hero(hero.id))
        .any(carries);
    let map = adventure.map();
    let part = rules.towns();
    let built = (0..=u16::MAX)
        .take(map.towns().len())
        .map(TownId::new)
        .filter(|&town| map.town_object(town).and_then(|at| adventure.owner(at)) == Some(viewer))
        .filter_map(|town| state.towns().get(town))
        .any(|town| {
            (part.town(town.faction())).is_some_and(|record| {
                (record.buildings.iter().enumerate()).any(|(id, building)| {
                    building.roles.grail
                        && BuildingId::from_index(id).is_some_and(|id| town.built().contains(id))
                })
            })
        });
    carried || built
}
