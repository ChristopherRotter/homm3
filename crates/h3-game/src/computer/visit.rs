//! The town visit (E31 T3e; survey `docs/rules/surveys/E31-computer-player.md` §3.3):
//! `ai_town_visit` 0x5253D0 ([`Visit`], CPU-TWN-016), where a human works in the town screen, as an
//! errand of the frame (`super::errand`, CPU-TRN-006). It runs at a hero's turn when the hero
//! stands on its own town's entrance (`ai_hero_turn` 0x526262, `super::turn`) and when a walk's
//! move enters such a town (`town_visit` 0x4AB0CE, `super::walk`): an own one or one it captured
//! (an ally's with E10's teams: `h3_adventure::allied` is the player alone). In the original's
//! order:
//!
//! 1. the Grail the visitor carries to a town that may build its building ([`grail`],
//!    CPU-TWN-025, since E31 T5h: the human's `TownCommand::Build`, free and on any day);
//! 2. in an own town the victory town's hold (`ai_victory_town_hold` 0x525200, [`hold`],
//!    CPU-TWN-024, since E31 T5b: its points set to 0, the exchange with the upper bar and the
//!    formation, the garrison's merge and its emptying), then with points left (+0x4D, the turn's
//!    overlay) the recruits (`ai_town_visit_recruit`
//!    0x42BA60: the exchange with the upper bar, `super::armies::exchange`; the formation; the run
//!    with its trades; the visit's dwelling and the run once more; CPU-TWN-017) and the guild
//!    (`ai_town_guild_buy` 0x42BEB0, CPU-TWN-018);
//! 3. the spell book (0x5254C2 to 0x525531, CPU-TWN-019);
//! 4. in an own town with points left: the upgrades of the hero's stacks ([`upgrade`],
//!    CPU-TWN-027, since E31 T6b: the human's `TownCommand::Upgrade`), the building a hero visits
//!    once or the Conflux's Magic University bought for its worth ([`Visit::bonus`], CPU-TWN-028,
//!    since T6b), the Artifact Merchants (`ai_artifact_merchants_visit`
//!    0x5259E0, CPU-TWN-022, since T3f: their building, their purchases, CPU-TWN-023, and the
//!    hero's artifacts arranged after them, `super::equip`, CPU-ART-013), above Easy with a garrison
//!    hero the two heroes' artifact exchange (CPU-TWN-026 since E31 T6a: the engine's rule for a
//!    player not human, TWN-ROW-006, AI-Q50; the human's town screen trades no artifact between
//!    them) and, above Easy, the war machines (`ai_buy_war_machine` 0x525CA0, CPU-TWN-020);
//! 5. the Magic University (`ai_university` 0x524ED0, CPU-TWN-021);
//! 6. the town's buildings visited by the garrison hero, then the visitor (`town_visit_buildings`
//!    0x5BD8E0 at 0x525977 and 0x5259B1): the human's opening of the town (`TownCommand::Open`).
//!
//! Every purchase is the human's command: the recruits the town's hire dialog (`super::armies::run`),
//! the buildings `TownCommand::Build` (the guild's, a missing Blacksmith's, the visiting building's
//! and the Artifact Merchants' paid with trades first, `super::trades::Payment`), the upgrades
//! `TownCommand::Upgrade`, the book `BuySpellBook`, the
//! machines `BuyWarMachine`, the skills the University's decision, the artifacts the market
//! window's purchases at the window's trader's prices (survey §5.3 row 7: the original computer's,
//! one unit less than the human's at most, TWN-MKT-006), the arrangement the hero's artifact
//! moves. The engine gives a step's visit of the town's buildings at the
//! step that enters it (TWN-ONC-001, the town lane's), before the computer's purchases; the
//! original at the visit's end.

mod hold;
#[cfg(test)]
mod tests;

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{SearchFog, Trader};
use h3_content::{ArtifactClass, ArtifactTypeId, MAX_HERO_SKILLS, ResourceId, SkillId, SpellId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactInstance, computer_skill_value, computer_takes_new_skill};
use h3_kernel::arith::SignedX87;
use h3_towns::{BuildingId, Town};

use super::armies::arrange::Formation;
use super::armies::exchange::Exchange;
use super::armies::run::{Run, Site};
use super::armies::{Offer, Plan, creature_costs, short};
use super::artifacts::{self, Valued};
use super::build::{self, buildable_now, cost_of};
use super::defence;
use super::equip;
use super::errand::{Ctx, Step};
use super::fight::Fighter;
use super::memory::Reader;
use super::skills;
use super::spells;
use super::stock;
use super::towns::{self, Asked, wears_alliance};
use super::trades::{Payment, read_ints, treasury, write_ints};
use super::turn::{owner, primary_sum_of, towns_of};
use crate::{Actor, GameState, legal_commands};

pub(super) use hold::holds;

/// The levels of a Mage Guild the computer buys (0x42BEC5: up to the fifth).
const GUILD_LEVELS: u8 = 5;

/// The guild levels a hero learns without Wisdom (0x42BEDB: two).
const LEVELS_WITHOUT_WISDOM: i32 = 2;

/// The Spell Power and Knowledge from which a hero buys any guild level (0x42BF05: 3).
const CASTER: i8 = 3;

/// Dispel and Cure, the first guild level's spells whose lack makes a weak caster buy it (0x42BF28,
/// 0x42BF36: the available spells' 37 and 35).
const FIRST_LEVEL_SPELLS: [SpellId; 2] = [SpellId::from_raw(37), SpellId::from_raw(35)];

/// The original's ids of the base dwellings, levels 1 to 7 (0x42BC8E: 30 to 36).
const DWELLINGS: core::ops::RangeInclusive<u8> = 30..=36;

/// The original's ids of the buildings that sell a war machine, in the visit's order: the
/// Blacksmith (16) and the Stronghold's Ballista Yard (22) (0x52590C, 0x52591F).
const SMITHS: [u8; 2] = [16, 22];

/// The towns whose Artifact Merchants the computer visits, the Tower and the Dungeon by the
/// original's ids (0x5259F1: 2 and 5; not the Conflux's).
const MERCHANT_TOWNS: [u16; 2] = [2, 5];

/// The Artifact Merchants' original id (0x525A6E, 0x525A92: 17).
const MERCHANTS: u8 = 17;

/// The gold a University's skill costs the computer, and its loop's test (0x524EF0, 0x524F94).
const UNIVERSITY_GOLD: i32 = 2000;

/// The Wisdom skill (the original's skill 7).
const WISDOM: SkillId = SkillId::from_raw(7);

/// A town visit in progress (`ai_town_visit` 0x5253D0; CPU-TWN-016): the visiting hero, the town,
/// whether the hero had points left when the visit began (+0x4D, after the victory town's hold:
/// nothing else in the visit spends them), whether it holds the town ([`holds`], CPU-TWN-024)
/// and where the visit stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Visit {
    hero: HeroId,
    town: TownId,
    moves: bool,
    held: bool,
    stage: Stage,
}

/// A building the visit buys through `town_buy` 0x5BF3C0's path (paid with trades first): its
/// building, its cost by resource and what follows its build.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Purchase {
    building: BuildingId,
    cost: Vec<i32>,
    after: After,
}

/// What follows a [`Purchase`]: the book (the guild's), a war machine (a smith's building, its
/// place in [`SMITHS`]), the stock's purchases (the Artifact Merchants') or the Artifact Merchants
/// (the visiting building's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    Book,
    Smith(u8),
    Stock,
    Merchants,
}

/// Where a [`Visit`] stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// Its start: the Grail carried (CPU-TWN-025).
    Start,
    /// The Grail's building built or not: the town's owner and the points, a stage of its own as
    /// the exchange reads the hero's morale after the build (a Colossus raises it, TWN-GRB-002).
    Owner,
    /// The exchange with the upper bar (CPU-ARM-009): the hold's, or the recruits'.
    Exchange(Exchange),
    /// The formation after it (CPU-ARM-007).
    Formation(Formation),
    /// The hold's merge of the garrison (CPU-TWN-024).
    Merge,
    /// The hold's emptying of the garrison (CPU-TWN-024).
    Reset,
    /// The recruits' run (CPU-ARM-006).
    Recruits(Run),
    /// The visit's dwelling.
    Dwelling,
    /// The dwelling built: the run on the town's counts again is next.
    Grow,
    /// That run.
    Grown(Run),
    /// The guild's choice.
    Guild,
    /// A purchase paid with trades.
    Pay(Purchase, Payment),
    /// A purchase's tests and its build.
    Buy(Purchase),
    /// The spell book.
    Book,
    /// The upgrades from this position of [`upgrade`]'s order (CPU-TWN-027).
    Upgrades(u8),
    /// The building a hero visits once, or the Magic University (CPU-TWN-028).
    Bonus,
    /// The Artifact Merchants' visit (CPU-TWN-022).
    Merchants,
    /// Their stock's purchases (CPU-TWN-023).
    Stock,
    /// The hero's artifacts arranged after them (CPU-ART-013).
    Received,
    /// The visitor's artifacts offered to the town's garrison hero (TWN-ROW-006, CPU-TWN-026).
    Given(HeroId),
    /// The garrison hero's offered back to the visitor (TWN-ROW-006, CPU-TWN-026).
    Returned(HeroId),
    /// The war machine of the smith at this place of [`SMITHS`].
    Smith(u8),
    /// A smith's building built: its machine next.
    Machine(u8, BuildingId),
    /// The University's choice.
    University,
    /// The University's decision open: its purchases.
    Learning,
    /// The opening of the town.
    Open,
    /// The visit's end.
    Over,
}

impl Visit {
    /// The visit of `town` by `hero`, `moves` whether it has points left (the turn's overlay,
    /// after the hold), `held` whether it holds the town ([`holds`]: the caller sets the points
    /// to 0).
    pub(super) const fn new(hero: HeroId, town: TownId, (moves, held): (bool, bool)) -> Self {
        Self {
            hero,
            town,
            moves,
            held,
            stage: Stage::Start,
        }
    }

    /// The visit's next batch (CPU-TWN-016; `Errand::resume` gives it), false at its end: the
    /// steps of the module's order, each a stage that ends in the next one. The visit ends at once
    /// for a hero no longer on the map or a town not in the store.
    // rule: CPU-TWN-016
    pub(super) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        let (state, town) = (ctx.state, self.town);
        let Some((_, record)) = state
            .adventure()
            .hero(self.hero)
            .zip(state.towns().get(town))
        else {
            return false;
        };
        let own = owner(state, town) == Some(ctx.player);
        let errands = own && self.moves;
        self.stage = match core::mem::replace(&mut self.stage, Stage::Over) {
            Stage::Start => {
                let built = grail(ctx, (self.hero, town), record);
                queue.extend(built.map(|building| Step::Build(town, building)));
                Stage::Owner
            }
            Stage::Owner => {
                if self.held || errands {
                    Stage::Exchange(self.exchange(ctx))
                } else {
                    Stage::Book
                }
            }
            Stage::Exchange(mut exchange) => {
                if exchange.next(ctx, queue) {
                    Stage::Exchange(exchange)
                } else {
                    Stage::Formation(Formation::new(state, ctx.rules, self.hero))
                }
            }
            Stage::Formation(mut formation) => {
                if formation.next(ctx, queue) {
                    Stage::Formation(formation)
                } else if self.held {
                    Stage::Merge
                } else {
                    Stage::Recruits(self.run(ctx, record))
                }
            }
            Stage::Merge => {
                queue.extend(hold::merge(state, ctx.rules, (self.hero, town)));
                Stage::Reset
            }
            Stage::Reset => {
                queue.extend(hold::reset(state, town, super::slips(ctx.rules)));
                Stage::Book
            }
            Stage::Recruits(mut run) => {
                if run.next(ctx, queue) {
                    Stage::Recruits(run)
                } else {
                    Stage::Dwelling
                }
            }
            Stage::Dwelling => {
                let chosen = dwelling(ctx, (self.hero, town), record)
                    .filter(|&building| offered(ctx, town, building));
                chosen.map_or(Stage::Guild, |building| {
                    queue.push(Step::Build(town, building));
                    Stage::Grow
                })
            }
            Stage::Grow => Stage::Grown(self.run(ctx, record)),
            Stage::Grown(mut run) => {
                if run.next(ctx, queue) {
                    Stage::Grown(run)
                } else {
                    Stage::Guild
                }
            }
            Stage::Guild => {
                let purchase = guild(ctx, (self.hero, town), record);
                purchase.map_or(Stage::Book, |purchase| paid(ctx, purchase))
            }
            Stage::Pay(purchase, mut payment) => {
                if payment.next(ctx, queue) {
                    Stage::Pay(purchase, payment)
                } else {
                    Stage::Buy(purchase)
                }
            }
            Stage::Buy(purchase) => {
                let built = pays(ctx, &purchase.cost)
                    && !build::marked(state, ctx.kept, town)
                    && offered(ctx, town, purchase.building);
                queue.extend(built.then_some(Step::Build(town, purchase.building)));
                match purchase.after {
                    After::Book => Stage::Book,
                    After::Smith(at) if built => Stage::Machine(at, purchase.building),
                    After::Smith(at) => Stage::Smith(at.wrapping_add(1)),
                    After::Stock => Stage::Stock,
                    After::Merchants => Stage::Merchants,
                }
            }
            Stage::Book => {
                queue.extend(book(ctx, (self.hero, town), record).then_some(Step::Book(town)));
                if errands {
                    Stage::Upgrades(0)
                } else {
                    Stage::University
                }
            }
            Stage::Upgrades(at) => {
                let next = upgrade(ctx, (self.hero, town), record, at);
                next.map_or(Stage::Bonus, |(at, step)| {
                    queue.push(step);
                    Stage::Upgrades(at)
                })
            }
            Stage::Bonus => self.bonus(ctx, record),
            Stage::Merchants => self.merchants(ctx, record),
            Stage::Stock => self.stock(ctx, record, queue),
            Stage::Received => {
                let player = (ctx.player, &*ctx.record);
                queue.extend(equip::received(state, ctx.rules, player, self.hero));
                self.machines(ctx)
            }
            Stage::Given(garrison) => {
                queue.extend(equip::exchanged(ctx, (self.hero, garrison)));
                Stage::Returned(garrison)
            }
            Stage::Returned(garrison) => {
                queue.extend(equip::exchanged(ctx, (garrison, self.hero)));
                Stage::Smith(0)
            }
            Stage::Smith(at) => self.smith(ctx, record, at, queue),
            Stage::Machine(at, building) => {
                let machine = machine_cost(ctx, record, building);
                let buys = machine.is_some_and(|cost| pays(ctx, &cost));
                queue.extend(buys.then_some(Step::Machine(town, building)));
                Stage::Smith(at.wrapping_add(1))
            }
            Stage::University => {
                let first = university(ctx, (self.hero, town), record);
                first.map_or(Stage::Open, |_| {
                    queue.push(Step::University(town, self.hero));
                    Stage::Learning
                })
            }
            Stage::Learning => {
                let open = ctx.state.university(ctx.player);
                let legal = legal_commands(ctx.state, ctx.rules, Actor::Player(ctx.player));
                let chosen = open
                    .zip(learned(ctx, self.hero))
                    .and_then(|(open, skill)| open.skills.iter().position(|&s| s == skill))
                    .and_then(|slot| u8::try_from(slot).ok())
                    // §5.5 #84: a ninth skill the engine refuses (no slot open) ends it.
                    .filter(|&slot| legal.contains(&Step::Learn(slot).command()));
                queue.push(chosen.map_or(Step::Graduate, Step::Learn));
                if chosen.is_some() {
                    Stage::Learning
                } else {
                    Stage::Open
                }
            }
            Stage::Open => {
                queue.push(Step::Open(town));
                Stage::Over
            }
            Stage::Over => return false,
        };
        true
    }

    /// The exchange of the recruits (`ai_town_visit_recruit` 0x42BA60 at 0x42BB1D to 0x42BBA9): the
    /// Alliance's flag of the hero's owner, the hero's own morale, its primary sum less the
    /// garrison hero's (none: its own), as a word.
    fn exchange(&self, ctx: &Ctx<'_>) -> Exchange {
        let (state, rules) = (ctx.state, ctx.rules);
        let sum = |hero| {
            state
                .hero(hero)
                .map_or(0, |d| primary_sum_of(d, rules.core()))
        };
        let held = state
            .adventure()
            .town_hero(self.town)
            .map_or(0, |g| sum(g.id));
        let advantage = sum(self.hero).wrapping_sub(held);
        Exchange::new(
            (self.hero, self.town),
            (
                wears_alliance(state, ctx.player),
                hero_morale(ctx, self.hero),
                i16::from_ne_bytes(advantage.to_ne_bytes()),
            ),
        )
    }

    /// The recruits' run (`ai_army_plan_run` 0x42D690 at 0x42BBE7 and 0x42BE83; CPU-ARM-006) of
    /// the town's counts as they stand (`ai_army_plan_init_town` 0x42D1B0, `defence::offers`) on
    /// the hero's army with the upper bar as the spare, the costs not weighed, with trades.
    fn run(&self, ctx: &Ctx<'_>, record: &Town) -> Run {
        let offers = defence::offers(ctx.rules.towns(), record);
        Run::new(
            ctx.state,
            Site::Visit(self.hero, self.town),
            offers,
            (
                wears_alliance(ctx.state, ctx.player),
                hero_morale(ctx, self.hero),
            ),
            (false, true),
        )
    }

    /// The building a hero visits once bought at the visit (`ai_town_visit` 0x5253D0's switch
    /// 0x5256E7 to 0x5258C3; CPU-TWN-028), in an own town with points left, then the Artifact
    /// Merchants: of the town's faction's record the building the hero visits once (by its role,
    /// as the original's by the faction: the Tower's, the Inferno's, the Dungeon's and the
    /// Stronghold's 23, the Fortress's 17), else its Magic University (the Conflux's 21), when the
    /// town can buy it ([`can_buy`]: not marked, buildable now) and the hero's worth of it is
    /// above the cost's worth ([`towns::OnceWorth::above`] of [`weighed`]), the University's when
    /// its value to the hero is above 0 (`ai_university_value` 0x525BF0; as read without its gold
    /// test, survey §5.5 #31, a slip behind AI-QUIRK-1; without the flag with the test on the
    /// treasury the building's cost leaves, so its 2 000 gold a skill are there after it): bought
    /// as `town_buy` 0x5BF3C0 buys, paid with trades first. Nothing reads the hero's mark: the
    /// visit gives the bonus only to a hero without it (TWN-ONC-001).
    // rule: CPU-TWN-028
    fn bonus(&self, ctx: &mut Ctx<'_>, record: &Town) -> Stage {
        let (rules, town) = (ctx.rules, self.town);
        let faction = record.faction();
        let part = rules.towns().town(faction);
        let of = |role: &dyn Fn(&h3_towns::BuildingRoles) -> bool| {
            part.and_then(|part| {
                let at = part.buildings.iter().position(|b| role(&b.roles));
                at.and_then(BuildingId::from_index)
                    .zip(at.and_then(|at| part.buildings.get(at)))
            })
        };
        let found = of(&|r| r.visited_once()).or_else(|| of(&|r| r.university));
        let Some((building, info)) = found.filter(|&(b, _)| can_buy(ctx, (town, record), b)) else {
            return Stage::Merchants;
        };
        let cost = cost_of((rules.core(), rules.towns()), faction, info);
        let weighed = weighed(ctx, &cost);
        let left: Vec<i32> = treasury(ctx.state, ctx.player)
            .iter()
            .enumerate()
            .map(|(r, &held)| held.wrapping_sub(cost.get(r).copied().unwrap_or(0)))
            .collect();
        let offered = rules
            .towns()
            .params()
            .map_or(&[][..], |p| &p.university_skills[..]);
        let slips = super::slips(rules);
        let worth = with_valued(ctx, self.hero, |valued| {
            let asked = Asked {
                hero: valued,
                record: ctx.record,
            };
            towns::once_worth(asked, &info.roles).map_or_else(
                || {
                    let hero = asked.fighter();
                    let gains = asked.values().spells;
                    let reads = skills::reads(asked.state(), rules, hero, &gains, asked.record);
                    let gold = (!slips).then_some(&left[..]);
                    skills::university_value(rules, hero, &reads, (offered, gold)) > 0
                },
                |worth| worth.above(weighed),
            )
        });
        if !worth {
            return Stage::Merchants;
        }
        paid(
            ctx,
            Purchase {
                building,
                cost,
                after: After::Merchants,
            },
        )
    }

    /// The Artifact Merchants at the visit (`ai_artifact_merchants_visit` 0x5259E0; CPU-TWN-022): in
    /// a Tower or a Dungeon only (the original's towns 2 and 5); with the merchants (the original's
    /// 17) standing, their stock's purchases; else, when the town can buy them ([`can_buy`]) and the
    /// treasury covers their cost, they are bought (paid with trades first, as `town_buy`'s) when
    /// the stock's worth ([`worth`]: each entry's net, at least 0, that the resources left after the
    /// building pay) is at least the cost's weighed worth (each resource's cost at its weight added
    /// to the sum, truncated at each), then their purchases. Neither: the war machines.
    ///
    /// A stock the state does not hold (the fair variant's world, CPU-TWN-029) is worth its mean
    /// ([`worth`]), nothing where the merchants of another town of the player's already sell it:
    /// one stock for the whole game.
    // rule: CPU-TWN-022, CPU-TWN-029
    fn merchants(&self, ctx: &mut Ctx<'_>, record: &Town) -> Stage {
        let (state, rules, town) = (ctx.state, ctx.rules, self.town);
        let faction = record.faction();
        let Some(building) = merchants_of(rules, record) else {
            return self.machines(ctx);
        };
        if record.built().contains(building) {
            return Stage::Stock;
        }
        let cost = rules
            .towns()
            .town(faction)
            .and_then(|r| r.building(building))
            .map_or(Vec::new(), |b| {
                cost_of((rules.core(), rules.towns()), faction, b)
            });
        let stock = treasury(state, ctx.player);
        let left: Vec<i32> = (0..stock.len().max(cost.len()))
            .map(|r| {
                let at = |list: &[i32]| list.get(r).copied().unwrap_or(0);
                at(&stock).wrapping_sub(at(&cost))
            })
            .collect();
        if !can_buy(ctx, (town, record), building) || left.iter().any(|&l| l < 0) {
            return self.machines(ctx);
        }
        if worth(ctx, town, &left) < weighed(ctx, &cost) {
            return self.machines(ctx);
        }
        paid(
            ctx,
            Purchase {
                building,
                cost,
                after: After::Stock,
            },
        )
    }

    /// The stock's next purchase (`ai_buy_stock_artifacts` 0x524400 with the merchants' stock and
    /// the trader's count; CPU-TWN-023): with the backpack full, none and no arrangement (the
    /// window left when open); else of the stock's entries ([`chosen`]) the one of greatest net
    /// above 0, the first on ties, bought in the market window of the town (opened first) paying
    /// in its resource; none: the window left when open, then the hero's artifacts arranged. The
    /// game emptied its entry. Without the merchants standing (their build refused by the engine
    /// after the original's tests passed) nothing is bought: the original's purchases do not test
    /// the building. A part that completes a combination is built at once (`hero_give_artifact`
    /// 0x4E3070 at 0x524511, CPU-ART-015): the window left, the assembly (the engine takes none
    /// while it is open), the window opened again for what is bought next.
    ///
    /// A stock the state does not hold (the fair variant's world, CPU-TWN-029): the window opened
    /// alone when it may hold a purchase ([`opens`]), the purchases chosen from what it then shows;
    /// an open window is never opened again, so the visit goes on whatever it shows.
    // rule: CPU-TWN-023, CPU-ART-015, CPU-TWN-029
    fn stock(&self, ctx: &Ctx<'_>, record: &Town, queue: &mut Vec<Step>) -> Stage {
        let state = ctx.state;
        let most = ctx
            .rules
            .core()
            .hero_params()
            .map_or(0, |p| usize::from(p.backpack));
        let full = state
            .hero(self.hero)
            .is_some_and(|d| d.backpack.len() >= most);
        let open = state.market(ctx.player).is_some();
        let standing = sells(ctx.rules, record);
        let entries = merchants_entries(state);
        if entries.is_empty() && !(full || open) && opens(ctx, record) {
            queue.push(Step::Market(self.town));
            return Stage::Stock;
        }
        let (count, trader) = window(ctx);
        let next = if full || !standing {
            None
        } else {
            chosen(Buyer::of(ctx), (&entries, count, trader))
        };
        if let Some((entry, pay)) = next {
            queue.extend((!open).then_some(Step::Market(self.town)));
            queue.push(Step::Purchase(entry, pay));
            let bought = entries.iter().find(|&&(at, _)| at == entry);
            let build = bought
                .and_then(|&(_, artifact)| artifact)
                .zip(state.hero(self.hero))
                .and_then(|(artifact, details)| {
                    equip::build_after(ctx.rules.core(), (self.hero, details), artifact)
                });
            queue.extend(build.into_iter().flat_map(|build| [Step::Leave, build]));
            return Stage::Stock;
        }
        queue.extend(open.then_some(Step::Leave));
        if full {
            self.machines(ctx)
        } else {
            Stage::Received
        }
    }

    /// A smith's war machine (`ai_buy_war_machine` 0x525CA0; CPU-TWN-020): the building of the
    /// original's id at `at` of [`SMITHS`] that sells a machine; nothing when the hero carries the
    /// machine, values it at 0 (`artifacts::hero_value` as a candidate, counted) or the treasury
    /// does not cover its creature's cost; a standing building sells it now, a missing one is
    /// bought first (`town_buy` 0x5BF3C0: the town not marked and the building buildable now, paid
    /// with trades, its tests, then the machine's cost again). Past the smiths: the University.
    // rule: CPU-TWN-020
    fn smith(&self, ctx: &mut Ctx<'_>, record: &Town, at: u8, queue: &mut Vec<Step>) -> Stage {
        let (rules, town) = (ctx.rules, self.town);
        let Some(&id) = SMITHS.get(usize::from(at)) else {
            return Stage::University;
        };
        let next = Stage::Smith(at.wrapping_add(1));
        let sells = rules.towns().town(record.faction()).and_then(|r| {
            let building = r.building_by_original_id(id);
            building.zip(
                building
                    .and_then(|b| r.building(b))
                    .and_then(|b| b.war_machine),
            )
        });
        let Some((building, artifact)) = sells else {
            return next;
        };
        let wanted = with_valued(ctx, self.hero, |valued| {
            let item = ArtifactInstance {
                artifact,
                spell: None,
            };
            !towns::carries(valued.hero.details, artifact)
                && artifacts::hero_value(valued, item, false, true) != 0
        });
        let cost = machine_cost(ctx, record, building);
        if !(wanted && cost.is_some_and(|cost| pays(ctx, &cost))) {
            return next;
        }
        if record.built().contains(building) {
            queue.push(Step::Machine(town, building));
            return next;
        }
        if !can_buy(ctx, (town, record), building) {
            return next;
        }
        let cost = rules
            .towns()
            .town(record.faction())
            .map_or(Vec::new(), |r| {
                r.building(building).map_or(Vec::new(), |b| {
                    cost_of((rules.core(), rules.towns()), record.faction(), b)
                })
            });
        paid(
            ctx,
            Purchase {
                building,
                cost,
                after: After::Smith(at),
            },
        )
    }

    /// The visit as the encoding writes it: the hero and the town (u16 each), the points flag and
    /// the hold's (u8 each, E31 T5b), then the stage (u8: the variants' order from 0, the hold's
    /// merge and emptying 20 and 21 after the end's 19, the owner's test after the Grail 22, E31
    /// T5h) and its fields: an exchange
    /// (`Exchange::encode`), a formation (`Formation::encode`), a run (`Run::encode`), a purchase
    /// (its building u8, its cost: its length u32 and each i32, what follows it u8: a smith's place,
    /// 0xFF the book, 0xFE the stock, 0xFD the merchants, E31 T6b) with its payment
    /// (`Payment::encode`), a smith's place (u8) and a building (u8); the upgrades 25 with their
    /// position (u8) and the visiting building 26 (E31 T6b).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        out.extend_from_slice(&self.town.raw().to_le_bytes());
        out.push(u8::from(self.moves));
        out.push(u8::from(self.held));
        let purchase = |out: &mut Vec<u8>, p: &Purchase| {
            out.push(p.building.raw());
            write_ints(out, &p.cost);
            out.push(match p.after {
                After::Book => u8::MAX,
                After::Stock => u8::MAX - 1,
                After::Merchants => u8::MAX - 2,
                After::Smith(at) => at,
            });
        };
        match &self.stage {
            Stage::Start => out.push(0),
            Stage::Exchange(exchange) => {
                out.push(1);
                exchange.encode(out);
            }
            Stage::Formation(formation) => {
                out.push(2);
                formation.encode(out);
            }
            Stage::Recruits(run) => {
                out.push(3);
                run.encode(out);
            }
            Stage::Dwelling => out.push(4),
            Stage::Grow => out.push(5),
            Stage::Grown(run) => {
                out.push(6);
                run.encode(out);
            }
            Stage::Guild => out.push(7),
            Stage::Pay(p, payment) => {
                out.push(8);
                purchase(out, p);
                payment.encode(out);
            }
            Stage::Buy(p) => {
                out.push(9);
                purchase(out, p);
            }
            Stage::Book => out.push(10),
            Stage::Merchants => out.push(11),
            Stage::Stock => out.push(12),
            Stage::Received => out.push(13),
            Stage::Smith(at) => out.extend_from_slice(&[14, *at]),
            Stage::Machine(at, building) => out.extend_from_slice(&[15, *at, building.raw()]),
            Stage::University => out.push(16),
            Stage::Learning => out.push(17),
            Stage::Open => out.push(18),
            Stage::Over => out.push(19),
            Stage::Merge => out.push(20),
            Stage::Reset => out.push(21),
            Stage::Owner => out.push(22),
            Stage::Given(garrison) => {
                out.push(23);
                out.extend_from_slice(&garrison.raw().to_le_bytes());
            }
            Stage::Returned(garrison) => {
                out.push(24);
                out.extend_from_slice(&garrison.raw().to_le_bytes());
            }
            Stage::Upgrades(at) => out.extend_from_slice(&[25, *at]),
            Stage::Bonus => out.push(26),
        }
    }

    /// The visit [`Self::encode`] wrote, if the bytes are one's (a building past a record's most
    /// refused).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let town = TownId::new(u16::from_le_bytes(reader.take()?));
        let moves = reader.flag()?;
        let held = reader.flag()?;
        let building = |reader: &mut Reader<'_>| {
            let [raw] = reader.take()?;
            BuildingId::from_index(raw.into())
        };
        let purchase = |reader: &mut Reader<'_>| {
            let building = building(reader)?;
            let cost = read_ints(reader)?;
            let [after] = reader.take()?;
            let after = match after {
                u8::MAX => After::Book,
                0xFE => After::Stock,
                0xFD => After::Merchants,
                at => After::Smith(at),
            };
            Some(Purchase {
                building,
                cost,
                after,
            })
        };
        let stage = match reader.take()? {
            [0] => Stage::Start,
            [1] => Stage::Exchange(Exchange::decode(reader)?),
            [2] => Stage::Formation(Formation::decode(reader)?),
            [3] => Stage::Recruits(Run::decode(reader)?),
            [4] => Stage::Dwelling,
            [5] => Stage::Grow,
            [6] => Stage::Grown(Run::decode(reader)?),
            [7] => Stage::Guild,
            [8] => {
                let p = purchase(reader)?;
                Stage::Pay(p, Payment::decode(reader)?)
            }
            [9] => Stage::Buy(purchase(reader)?),
            [10] => Stage::Book,
            [11] => Stage::Merchants,
            [12] => Stage::Stock,
            [13] => Stage::Received,
            [14] => Stage::Smith(reader.take::<1>()?[0]),
            [15] => {
                let [at] = reader.take()?;
                Stage::Machine(at, building(reader)?)
            }
            [16] => Stage::University,
            [17] => Stage::Learning,
            [18] => Stage::Open,
            [19] => Stage::Over,
            [20] => Stage::Merge,
            [21] => Stage::Reset,
            [22] => Stage::Owner,
            [23] => Stage::Given(reader.hero()?),
            [24] => Stage::Returned(reader.hero()?),
            [25] => Stage::Upgrades(reader.take::<1>()?[0]),
            [26] => Stage::Bonus,
            _ => return None,
        };
        Some(Self {
            hero,
            town,
            moves,
            held,
            stage,
        })
    }
}

/// The Artifact Merchants' building of `record`'s faction (the original's 17) in a Tower or a
/// Dungeon (the original's towns 2 and 5), none in another town.
fn merchants_of(rules: &crate::GameRuleset, record: &Town) -> Option<BuildingId> {
    let faction = record.faction();
    rules
        .towns()
        .town(faction)
        .and_then(|r| r.building_by_original_id(MERCHANTS))
        .filter(|_| MERCHANT_TOWNS.contains(&faction.raw()))
}

impl Visit {
    /// The stage after the Artifact Merchants (`ai_town_visit` 0x5258D1: the difficulty above
    /// Easy): with a garrison hero (the town's, read at the visit's start, 0x52544C), the two
    /// heroes' artifact exchange, the visitor's offered to the garrison hero (0x5258EC), then the
    /// garrison hero's back (0x5258F5), each `ai_heroes_artifact_exchange` 0x433FE0 as at a
    /// meeting ([`equip::exchanged`], CPU-ART-014), then the war machines; at Easy the University.
    /// The exchange is the engine's rule for a player not human (TWN-ROW-006: `TWN-QUIRK-40`'s
    /// flag, `faithful` on, AI-Q50): where the engine does not admit it (the flag off) the policy
    /// plays as a human and moves no artifact between the two. So does the fair variant wherever it
    /// plays (AI-Q101): a human moves them only at a meeting on the map.
    // rule: CPU-TWN-026
    fn machines(&self, ctx: &Ctx<'_>) -> Stage {
        let (state, rules) = (ctx.state, ctx.rules);
        if state.adventure().difficulty() == 0 {
            return Stage::University;
        }
        let garrison = state.adventure().town_hero(self.town).map(|on| on.id);
        garrison
            .filter(|&garrison| {
                ctx.fog == SearchFog::Computer
                    && crate::town::exchange::admits(
                        state,
                        rules,
                        ctx.player,
                        (self.hero, garrison),
                    )
            })
            .map_or(Stage::Smith(0), Stage::Given)
    }
}

/// The price the computer pays for `artifact` at a market of `count` Marketplaces as `trader`
/// (`ai_artifact_market_price` 0x524550's choice; CPU-TWN-023): the window's trader's prices
/// (`MarketParams::trader_artifact_price`: since E09 T89b2 a town's merchants give a computer
/// player the original computer's own, one unit less at most, TWN-MKT-006, since E12 T41 a Black
/// Market's window too, ADV-MKT-007): in gold (the market's cost resource) its price; then, for
/// each other resource in order whose price the treasury `stock` holds, that one when its weighed
/// worth is not above the cheapest so far (the later on ties). None without a price in gold (no
/// market parameters, no cost).
fn price(
    rules: &crate::GameRuleset,
    (artifact, count, trader): (ArtifactTypeId, u8, Trader),
    (stock, weights): (&[i32], &[SignedX87]),
) -> Option<(i32, ResourceId)> {
    rules.adventure().params().market().and_then(|market| {
        let gold = market.cost();
        let cost = rules
            .core()
            .artifact(artifact)
            .and_then(|a| a.cost.iter().find(|&&(r, _)| r == gold))
            .map_or(0, |&(_, c)| c);
        let in_ = |resource: ResourceId| {
            market
                .trader_artifact_price(trader, count, cost, resource)
                .map(|p| i32::try_from(p).unwrap_or(i32::MAX))
        };
        let weight = |resource: ResourceId| {
            weights
                .get(resource.index())
                .copied()
                .unwrap_or(SignedX87::ZERO)
        };
        let worth =
            |amount: i32, resource| SignedX87::int(amount.into()).times(weight(resource)).ftol();
        let p = in_(gold)?;
        let start = (worth(p, gold), p, gold);
        let resources = rules.core().resources().len();
        let (_, price, resource) = (0..=u16::MAX)
            .take(resources)
            .map(ResourceId::from_raw)
            .filter(|&r| r != gold)
            .fold(start, |best, resource| {
                let held = stock.get(resource.index()).copied().unwrap_or(0);
                match in_(resource).filter(|&amount| amount <= held) {
                    Some(amount) if worth(amount, resource) <= best.0 => {
                        (worth(amount, resource), amount, resource)
                    }
                    _ => best,
                }
            });
        Some((price, resource))
    })
}

/// Who buys from a stock (CPU-TWN-023; since E31 T4b a Black Market's too, CPU-ANS-009): the
/// game, the rules, the player and its turn's record (the weights).
#[derive(Clone, Copy)]
pub(super) struct Buyer<'b> {
    pub(super) state: &'b GameState,
    pub(super) rules: &'b crate::GameRuleset,
    pub(super) player: PlayerId,
    pub(super) record: &'b super::start::Record,
}

impl<'b> Buyer<'b> {
    /// The errand's buyer.
    fn of(ctx: &'b Ctx<'_>) -> Self {
        Self {
            state: ctx.state,
            rules: ctx.rules,
            player: ctx.player,
            record: ctx.record,
        }
    }
}

/// A stock's entries, each its index and its artifact (none: sold or empty), the count of
/// Marketplaces its prices are at and (E09 T89b2) the window's trader.
pub(super) type Stock<'s> = (&'s [(u8, Option<ArtifactTypeId>)], u8, Trader);

/// The Artifact Merchants' entries (`h3_adventure::AdventureState::merchants_stock`) by index.
fn merchants_entries(state: &GameState) -> Vec<(u8, Option<ArtifactTypeId>)> {
    (0..=u8::MAX)
        .zip(state.adventure().merchants_stock().iter().copied())
        .collect()
}

/// The count and the trader of the prices in a town's market window (E09 T89b2).
fn window(ctx: &Ctx<'_>) -> (u8, Trader) {
    (
        crate::town::market::count(ctx.state, ctx.rules, ctx.player),
        crate::town::market::trader(ctx.state, ctx.rules, ctx.player),
    )
}

/// The classes of the Artifact Merchants' stock (the town part's, TWN-STK-001; none without its
/// parameters).
fn merchants_classes(rules: &crate::GameRuleset) -> &[ArtifactClass] {
    (rules.towns().params()).map_or(&[], |params| &params.merchants_stock)
}

/// What each artifact of a stock (the Artifact Merchants', a Black Market's) is worth to its
/// buyer (CPU-TWN-022, -023, CPU-ANS-009): the player's treasury, its weights and its heroes, read
/// once for all of them, and the count and the trader the prices are at.
struct Nets<'b> {
    rules: &'b crate::GameRuleset,
    weights: &'b [SignedX87],
    treasury: Vec<i32>,
    heroes: Vec<Valued<'b>>,
    prices: (u8, Trader),
}

impl<'b> Nets<'b> {
    /// `buyer`'s, on its record's `weights`, at `prices`.
    fn new(buyer: Buyer<'b>, weights: &'b [SignedX87], prices: (u8, Trader)) -> Self {
        let Buyer {
            state,
            rules,
            player,
            record,
        } = buyer;
        Self {
            rules,
            weights,
            treasury: treasury(state, player),
            heroes: artifacts::players_heroes(state, rules, (record, weights), (player, &[])),
            prices,
        }
    }

    /// The resource `artifact` is paid in and its net to the player, where the resources `left`
    /// cover its price: the price as a human pays it ([`price`]); the net its value to the player
    /// (`ai_artifact_value_to_player` 0x433AA0, [`artifacts::value_to_player`]) less the price at
    /// its resource's weight, truncated.
    fn of(&self, artifact: ArtifactTypeId, left: &[i32]) -> Option<(ResourceId, i32)> {
        let (count, trader) = self.prices;
        let wallet = (&self.treasury[..], self.weights);
        let (amount, resource) = price(self.rules, (artifact, count, trader), wallet)
            .filter(|&(amount, r)| amount <= left.get(r.index()).copied().unwrap_or(0))?;
        let value = artifacts::value_to_player(&self.heroes, ArtifactInstance::from(artifact));
        let weight = self.weights.get(resource.index()).copied();
        let net = SignedX87::int(value.into())
            .minus(SignedX87::int(amount.into()).times(weight.unwrap_or(SignedX87::ZERO)))
            .ftol();
        Some((resource, net))
    }

    /// The purchase of `artifact` (CPU-TWN-023): the resource it is paid in and its net, where
    /// that is above 0 and the treasury covers the price.
    fn purchase(&self, artifact: ArtifactTypeId) -> Option<(ResourceId, i32)> {
        self.of(artifact, &self.treasury)
            .filter(|&(_, net)| net > 0)
    }
}

/// The stock's worth to the Artifact Merchants' building at `town` (CPU-TWN-022): the sum of each
/// entry's net, at least 0, whose price the resources `left` after the building cover
/// ([`Nets::of`]). A stock the state does not hold (CPU-TWN-029): 0 while the merchants of another
/// town of the player's stand; else what their window last showed (`stock::Seen`), never seen the
/// mean of its classes' artifacts' ([`stock::guess`]).
// rule: CPU-TWN-029
fn worth(ctx: &Ctx<'_>, town: TownId, left: &[i32]) -> i32 {
    let (state, rules) = (ctx.state, ctx.rules);
    let weights = ctx.record.weights(rules);
    let nets = Nets::new(Buyer::of(ctx), &weights, window(ctx));
    let net = |artifact| nets.of(artifact, left).map_or(0, |(_, net)| net.max(0));
    let entries = merchants_entries(state);
    if entries.is_empty() {
        let selling = |town| (state.towns().get(town)).is_some_and(|other| sells(rules, other));
        if towns_of(state, ctx.player).any(|other| other != town && selling(other)) {
            return 0;
        }
        return match ctx.record.seen.merchants() {
            Some(left) => (left.iter()).fold(0, |sum: i32, &it| sum.wrapping_add(net(it))),
            None => stock::guess(state, rules, merchants_classes(rules), net),
        };
    }
    entries
        .into_iter()
        .filter_map(|(_, artifact)| artifact)
        .fold(0_i32, |sum, artifact| sum.wrapping_add(net(artifact)))
}

/// Whether the merchants' building of `record` stands ([`merchants_of`]).
fn sells(rules: &crate::GameRuleset, record: &Town) -> bool {
    merchants_of(rules, record).is_some_and(|building| record.built().contains(building))
}

/// Whether the visitor of the town `record` opens the market window to see a stock the state does
/// not hold (CPU-TWN-029): the window shows it (`h3_towns::check_market` with a hero: the
/// merchants standing) and it may hold a purchase, some artifact passing the purchase's tests
/// ([`Nets::purchase`]) of those their window last showed (`stock::Seen`), never seen of its
/// classes' (`stock::pool`, a public fact). So a window that sells the player nothing shows it at
/// least one artifact fewer than it knew of, and is not opened again for the same.
// rule: CPU-TWN-029
fn opens(ctx: &Ctx<'_>, record: &Town) -> bool {
    let (state, rules) = (ctx.state, ctx.rules);
    let shows = h3_towns::check_market(record, rules.towns(), true);
    if !shows.is_ok_and(|offer| offer.merchants) {
        return false;
    }
    let weights = ctx.record.weights(rules);
    let nets = Nets::new(Buyer::of(ctx), &weights, window(ctx));
    let buys = |artifact| nets.purchase(artifact).is_some();
    match ctx.record.seen.merchants() {
        Some(left) => left.iter().any(|&artifact| buys(artifact)),
        None => ArtifactClass::ALL.into_iter().any(|class| {
            merchants_classes(rules).contains(&class) && stock::pool(state, rules, class).any(buys)
        }),
    }
}

/// The stock's entry the next purchase takes and the resource it pays in (CPU-TWN-023): of the
/// entries whose price the treasury covers, the greatest net above 0 ([`Nets::purchase`]), the
/// first on ties.
pub(super) fn chosen(
    buyer: Buyer<'_>,
    (entries, count, trader): Stock<'_>,
) -> Option<(u8, ResourceId)> {
    let weights = buyer.record.weights(buyer.rules);
    let nets = Nets::new(buyer, &weights, (count, trader));
    entries
        .iter()
        .filter_map(|&(entry, artifact)| Some((entry, nets.purchase(artifact?)?)))
        .min_by_key(|&(_, (_, net))| core::cmp::Reverse(net))
        .map(|(entry, (resource, _))| (entry, resource))
}

/// A cost's worth to the player (`ai_resources_value` 0x526C70, as `objects::resources_value`):
/// each resource's cost at its weight added to the sum, truncated at each.
fn weighed(ctx: &Ctx<'_>, cost: &[i32]) -> i32 {
    let weights = ctx.record.weights(ctx.rules);
    cost.iter().zip(&weights).fold(0_i32, |sum, (&c, &weight)| {
        SignedX87::int(c.into())
            .times(weight)
            .plus(SignedX87::int(sum.into()))
            .ftol()
    })
}

/// The levels and the slots the upgrades walk (0x52555C: the upgraded dwellings 37 to 43; the
/// hero's seven slots, 0x52558F).
const UPGRADE_LEVELS: u8 = 7;

/// The hero's slots an upgrade reads (0x52558F: seven).
const UPGRADE_SLOTS: u8 = 7;

/// The visit's next upgrade from position `at` (`ai_town_visit` 0x5253D0 at 0x52555C to 0x5256A2;
/// CPU-TWN-027), the positions a level's place in the town's record times seven plus a slot: in
/// the original's order, the levels first, then the hero's slots, the first stack whose creature
/// is the town's base creature of that level, the level's upgraded dwelling ever built
/// (`h3_towns::TownUpgrades`, TWN-UPG-001), and whose cost difference to the upgrade times its
/// count, per resource in 32 bits and signed (never clamped at 0), the treasury covers in every
/// resource; the human's `TownCommand::Upgrade` of the visitor's stack (the whole stack, its
/// count kept), given when the engine's price (`h3_towns::upgrade_price`) is within the treasury
/// too. Its position plus one and the step; none past the last. A part of a stack, the upper
/// bar's and the garrison hero's are never upgraded.
// rule: CPU-TWN-027
fn upgrade(
    ctx: &Ctx<'_>,
    (hero, town): (HeroId, TownId),
    record: &Town,
    at: u8,
) -> Option<(u8, Step)> {
    let (state, rules) = (ctx.state, ctx.rules);
    let army = state
        .adventure()
        .hero(hero)
        .map_or(&[][..], |h| &h.army[..]);
    let upgrades = h3_towns::town_upgrades(record, rules.towns());
    let stock = treasury(state, ctx.player);
    let held = |r: usize| stock.get(r).copied().unwrap_or(0);
    (at..UPGRADE_LEVELS * UPGRADE_SLOTS).find_map(|position| {
        let (level, slot) = (position / UPGRADE_SLOTS, position % UPGRADE_SLOTS);
        let stack = army.iter().find(|stack| stack.slot == slot)?;
        let target = upgrades
            .level_target(stack.creature)
            .filter(|&(l, _)| l == level)
            .map(|(_, target)| target)?;
        let count = i32::from_ne_bytes(stack.count.to_ne_bytes());
        let (from, to) = (
            creature_costs(rules, stack.creature),
            creature_costs(rules, target),
        );
        let covers = to.iter().enumerate().all(|(r, &cost)| {
            let more = cost.wrapping_sub(from.get(r).copied().unwrap_or(0));
            more.wrapping_mul(count) <= held(r)
        });
        let price: Vec<(ResourceId, u32)> =
            h3_towns::upgrade_price(rules.core(), (stack.creature, target), stack.count).collect();
        let pays = covers && state.can_pay(ctx.player, &price);
        pays.then_some((position.wrapping_add(1), Step::Upgrade(town, slot, target)))
    })
}

/// The purchase paid with trades first (`ai_pay_with_trades` 0x42A470 with its count 1: the
/// guild's at 0x42BFF7, `town_buy`'s computer hook `ai_town_buy_hook` 0x526D20 for a smith's):
/// the payment's stage, or the purchase's tests at once when it trades nothing.
fn paid(ctx: &mut Ctx<'_>, purchase: Purchase) -> Stage {
    match Payment::start(ctx, purchase.cost.clone(), 1) {
        Some(payment) => Stage::Pay(purchase, payment),
        None => Stage::Buy(purchase),
    }
}

/// The hero's own morale (`hero_morale` 0x4E39B0 clamped; `towns::morale`), 0 for a hero not on the
/// map.
fn hero_morale(ctx: &Ctx<'_>, hero: HeroId) -> i16 {
    let state = ctx.state;
    let on_map = state.adventure().hero(hero);
    on_map.zip(state.hero(hero)).map_or(0, |(on_map, details)| {
        towns::morale(state, ctx.rules, Fighter { on_map, details })
    })
}

/// `f` of the hero's reads (`artifacts::Valued` on the turn's record and its weights, its caster
/// record); `f`'s default for a hero not on the map.
fn with_valued<T: Default>(ctx: &Ctx<'_>, hero: HeroId, f: impl FnOnce(&Valued<'_>) -> T) -> T {
    let (state, rules) = (ctx.state, ctx.rules);
    let on_map = state.adventure().hero(hero);
    on_map
        .zip(state.hero(hero))
        .map_or_else(T::default, |(on_map, details)| {
            let fighter = Fighter { on_map, details };
            let weights = ctx.record.weights(rules);
            let caster = spells::record(state, rules, fighter);
            let valued = Valued::with(state, rules, (ctx.record, &weights), (fighter, caster));
            f(&valued)
        })
}

/// Whether the treasury covers `cost` in every resource (`current_player_can_pay_building`
/// 0x461130's test).
fn pays(ctx: &Ctx<'_>, cost: &[i32]) -> bool {
    let stock = treasury(ctx.state, ctx.player);
    let at = |r: usize| stock.get(r).copied().unwrap_or(0);
    cost.iter().enumerate().all(|(r, &c)| at(r) >= c)
}

/// Whether the town's hall offers `building` payable now (`TownCommand::Build`'s test).
fn offered(ctx: &Ctx<'_>, town: TownId, building: BuildingId) -> bool {
    let offer = ctx.state.town_offer(ctx.rules, ctx.player, town);
    offer.is_some_and(|offer| offer.payable.contains(building))
}

/// The Grail's building the visitor's Grail builds as the visit begins (`ai_town_visit` 0x5253D0
/// at 0x5253DD to 0x525447; CPU-TWN-025): when the hero carries the Grail (`hero_has_artifact`
/// with the original's artifact 2, worn or in its backpack) and the town's Grail's building (the
/// original's 26) does not stand, the building when the hall offers it (`town_building_allowed`
/// 0x5C12A0: the faction lists it and it is not forbidden; the human's `TownCommand::Build`, free
/// and on any day, TWN-GRB-001). No day's mark, owner, difficulty or other hero is read: only the
/// visitor's Grail. The build takes the Grail and tests the Grail's victory as the original's
/// `hero_take_artifact`, `town_build_effects` with the mark and the visit, `victory_grail_test`
/// and `scenario_condition_met` do.
// rule: CPU-TWN-025
fn grail(ctx: &Ctx<'_>, (hero, town): (HeroId, TownId), record: &Town) -> Option<BuildingId> {
    let state = ctx.state;
    let carried = state
        .hero(hero)
        .is_some_and(|details| towns::carries(details, towns::GRAIL));
    let part = ctx.rules.towns().town(record.faction());
    part.and_then(|part| part.building_by_original_id(build::GRAIL))
        .filter(|&building| {
            carried && !record.built().contains(building) && offered(ctx, town, building)
        })
}

/// `town_can_buy` 0x5C0D20: the town not marked (its day's mark or the policy's kept one) and
/// `building` buildable now.
fn can_buy(ctx: &Ctx<'_>, (town, record): (TownId, &Town), building: BuildingId) -> bool {
    !build::marked(ctx.state, ctx.kept, town)
        && buildable_now(ctx.state, ctx.rules, ctx.player, (town, record)).contains(building)
}

/// The cost by resource of the war machine `building` sells: its machine's creature's.
fn machine_cost(ctx: &Ctx<'_>, record: &Town, building: BuildingId) -> Option<Vec<i32>> {
    let rules = ctx.rules;
    rules
        .towns()
        .town(record.faction())
        .and_then(|part| part.building(building))
        .and_then(|b| b.war_machine)
        .and_then(|artifact| rules.core().artifact(artifact))
        .and_then(|artifact| artifact.war_machine)
        .map(|creature| creature_costs(rules, creature))
}

/// The visit's dwelling (`ai_town_visit_recruit` 0x42BA60 at 0x42BBEC to 0x42BDE0; CPU-TWN-017):
/// none when the town is marked (its day's mark or the policy's kept one) or on Easy for a player
/// whose team has no human; else of the base dwellings (the original's 30 to 36, in that order)
/// buildable now whose cost the treasury covers in every resource, the one whose purchase of a
/// week's growth of its level's creature (its own growth, not free) is worth most above 0 to the
/// hero's army with the upper bar as the spare and the treasury less the cost
/// (`Plan::purchase_value`, the costs not weighed), the first on ties.
// rule: CPU-TWN-017
fn dwelling(ctx: &Ctx<'_>, (hero, town): (HeroId, TownId), record: &Town) -> Option<BuildingId> {
    let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
    let easy_alone = state.adventure().difficulty() == 0 && !build::team_has_human(state, player);
    if build::marked(state, ctx.kept, town) || easy_alone {
        return None;
    }
    let army = state
        .adventure()
        .hero(hero)
        .map_or(&[][..], |h| &h.army[..]);
    let upper = state.adventure().upper_bar(town);
    let now = buildable_now(state, rules, player, (town, record));
    let factions = super::armies::alliance_factions(rules);
    let join = super::armies::joined(&factions, wears_alliance(state, player));
    let morale = hero_morale(ctx, hero);
    let stock = treasury(state, player);
    let parts = rules.towns().town(record.faction());
    let valued = DWELLINGS.enumerate().filter_map(|(level, original)| {
        let (part, building) =
            parts.and_then(|p| p.building_by_original_id(original).map(|b| (p, b)))?;
        // The level's first line (E09 T91d2b; SoD: line `level + 1`).
        // stub: TWN-STUB-28 (a level of several lines read by its first)
        let line = u8::try_from(level + 1)
            .ok()
            .and_then(|l| part.first_line(l));
        let creature = line.map(|(_, c)| c.base());
        let info = creature.and_then(|c| rules.core().creature(c).map(|i| (c, i.growth)));
        let cost = part.building(building).map_or(Vec::new(), |b| {
            cost_of((rules.core(), rules.towns()), record.faction(), b)
        });
        let after: Vec<i32> = (0..stock.len().max(cost.len()))
            .map(|r| {
                let held = stock.get(r).copied().unwrap_or(0);
                held.wrapping_sub(cost.get(r).copied().unwrap_or(0))
            })
            .collect();
        let (creature, growth) = info.filter(|_| now.contains(building))?;
        if after.iter().any(|&left| left < 0) {
            return None;
        }
        let offer = Offer {
            creature,
            count: short(i32::from(growth)),
            free: false,
        };
        let mut plan = Plan::new(rules, &[], vec![offer]).unweighed();
        let value = plan.purchase_value((army, Some(upper)), after, (join, morale));
        Some((value, building))
    });
    // The first of the greatest above 0 (`min_by_key`'s first on ties).
    valued
        .filter(|&(value, _)| value > 0)
        .min_by_key(|&(value, _)| core::cmp::Reverse(value))
        .map(|(_, building)| building)
}

/// The guild's purchase (`ai_town_guild_buy` 0x42BEB0; CPU-TWN-018): the next level L (the town's
/// guild level, `h3_towns::guild_level`, as the original's building id) unless it is the sixth or
/// more, or L reaches the hero's Wisdom plus 2, or the town cannot buy it ([`can_buy`]); the
/// hero's Spell Power and Knowledge (the worn artifacts', their signed byte) both 3 or more, or,
/// for the first level only, neither Dispel nor Cure among its available spells; then, unless L is
/// the first and the record's means reach its demand in the first and the third resource (wood and
/// ore), none when another of the player's towns has a higher guild below the hero's limit whose
/// next level it can buy. Its cost as the original reads it.
// rule: CPU-TWN-018
fn guild(ctx: &Ctx<'_>, (hero, town): (HeroId, TownId), record: &Town) -> Option<Purchase> {
    let (state, rules) = (ctx.state, ctx.rules);
    let part = rules.towns();
    let level = h3_towns::guild_level(record, part);
    let faction = part.town(record.faction());
    let next = faction.and_then(|f| f.building_by_original_id(level));
    state
        .hero(hero)
        .zip(faction.zip(next))
        .and_then(|(details, (faction, building))| {
            let wisdom = details
                .skills
                .iter()
                .find(|&&(s, _)| s == WISDOM)
                .map_or(0, |&(_, l)| i32::from(l));
            let limit = wisdom.wrapping_add(LEVELS_WITHOUT_WISDOM);
            let learns = level < GUILD_LEVELS && i32::from(level) < limit;
            if !(learns && can_buy(ctx, (town, record), building)) {
                return None;
            }
            let [_, _, power, knowledge] = h3_heroes::primary_skills(details, rules.core());
            let caster = [power, knowledge]
                .iter()
                .all(|&v| i8::from_ne_bytes([v]) >= CASTER);
            let available = h3_heroes::available_spells(details, rules.core()).unwrap_or_default();
            let has_first = FIRST_LEVEL_SPELLS.iter().any(|s| available.contains(s));
            if !caster && (level > 0 || has_first) {
                return None;
            }
            let at = |list: &[i32], r: usize| list.get(r).copied().unwrap_or(0);
            let (means, demand) = (&ctx.record.means, &ctx.record.demand);
            let covered = at(means, 0) >= at(demand, 0) && at(means, 2) >= at(demand, 2);
            let higher = |other: TownId| {
                state.towns().get(other).is_some_and(|theirs| {
                    let guild = h3_towns::guild_level(theirs, part);
                    let next = part
                        .town(theirs.faction())
                        .and_then(|r| r.building_by_original_id(guild));
                    guild > level
                        && i32::from(guild) < limit
                        && next.is_some_and(|b| can_buy(ctx, (other, theirs), b))
                })
            };
            if (level > 0 || !covered) && towns_of(state, ctx.player).any(higher) {
                return None;
            }
            let cost = faction.building(building).map_or(Vec::new(), |b| {
                cost_of((rules.core(), part), record.faction(), b)
            });
            Some(Purchase {
                building,
                cost,
                after: After::Book,
            })
        })
}

/// Whether the visit buys the hero a spell book (0x5254C2 to 0x525531; CPU-TWN-019): the town's
/// guild stands, the treasury covers the book's price (the part's; the original's 500 gold) and the
/// hero wears no spell book (artifact 0, `hero_wears_artifact`).
// rule: CPU-TWN-019
fn book(ctx: &Ctx<'_>, (hero, _): (HeroId, TownId), record: &Town) -> bool {
    let (state, rules) = (ctx.state, ctx.rules);
    let price = h3_towns::check_spell_book(record, rules.towns());
    let wears = state
        .hero(hero)
        .is_some_and(|details| h3_heroes::wears_spell_book(details, rules.core()));
    price.is_ok_and(|price| state.can_pay(ctx.player, price)) && !wears
}

/// The skill the University's first purchase would take (`ai_university` 0x524ED0's tests before
/// its loop; CPU-TWN-021): none unless the town's University stands (`h3_towns::check_university`),
/// the hero knows fewer than the most skills and the treasury holds 2 000 gold ([`learned`]).
// rule: CPU-TWN-021
fn university(ctx: &Ctx<'_>, (hero, _): (HeroId, TownId), record: &Town) -> Option<SkillId> {
    let stands = h3_towns::check_university(record, ctx.rules.towns()).is_ok();
    let room = ctx
        .state
        .hero(hero)
        .is_some_and(|details| details.skills.len() < MAX_HERO_SKILLS);
    learned(ctx, hero).filter(|_| stands && room)
}

/// The skill `ai_university` 0x524ED0's loop learns next (CPU-TWN-021; the visit buys it only where
/// the engine's University lists the purchase: the original's loop, its skill count tested once,
/// pays 2 000 gold for a ninth skill `hero_learn_secondary_skill` 0x4E22D0 refuses, survey §5.5
/// #84, which the human's University cannot): none while the treasury
/// holds less than 2 000 gold; else of the part's four skills, in their order, those the hero's
/// class may get (a weight above 0), it lacks and it would take (`computer_takes_new_skill`), the
/// one of greatest value (`computer_skill_value`, the flag-set path's reads), at least 0 (a skill
/// worth 0 bought: survey §5.5 #32, a slip behind AI-QUIRK-1; without the flag above 0), the last
/// on ties.
// rule: CPU-TWN-021
fn learned(ctx: &Ctx<'_>, hero: HeroId) -> Option<SkillId> {
    let offered = ctx
        .rules
        .towns()
        .params()
        .map_or(&[][..], |p| &p.university_skills[..]);
    with_valued(ctx, hero, |valued| {
        let asked = Asked {
            hero: valued,
            record: ctx.record,
        };
        learned_of(asked, offered)
    })
}

/// [`learned`]'s pick of the skills `offered` for the asked hero (since E31 T4b a University's on
/// the map too, CPU-ANS-009).
// rule: CPU-TWN-021
pub(super) fn learned_of(asked: Asked<'_, '_>, offered: &[SkillId]) -> Option<SkillId> {
    if asked.gold() < UNIVERSITY_GOLD {
        return None;
    }
    let rules = asked.hero.rules;
    let (core, slips) = (rules.core(), super::slips(rules));
    let hero = asked.fighter();
    let details = hero.details;
    let gains = asked.values().spells;
    let reads = skills::reads(asked.state(), rules, hero, &gains, asked.record);
    let class = core
        .hero_type(details.hero_type)
        .and_then(|h| core.hero_class(h.class));
    let weighed = |skill: SkillId| {
        class.is_some_and(|c| c.skill_weights.iter().any(|&(s, w)| s == skill && w > 0))
    };
    let lacks = |skill: SkillId| details.skills.iter().all(|&(s, _)| s != skill);
    // The last of the greatest on ties (`max_by_key`'s), from 0.
    offered
        .iter()
        .copied()
        .filter(|&skill| {
            weighed(skill) && lacks(skill) && computer_takes_new_skill(details, core, &reads, skill)
        })
        .map(|skill| (computer_skill_value(details, core, &reads, skill), skill))
        .filter(|&(value, _)| value > 0 || (slips && value == 0))
        .max_by_key(|&(value, _)| value)
        .map(|(_, skill)| skill)
}
