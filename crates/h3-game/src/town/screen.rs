//! The town screen's facts asked (TWN-VEW-008; E09 T90a, the town epic's design note §168.1,
//! §168.2, decision 327 (a); MCL-Q300, MCL-Q303): what the original's town screen draws beside
//! the town's view, computed at each ask, never kept or told: the ship at the Shipyard (the
//! original's `town_ship_update` 0x5BF210 at every `town_screen_load`) and the growth box's parts
//! (`town_dwelling_growth` 0x5BFB60 at every `RefreshScreen`), since E24 M7 R6 the upgrades its
//! creature dialogs offer (`creature_dialog` 0x4C6C50 with the town), since E24 M7 T9 the heroes
//! of an ally there, as the bars and their dialogs show them (TWN-VEW-009). A client asks at each
//! load of its town screen and after each command it sends from it; nothing it shows changes
//! between (other players act outside its turn).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, QuestLogEntry};
use h3_content::{Formation, HeroTypeId};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_towns::{Counts, Town};

use super::command::{Access, access};
use super::growth::inputs_of;
use super::market::{MerchantsView, merchants};
use super::upgrade::{UpgradeOffer, offered};
use crate::facts::{hero_facts_of, stacks_in_town};
use crate::{GameRuleset, GameState, HeroFacts, StackFacts};

/// What a town's screen shows beside its view (TWN-VEW-008; E09 T90a, design §168.1, §168.2):
/// the facts its owner (or since E24 M8 a player of its team) sees there and no view holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownScreenView {
    /// Whether the screen draws the ship (the original's building 20): a building of role
    /// `shipyard` standing and the town's spot taken (an empty boat on it, or any hero there,
    /// in a boat or by Water Walk; TWN-SHY-001's spot, [`h3_adventure::AdventureState::free_town_boat_spot`]
    /// none while the map gives the town a spot). Never stored (T-27, decision 207): at each ask
    /// it equals the original's at a load.
    pub ship: bool,
    /// Each creature index's growth a week as the town's cells show it ([`h3_towns::growth`] with
    /// the town's inputs; 0 at an index without its dwelling), by the part's
    /// [`h3_towns::TownRuleset::indexes`] (E09 T91e, design §169; SoD's 14).
    pub growth: Counts,
    /// The town's growth inputs (TWN-GRO-001): the owner's Statue share in basis points, the
    /// town's heroes' Legion by level, the owner's dwellings on the map by index; `owned` always
    /// set. The growth box's lines follow from them and the town (the Statue's is (g + the
    /// castle's) × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the dwellings'
    /// `dwellings[index]`, the Grail's the rest).
    pub inputs: GrowthInputs,
    /// The upgrades of the bars' stacks the asking player may give (E24 M7 R6; TWN-UPG-001), as
    /// `TownCommand::Upgrade` takes them in its turn: its own town's upper bar's and visitor's, at
    /// an ally's its visitor's alone; each with its price and whether its treasury holds it.
    pub upgrades: Vec<UpgradeOffer>,
    /// The Artifact Merchants as the asking player's market window there shows them (MCL-Q315
    /// (a)): the stock with its prices and what its hero sells there, on any turn; none where its
    /// `TownCommand::Market` would show no stock (no visitor of its, no merchants standing).
    pub merchants: Option<MerchantsView>,
    /// Another player's heroes at the town, an ally's of the asking player, as the bars and their
    /// dialogs show them (TWN-VEW-009; E24 M7 T9): the garrison hero, then the visitor; none of the
    /// asking player's own, which its view holds whole.
    pub allies: Vec<AllyHeroView>,
}

/// An ally's hero at a town whose screen the asking player may open, as the original's town screen
/// shows it (TWN-VEW-009; E24 M7 T9): told with the town's screen, at the ask alone, while the hero
/// stands there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllyHeroView {
    /// The hero.
    pub id: HeroId,
    /// Its hero type: its name, class and portrait.
    pub hero_type: HeroTypeId,
    /// Its army by slot, exact, as the town's bar shows it.
    pub army: Vec<ArmyStack>,
    /// What shows of it by its bar.
    pub seen: AllySeen,
}

/// What the town screen shows of an ally's hero beside its army, by its bar (TWN-VEW-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllySeen {
    /// The visitor of the asking player's own town: its portrait opens no hero screen on the town's
    /// (the original only selects one not the viewing player's), its quick view is the map's; on the
    /// Kingdom Overview's row of the town it opens it (0x51F523, no owner's test).
    Visitor {
        /// Each stack's numbers with the hero and the town: its dialog's under the right button.
        stacks: Vec<StackFacts>,
        /// Whether the town's Mage Guild offers it a spell book for the asking player's gold
        /// (TWN-GLD-007: it wears none, the guild stands).
        book: bool,
        /// What its hero screen shows.
        screen: AllyScreen,
    },
    /// The garrison hero of an ally's town a hero of the asking player's visits: its portrait opens
    /// its hero screen.
    Held {
        /// Its details. The levels last offered (HER-LVL-004) are no screen's: `h3-protocol` tells
        /// none of them, nor the base primary skills ([`HeroFacts::primary`]'s show) nor the
        /// spells (the book's own question, [`GameState::book_spells`]).
        details: Arc<HeroDetails>,
        /// Its facts as its owner has them (GAM-HER-004, [`crate::hero_facts_of`]).
        facts: HeroFacts,
        /// Its battle formation.
        formation: Formation,
        /// Its tactics flag.
        tactics: bool,
        /// Its owner's quest log ([`h3_adventure::AdventureState::quest_log`], ADV-QST-011): what its
        /// screen's Quest Log opens (E24 L5, MCL-Q331 (b)).
        quests: Vec<QuestLogEntry>,
    },
}

/// An ally's hero as its hero screen shows it (TWN-VEW-009): what [`AllySeen::Held`] tells of a
/// garrison hero, of a visitor (E24 L10: the Kingdom Overview's portrait).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllyScreen {
    /// Its details, as [`AllySeen::Held`]'s.
    pub details: Arc<HeroDetails>,
    /// Its facts as its owner has them (GAM-HER-004).
    pub facts: HeroFacts,
    /// Its battle formation.
    pub formation: Formation,
    /// Its tactics flag.
    pub tactics: bool,
    /// Its owner's quest log, as [`AllySeen::Held`]'s.
    pub quests: Vec<QuestLogEntry>,
}

/// The garrison hero of `player`'s ally in `town`, its owner's own, visited by a hero of
/// `player`'s ([`Access::Visit`]): its portrait opens its hero screen for the visitor's player.
fn held_ally(state: &GameState, player: PlayerId, town: TownId) -> Option<&HeroOnMap> {
    let visit = matches!(access(state, town, player), Ok(Access::Visit(_)));
    state.adventure().town_hero(town).filter(|_| visit)
}

/// The visitor of `player`'s own `town` that is its ally's.
fn visiting_ally(state: &GameState, player: PlayerId, town: TownId) -> Option<&HeroOnMap> {
    let own = matches!(access(state, town, player), Ok(Access::Own));
    let adventure = state.adventure();
    (adventure.town_visitor(town))
        .and_then(|visitor| adventure.hero(visitor))
        .filter(|on| own && on.owner != player && adventure.allied(on.owner, player))
}

/// The ally's hero `hero` where a town's screen or the Kingdom Overview's row of it opens its hero
/// screen for `player` (TWN-VEW-009, [`AllySeen`]): its spell book is opened from it (GAM-SPL-002).
// rule: TWN-VEW-009
pub(crate) fn shown_ally(state: &GameState, player: PlayerId, hero: HeroId) -> Option<&HeroOnMap> {
    (0..state.towns().len())
        .filter_map(|town| u16::try_from(town).ok())
        .map(TownId::new)
        .flat_map(|town| {
            [
                held_ally(state, player, town),
                visiting_ally(state, player, town),
            ]
        })
        .flatten()
        .find(|on| on.id == hero)
}

/// The ally's heroes at `player`'s screen of `town` ([`held_ally`], then [`visiting_ally`]).
// rule: TWN-VEW-009, ADV-QST-011
fn allies(
    state: &GameState,
    rules: &GameRuleset,
    (player, town, record): (PlayerId, TownId, &Town),
) -> Vec<AllyHeroView> {
    let (core, part) = (rules.core(), rules.towns());
    let view = |on: &HeroOnMap, hero_type, seen| AllyHeroView {
        id: on.id,
        hero_type,
        army: on.army.clone(),
        seen,
    };
    // Every hero on the map or in a garrison has its details in the store (GAM-HER-001).
    let of = |on: &HeroOnMap| state.heroes().get(usize::from(on.id.raw())).cloned();
    let quests =
        |on: &HeroOnMap| (state.adventure()).quest_log(rules.adventure(), state.heroes(), on.owner);
    let held = held_ally(state, player, town).and_then(|on| {
        let told = of(on).zip(hero_facts_of(state, rules, on.id));
        told.map(|(details, facts)| {
            let hero_type = details.hero_type;
            let seen = AllySeen::Held {
                details,
                facts,
                formation: on.formation,
                tactics: on.tactics,
                quests: quests(on),
            };
            view(on, hero_type, seen)
        })
    });
    let visitor = visiting_ally(state, player, town).and_then(|on| {
        let siege = h3_towns::siege(record, part);
        let given = (siege.morale(), siege.luck());
        let told = of(on).zip(stacks_in_town(state, rules, on, given));
        let told = told.zip(hero_facts_of(state, rules, on.id));
        told.map(|((details, stacks), facts)| {
            // rule: TWN-GLD-007
            let book = h3_towns::check_spell_book(record, part).is_ok()
                && h3_heroes::spell_book(core).is_some()
                && !h3_heroes::wears_spell_book(&details, core);
            let hero_type = details.hero_type;
            let screen = AllyScreen {
                details,
                facts,
                formation: on.formation,
                tactics: on.tactics,
                quests: quests(on),
            };
            view(
                on,
                hero_type,
                AllySeen::Visitor {
                    stacks,
                    book,
                    screen,
                },
            )
        })
    });
    held.into_iter().chain(visitor).collect()
}

/// A town's growth inputs as its screen lists them (TWN-GRO-001, TWN-VEW-008; E09 T90a): the
/// engine's [`h3_towns::GrowthInputs`] by the part's lengths (E09 T91e, design §169: the Legion
/// by [`h3_towns::TownRuleset::levels`], SoD's 7; the dwellings by
/// [`h3_towns::TownRuleset::indexes`], SoD's 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrowthInputs {
    /// Whether the town has an owner (the screen's: always).
    pub owned: bool,
    /// The owner's share a week more, in basis points of the base and the castle's.
    pub share_bp: u16,
    /// What each level grows more, from level 1 (the Legion's).
    pub legion: Counts,
    /// What each creature index grows more (the owner's dwellings on the map).
    pub dwellings: Counts,
}

impl GrowthInputs {
    /// The engine's `inputs` by `part`'s lengths.
    fn of(inputs: &h3_towns::GrowthInputs, part: &h3_towns::TownRuleset) -> Self {
        Self {
            owned: inputs.owned,
            share_bp: inputs.share_bp,
            legion: Counts::of(&inputs.legion, usize::from(part.levels())),
            dwellings: Counts::of(&inputs.dwellings, part.indexes()),
        }
    }
}

/// The facts of `town`'s screen as `player` sees them now (TWN-VEW-008; E09 T90a, design §168.1,
/// §168.2): `None` for a town the game does not have, and unless `player` is of its owner's team
/// (TWN-VEW-004's buildings rule, `view::tells_buildings`: MCL-Q195, from afar too; an own town by
/// `command::access`). In its turn or not, as [`GameState::town_offer`]; a pure function of the
/// state: nothing is drawn, kept or told. Every fact but the upgrades (E24 M7 R6), the
/// merchants (MCL-Q315) and the allies' heroes (E24 M7 T9) is the town's, the same for both
/// viewers.
// rule: TWN-VEW-008, TWN-SHY-001, TWN-GRO-001, TWN-UPG-001, TWN-MKT-004
#[must_use]
pub fn town_screen(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    town: TownId,
) -> Option<TownScreenView> {
    let record = state.towns().get(town)?;
    // An ally's from afar (MCL-Q195): the town's facts, no bar and no hero there its own.
    let tells = || super::view::tells_buildings(state, player, town);
    (access(state, town, player).is_ok() || tells()).then_some(())?;
    let (part, core, adventure) = (rules.towns(), rules.core(), state.adventure());
    let engine = inputs_of(state, rules, town);
    let growth = Counts::from_fn(part.indexes(), |at| {
        h3_towns::growth(record, part, core, at, &engine)
    });
    let inputs = GrowthInputs::of(&engine, part);
    // rule: TWN-SHY-001
    let ship = h3_towns::check_boat(record, part).is_ok()
        && adventure.map().town_boat_spot(town).is_some()
        && adventure.free_town_boat_spot(town).is_none();
    Some(TownScreenView {
        ship,
        growth,
        inputs,
        upgrades: offered(state, rules, player, (town, record)),
        merchants: merchants(state, rules, (town, player)),
        allies: allies(state, rules, (player, town, record)),
    })
}
