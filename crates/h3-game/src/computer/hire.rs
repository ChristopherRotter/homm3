//! The hires (E31 T3d; survey §3.2): the middle's hire of the day after its builds
//! (`ai_hero_hire_choice` 0x431360, [`choice`], CPU-TWN-012), the town and the bar of
//! `ai_hero_hire` 0x431800 (CPU-TWN-013) and the prospects of a hire in a town
//! (`ai_town_hero_prospects` 0x431BD0, [`prospects`], CPU-TWN-014). The original plays the
//! prospects out on the real hero, treasury and town and undoes them; the port computes them on
//! its own copies (ADR-0030 point 4): the hero's army plan on copies of its army and the town's
//! shown army (`super::armies::Plan::prospect`), the treasury less the price and the purchases as
//! the values' overlay (`super::artifacts::Valued::paying`), the hero put on the town's entrance as
//! a [`HeroOnMap`] the map does not hold. The hire itself is the human's: the Tavern's build when
//! the town has none, then the town's hire (`TownCommand::Build`, `TownCommand::Hire`), an errand
//! of the frame ([`Hire`], CPU-TRN-006).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_adventure::search::marks::REACHED;
use h3_adventure::{HERO_FACING, HeroOnMap, Pos, SearchFog, SearchMode, SearchNode};
use h3_content::ResourceId;
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactInstance, HeroDetails};
use h3_kernel::arith::SignedX87;
use h3_towns::BuildingId;

use super::armies::{self, Army, Plan, creature_costs, weighted_cost};
use super::artifacts::{self, Valued};
use super::build;
use super::errand::{Ctx, Step};
use super::fight::Fighter;
use super::memory::{Plans, Reader, Turn};
use super::objects::{self, At};
use super::plan::{Danger, Planner, place};
use super::spells;
use super::towns;
use super::trades;
use super::turn::{primary_sum_of, towns_of};
use crate::{GameRuleset, GameState};

#[cfg(test)]
pub(super) mod tests;

/// The heroes on the map with which the computer hires none (0x431390: 8).
const MOST_ON_MAP: usize = 8;

/// The heroes a computer player hires up to, by difficulty (`ai_hero_limits` 0x660518).
const HERO_LIMITS: [usize; 5] = [2, 3, 4, 5, 6];

/// The heroes all living computer players together hire up to, by difficulty, once the player
/// has one (`ai_computer_hero_limits` 0x66052C).
const COMPUTER_LIMITS: [usize; 5] = [8, 11, 14, 17, 20];

/// The original's building id of the Tavern (5).
const TAVERN: u8 = 5;

/// The prospects' search budget (0x431DFB: 0x7FFF).
const PROSPECT_BUDGET: i32 = 0x7FFF;

/// What a hire reads: the game, the player, its turn (the record with its weights, the points
/// overlay) and its heroes' kept plans (their claims in the prospects' candidates).
pub(super) struct Hiring<'h> {
    pub(super) state: &'h GameState,
    pub(super) rules: &'h GameRuleset,
    pub(super) player: PlayerId,
    pub(super) turn: &'h Turn,
    pub(super) plans: &'h Plans,
    /// The variant's fog of the prospects' searches ([`Planner::fog`]).
    pub(super) fog: SearchFog,
}

/// A tavern offer (player +0x28, +0x2C): its slot, its hero's record and details and what it
/// takes onto the map.
struct Offered<'s> {
    slot: u8,
    hero: HeroId,
    details: &'s HeroDetails,
    away: (&'s [ArmyStack], h3_content::Formation, bool, (u32, u32)),
}

impl Hiring<'_> {
    /// The towns' gold (the original's resource 6, +0xB4).
    fn gold(&self) -> Option<ResourceId> {
        self.rules.towns().params().map(|params| params.gold)
    }

    /// The player's stock of gold.
    fn stock(&self) -> i32 {
        let treasury = trades::treasury(self.state, self.player);
        self.gold()
            .and_then(|g| treasury.get(g.index()).copied())
            .unwrap_or(0)
    }

    /// The gold weight (the record's weights' copy at player +0x158).
    fn gold_weight(&self, weights: &[SignedX87]) -> SignedX87 {
        self.gold()
            .and_then(|g| weights.get(g.index()).copied())
            .unwrap_or(SignedX87::ZERO)
    }

    /// The player's heroes on the map (player +0x1: its list, the garrison heroes left out by
    /// `town_visitor_to_garrison` 0x4B9FC0).
    fn on_map(&self, player: PlayerId) -> usize {
        let heroes = self.state.adventure().heroes().iter();
        heroes.filter(|hero| hero.owner == player).count()
    }

    /// The offer in the player's tavern `slot` (0 or 1), if it holds one.
    fn offered(&self, slot: u8) -> Option<Offered<'_>> {
        let state = self.state;
        let ty = state
            .player_tavern(self.player)
            .and_then(|tavern| tavern.slots[usize::from(slot)]);
        ty.and_then(|ty| {
            let hero = state.hero_record(ty);
            let details = hero.and_then(|hero| state.hero(hero));
            hero.zip(details)
                .zip(state.away_hero(ty))
                .map(|((hero, details), away)| Offered {
                    slot,
                    hero,
                    details,
                    away,
                })
        })
    }
}

/// The hero's price (`hero_price` 0x67814C: 2 500): the town part's hire price in gold.
pub(super) fn price(rules: &GameRuleset) -> i32 {
    let params = rules.towns().params();
    let gold = params.map_or(0, |p| {
        let paid = p.hire_price.iter().filter(|&&(r, _)| r == p.gold);
        paid.map(|&(_, amount)| amount).sum::<u32>()
    });
    i32::try_from(gold).unwrap_or(i32::MAX)
}

/// What an offer's artifacts are worth to the player (`ai_hero_hire_choice` 0x431360 at 0x43143B
/// to 0x4315A0; `ai_hero_hire` 0x431800 to 0x43191A): its carried artifacts, then its worn ones,
/// each its value to the player (`ai_artifact_value_to_player` 0x433AA0,
/// [`artifacts::value_to_player`]: at least 10; the choice's loop inlines it) as the artifact
/// alone (the subtype −1 pushed: a scroll without its spell), summed in 32 bits; an empty
/// position 0.
fn carried_worth(heroes: &[Valued<'_>], details: &HeroDetails) -> i32 {
    let items = details.backpack.iter().chain(details.worn.iter().flatten());
    items.fold(0_i32, |sum, item| {
        let alone = ArtifactInstance::from(item.artifact);
        sum.wrapping_add(artifacts::value_to_player(heroes, alone))
    })
}

/// The hire of the day (`ai_hero_hire_choice` 0x431360; survey §3.2; CPU-TWN-012), the middle's
/// after its builds: none with eight heroes on the map, with less gold than the price, with as
/// many heroes as [`HERO_LIMITS`] allows at the game's difficulty or, once the player has one,
/// while the living computer players' heroes on the map (the players not human, the player
/// among them) reach [`COMPUTER_LIMITS`]. Each tavern offer is worth its artifacts
/// ([`carried_worth`] to the player's heroes on the map); the first is taken unless the second
/// is worth more, on equal worth the larger primary sum (`hero_primary_sum` 0x4E5960, the first
/// on ties). With no second offer the original compares the first's worth with a stale slot that
/// holds the player record's address (0x431745), so it hires neither (survey §5.5 #25, a slip
/// behind AI-QUIRK-1: without the flag it takes the first); with no first it takes the second.
/// Then the chosen hero's town and bar ([`hire_of`], CPU-TWN-013).
// rule: CPU-TWN-012
pub(super) fn choice(hiring: &Hiring<'_>) -> Option<Hire> {
    let (state, rules, player) = (hiring.state, hiring.rules, hiring.player);
    let difficulty = usize::from(state.adventure().difficulty()).min(HERO_LIMITS.len() - 1);
    let mine = hiring.on_map(player);
    if mine >= MOST_ON_MAP || hiring.stock() < price(rules) || mine >= HERO_LIMITS[difficulty] {
        return None;
    }
    let computers = (0..=u8::MAX)
        .take(state.players())
        .map(PlayerId::new)
        .filter(|&p| state.defeated(p).is_none() && state.human(p) == Some(false))
        .map(|p| hiring.on_map(p))
        .sum::<usize>();
    if mine > 0 && computers >= COMPUTER_LIMITS[difficulty] {
        return None;
    }
    let record = &hiring.turn.record;
    let weights = record.weights(rules);
    let heroes = artifacts::players_heroes(state, rules, (record, &weights), (player, &[]));
    let worth = |offer: &Offered<'_>| carried_worth(&heroes, offer.details);
    let chosen = match (hiring.offered(0), hiring.offered(1)) {
        (None, second) => second,
        (Some(first), None) => (!super::slips(rules)).then_some(first),
        (Some(first), Some(second)) => {
            let (one, two) = (worth(&first), worth(&second));
            let sum = |offer: &Offered<'_>| primary_sum_of(offer.details, rules.core());
            let takes_second = two > one || (two == one && sum(&second) > sum(&first));
            Some(if takes_second { second } else { first })
        }
    };
    chosen.and_then(|offer| hire_of(hiring, &offer, worth(&offer)))
}

/// The town and the bar of a hire (`ai_hero_hire` 0x431800; survey §3.2; CPU-TWN-013) of the
/// offer `offer` worth `worth` (its artifacts, [`carried_worth`]): its worth V is that plus its
/// army's cost, per stack in slot order and per resource the running total plus the cost times
/// the weight times the count, in double precision, truncated at each step; the bar T the heroes
/// on the map times the gold weight times the price, truncated; T above V with less gold than
/// the heroes times the price: none. Each of the player's towns in order with no visitor (+0x10)
/// scores V, less the Tavern's weighted cost (`ai_weighted_cost` 0x526CC0, at the town's own
/// cost, `build::cost_of`) when it has never built one (then the hall must offer it, its day's
/// mark clear, and the treasury pay it: `town_can_buy` 0x5C0D20, `current_player_can_pay_building`
/// 0x461130), plus the hero's [`prospects`] there; the best above T, the first on ties. None: no
/// hire. Else the errand of the Tavern's build when it has none, then the hire ([`Hire`]).
// rule: CPU-TWN-013
fn hire_of(hiring: &Hiring<'_>, offer: &Offered<'_>, worth: i32) -> Option<Hire> {
    let (state, rules, player) = (hiring.state, hiring.rules, hiring.player);
    let (core, part) = (rules.core(), rules.towns());
    let weights = hiring.turn.record.weights(rules);
    let army = offer.away.0.iter().fold(worth, |total, stack| {
        let count = SignedX87::int(stack.count.into());
        let costs = creature_costs(rules, stack.creature);
        costs
            .iter()
            .zip(&weights)
            .fold(total, |total, (&cost, &weight)| {
                SignedX87::int(cost.into())
                    .times(weight)
                    .times(count)
                    .plus(SignedX87::int(total.into()))
                    .ftol()
            })
    });
    let heroes = i32::try_from(hiring.on_map(player)).unwrap_or(i32::MAX);
    let bar = SignedX87::int(heroes.into())
        .times(hiring.gold_weight(&weights))
        .times(SignedX87::int(price(rules).into()))
        .ftol();
    if bar > army && hiring.stock() < heroes.wrapping_mul(price(rules)) {
        return None;
    }
    let adventure = state.adventure();
    let mut best: Option<(i32, TownId, Option<BuildingId>)> = None;
    let towns = towns_of(state, player)
        .filter(|&town| adventure.town_visitor(town).is_none())
        .filter_map(|id| state.towns().get(id).map(|t| (id, t)));
    for (id, town) in towns {
        let record = part.town(town.faction());
        let tavern = record.and_then(|r| r.building_by_original_id(TAVERN));
        let built = tavern.is_some_and(|b| town.built().contains(b));
        let mut score = army;
        let mut missing = None;
        if !built {
            let offer = state.town_offer(rules, player, id);
            let open = |b: BuildingId| {
                offer
                    .as_ref()
                    .is_some_and(|o| o.buildable.contains(b) && o.payable.contains(b))
                    && !hiring.turn.marks.kept.contains(&id)
            };
            let Some((building, def)) = tavern
                .filter(|&b| open(b))
                .zip(tavern.and_then(|b| record.and_then(|r| r.building(b))))
            else {
                continue;
            };
            let cost = build::cost_of((core, part), town.faction(), def);
            score = score.wrapping_sub(weighted_cost(&weights, &cost));
            missing = Some(building);
        }
        score = score.wrapping_add(prospects(hiring, offer, id));
        if score > best.map_or(bar, |(most, ..)| most) {
            best = Some((score, id, missing));
        }
    }
    best.map(|(_, town, tavern)| Hire {
        town,
        tavern,
        slot: Some(offer.slot),
    })
}

/// What a hero hired in `town` could do there (`ai_town_hero_prospects` 0x431BD0; survey §3.2;
/// CPU-TWN-014), played on the policy's copies (ADR-0030 point 4): the hero the player's, the
/// price taken from the gold; its army plan on the town's recruits (`towns::recruits`, the
/// original's 0x42D1B0) with the town's shown army as the spare, its Alliance's flag (its own
/// Angelic Alliance or a hero of the player's), its own morale and its primary sum
/// ([`Plan::prospect`]: the exchange, the formation and the run on the treasury without trades);
/// the hero put on the town's entrance with that army and its points, and its candidates listed
/// from there (`ai_hero_candidates` 0x42EDD0 with the budget 0x7FFF, the cost 10 000, the mode
/// flag clear and no turn's flag; no danger, no boat marks; inside the patrol an offer beaten
/// before keeps from the map, GAM-HER-007), the values reading the treasury the run left
/// (`Valued::paying`). Over the candidates in order: on an own hero's tile its value
/// becomes that node's key; else a candidate whose node's key is at least 0, or whose path met no
/// guard, adds its value to S; behind a guard (key below 0) its value is added to the guard's
/// node's key, the guard taken once (its node's reached flag cleared). Each guard taken whose key
/// ends above 0 adds it to S. Then n = 1 plus the player's heroes on the map on the town's level
/// whose node the search reached (a guard taken counts as not reached), M the best of 0 and their
/// node's keys (plus the key of their path's guard when below 0); the prospects are (S + M) / n,
/// an integer division toward zero.
///
/// The original reads a path's absent guard as the tile (−1, −1, −1) (the start's packed −1,
/// 0x56B8CA; its test 0x431F19 takes only a column of 255 to 511 as none): a read and a write
/// before the pathfinder's nodes (survey §5.5 #83, an exploit-fix); the port counts such a
/// candidate whole and adds no guard's key to such a hero.
// rule: CPU-TWN-014
fn prospects(hiring: &Hiring<'_>, offer: &Offered<'_>, town: TownId) -> i32 {
    let (state, rules, player) = (hiring.state, hiring.rules, hiring.player);
    let adventure = state.adventure();
    let turn = hiring.turn;
    let weights = turn.record.weights(rules);
    let (army, formation, tactics, (movement, max_movement)) = offer.away;
    let entrance = adventure
        .map()
        .town_entrance(town)
        .unwrap_or(Pos::new(0, 0, 0));
    let mut hero = HeroOnMap {
        id: offer.hero,
        owner: player,
        pos: entrance,
        army: army.to_vec(),
        formation,
        tactics,
        movement,
        boat: None,
        max_movement,
        listed: u32::MAX,
        facing: HERO_FACING,
    };
    let fighter = Fighter {
        on_map: &hero,
        details: offer.details,
    };
    let alliance = offer
        .details
        .worn
        .iter()
        .flatten()
        .any(|item| item.artifact == armies::ANGELIC_ALLIANCE)
        || towns::wears_alliance(state, player);
    let factions = armies::alliance_factions(rules);
    let join = armies::joined(&factions, alliance);
    let morale = towns::morale(state, rules, fighter);
    let advantage = i16::try_from(primary_sum_of(offer.details, rules.core())).unwrap_or(i16::MAX);
    let gold = hiring.gold().map_or(usize::MAX, ResourceId::index);
    let mut treasury = trades::treasury(state, player);
    treasury
        .get_mut(gold)
        .into_iter()
        .for_each(|stock| *stock = stock.wrapping_sub(price(rules)));
    let mut plan = Plan::new(rules, &weights, towns::recruits(state, rules, town));
    let shown = adventure.upper_bar(town);
    let (led, left): (Army, Vec<i32>) =
        plan.prospect((army, shown), treasury, (join, morale, advantage));
    hero.army = led.to_stacks();
    let fighter = Fighter {
        on_map: &hero,
        details: offer.details,
    };
    let caster = spells::record(state, rules, fighter);
    let valued =
        Valued::with(state, rules, (&turn.record, &weights), (fighter, caster)).paying(left);
    let danger = Danger::default();
    let planner = Planner {
        mode: SearchMode::Replan,
        spent: &turn.spent,
        kept: &turn.marks.kept,
        fixed_cost: true,
        fog: hiring.fog,
        ..Planner::new((state, rules), &valued, (&turn.record, &danger, false))
    };
    let asking = planner.asking(None);
    let search = planner.placed_search(PROSPECT_BUDGET, asking);
    let (_, candidates) = planner.candidates(&search, hiring.plans, asking);
    let listed: Vec<(Pos, i32, bool)> = candidates
        .iter()
        .filter_map(|candidate| candidate.pos.map(|pos| (pos, candidate.value)))
        .map(|(pos, value)| (pos, value, own_hero_at(state, rules, (player, pos))))
        .collect();
    let colleagues = adventure.heroes().iter().filter(|h| h.owner == player);
    let level = colleagues
        .map(|h| h.pos)
        .filter(|p| p.level == entrance.level);
    tally(&listed, |pos| place(&search, pos), level)
}

/// Whether `player`'s own hero stands at `pos` (the map item's class 34 with its entrance bit,
/// the hero's owner the town's, 0x431EC2 to 0x431EF9).
fn own_hero_at(state: &GameState, rules: &GameRuleset, (player, pos): (PlayerId, Pos)) -> bool {
    let at = objects::at(state, rules, pos);
    matches!(at, Some(At::Hero(other)) if other.owner == player)
}

/// The prospects' tally (`ai_town_hero_prospects` 0x431BD0 at 0x431E31 to 0x4321CC; CPU-TWN-014)
/// of the `candidates` in order (each its tile, its value and whether an own hero stands there),
/// `node` a tile's place node of the search, `heroes` the tiles of the player's heroes on the
/// town's level: see [`prospects`].
fn tally(
    candidates: &[(Pos, i32, bool)],
    node: impl Fn(Pos) -> SearchNode,
    heroes: impl Iterator<Item = Pos>,
) -> i32 {
    let mut keys: BTreeMap<Pos, i32> = BTreeMap::new();
    let mut taken: Vec<Pos> = Vec::new();
    let key = |keys: &BTreeMap<Pos, i32>, pos: Pos| {
        keys.get(&pos).copied().unwrap_or_else(|| node(pos).key)
    };
    let mut sum = 0_i32;
    for &(pos, value, own) in candidates {
        if own {
            keys.insert(pos, value);
            continue;
        }
        match node(pos).guard.filter(|_| key(&keys, pos) < 0) {
            None => sum = sum.wrapping_add(value),
            Some(guard) => {
                if node(guard).marks & REACHED != 0 && !taken.contains(&guard) {
                    taken.push(guard);
                }
                let raised = key(&keys, guard).wrapping_add(value);
                keys.insert(guard, raised);
            }
        }
    }
    for &guard in &taken {
        sum = sum.wrapping_add(key(&keys, guard).max(0));
    }
    let (mut n, mut most) = (1_i32, 0_i32);
    for at in heroes {
        let hero = node(at);
        if hero.marks & REACHED == 0 || taken.contains(&at) {
            continue;
        }
        n += 1;
        let behind = hero.guard.map_or(0, |g| key(&keys, g).min(0));
        most = most.max(key(&keys, at).wrapping_add(behind));
    }
    sum.wrapping_add(most) / n
}

/// A hire in progress (`ai_hero_hire` 0x431800 from 0x431B08; CPU-TWN-013), an errand of the
/// frame (CPU-TRN-006): the Tavern to build first when the town has none, then the tavern slot to
/// hire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Hire {
    town: TownId,
    tavern: Option<BuildingId>,
    slot: Option<u8>,
}

impl Hire {
    /// The hire's next batch (CPU-TWN-013; `Errand::resume` gives it), false at its end: the
    /// Tavern's build (`town_buy` 0x5BF3C0 with 5: its tests passed at the choice and nothing
    /// since changed them, so the engine takes it); then the gold's test again (0x431B5A: less
    /// than the price, no hire) and the hire (`town_tavern_hire` 0x5C12E0, `TownCommand::Hire`).
    // rule: CPU-TWN-013
    pub(super) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        if let Some(tavern) = self.tavern.take() {
            queue.push(Step::Build(self.town, tavern));
            return true;
        }
        let Some(slot) = self.slot.take() else {
            return false;
        };
        let gold = ctx.rules.towns().params().map(|p| p.gold);
        let treasury = trades::treasury(ctx.state, ctx.player);
        let stock = gold.and_then(|g| treasury.get(g.index()).copied());
        let paid = stock.is_some_and(|stock| stock >= price(ctx.rules));
        queue.extend(paid.then_some(Step::Hire(self.town, slot)));
        true
    }

    /// The hire as the encoding writes it: the town (u16), the Tavern to build (0 none, else 1
    /// and the building u8), then the slot (0 hired already, else 1 and the slot u8).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.town.raw().to_le_bytes());
        out.push(u8::from(self.tavern.is_some()));
        self.tavern.iter().for_each(|b| out.push(b.raw()));
        out.push(u8::from(self.slot.is_some()));
        self.slot.iter().for_each(|&slot| out.push(slot));
    }

    /// The hire [`Self::encode`] wrote, if the bytes are one's (a building past a record's most,
    /// a slot past the two refused).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let town = TownId::new(u16::from_le_bytes(reader.take()?));
        let tavern = if reader.flag()? {
            let [raw] = reader.take()?;
            Some(BuildingId::from_index(raw.into())?)
        } else {
            None
        };
        let slot = if reader.flag()? {
            let [slot] = reader.take()?;
            Some((slot < 2).then_some(slot)?)
        } else {
            None
        };
        Some(Self { town, tavern, slot })
    }
}
