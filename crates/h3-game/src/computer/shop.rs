//! The computer's purchases at its visits (E31 T4b; survey `docs/rules/surveys/E31-computer-player.md`
//! §3.4, §3.5; ADR-0030 point 3): where a human gets a hire question and its dialog, a Hill Fort's,
//! a market's or a University's window, `visit_object` 0x4A84F0 calls the computer's routine,
//! which buys at once; the policy answers the human's question and window with the routine's
//! purchases, one command a call, each the routine's next computed on the state as it stands
//! ([`question`], [`answer`]):
//!
//! - a dwelling and a Refugee Camp (`ai_dwelling_visit` 0x527B00, `ai_refugee_camp_hire` 0x527E10;
//!   CPU-ANS-006): the army plan's run on the hero's army with no spare, bought through the hire
//!   dialog, its merges, trades and displaced stacks before the step that visits ([`ahead`],
//!   CPU-ARM-010: the engine takes none of them while the question or the dialog is open;
//!   `AI-STUB-38`: what that order leaves);
//! - a War Machine Factory (`ai_war_machine_factory_visit` 0x524FC0; CPU-ANS-007): the Ballista,
//!   the First Aid Tent and the Ammo Cart in that order, each when its value is above 0;
//! - a Hill Fort (`ai_hill_fort_visit` 0x527BB0; CPU-ANS-008): each stack with an upgrade whose
//!   price the treasury covers, in slot order, never weighed;
//! - a Black Market (`ai_black_market_visit` 0x5243F0, `ai_buy_stock_artifacts` 0x524400 at row 5;
//!   CPU-ANS-009): the stock's best net above 0 while the backpack has room, then the window left
//!   and the hero's artifacts arranged (`super::equip::received`, an errand: [`Arrange`]); a
//!   University on the map (`ai_university` 0x524ED0): its skills as the Conflux's
//!   (`super::visit::learned_of`); a Trading Post's, a Freelancer's Guild's, a map Tavern's and an
//!   Altar of Sacrifice's windows left at once (the computer's branches do nothing there).
//!
//! Nothing a routine skips becomes worth buying after a later purchase of the same visit (the
//! treasury only falls; a machine's value reads no other machine; an upgraded stack has no
//! upgrade left; the plan's next step is its best on the army and treasury its last purchase
//! left), so the routine's next purchase computed anew is the original's.

pub(super) mod ahead;
#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::{
    HillFortVisit, HireDialog, HireSource, HireTarget, MarketPlace, MarketVisit, ObjectKind,
    ObjectTypeId, Offer, Pos, Trader, UniversityVisit,
};
use h3_content::{ArtifactTypeId, CreatureTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId};

use super::answer::{class_of, with_asking};
use super::armies::{self, Plan};
use super::errand::Step;
use super::memory::{Plans, Reader};
use super::objects::{self, Class};
use super::start::Record;
use super::towns::Asked;
use super::visit::{self, Buyer};
use crate::{
    AltarAnswer, Answer, GameRuleset, GameState, HillFortAnswer, HireAnswer, MarketAnswer,
    TavernAnswer, UniversityAnswer,
};

/// The original's ids of the war machines' artifacts in the order the computer buys them at a War
/// Machine Factory: the Ballista (4, 0x524FCC), the First Aid Tent (6, 0x525037), the Ammo Cart
/// (5, 0x5250A5).
const MACHINES: [ArtifactTypeId; 3] = [
    ArtifactTypeId::from_raw(4),
    ArtifactTypeId::from_raw(6),
    ArtifactTypeId::from_raw(5),
];

/// The level of the creatures a dwelling gives its owner free (the plan's offer free when its
/// level, +4, is 0: the core's level 1; `ai_army_plan_init_dwelling` 0x42CB70).
const FREE_LEVEL: u8 = 1;

/// What a hire question or dialog sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shop {
    /// A dwelling's creatures.
    Dwelling,
    /// A Refugee Camp's creature.
    Camp,
    /// A War Machine Factory's machines.
    Factory,
}

/// What the object type `ty` sells through a hire question, none for any other.
fn shop(rules: &GameRuleset, ty: ObjectTypeId) -> Option<Shop> {
    match class_of(rules, ty) {
        Some(Class::Dwelling) => Some(Shop::Dwelling),
        Some(Class::RefugeeCamp) => Some(Shop::Camp),
        Some(Class::WarMachineFactory) => Some(Shop::Factory),
        _ => None,
    }
}

/// Whether the computer takes the hire question `offer` at the object at `index` (CPU-ANS-006,
/// -007): when the routine its visit runs buys something: at its own dwelling or a camp the
/// plan's first purchase ([`purchase`], the dwelling's first level free), at a factory a machine
/// of value above 0 ([`machine`]). Not at an ally's dwelling (the computer hires only at its own
/// or an unflagged one, `visit_dwelling` 0x4A2032; the visit flags an unflagged one first).
pub(super) fn question(asked: Asked<'_, '_>, offer: &Offer, index: Option<usize>) -> bool {
    let state = asked.state();
    let rules = asked.hero.rules;
    let dialog = index.map(|index| HireDialog {
        target: HireTarget::Hero(offer.hero),
        source: HireSource::Object {
            index,
            object_type: offer.object_type,
            anchor: offer.anchor,
        },
    });
    let stock = dialog
        .and_then(|dialog| state.hire_stock(rules, &dialog))
        .unwrap_or_default();
    let own = index.is_some_and(|i| state.adventure().owner(i) == Some(asked.player()));
    shop(rules, offer.object_type).is_some_and(|shop| match shop {
        Shop::Factory => machine(asked, offer.object_type).is_some(),
        Shop::Dwelling => own && purchase(asked, &offers(rules, &stock, true)).is_some(),
        Shop::Camp => purchase(asked, &offers(rules, &stock, false)).is_some(),
    })
}

/// The answer to `player`'s open hire dialog of a map object, Hill Fort, market, University, map
/// Tavern or Altar of Sacrifice (CPU-ANS-006 to -009) with its turn's `record` and the heroes'
/// kept plans; none for any other decision or a town's hire dialog (its errand's).
pub(super) fn answer(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (record, plans): (&Record, &Plans),
) -> Option<Answer> {
    if let Some(dialog) = state.hire_dialog(player) {
        return hire(state, rules, (record, plans), dialog).map(Answer::Hire);
    }
    if let Some(visit) = state.hill_fort(player) {
        return Some(Answer::HillFort(upgrade(state, rules, player, visit)));
    }
    if let Some(visit) = state.market(player) {
        let buyer = Buyer {
            state,
            rules,
            player,
            record,
        };
        return Some(Answer::Market(market(buyer, visit)));
    }
    if let Some(visit) = state.university(player) {
        let pick = with_asking(state, rules, (record, plans), visit.hero, |asking| {
            Some(skill(asking.asked, visit))
        });
        return pick.map(Answer::University);
    }
    if state.tavern(player).is_some() {
        // rule: CPU-ANS-009
        // The map Tavern's computer branch returns at once (0x4AA0E7): no hire.
        return Some(Answer::Tavern(TavernAnswer::Close));
    }
    // rule: CPU-ANS-009
    // The Altar's computer branch does nothing (visit_object's case 2, 0x4A8541).
    state
        .altar(player)
        .map(|_| Answer::Altar(AltarAnswer::Leave))
}

/// The hero and the object type of a map object's hire dialog, none for a town's.
fn object_hire(dialog: &HireDialog) -> Option<(HeroId, ObjectTypeId)> {
    match (dialog.target, dialog.source) {
        (HireTarget::Hero(hero), HireSource::Object { object_type, .. }) => {
            Some((hero, object_type))
        }
        _ => None,
    }
}

/// What the open hire `dialog` of a dwelling shows left in it, by the entrance its hero stands on
/// (CPU-TRN-007, `super::left`): its creatures' counts in the dwelling's order, a free one's
/// ([`free`]: those that joined at the question) 0; none for a camp, a factory or a town.
pub(super) fn left(
    state: &GameState,
    rules: &GameRuleset,
    dialog: &HireDialog,
) -> Option<(Pos, Vec<u32>)> {
    let hero = object_hire(dialog)
        .filter(|&(_, ty)| shop(rules, ty) == Some(Shop::Dwelling))
        .and_then(|(hero, _)| state.adventure().hero(hero));
    let left = |(creature, count)| if free(rules, creature) { 0 } else { count };
    hero.zip(state.hire_stock(rules, dialog))
        .map(|(hero, stock)| (hero.pos, stock.into_iter().map(left).collect()))
}

/// The next purchase in a map object's hire `dialog` (CPU-ANS-006, -007): a dwelling's or a
/// camp's plan's ([`purchase`]; a dwelling's free creatures not sold: those its question gave
/// joined, the rest found no room), where the engine sells it (`crate::hire_range`: the plan's
/// copy merged the hero's stacks of one creature, the game's army may have no room where the
/// preparation left it unmerged, `AI-STUB-38`), a factory's machine ([`machine`]); none: the
/// dialog closed.
fn hire(
    state: &GameState,
    rules: &GameRuleset,
    (record, plans): (&Record, &Plans),
    dialog: &HireDialog,
) -> Option<HireAnswer> {
    let (hero, ty) = object_hire(dialog)?;
    let stock = state.hire_stock(rules, dialog).unwrap_or_default();
    with_asking(state, rules, (record, plans), hero, |asking| {
        let asked = asking.asked;
        let next = shop(rules, ty).and_then(|shop| match shop {
            Shop::Factory => machine(asked, ty).map(|creature| (creature, 1)),
            Shop::Dwelling | Shop::Camp => {
                let sold: Vec<_> = offers(rules, &stock, false)
                    .into_iter()
                    .filter(|offer| shop == Shop::Camp || !free(rules, offer.creature))
                    .collect();
                // stub: AI-STUB-38
                purchase(asked, &sold).filter(|&(creature, amount)| {
                    crate::hire_range(state, rules, asked.player(), creature).contains(&amount)
                })
            }
        });
        Some(
            next.map_or(HireAnswer::Close, |(creature, amount)| HireAnswer::Buy {
                creature,
                amount,
            }),
        )
    })
}

/// Whether `creature` is of a dwelling's free level ([`FREE_LEVEL`]).
fn free(rules: &GameRuleset, creature: CreatureTypeId) -> bool {
    rules
        .core()
        .creature(creature)
        .is_some_and(|c| c.level == FREE_LEVEL)
}

/// The plan's offers of `stock` (each creature and its count, a count's low 16 bits), free by
/// level when `dwelling` ([`free`]: `ai_army_plan_init_dwelling` 0x42CB70), else paid
/// (`ai_army_plan_init_creature` 0x42CF50 with the flag clear).
fn offers(
    rules: &GameRuleset,
    stock: &[(CreatureTypeId, u32)],
    dwelling: bool,
) -> Vec<armies::Offer> {
    stock
        .iter()
        .map(|&(creature, count)| armies::Offer {
            creature,
            count: armies::short(i32::from_ne_bytes(count.to_ne_bytes())),
            free: dwelling && free(rules, creature),
        })
        .collect()
}

/// The hero's next purchase of `offers` (CPU-ANS-006): the plan's run on its army with no spare,
/// the player's resources, the Alliance's flag and its own morale (`Plan::next_purchase`): the
/// creature and the count, none without a gain or when it would replace another creature's stack
/// (the preparation dismissed it, CPU-ARM-010, but where `AI-STUB-38` says).
// rule: CPU-ANS-006
fn purchase(asked: Asked<'_, '_>, offers: &[armies::Offer]) -> Option<(CreatureTypeId, u32)> {
    let rules = asked.hero.rules;
    let factions = armies::alliance_factions(rules);
    let mut plan = Plan::new(rules, asked.hero.weights, offers.to_vec());
    let army = &asked.fighter().on_map.army;
    let join = (asked.join(&factions), asked.morale());
    let (offer, count, displaces) = plan.next_purchase(army, asked.treasury(), join)?;
    // stub: AI-STUB-38
    (!displaces).then(|| (offer.creature, u32::from_ne_bytes(count.to_ne_bytes())))
}

/// The factory's next machine (`ai_war_machine_factory_visit` 0x524FC0; CPU-ANS-007): of the
/// Ballista, the First Aid Tent and the Ammo Cart in that order ([`MACHINES`]), the first the
/// factory sells whose value (`ai_war_machine_value` 0x525120 with a cost of 0, so no price
/// weighed: `objects::war_machine`) is above 0: 0 when the hero carries it, on Easy or when the
/// treasury lacks a resource of its creature's cost. Its creature.
// rule: CPU-ANS-007
fn machine(asked: Asked<'_, '_>, ty: ObjectTypeId) -> Option<CreatureTypeId> {
    let kind = asked
        .hero
        .rules
        .adventure()
        .object_type(ty)
        .map(|t| &t.kind);
    let machines = match kind {
        Some(ObjectKind::WarMachineFactory(factory)) => &factory.machines[..],
        _ => &[],
    };
    MACHINES.iter().find_map(|&artifact| {
        machines
            .iter()
            .find(|&&(_, a)| a == artifact)
            .filter(|&&pair| objects::war_machine(asked, pair, 0) > 0)
            .map(|&(creature, _)| creature)
    })
}

/// The Hill Fort's next upgrade (`ai_hill_fort_visit` 0x527BB0; CPU-ANS-008): of the hero's
/// stacks in slot order, the first with an upgrade (the enabled packs': an RoE game's elementals
/// have none) whose price for the whole stack (the human's, `hill_fort_rows`: the gold at the
/// level's factor, as the original's) the treasury covers in every resource; none: leaving. The
/// upgrade's value is never weighed.
// rule: CPU-ANS-008
fn upgrade(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    visit: &HillFortVisit,
) -> HillFortAnswer {
    let part = (rules.core(), rules.adventure());
    let rows = state
        .adventure()
        .hill_fort_rows(part, visit)
        .unwrap_or_default();
    let held = state.treasury(player).unwrap_or_default();
    let covered = |price: &[(ResourceId, u32)]| {
        price
            .iter()
            .all(|&(r, n)| held.get(r.index()).copied().unwrap_or(0) >= n)
    };
    rows.iter()
        .filter(|row| row.upgrade.is_some() && covered(&row.price))
        .min_by_key(|row| row.slot)
        .map_or(HillFortAnswer::Leave, |row| {
            HillFortAnswer::Upgrade(row.slot)
        })
}

/// The answer in a market's window (CPU-ANS-009): at a Black Market the stock's next purchase
/// ([`black_market`]); none, or at any other market, leaving.
// rule: CPU-ANS-009
fn market(buyer: Buyer<'_>, visit: &MarketVisit) -> MarketAnswer {
    black_market(buyer, visit).map_or(MarketAnswer::Leave, |(entry, pay)| MarketAnswer::Buy {
        entry,
        pay,
    })
}

/// The Black Market's next purchase (`ai_buy_stock_artifacts` 0x524400 with row 5, from
/// `ai_black_market_visit` 0x5243F0; CPU-ANS-009): none at another market or with the hero's
/// backpack full; else of its unsold entries, at the window's count (the market kind's, the
/// original's 5), the best net above 0 whose price the treasury covers, the first on ties
/// (`super::visit::chosen`: the window's trader's prices, since E12 T41 the original computer's
/// own for a computer's seat, ADV-MKT-007, `ADV-QUIRK-92`; the original's choice of resource), and
/// the resource it pays in. The combinations the parts complete are built once the window is left
/// (the engine takes no assembly while it is open: `AI-STUB-37`), so a later purchase is valued
/// with the parts still worn.
fn black_market(buyer: Buyer<'_>, visit: &MarketVisit) -> Option<(u8, ResourceId)> {
    let Buyer {
        state,
        rules,
        player,
        ..
    } = buyer;
    let (count, trader) = state
        .market_window(rules, player, visit)
        .map_or((0, Trader::Human), |window| (window.count, window.trader));
    black_market_entries(state, rules, visit)
        .filter(|_| room(state, rules, visit))
        .and_then(|entries| {
            // stub: AI-STUB-37
            visit::chosen(buyer, (&entries, count, trader))
        })
}

/// The entries of the stock of the Black Market `visit` opened, each its place and its artifact,
/// none for a sold one; none for another market.
pub(super) fn black_market_entries(
    state: &GameState,
    rules: &GameRuleset,
    visit: &MarketVisit,
) -> Option<Vec<(u8, Option<ArtifactTypeId>)>> {
    let adventure = state.adventure();
    black_index(rules, visit).map(|index| {
        let stock = adventure
            .object(index)
            .map_or(&[][..], |object| object.resolved.stock());
        let entries = (0..=u8::MAX).zip(stock).map(|(entry, &artifact)| {
            let left = !adventure.is_sold(index, entry);
            (entry, left.then_some(artifact))
        });
        entries.collect()
    })
}

/// The object index of the Black Market `visit` opened, none for another market.
fn black_index(rules: &GameRuleset, visit: &MarketVisit) -> Option<usize> {
    match visit.place {
        MarketPlace::Object {
            index, object_type, ..
        } if class_of(rules, object_type) == Some(Class::BlackMarket) => Some(index),
        _ => None,
    }
}

/// Whether the market `visit`'s hero has room in its backpack (`ai_buy_stock_artifacts`
/// 0x524400's test: below 64).
fn room(state: &GameState, rules: &GameRuleset, visit: &MarketVisit) -> bool {
    let most = rules
        .core()
        .hero_params()
        .map_or(0, |p| usize::from(p.backpack));
    visit
        .hero
        .and_then(|hero| state.hero(hero))
        .is_some_and(|details| details.backpack.len() < most)
}

/// The end of the purchases at a Black Market, the market `visit` left: its hero, and whether the
/// computer arranges its artifacts next (`ai_buy_stock_artifacts` 0x524400: `ai_artifact_received`
/// 0x433B40 once none is left, not with the backpack full); none at another market.
pub(super) fn ended(
    state: &GameState,
    rules: &GameRuleset,
    visit: &MarketVisit,
) -> Option<(HeroId, bool)> {
    black_index(rules, visit)
        .and(visit.hero)
        .map(|hero| (hero, room(state, rules, visit)))
}

/// The University's next skill on the map (`ai_university` 0x524ED0 with its four skills;
/// CPU-ANS-009): nothing with the most skills known (its test before the loop); else
/// `super::visit::learned_of`'s pick of the visit's skills, bought at its slot when the engine
/// lists it (§5.5 #84: a ninth skill ends it); none: leaving.
// rule: CPU-ANS-009
fn skill(asked: Asked<'_, '_>, visit: &UniversityVisit) -> UniversityAnswer {
    let details = asked.fighter().details;
    let room = details.skills.len() < h3_content::MAX_HERO_SKILLS;
    let pick = visit::learned_of(asked, &visit.skills).filter(|_| room);
    let slot = pick
        .and_then(|skill| visit.skills.iter().position(|&s| s == skill))
        .and_then(|slot| u8::try_from(slot).ok());
    slot.map_or(UniversityAnswer::Leave, UniversityAnswer::Buy)
}

/// The arrangement of a hero's artifacts after a gain (`ai_artifact_received` 0x433B40; a Black
/// Market's at `ai_buy_stock_artifacts` 0x524400's end, CPU-ANS-009; CPU-ART-013, CPU-ART-015): an
/// errand of the frame (`super::errand`), its queue the builds that come first
/// (`super::equip::follow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Arrange {
    hero: HeroId,
    done: bool,
}

impl Arrange {
    /// The arrangement of `hero`'s artifacts, when `arranges`; else nothing after the queue.
    pub(super) const fn new(hero: HeroId, arranges: bool) -> Self {
        Self {
            hero,
            done: !arranges,
        }
    }

    /// Its batch (`super::equip::received`'s moves), false once given.
    pub(super) fn next(&mut self, ctx: &mut super::errand::Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        if self.done {
            return false;
        }
        self.done = true;
        let record = &*ctx.record;
        queue.extend(super::equip::received(
            ctx.state,
            ctx.rules,
            (ctx.player, record),
            self.hero,
        ));
        true
    }

    /// The arrangement as the encoding writes it: the hero (u16) and the done flag (u8).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        out.push(u8::from(self.done));
    }

    /// The arrangement [`Self::encode`] wrote.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let done = reader.flag()?;
        Some(Self { hero, done })
    }
}
