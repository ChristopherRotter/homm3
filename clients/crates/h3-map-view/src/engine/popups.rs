//! What the engine's view tells of a right press's popup in play (E24 L3, *provisional*;
//! `docs/epics/E24-design-last.md` §9.32, [`crate::popup`]): a town's and a map garrison's at the
//! level the view shows them at (TWN-VEW-001 to -003, ADV-GAR-006), and a tile's hint as the view
//! stands at the press ([`hint`]), whatever the mouse-over's facts knew at the view's start.

use alloc::vec::Vec;

use h3_adventure::TileMask;
use h3_game::GameRuleset;
use h3_protocol::wire::game::{
    GameObservation, Garrison, GuardKind, MapGarrison, Object, Pos, Town,
};
use toml::Value;

use super::{Creatures, hover as facts, panels};
use crate::art::MapArt;
use crate::hover::contents::SEER;
use crate::hover::{Facts, Hint, Hover, Tile};
use crate::lists::TownFrames;
use crate::live::{KingdomTown, Stack, Status};
use crate::popup::towns::{GarrisonFacts, TownFacts};
use crate::status::StatusArt;
use crate::town::quick::QuickView;

/// The view's tile `at` lies on, by an art's anchor.
fn is(anchor: Pos, at: h3_map::model::Pos) -> bool {
    (anchor.x, anchor.y, anchor.level) == (u16::from(at.x), u16::from(at.y), at.z)
}

/// The town of `view` that the map's object `object` is; none for an object that is none it shows.
#[must_use]
pub fn town_of<'a>(view: &'a GameObservation, art: &MapArt, object: usize) -> Option<&'a Town> {
    let anchor = art.objects.get(object)?.anchor;
    view.towns.iter().find(|t| is(t.anchor, anchor))
}

/// The town of `view` on the row `listed` of the town list shown (its place, its entrance:
/// [`TownOf::Listed`](crate::popup::TownOf::Listed)): by its entrance, whoever holds it now, else
/// the viewer's at the place; none as [`town_of`].
#[must_use]
pub fn town_listed<'a>(
    view: &'a GameObservation,
    art: &MapArt,
    (place, door): (usize, Option<h3_map::model::Pos>),
) -> Option<&'a Town> {
    let Some(door) = door else {
        return super::viewer_towns(view).get(place).copied();
    };
    let door = [i32::from(door.x), i32::from(door.y), i32::from(door.z)];
    let mut towns = view.towns.iter();
    towns.find(|t| crate::town::played::entrance(art, t) == Some(door))
}

/// The map garrison of `view` that the map's object `object` is; none as [`town_of`].
#[must_use]
pub fn garrison_of<'a>(
    view: &'a GameObservation,
    art: &MapArt,
    object: usize,
) -> Option<&'a MapGarrison> {
    let anchor = art.objects.get(object)?.anchor;
    view.garrisons.iter().find(|g| is(g.anchor, anchor))
}

/// An army as the view's level shows it, packed: each stack's count, at the level of the words the
/// first count of its word, below it one.
fn army(garrison: &Garrison, creatures: &Creatures) -> [Option<Stack>; 7] {
    let mut army = [None; 7];
    for (place, stack) in army.iter_mut().zip(&garrison.stacks) {
        let word = stack.count_word.map_or(1, super::first_count_of);
        *place = Some(Stack {
            creature: creatures.number(stack.creature),
            count: i32::try_from(stack.count.unwrap_or(word)).unwrap_or(i32::MAX),
        });
    }
    army
}

/// The popup's facts of `town` in `view`, its picture's frame by `frames` and `status`, a town
/// without a name its client's pick by `picks`; its background in its owner's colours, a neutral
/// town's in the viewer's (`town_quick_view_create` 0x530248).
#[must_use]
pub fn town(
    view: &GameObservation,
    town: &Town,
    (frames, status): (&TownFrames, &StatusArt),
    picks: Option<u64>,
    creatures: &Creatures,
) -> Option<TownFacts> {
    let Some(Status::Town(mut shown)) =
        Status::read(&Value::Table(panels::town_status(town, picks, creatures)))
    else {
        return None;
    };
    shown.army = army(&town.garrison, creatures);
    let listed = KingdomTown {
        faction: u8::try_from(town.faction).unwrap_or(u8::MAX),
        fort: town.fort > 0,
        built: town.built_today,
    };
    let owner = usize::from(town.owner.unwrap_or(view.adventure.viewer));
    Some(TownFacts {
        quick: QuickView {
            status: shown,
            picture: frames.frame(listed).saturating_sub(status.town_list),
            owner: view.players.get(owner).map_or(0, |p| p.colour),
        },
        level: town.garrison.level,
    })
}

/// The popup's facts of the map garrison `garrison`, its background in `colours`
/// ([`GarrisonFacts::colours`]).
#[must_use]
pub fn garrison(
    garrison: &MapGarrison,
    creatures: &Creatures,
    colours: Option<u8>,
) -> GarrisonFacts {
    GarrisonFacts {
        army: army(&garrison.garrison, creatures),
        level: garrison.garrison.level,
        colours,
    }
}

/// The kinds of guards the engine told, by the original's creature numbers, each with the first
/// count of its size word.
#[must_use]
pub fn kinds(guards: &[GuardKind], creatures: &Creatures) -> Vec<(u32, u32)> {
    let kind = |k: &GuardKind| {
        let number = u32::from(creatures.number(k.creature));
        (number, super::first_count_of(k.count_word))
    };
    guards.iter().map(kind).collect()
}

/// The hint of the hint tile `tile` lying at `at` as `view` tells it now: the mouse-over `hover`
/// with the tile's object's facts read again (`super::hover`'s table of that object alone), the
/// viewer's selected hero the one of type `selected`; `hover`'s own where the view shows no such
/// object.
#[must_use]
pub fn hint(
    view: &GameObservation,
    (rules, creatures, picks): (&GameRuleset, &Creatures, Option<u64>),
    (art, hover): (&MapArt, &Hover),
    (tile, at): (&Tile, [i32; 3]),
    selected: Option<u8>,
) -> Hint {
    let fresh = || {
        let object = tile.object?;
        let anchor = art.objects.get(object)?.anchor;
        let told = (view.adventure.objects.iter()).filter(|o| is(o.anchor, anchor));
        // Of the objects on one anchor the one entered from the tile.
        let entered = |o: &&Object| {
            let column = u8::try_from(i32::from(o.anchor.x) - at[0]);
            let row = u8::try_from(i32::from(o.anchor.y) - at[1]);
            let mask = TileMask::from_bits(o.visitable.0);
            (column.ok().zip(row.ok())).is_some_and(|(column, row)| mask.contains(column, row))
        };
        let shown = told.clone().find(entered).or_else(|| told.clone().next())?;
        let count = art.objects.len();
        let views = (0..count).map(|i| (i == object).then_some(shown)).collect();
        let class = (tile.class, tile.subclass);
        let classes = (0..count).map(|i| if i == object { class } else { (0, 0) });
        let sight = facts::Sight {
            creatures,
            views,
            classes: classes.collect(),
            selected: Some(selected.map(u16::from)),
        };
        let table = Value::Table(facts::table(view, picks, art, rules, &sight));
        let heroes = view.adventure.heroes.len();
        let owner = shown.owner.and_then(|o| view.players.get(usize::from(o)));
        let own = (object, owner.map(|p| p.colour));
        Facts::read(&table, count, heroes, art.size, art.levels)
            .map(|told| hover.with_facts(told, own))
    };
    fresh().map_or_else(|| hover.hint_of(tile), |fresh| fresh.hint_of(tile))
}

/// `hint` with the seer the engine told of its hut (`TileGlance::seer`): one the viewer visited
/// whose quest is done, or that never held one, is in no quest log, and keeps its seer's name.
#[must_use]
pub fn met(hint: Hint, seer: Option<u8>) -> Hint {
    match (hint, seer) {
        (Hint::Object(SEER), Some(_)) => Hint::Quest {
            class: SEER,
            seer,
            quest: None,
        },
        (hint, _) => hint,
    }
}
