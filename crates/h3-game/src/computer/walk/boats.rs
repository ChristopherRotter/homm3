//! The walk's boats (E31 T2j; survey §1.3 step 5, §1.10): the turn's boat marks (`ai_hero_turn`
//! 0x5261F0 at 0x5263B6..0x52655A, cleared after the walk at 0x526583..0x52667D) and their price
//! for the search (`ai_boat_purchase_cost` 0x431160; CPU-WLK-007); the step onto a boat node,
//! Summon Boat or the purchase (`ai_hero_step` 0x42FC50 at 0x42FCFD..0x42FD86, `ai_boat_create`
//! 0x430F80; CPU-WLK-006).

use alloc::vec::Vec;

use h3_adventure::{AdventureCommand, AdventureSpell, HeroOnMap, ObjectKind, Pos};
use h3_content::ResourceId;
use h3_contracts::{PlayerId, TownId};
use h3_towns::{BuildingId, TownCommand};

use super::super::fight::Fighter;
use super::super::objects::{WOOD, resources_value};
use super::super::plan::{raise_at, spell_of, summons};
use super::super::towns::{Asked, ever_built};
use super::super::turn::towns_of;
use super::{Ctx, Next, Phase, Walk};
use crate::{GameCommand, GameRuleset, GameState};

/// The wood and gold a boat takes (0x5263C2, 0x5263CE, 0x4310F1, 0x4310FA, 0x431134: 10 and
/// 1 000).
const BOAT_WOOD: i32 = 10;
const BOAT_GOLD: i32 = 1000;

/// The purchase's price for a tile no town or Shipyard of the player's builds at (0x4312EB:
/// −200 000).
const NO_PURCHASE: i32 = -200_000;

/// The towns' gold (the original's resource 6).
fn gold(rules: &GameRuleset) -> Option<ResourceId> {
    rules.towns().params().map(|params| params.gold)
}

/// `player`'s treasury as the original's `i32` per resource, 0 past it.
fn treasury(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<i32> {
    let held = state.treasury(player).unwrap_or_default();
    (0..rules.core().resources().len())
        .map(|r| i32::from_ne_bytes(held.get(r).copied().unwrap_or(0).to_ne_bytes()))
        .collect()
}

/// Whether `treasury` holds a boat's 10 wood and 1 000 gold.
fn holds_a_boat(rules: &GameRuleset, treasury: &[i32]) -> bool {
    let of = |r: Option<ResourceId>| r.and_then(|r| treasury.get(r.index())).copied();
    of(Some(WOOD)).unwrap_or(0) >= BOAT_WOOD && of(gold(rules)).unwrap_or(0) >= BOAT_GOLD
}

/// A boat's 10 wood and 1 000 gold, by resource.
fn boat_cost(rules: &GameRuleset) -> Cost {
    let mut cost = alloc::vec![(WOOD, BOAT_WOOD)];
    cost.extend(gold(rules).map(|gold| (gold, BOAT_GOLD)));
    cost
}

/// `cost` with each resource once, its amounts summed (the original's seven `i32`s).
fn summed(cost: Cost) -> Cost {
    let mut merged: Cost = Vec::new();
    for (resource, amount) in cost {
        match merged.iter_mut().find(|(r, _)| *r == resource) {
            Some((_, total)) => *total = total.wrapping_add(amount),
            None => merged.push((resource, amount)),
        }
    }
    merged
}

/// A cost by resource, as the original's `i32`s.
type Cost = Vec<(ResourceId, i32)>;

/// `town`'s Shipyard (building 6: the town's record's building of role `shipyard`) with its cost,
/// and whether the town has ever built it (town +0x158 against `building_bits` 0x66CDC8).
fn shipyard(
    state: &GameState,
    rules: &GameRuleset,
    town: TownId,
) -> Option<(BuildingId, Cost, bool)> {
    let record = state.towns().get(town);
    let part = record.and_then(|record| rules.towns().town(record.faction()));
    let found = part.and_then(|part| {
        let mut buildings = part.buildings.iter().enumerate();
        buildings.find(|(_, b)| b.roles.shipyard)
    });
    found.zip(record).and_then(|((at, building), record)| {
        let cost = building
            .cost
            .iter()
            .map(|&(r, n)| (r, i32::from_ne_bytes(n.to_ne_bytes())))
            .collect();
        let built = ever_built(part, record, |roles| roles.shipyard);
        BuildingId::from_index(at).map(|id| (id, cost, built))
    })
}

/// The first of `player`'s towns whose boat spot is `pos` (its +8, +9, +7; `TownId` order) and
/// that `takes` holds of.
fn town_at(
    state: &GameState,
    player: PlayerId,
    pos: Pos,
    mut takes: impl FnMut(TownId) -> bool,
) -> Option<TownId> {
    towns_of(state, player)
        .find(|&town| state.adventure().map().town_boat_spot(town) == Some(pos) && takes(town))
}

/// Whether `town` of `player`'s, with `held` in its treasury, makes its boats (CPU-WLK-007): its
/// Shipyard ever built (`town_has_building` 0x4305A0 with the flag) or one it can buy now
/// (`town_can_buy` 0x5C0D20: the hall's offer, `GameState::town_offer`) with its cost plus 10
/// wood and 1 000 gold in each resource.
fn makes_boats(
    state: &GameState,
    rules: &GameRuleset,
    (player, town): (PlayerId, TownId),
    held: &[i32],
) -> bool {
    let yard = shipyard(state, rules, town);
    yard.is_some_and(|(id, cost, built)| {
        let offered = || {
            let offer = state.town_offer(rules, player, town);
            offer.is_some_and(|offer| offer.buildable.contains(id))
        };
        let afford = || {
            let mut need = alloc::vec![0_i32; held.len()];
            for &(r, n) in cost.iter().chain(&boat_cost(rules)) {
                need.get_mut(r.index()).into_iter().for_each(|m| *m += n);
            }
            held.iter().zip(&need).all(|(held, need)| held >= need)
        };
        built || (offered() && afford())
    })
}

/// `player`'s map Shipyards (player +0x8C), in object order: each one's type, anchor and boat
/// tile.
fn shipyards<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    player: PlayerId,
) -> impl Iterator<Item = (h3_adventure::ObjectTypeId, Pos, Pos)> + use<'a> {
    let adventure = state.adventure();
    let map = adventure.map();
    map.ownables()
        .iter()
        .filter(move |&&index| adventure.owner(index) == Some(player))
        .filter_map(move |&index| {
            let object = map.objects().get(index);
            let typed = object.and_then(|object| object.object_type.zip(Some(object)));
            typed.and_then(|(ty, object)| {
                let kind = rules.adventure().object_type(ty).map(|t| &t.kind);
                let yard = matches!(kind, Some(ObjectKind::Shipyard { .. }));
                let tile = object.resolved.boat_tile().filter(|_| yard);
                tile.map(|tile| (ty, object.anchor, tile))
            })
        })
}

/// The turn's boat marks of `player`'s hero's turn (`ai_hero_turn` 0x5261F0 at
/// 0x5263B6..0x52655A; CPU-WLK-007), with at least 10 wood and 1 000 gold: each of its towns'
/// boat spots (`TownId` order) whose town makes boats ([`makes_boats`]); then each of its map
/// Shipyards' boat tiles, without a test (0x526545). The search reads them
/// (`SearchAsks::boat_mark`); they are dropped once the walk is over (0x526583..0x52667D).
// rule: CPU-WLK-007
pub(in super::super) fn marks(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Vec<Pos> {
    let held = treasury(state, rules, player);
    if !holds_a_boat(rules, &held) {
        return Vec::new();
    }
    let towns = towns_of(state, player).filter_map(|town| {
        let spot = state.adventure().map().town_boat_spot(town)?;
        makes_boats(state, rules, (player, town), &held).then_some(spot)
    });
    let mut marks: Vec<Pos> = towns.collect();
    marks.extend(shipyards(state, rules, player).map(|(_, _, tile)| tile));
    marks
}

/// The change of a boat node's key at the marked tile `pos` for the asked hero's player
/// (`ai_boat_purchase_cost` 0x431160, read whole at T1a3d1 and blind-confirmed at T2j;
/// CPU-WLK-007): the first of its towns whose boat spot is `pos` (no fall-back to the map list):
/// 10 wood and 1 000 gold, plus the Shipyard's cost when the town has never built it, with no
/// test of whether it can be built (no build rule, no day's mark, no town type, no treasury:
/// 0x4312F7..0x431315, survey §5.5 #34, a slip behind AI-QUIRK-1; without it the first such town
/// that makes boats, [`makes_boats`], the marks' test, the user's, AI-Q57); else one of its map
/// Shipyards whose boat tile is `pos`: 10 wood and 1 000 gold; minus the cost's value to the
/// player (`ai_resources_value` 0x526C70, `objects::resources_value`); neither −200 000.
// rule: CPU-WLK-007
pub(in super::super) fn purchase(asked: Asked<'_, '_>, pos: Pos) -> i32 {
    let (state, rules) = (asked.hero.state, asked.hero.rules);
    let player = asked.hero.hero.on_map.owner;
    let slips = super::super::slips(rules);
    let held = if slips {
        Vec::new()
    } else {
        treasury(state, rules, player)
    };
    let takes = |town| slips || makes_boats(state, rules, (player, town), &held);
    let cost = match town_at(state, player, pos, takes) {
        Some(town) => {
            let mut cost = boat_cost(rules);
            let unbuilt = shipyard(state, rules, town).filter(|&(_, _, built)| !built);
            cost.extend(unbuilt.into_iter().flat_map(|(_, cost, _)| cost));
            Some(cost)
        }
        None => shipyards(state, rules, player)
            .any(|(_, _, tile)| tile == pos)
            .then(|| boat_cost(rules)),
    };
    cost.map_or(NO_PURCHASE, |cost| {
        resources_value(asked, &summed(cost)).wrapping_neg()
    })
}

/// The step onto a boat node from land (`ai_hero_step` 0x42FC50 at 0x42FCFD..0x42FD86;
/// CPU-WLK-006), at `pos`: a hero whose Summon Boat would bring a boat
/// (`hero_summon_boat_possible` 0x4E5550, `plan::summons`) casts it on the walk's first step only
/// (`adventure_spell` 0x41C490 with 0: the engine's `Cast`, which a refusal turns into the points
/// 0 so that the hero does not plan the same again) and the walk ends either way; else on a
/// marked tile the boat bought ([`create`]) and the step goes on, one command a call (a purchase
/// that fails, as the original's step onto plain water then refused: the points 0, the walk's
/// end); else that step refused alike.
// rule: CPU-WLK-006
pub(super) fn step(ctx: &mut Ctx<'_>, walk: &mut Walk, hero: &HeroOnMap, pos: Pos) -> Next {
    let (state, rules) = (ctx.state, ctx.rules);
    let summon = state.hero(hero.id).is_some_and(|details| {
        let fighter = Fighter {
            on_map: hero,
            details,
        };
        let spell = spell_of(rules, AdventureSpell::SummonBoat);
        summons(
            state,
            rules,
            fighter,
            (spell, raise_at(state, rules, hero.pos)),
        )
    });
    if summon {
        if !walk.first {
            return Next::End;
        }
        return ctx.cast(hero.id, AdventureSpell::SummonBoat).map_or_else(
            || {
                ctx.zero(hero.id);
                Next::End
            },
            |command| {
                walk.phase = Phase::Over;
                Next::Command(command)
            },
        );
    }
    let bought = walk
        .marks
        .contains(&pos)
        .then(|| create(ctx, pos))
        .flatten();
    bought.map_or_else(
        || {
            ctx.zero(hero.id);
            Next::End
        },
        Next::Command,
    )
}

/// A boat bought at the marked tile `pos` (`ai_boat_create` 0x430F80, read whole; CPU-WLK-006):
/// the player's first town whose boat spot it is (without AI-QUIRK-1 the first that makes boats,
/// [`makes_boats`], where [`purchase`] priced it: survey §5.5 #34's fixed side): its Shipyard
/// bought first when it has never built it (`town_buy` 0x5BF3C0: the engine's `Build`; its
/// failure the end); else the player's
/// map Shipyard whose boat tile it is; then, with 10 wood and 1 000 gold, the boat
/// (`create_boat` 0x4BB250 for the player, the wood and gold taken: the engine's `BuildBoat` of
/// the town or of the Shipyard). The next command, none when the purchase fails (one the engine
/// refuses too). No visit of the Shipyard.
fn create(ctx: &Ctx<'_>, pos: Pos) -> Option<GameCommand> {
    let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
    let held = treasury(state, rules, player);
    let slips = super::super::slips(rules);
    let takes = |town| slips || makes_boats(state, rules, (player, town), &held);
    let command = match town_at(state, player, pos, takes) {
        Some(town) => match shipyard(state, rules, town) {
            Some((building, _, false)) => GameCommand::Town(TownCommand::Build { town, building }),
            _ => GameCommand::Town(TownCommand::BuildBoat { town }),
        },
        None => {
            let (object_type, anchor, _) =
                shipyards(state, rules, player).find(|&(_, _, tile)| tile == pos)?;
            GameCommand::Adventure(AdventureCommand::BuildBoat {
                object_type,
                anchor,
            })
        }
    };
    let building = matches!(command, GameCommand::Town(TownCommand::Build { .. }));
    let paid = building || holds_a_boat(rules, &held);
    Some(command).filter(|command| paid && ctx.accepts(command))
}
