//! A town's facts from the engine's view (E24 M7 T3a; `docs/epics/E24-design-m7.md` §7.20): the
//! town screen in play reads the screen player's `GameObservation` (its towns' `TownBuildings`,
//! `TownOwnerFacts` and garrisons, its heroes) and the engine's own `GameRuleset` (the town part:
//! the buildings' original ids, what an ever-built building supersedes, the growths), never a
//! client table, into the [`TownShown`] a recording's kept part gives too.
//!
//! - **The list** ([`list`]): the viewer's towns in its town list's order
//!   ([`crate::engine::viewer_towns`]: by their tiles, E24 M7 T9), each named by the map or the client's draw (`crate::picks`).
//! - **The buildings:** the view's `built` (bit `i` the faction's town record's building `i`) and
//!   the standing ones the engine derives (`h3_towns::Town::standing`, a dwelling beside its base
//!   horde kept standing as the original's: [`standing`]), each by its original id.
//! - **The town screen's answer** (E24 M7's T90 read-in, design-m7 §7.56; E09 design §168,
//!   protocol v139: `GameQuery::TownScreen`, the engine's `h3_game::town_screen`, MCL-Q300 and
//!   MCL-Q303 answered): each town's the host asked ([`Sources::screens`]). **The ship** (the
//!   original's building 20, `town_ship_update` 0x5BF210 at each load) standing when it tells
//!   `ship`. **The growths:** each dwelling's index's week its `growth`; the growth box's parts
//!   (the engine's order, [`super::growth::text`]'s): the Statue's line (the base and the castle's)
//!   × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the owner's dwellings'
//!   `dwellings[index]`, the Grail's the rest. Without an answer (a server's not come yet) no ship
//!   and the engine's `h3_towns::growth` with none of the map's inputs (`GrowthInputs`), as before.
//! - **The heroes:** the garrison hero the view's own garrison hero of the town, the visitor the
//!   hero on the town's entrance (the viewer's, or an ally's on the viewer's own town's, its army
//!   the view's, since E24 M7 T8); each named by the map or its type, its portrait its own as the
//!   view's looks give it (E24 M7 T9: `GameObservation::hero_looks`, a map's repainted one), else
//!   its type's. Since E24 M7 T9 (design-m7 §7.93) an ally's garrison hero in its town at its visit
//!   too, and what an ally's hero's screen shows of it, from the town screen's answer
//!   ([`with_allies`], TWN-VEW-009).
//!
//! - **The hall** ([`hall`], E24 M7 T4d1, design-m7 §7.29): the buildings standing and ever built
//!   as the town record's (not the screen's own pieces), the hall's offer the engine's
//!   (`GameQuery::TownOffer`: never, not now, now and paid), the owner's Capitol and the boat spot
//!   the view's (`TownBuildings::water`, protocol v122, MCL-Q305); a build's command by the
//!   record's index ([`build_index`]).
//! - **The fort's window and the guild** ([`fort`], [`guild`], E24 M7 T5d1, design-m7 §7.35): the
//!   rows' counts and the Portal the view's, their growths the town screen's answer's (since the
//!   T90 read-in; without one the engine's of the buildings shown);
//!   the guild's slots the engine's, its spells and the Aurora the view's; the spell book's offer
//!   ([`book_offer`]) by the visitor's (else the garrison hero's) details and the treasury against
//!   the rules' price, in the viewer's own town alone (R1, the user, 2026-12-16: an ally's sells
//!   nothing, TD-11, as MCL-Q306's hall offers nothing); since E24 M7 T9 to an ally's visitor
//!   there too.
//!
//! *Provisional* (M7's review list): [`Sources`], the list's order.

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_content::{ArtifactTypeId, FactionId, HeroEffect};
use h3_game::GameRuleset;
use h3_protocol::wire::game::{
    AllyHero, AllySeen, Amount, ArmyStack, Bonuses, DaySpells, Formation, GameObservation,
    GarrisonHero, HeroDetails, HeroFacts, HeroInfo, Hire, HireCreature, HireSeen, HireTarget,
    MapHero, OfferLevels, OwnMapHero, Town, TownBuildings, TownOffer, TownScreen,
};
use h3_towns::{BuildingId, BuildingSet, GrowthInputs, RecruitSource, Summoned, TownRecord};
use h3_ui::text::{Args, Catalogue};
use h3_view::tables::Tables;

use super::dwelling::TownCreatures;
use super::fort;
use super::growth::{self, FACTION_KEYS, Growth};
use super::guild;
use super::panel::{CELLS, LIST_SLOTS, Level};
use super::quick::{self, QuickView};
use super::sequence::{Book, FortFacts, GuildFacts, HallFacts, SmithFacts, TransformerFacts};
use super::shown::TownShown;
use super::smith;
use super::still::PanelFacts;
use super::transformer::Sale;
use super::{Buildings, Faction, Table};
use crate::art::MapArt;
use crate::engine::Creatures;
use crate::garrison::Picture;
use crate::live::{KingdomTown, Stack, TownName, TownStatus};
use crate::objects;
use crate::picks::town_name;
use crate::spells;
use crate::status::{hero_key, listed_town, town_key};
use crate::tables::ViewArt;

/// The creature levels: the panel's seven cells (the original's layout), each the record's
/// creature line from 1 (which building is a level's dwelling, its upgrade, the Silo, the Portal:
/// the record's roles since E24 M7 T8, R3-7).
const LEVELS: u8 = 7;
/// The ship (the original's building 20, a piece of the town table's: no building of the
/// engine's, T-27).
const SHIP: u8 = 20;
/// Gold's resource.
const GOLD: u16 = 6;
/// An army's slots.
const SLOTS: u8 = 7;
/// A town's class and a random town's (their templates' entrance is a town's).
const TOWN_CLASSES: [u32; 2] = [98, 77];

/// What play's town screen reads beside the engine's view.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    /// The engine's rules (the game's).
    pub rules: &'a GameRuleset,
    /// The view's tables (the list's pictures, the portraits, the hall's and the fort's frames).
    pub art: &'a ViewArt,
    /// The map's art (its objects' entrances, the names it gives hero types).
    pub map: &'a MapArt,
    /// The battle's asset tables (the town's creatures' original numbers and DEFs).
    pub tables: &'a Tables,
    /// The creatures' original numbers by handle.
    pub creatures: &'a Creatures,
    /// The catalogue (the heroes' and the unnamed towns' names).
    pub texts: &'a Catalogue,
    /// The client's picks' seed of the names of towns the engine left unnamed
    /// (`crate::picks::town_name`; since E09 T88 only with a part without lists of names).
    pub picks: Option<u64>,
    /// The town screen's tables (since E24 M7 T3a2: each faction's display pieces and its halls'
    /// companions, standing once the screen is open).
    pub town: &'a Table,
    /// The town screen's answers the host has, by town (E24 M7's T90 read-in, design-m7 §7.56:
    /// `GameQuery::TownScreen`, asked at each load and after each command); a town without one is
    /// shown as before the query (no ship, the growths without the map's inputs).
    pub screens: &'a [(u16, TownScreen)],
}

impl core::fmt::Debug for Sources<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Sources")
            .field("picks", &self.picks)
            .finish_non_exhaustive()
    }
}

/// A town of the screen player's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The town's id.
    pub town: u16,
    /// Its name.
    pub name: String,
    /// Its entrance [x, y, level], none where the map's file has no town object at its anchor.
    pub entrance: Option<[i32; 3]>,
    /// Its picture in the list (`town_list_frame` with 1: its faction, a fort, its build of the
    /// day), the list's DEF's frame.
    pub frame: u32,
}

/// The original's faction code of the faction handle `faction` (the packs' keys by the original's
/// codes, [`FACTION_KEYS`]).
pub(crate) fn code(rules: &GameRuleset, faction: u16) -> Option<u8> {
    let at = FACTION_KEYS.iter().position(|key| {
        rules
            .core()
            .faction_by_key(key)
            .is_some_and(|f| f.raw() == faction)
    })?;
    u8::try_from(at).ok()
}

/// The hall's facts of the viewer's town `id` in `observation` (E24 M7 T4d1; the module's
/// documentation): its buildings by the town record of `rules`, the hall's `offer` (none: nothing
/// offered), the owner's Capitol and the town's boat spot the view's, in the viewer's colour
/// `colour`. Since E24 M7 T4d2 (design-m7 §7.30) also an ally's town at its visit: no offer (the
/// engine's is the owner's), so every building not built greyed as never buildable, Build greyed
/// (`HallFacts::own`); MCL-Q306 (the user): a harmless deviation, the original marks the town's
/// buildable set and the visitor's treasury.
///
/// # Errors
/// The town is not in the view, its buildings are not shown, its faction is no town's of the rules.
pub fn hall(
    observation: &GameObservation,
    (id, offer): (u16, Option<&TownOffer>),
    rules: &GameRuleset,
    colour: u8,
) -> Result<HallFacts, String> {
    let viewed = Viewed::of(observation, id, rules)?;
    let (town, shown, record) = (viewed.town, viewed.shown, viewed.record);
    let offered = |bits: Option<u64>| originals(set_of(bits.unwrap_or(0)), record);
    Ok(HallFacts {
        faction: viewed.faction,
        viewer: colour,
        standing: viewed.standing(),
        every_built: viewed.every_built(),
        built_today: town.built_today,
        possible: offered(offer.map(|o| o.possible.0)),
        buildable: offered(offer.map(|o| o.buildable.0)),
        payable: offered(offer.map(|o| o.payable.0)),
        holds_capitol: observation
            .towns
            .iter()
            .any(|t| t.owner.is_some() && t.owner == town.owner && t.capitol),
        water: shown.water,
        own: viewed.own(observation),
    })
}

/// A town of the view read for its windows (E24 M7 T4d1's hall, T5d1's fort and guild): the town,
/// its buildings shown, its faction's original code and town record, and the engine's town of its
/// buildings (`h3_towns::Town`: the standing ones, the growths, the guild's slots).
struct Viewed<'o> {
    town: &'o Town,
    shown: &'o TownBuildings,
    faction: u8,
    record: &'o TownRecord,
    engine: h3_towns::Town,
}

impl<'o> Viewed<'o> {
    /// The town `id` of `observation` by `rules`.
    fn of(
        observation: &'o GameObservation,
        id: u16,
        rules: &'o GameRuleset,
    ) -> Result<Self, String> {
        let town = observation
            .towns
            .iter()
            .find(|t| t.town == id)
            .ok_or_else(|| format!("town {id}: not in the view"))?;
        let shown = town
            .buildings
            .as_ref()
            .ok_or_else(|| format!("town {id}: its buildings not shown"))?;
        let faction_id = FactionId::from_raw(town.faction);
        let (faction, record) = code(rules, town.faction)
            .zip(rules.towns().town(faction_id))
            .ok_or_else(|| format!("town {id}: its faction is no town's of the rules"))?;
        let engine =
            h3_towns::Town::new(faction_id, set_of(shown.built.0), set_of(shown.forbidden.0));
        Ok(Self {
            town,
            shown,
            faction,
            record,
            engine,
        })
    }

    /// The buildings standing as the original's ([`standing`]), by their original ids.
    fn standing(&self) -> Vec<u8> {
        originals(standing(&self.engine, self.record), self.record)
    }

    /// The buildings ever built, by their original ids.
    fn every_built(&self) -> Vec<u8> {
        originals(self.engine.built(), self.record)
    }

    /// Whether the town is the viewer's (not an ally's at its visit, E24 M7 T4d2).
    fn own(&self, observation: &GameObservation) -> bool {
        self.town.owner == Some(observation.adventure.viewer)
    }
}

/// The fort's window's facts of the town `id` in `observation` (E24 M7 T5d1, design-m7 §7.35): its
/// rows ([`fort::view_rows`]: the counts and the Portal the view's, the growths the town screen's
/// answer `screen`'s (since E24 M7's T90 read-in, design-m7 §7.56), without one the engine's of its
/// buildings by `rules`, the creatures drawn by the battle's `tables`), the buildings standing (the
/// title's), the viewer's colour `colour`; the rows' DEFs' groups the host's to decode (`frames`
/// empty).
///
/// # Errors
/// The town is not in the view or its buildings not shown, its faction no town's of the rules, the
/// rules or the tables lack its creatures.
pub fn fort(
    observation: &GameObservation,
    (id, screen): (u16, Option<&TownScreen>),
    (rules, tables): (&GameRuleset, &Tables),
    colour: u8,
) -> Result<FortFacts, String> {
    let viewed = Viewed::of(observation, id, rules)?;
    let standing = viewed.standing();
    let every_built = viewed.every_built();
    let owned = viewed.town.owner.is_some();
    let (rows, _) = fort::view_rows(
        (rules, tables),
        (&viewed.engine, viewed.shown, owned, screen),
        (viewed.faction, &every_built),
    )
    .ok_or_else(|| format!("town {id}: the rules or the tables lack its creatures"))?;
    Ok(FortFacts {
        faction: viewed.faction,
        viewer: colour,
        standing,
        rows,
        frames: Vec::new(),
    })
}

/// A town as its guild is asked for: its id, its garrison hero and its visitor, the towns' answers.
type Asked<'a> = (u16, [Option<u16>; 2], &'a [(u16, TownScreen)]);

/// The Mage Guild's facts of the town `id` in `observation` and the spell book's offer before it
/// (E24 M7 T5d1, design-m7 §7.35): each level's slots the engine's of its buildings by `rules`
/// ([`guild::slots`]), its spells the view's (`TownBuildings::guild`, the engine's draw), the
/// Aurora the view's, the viewer's colour `colour`. The offer ([`book_offer`]) to the town's
/// `heroes` (its garrison hero and its visitor; an ally's visitor by the town's answer of
/// `screens`), in the viewer's own town alone.
///
/// # Errors
/// The town is not in the view or its buildings not shown, its faction no town's of the rules.
pub fn guild(
    observation: &GameObservation,
    (id, heroes, screens): Asked<'_>,
    rules: &GameRuleset,
    colour: u8,
) -> Result<(GuildFacts, Option<Book>), String> {
    let viewed = Viewed::of(observation, id, rules)?;
    // Rules without the town part's parameters show no slot (the record is the view's town's).
    let slots = guild::slots(rules, &viewed.engine).unwrap_or_default();
    let book = if viewed.own(observation) {
        book_offer(observation, (id, heroes, screens), rules)
    } else {
        None
    };
    Ok((
        GuildFacts {
            faction: viewed.faction,
            viewer: colour,
            slots,
            spells: (viewed.shown.guild.iter())
                .map(|level| {
                    level
                        .iter()
                        .map(|&s| spells::number(rules.core(), s))
                        .collect()
                })
                .collect(),
            aurora: viewed.shown.aurora,
        },
        book,
    ))
}

/// The spell book's offer at the guild of the town `id` (`mage_guild_open`, design-m7 §7.31; the
/// engine's `TownCommand::BuySpellBook`, TWN-GLD-007): to the visitor (any player's, as the
/// engine's buyer: since E24 M7 T8, R3-3, an ally's), else the garrison hero (`heroes`: the
/// garrison hero, the visitor), when it wears no spell book (a worn artifact, or one of a worn
/// combination's parts, of the `spell_book` effect); offered when the viewer's treasury pays the
/// rules' price, whoever's the hero (`mage_guild_open` 0x5CE64F: the current player's gold), else
/// the poor box. Of an ally's visitor the town's answer of `screens` tells whether it is offered
/// one (E24 M7 T9: the view tells nothing of what it wears). None without a hero, and for an ally's
/// before that answer came.
#[must_use]
pub fn book_offer(
    observation: &GameObservation,
    (id, [garrison, visitor], screens): Asked<'_>,
    rules: &GameRuleset,
) -> Option<Book> {
    let buyer = visitor.or(garrison)?;
    let details = (observation.heroes.iter())
        .find(|h| h.id == buyer)
        .and_then(|h| h.details.as_ref());
    let bookless = details.is_some_and(|details| !wears_book(details, rules));
    let told = told_ally(screens, id, buyer);
    if !told.map_or(bookless, |ally| {
        matches!(ally.seen, AllySeen::Visitor { book: true, .. })
    }) {
        return None;
    }
    let price = rules
        .towns()
        .params()
        .map_or(&[][..], |p| p.spell_book_price.as_slice());
    let pays = price.iter().all(|&(resource, amount)| {
        observation
            .treasury
            .get(resource.index())
            .is_some_and(|&have| have >= amount)
    });
    Some(if pays { Book::Offered } else { Book::Poor })
}

/// The hire of the first of the buildings of original ids `buildings` that sells in the viewer's
/// town `id` of `observation` (a horde, then its level's dwelling: the engine refuses a horde
/// the upgraded one replaced), for its screen on another player's turn (E24 M8 T5b2c3b,
/// design-m8 §8.27), where no `TownCommand::Recruit` is sent (a server refuses a command off its
/// player's turn) and so the engine opens none: the engine's own source and stock of the town
/// (`h3_towns::recruit_source`, `recruit_stock`: an upgraded index's two creatures from its one
/// count, the Portal's creature) of the view's counts and Portal, each creature's price of one
/// by `rules` (`h3_adventure::hire_price`), the town's garrison its target, as the engine's
/// `Recruit` would open it. *Provisional*: the wire has no query of a hire's view.
///
/// # Errors
/// The town is not in the view or its buildings not shown, its faction no town's of the rules, or
/// none of the buildings sells there.
pub fn hire(
    observation: &GameObservation,
    (id, buildings): (u16, &[u8]),
    rules: &GameRuleset,
) -> Result<Hire, String> {
    let viewed = Viewed::of(observation, id, rules)?;
    let shown = viewed.shown;
    let summoned = shown.portal.map(|p| Summoned {
        creature: h3_content::CreatureTypeId::from_raw(p.creature),
        count: p.count,
    });
    // The view's counts by the part's creature indexes (E09 T91e: the part's length).
    let town = (shown.available.iter().enumerate())
        .fold(viewed.engine.with_portal(summoned), |town, (k, &count)| {
            town.with_available(k, count)
        });
    let part = rules.towns();
    let source = (buildings.iter())
        .filter_map(|&b| build_index(rules, viewed.town.faction, b))
        .filter_map(|index| BuildingId::from_index(usize::from(index)))
        .find_map(|building| h3_towns::recruit_source(&town, part, building).ok())
        .ok_or_else(|| format!("town {id}: none of the buildings {buildings:?} sells"))?;
    let creatures = h3_towns::recruit_stock(&town, part, source)
        .into_iter()
        .map(|(creature, count)| HireCreature {
            creature: creature.raw(),
            count: u32::from(count),
            cost: (h3_adventure::hire_price(rules.core(), creature, 1).into_iter())
                .map(|(resource, amount)| Amount {
                    resource: resource.raw(),
                    amount,
                })
                .collect(),
        })
        .collect();
    Ok(Hire {
        target: HireTarget::Garrison { town: id },
        source: match source {
            RecruitSource::Index(index) => HireSeen::Town { town: id, index },
            RecruitSource::Portal => HireSeen::Portal { town: id },
        },
        creatures,
    })
}

/// The Blacksmith's facts of the building of original id `building` (the Blacksmith, a
/// Stronghold's Ballista Yard) in the town `id` of `observation` for its `visitor` (E24 M7 T6a4,
/// design-m7 §7.40): the machine it sells by `rules` ([`smith::machine`], drawn by the battle's
/// `tables`); Buy enabled (`town_blacksmith_buy`'s test as the engine's `BuyWarMachine`) when the
/// visitor's details are the viewer's, it holds no such machine (worn or in its backpack:
/// `HasWarMachine`) and the treasury pays the price (`CannotPay`); the viewer's colour `colour`;
/// the standing group's frames the host's to decode (1 here).
///
/// # Errors
/// The town is not in the view, or the building sells no war machine by the rules and the tables.
pub fn smith(
    observation: &GameObservation,
    (id, visitor, building): (u16, Option<u16>, u8),
    (rules, tables): (&GameRuleset, &Tables),
    colour: u8,
) -> Result<SmithFacts, String> {
    let town = (observation.towns.iter())
        .find(|t| t.town == id)
        .ok_or_else(|| format!("town {id}: not in the view"))?;
    let machine = smith::machine(rules, tables, town.faction, building)
        .ok_or_else(|| format!("town {id}: the building {building} sells no war machine"))?;
    let details = (observation.heroes.iter())
        .find(|h| Some(h.id) == visitor)
        .and_then(|h| h.details.as_ref());
    let holds = |d: &HeroDetails| {
        (d.worn.iter().flatten())
            .chain(&d.backpack)
            .any(|a| u32::from(a.artifact) == machine.artifact)
    };
    let gold = (observation.treasury.get(usize::from(smith::GOLD))).map_or(0, |&n| i64::from(n));
    let buy = details.is_some_and(|d| !holds(d)) && gold >= i64::from(machine.price);
    Ok(SmithFacts {
        viewer: colour,
        building,
        machine,
        frames: 1,
        buy,
    })
}

/// The Skeleton Transformer's facts (E24 M7 T6a4; T6a3's replay's): its targets the town part's
/// parameters of `rules` (`TownParams`' Transformer's: TWN-TRF-001), numbered by the battle's
/// asset tables `tables`; the viewer's colour `colour`; since E24 M7 T8b each creature's death
/// sound by its number, the tables' (a conversion's sample, `transformer_convert` 0x566CE9).
///
/// # Errors
/// The rules have no town parameters, or a target is not in the tables.
pub fn transformer(
    (rules, tables): (&GameRuleset, &Tables),
    colour: u8,
) -> Result<TransformerFacts, String> {
    let number = |handle: h3_content::CreatureTypeId| {
        (rules.core().creature_key(handle))
            .and_then(|key| tables.creatures.get(key.as_str()))
            .map(|entry| entry.original)
            .ok_or_else(|| String::from("a Transformer's creature not in the tables"))
    };
    let params = (rules.towns().params()).ok_or("the rules have no town parameters");
    params.map_err(String::from).and_then(|params| {
        let dragons: Result<Vec<u16>, String> = params
            .transformer_dragons
            .iter()
            .map(|&d| number(d))
            .collect();
        number(params.transformer_into).and_then(|into| {
            number(params.transformer_dragons_into).and_then(|dragons_into| {
                dragons.map(|dragons| TransformerFacts {
                    viewer: colour,
                    sale: Sale {
                        into,
                        dragons_into,
                        dragons,
                    },
                    deaths: deaths(tables),
                })
            })
        })
    })
}

/// Each creature's death sound in the battle's asset tables `tables` by its original number, as
/// the sound archives name it (E24 M7 T8b); one without none.
#[must_use]
pub fn deaths(tables: &Tables) -> BTreeMap<u16, String> {
    (tables.creatures.values())
        .filter_map(|c| (c.sounds.death.as_ref()).map(|d| (c.original, format!("{d}.wav"))))
        .collect()
}

/// Whether a hero of `details` wears a spell book by `rules`: a worn artifact of the `spell_book`
/// effect, or a worn combination with such a part (`h3_heroes::wears_spell_book`'s test on the
/// view's details).
fn wears_book(details: &HeroDetails, rules: &GameRuleset) -> bool {
    let core = rules.core();
    let gives = |id: ArtifactTypeId| {
        core.artifact(id)
            .is_some_and(|a| a.effects.iter().any(|e| matches!(e, HeroEffect::SpellBook)))
    };
    details.worn.iter().flatten().any(|worn| {
        let id = ArtifactTypeId::from_raw(worn.artifact);
        gives(id)
            || core
                .artifact(id)
                .is_some_and(|a| a.parts.iter().any(|&p| gives(p)))
    })
}

/// The index in its faction's town record of `rules` of the building of original id `building` of
/// a town of the faction handle `faction` (E24 M7 T4d1: `TownCommand::Build`'s), none where the
/// record has none.
#[must_use]
pub fn build_index(rules: &GameRuleset, faction: u16, building: u8) -> Option<u8> {
    rules
        .towns()
        .town(FactionId::from_raw(faction))?
        .buildings
        .iter()
        .position(|b| b.original_id == Some(building))
        .and_then(|at| u8::try_from(at).ok())
}

/// The original ids of the buildings that recruit at the creature line and step of the building of
/// original id `building` in the town record of the faction handle `faction` of `rules` (by their
/// `dwelling` or `horde` role: a dwelling's horde, a horde's dwelling), `building` first, the others
/// in the record's order; `building` alone for one that recruits at none (E24 M7 T8, R3-7 and
/// R4-1): a hire the engine refuses is tried again through the others, as a dwelling the client
/// keeps standing beside its base horde ([`standing`]) and the engine's standing set drops.
#[must_use]
pub fn recruiting(rules: &GameRuleset, faction: u16, building: u8) -> Vec<u8> {
    let buildings = (rules.towns().town(FactionId::from_raw(faction)))
        .map_or(&[][..], |record| record.buildings.as_slice());
    let level = |b: &h3_towns::Building| {
        (b.roles.dwelling.map(|d| (d.line, d.step))).or(b.roles.horde.map(|h| (h.line, h.step)))
    };
    let of = (buildings.iter())
        .find(|b| b.original_id == Some(building))
        .and_then(level);
    let twins = (buildings.iter())
        .filter(|b| of.is_some() && level(b) == of && b.original_id != Some(building))
        .filter_map(|b| b.original_id);
    core::iter::once(building).chain(twins).collect()
}

/// The screen player's towns in its list's order (the module's documentation), each with its name,
/// entrance and picture.
#[must_use]
pub fn list(observation: &GameObservation, sources: &Sources<'_>) -> Vec<Listed> {
    crate::engine::viewer_towns(observation)
        .into_iter()
        .map(|t| listed_of(t, sources))
        .collect()
}

/// The town anchored at `anchor` that the viewer's screen shows though it is not in its list (E24
/// M7 T4d2, design-m7 §7.30): another player's whose buildings the view shows (an ally's, at any
/// time since E24 M8, MCL-Q195: TWN-VEW-004), with its name, entrance and picture; none else.
#[must_use]
pub fn visited(
    observation: &GameObservation,
    anchor: [u16; 3],
    sources: &Sources<'_>,
) -> Option<Listed> {
    let viewer = observation.adventure.viewer;
    observation
        .towns
        .iter()
        .find(|t| [t.anchor.x, t.anchor.y, u16::from(t.anchor.level)] == anchor)
        .filter(|t| t.owner != Some(viewer) && t.buildings.is_some())
        .map(|t| listed_of(t, sources))
}

/// The town `town` as a list shows it: its name, entrance and picture.
fn listed_of(town: &Town, sources: &Sources<'_>) -> Listed {
    Listed {
        town: town.town,
        name: name(town, sources),
        entrance: entrance(sources.map, town),
        frame: sources.art.lists.towns.frame(KingdomTown {
            faction: code(sources.rules, town.faction).unwrap_or(u8::MAX),
            fort: town.fort > 0,
            built: town.built_today,
        }),
    }
}

/// A town's name (E09 T88, MCL-Q67 (a)): a listed one from the catalogue by its record, else the
/// engine's text; the client's draw of its faction's names only for a town the engine left
/// without either (a part without lists of names).
fn name(town: &Town, sources: &Sources<'_>) -> String {
    match town_name_of(town, sources.picks) {
        TownName::Record(record) => sources.texts.text(&town_key(record), &Args::new()),
        TownName::Own(own) => own,
    }
}

/// A town's name as [`name`] reads it, before the catalogue (E24 M7 T6c4: a town event's boxes in
/// play): its listed record, else the client's draw by the picks' seed `picks` for a town the
/// engine left unnamed, else the engine's text.
#[must_use]
pub fn town_name_of(town: &Town, picks: Option<u64>) -> TownName {
    match &town.listed {
        Some(listed) => TownName::Record(listed_town(listed)),
        None if town.name.is_empty() => TownName::Record(town_name(town.faction, town.town, picks)),
        None => TownName::Own(town.name.clone()),
    }
}

/// A town's entrance: its file's object at its anchor's visitable cell.
pub(crate) fn entrance(map: &MapArt, town: &Town) -> Option<[i32; 3]> {
    let a = town.anchor;
    let index = (0..map.objects.len()).find(|&i| {
        let o = &map.objects[i];
        objects::template(map, i).is_some_and(|t| TOWN_CLASSES.contains(&t.class))
            && (u16::from(o.anchor.x), u16::from(o.anchor.y), o.anchor.z) == (a.x, a.y, a.level)
    })?;
    objects::entrance(map, index).map(|(x, y)| [x, y, i32::from(a.level)])
}

/// A hero's name (the map's for its type, else the type's) and its portrait: its own as the view's
/// looks give it (E24 M7 T9, MCL-Q61 (a): the bars draw the hero's own, `garrison_interface_create`
/// 0x5A9D20 given its record), else its type's.
fn hero(
    observation: &GameObservation,
    id: u16,
    sources: &Sources<'_>,
) -> Result<(String, Picture), String> {
    let info = observation
        .heroes
        .iter()
        .find(|h| h.id == id)
        .ok_or_else(|| format!("hero {id}: not in the view"))?;
    let kind = u8::try_from(info.hero_type).map_err(|_| format!("hero {id}: no type"))?;
    let name = sources
        .map
        .hero_names
        .get(&kind)
        .cloned()
        .unwrap_or_else(|| sources.texts.text(&hero_key(kind), &Args::new()));
    let own = observation.hero_looks.of(id, info.hero_type).portrait;
    let portrait = sources
        .art
        .status
        .portraits
        .get(own.map_or(usize::from(kind), usize::from))
        .ok_or_else(|| format!("hero {id}'s portrait is past the tables'"))?;
    Ok((name, Picture::Portrait(portrait.clone())))
}

/// An army by slot as the bars read it, [creature, count] (the original's numbers), [−1, 0] an
/// empty slot.
fn army(stacks: &[ArmyStack], creatures: &Creatures) -> Vec<[i32; 2]> {
    (0..SLOTS)
        .map(|slot| {
            stacks.iter().find(|s| s.slot == slot).map_or([-1, 0], |s| {
                [
                    i32::from(creatures.number(s.creature)),
                    i32::try_from(s.count).unwrap_or(i32::MAX),
                ]
            })
        })
        .collect()
}

/// The set of `bits` (bit `i` the building `i`).
pub(crate) fn set_of(bits: u64) -> BuildingSet {
    (0..64)
        .filter(|i| bits >> i & 1 == 1)
        .filter_map(BuildingId::from_index)
        .fold(BuildingSet::EMPTY, BuildingSet::with)
}

/// The town screen's answer's number at `index` of `numbers` (its growths, Legion or dwellings: the
/// wire's vectors), 0 past their end.
fn told(numbers: &[u16], index: usize) -> i32 {
    numbers.get(index).map_or(0, |&n| i32::from(n))
}

/// The buildings of `town` standing as the original's (the town's +0x150) by its faction's
/// `record`: the engine's ([`h3_towns::Town::standing`]) with each dwelling put back that only a
/// base horde (a `horde` role of step 0) supersedes (E24 M7 T8, R4-1). The original keeps the
/// dwelling standing beside its base horde (`town-hire-horde-live.toml`: the Griffin Tower 32
/// beside the Griffin Bastion 18), the packs' base hordes supersede it; an upgraded horde takes
/// its dwellings down in both (`castle-all`). The town lane is asked whether the engine's should
/// say so too (its inbox).
#[must_use]
pub fn standing(town: &h3_towns::Town, record: &TownRecord) -> BuildingSet {
    let dwellings = (record.buildings.iter().enumerate())
        .filter(|(_, b)| b.roles.dwelling.is_some())
        .filter_map(|(at, _)| BuildingId::from_index(at))
        .fold(BuildingSet::EMPTY, BuildingSet::with);
    let built = town.built();
    let superseded =
        (built.iter())
            .filter_map(|id| record.building(id))
            .fold(BuildingSet::EMPTY, |set, b| {
                let base_horde = b.roles.horde.is_some_and(|h| h.step == 0);
                let kept = [BuildingSet::EMPTY, dwellings][usize::from(base_horde)];
                set.union(b.supersedes.difference(kept))
            });
    built.difference(superseded)
}

/// Whether `built` holds a building of `record` of a role `roles` tells (E24 M7 T8, R3-7: a
/// level's dwelling, its upgrade, the Silo by the record's roles, not the original's ids).
fn holds(
    record: &TownRecord,
    built: BuildingSet,
    roles: impl Fn(&h3_towns::BuildingRoles) -> bool,
) -> bool {
    (built.iter())
        .filter_map(|id| record.building(id))
        .any(|b| roles(&b.roles))
}

/// Whether `built` holds `record`'s dwelling of the creature line `line` (from 1) at `step`.
fn dwelling_built(record: &TownRecord, built: BuildingSet, (line, step): (u8, u8)) -> bool {
    holds(record, built, |roles| {
        roles
            .dwelling
            .is_some_and(|d| (d.line, d.step) == (line, step))
    })
}

/// The original ids of `set`'s buildings of `record`, ascending.
fn originals(set: BuildingSet, record: &TownRecord) -> Vec<u8> {
    let mut ids: Vec<u8> = set
        .iter()
        .filter_map(|id| record.building(id).and_then(|b| b.original_id))
        .collect();
    ids.sort_unstable();
    ids
}

/// `standing` and `every_built` with the pieces of the faction `view`'s screen: its display
/// pieces standing as it opens, and each hall's companion standing and ever built once the hall
/// was ever built (the original's `town_build` builds it with the hall); ascending, each once.
fn opened(
    mut standing: Vec<u8>,
    mut every_built: Vec<u8>,
    view: Option<&Faction>,
) -> (Vec<u8>, Vec<u8>) {
    if let Some(view) = view {
        let companions: Vec<u8> = (view.companions.iter())
            .filter(|[hall, _]| every_built.contains(hall))
            .map(|[_, piece]| *piece)
            .collect();
        standing.extend(view.display.iter().chain(&companions));
        every_built.extend(&companions);
        for set in [&mut standing, &mut every_built] {
            set.sort_unstable();
            set.dedup();
        }
    }
    (standing, every_built)
}

/// Whether the map hero `hero` of `observation` stands on a town's entrance (E24 M6 T3c1b,
/// design-m6 §6.11: a town's visitor, whose hero screen disables Dismiss, `hero_screen_refresh`
/// 0x4E1A56, §6.6), the entrances by the map's art `map`; false for a hero the view does not hold.
#[must_use]
pub fn visiting(observation: &GameObservation, map: &MapArt, hero: u16) -> bool {
    let Some(h) = observation.adventure.heroes.iter().find(|h| h.id == hero) else {
        return false;
    };
    let at = [
        i32::from(h.pos.x),
        i32::from(h.pos.y),
        i32::from(h.pos.level),
    ];
    observation
        .towns
        .iter()
        .any(|t| entrance(map, t) == Some(at))
}

/// The hero on the town `listed`'s entrance (its visitor), none: the viewer's, or since E24 M7 T8
/// (R3-3) an ally's on the viewer's own town's (the original's lower bar; the engine's
/// `town_visitor`, any player's, the spell book's buyer).
fn visitor<'o>(observation: &'o GameObservation, listed: &Listed) -> Option<&'o MapHero> {
    listed.entrance.and_then(|[x, y, level]| {
        observation.adventure.heroes.iter().find(|h| {
            [
                i32::from(h.pos.x),
                i32::from(h.pos.y),
                i32::from(h.pos.level),
            ] == [x, y, level]
        })
    })
}

/// The town list's top as the screen opens on the town at `place` of a list of `count` towns
/// (design §7.9: the dialog's +0x4C set once at its creation, the place less one kept within 0
/// and the count less the three slots; E24 M7 T3a2, found by `town-frames --engine`: play's was
/// 0).
#[must_use]
pub fn top(place: usize, count: usize) -> usize {
    place
        .saturating_sub(1)
        .min(count.saturating_sub(usize::from(LIST_SLOTS)))
}

/// The ids of the town `listed`'s garrison hero and its visitor (E24 M7 T3a2: the visit's boxes'
/// heroes in order, [`super::visit::boxes`]), each none without one; since E24 M7 T9 an ally's
/// garrison hero in its own town, told by the town's answer of `screens`.
#[must_use]
pub fn heroes(
    observation: &GameObservation,
    listed: &Listed,
    screens: &[(u16, TownScreen)],
) -> [Option<u16>; 2] {
    let visitor = visitor(observation, listed).map(|h| h.id);
    let own = (observation.adventure.garrison_heroes.iter()).find(|g| g.town == listed.town);
    let allied = || {
        (screens.iter().filter(|(town, _)| *town == listed.town))
            .flat_map(|(_, screen)| &screen.allies)
            .find(|ally| matches!(ally.seen, AllySeen::Held { .. }))
            .map(|ally| ally.hero)
    };
    [own.map(|g| g.id).or_else(allied), visitor]
}

/// The place of the hero `hero` among the heroes on the map `observation` shows.
fn on_map(observation: &GameObservation, hero: u16) -> Option<usize> {
    let mut heroes = observation.adventure.heroes.iter();
    heroes.position(|h| h.id == hero)
}

/// `observation` as the town screen reads its bars' heroes (E24 M7 T9, design-m7 §7.93): with the
/// ally's heroes that the towns' answers `screens` tell (`TownScreen::allies`, TWN-VEW-009) laid
/// in as the viewer's own are shown: a garrison hero whole, among the garrison heroes of its town,
/// whose owner is its; a visitor its army and its stacks' numbers, its details none. Itself without
/// one. A copy for the screen alone, never kept: the answers are its last ask's.
#[must_use]
pub fn with_allies<'v>(
    observation: &'v GameObservation,
    screens: &[(u16, TownScreen)],
) -> Cow<'v, GameObservation> {
    let mut view = Cow::Borrowed(observation);
    for (town, screen) in screens {
        for ally in &screen.allies {
            lay_in(view.to_mut(), *town, ally);
        }
    }
    view
}

/// The ally's hero `ally` at `town` laid into `view` ([`with_allies`]).
pub fn lay_in(view: &mut GameObservation, town: u16, ally: &AllyHero) {
    let (details, facts, formation, tactics) = match &ally.seen {
        // Its dialogs' numbers, the town's morale and luck in them (`creature::of` adds none to a
        // hero without details); what its quick view shows is the view's own.
        AllySeen::Visitor { stacks, .. } => (
            None,
            HeroFacts {
                primary: [0; 4],
                morale: 0,
                luck: 0,
                mana_max: 0,
                morale_luck: Vec::new(),
                stacks: stacks.clone(),
            },
            Formation::Loose,
            false,
        ),
        AllySeen::Held {
            level,
            experience,
            skills,
            worn,
            backpack,
            mana,
            facts,
            alliance,
            formation,
            tactics,
        } => {
            // What no screen shows is told by none: the levels last offered, the base primary
            // skills (the facts' hold what shows), the spells (the book's own question).
            let details = HeroDetails {
                hero_type: ally.hero_type,
                level: *level,
                experience: *experience,
                offered: OfferLevels {
                    wisdom: 0,
                    school: 0,
                },
                primary: facts.primary,
                skills: skills.clone(),
                worn: worn.clone(),
                backpack: backpack.clone(),
                spells: Vec::new(),
                mana: *mana,
            };
            let mut facts = facts.clone();
            // The Alliance's flag beside its hero's effects, where no own hero's facts hold it:
            // its wearer may be another of the ally's heroes (`creature::of`).
            if *alliance {
                facts.morale_luck.push(crate::creature::alliance());
            }
            (Some(details), facts, *formation, *tactics)
        }
    };
    let at = (view.heroes.iter().position(|h| h.id == ally.hero)).unwrap_or_else(|| {
        view.heroes.push(HeroInfo {
            id: ally.hero,
            hero_type: ally.hero_type,
            details: None,
            quick: None,
            facts: None,
        });
        view.heroes.len() - 1
    });
    let info = &mut view.heroes[at];
    // Told whole, its quick view is made of it as an own hero's.
    if details.is_some() {
        info.quick = None;
    }
    (info.details, info.facts) = (details, Some(facts));
    let own = OwnMapHero {
        army: ally.army.clone(),
        movement: 0,
        max_movement: 0,
        formation,
        tactics,
        marks: Vec::new(),
        bonuses: Bonuses {
            morale: 0,
            luck: 0,
            once: Vec::new(),
        },
        timed: Vec::new(),
        spells: DaySpells::default(),
        patrol: None,
    };
    match on_map(view, ally.hero) {
        Some(at) => view.adventure.heroes[at].own = Some(own),
        None => view.adventure.garrison_heroes.push(GarrisonHero {
            town,
            id: ally.hero,
            own,
        }),
    }
}

/// What the answer of the town `town` among `screens` tells of the ally's hero `hero`.
#[must_use]
pub fn told_ally(screens: &[(u16, TownScreen)], town: u16, hero: u16) -> Option<&AllyHero> {
    (screens.iter().filter(|(told, _)| *told == town))
        .flat_map(|(_, screen)| &screen.allies)
        .find(|ally| ally.hero == hero)
}

/// The town at `place` of the screen player's `list` as its screen shows it in play, the list's top
/// `top` (the module's documentation).
///
/// # Errors
/// The town is not in the view or not the viewer's (no buildings shown), its faction is not one of
/// the rules' towns, a hero there is not in the view.
pub fn of(
    observation: &GameObservation,
    (list, place, top): (&[Listed], usize, usize),
    sources: &Sources<'_>,
) -> Result<TownShown, String> {
    let listed = list
        .get(place)
        .ok_or_else(|| format!("no town at the list's place {place}"))?;
    shown(observation, (list, listed, Some(place), top), sources)
}

/// The town `listed` the screen player's screen shows though it is not in its `list` (E24 M7
/// T4d2, design-m7 §7.30: an ally's at its visit, [`visited`]), the list's top `top`: as [`of`]
/// with no place (the list's frame hidden, `town_screen_list_place` −1).
///
/// # Errors
/// As [`of`]'s.
pub fn outside(
    observation: &GameObservation,
    (list, listed, top): (&[Listed], &Listed, usize),
    sources: &Sources<'_>,
) -> Result<TownShown, String> {
    shown(observation, (list, listed, None, top), sources)
}

/// The town `listed` at `place` of `list` (none: not in it), the list's top `top` ([`of`]).
#[expect(
    clippy::too_many_lines,
    reason = "the town's facts one after another, as the still's"
)]
fn shown(
    observation: &GameObservation,
    (list, listed, place, top): (&[Listed], &Listed, Option<usize>, usize),
    sources: &Sources<'_>,
) -> Result<TownShown, String> {
    let id = listed.town;
    let town = observation
        .towns
        .iter()
        .find(|t| t.town == id)
        .ok_or_else(|| format!("town {id}: not in the view"))?;
    let shown = town
        .buildings
        .as_ref()
        .ok_or_else(|| format!("town {id}: its buildings not shown"))?;
    let rules = sources.rules;
    let faction_id = FactionId::from_raw(town.faction);
    let (faction, record) = code(rules, town.faction)
        .zip(rules.towns().town(faction_id))
        .ok_or_else(|| format!("town {id}: its faction is no town's of the rules"))?;
    let built = set_of(shown.built.0);
    let engine_town = h3_towns::Town::new(faction_id, built, set_of(shown.forbidden.0));
    // The screen's own pieces standing once it is open (E24 M7 T3a2, found by `town-frames
    // --engine`: the original's `town_screen_pieces` 0x5C33F0 display pieces and the halls'
    // companions, `hall_companions`, ever built with their hall, which no record of the
    // engine's holds).
    let (mut standing, every_built) = opened(
        originals(standing(&engine_town, record), record),
        originals(built, record),
        sources.town.faction(faction),
    );
    // The town screen's answer the host has (E24 M7's T90 read-in, design-m7 §7.56): the ship
    // standing as it tells (MCL-Q300: the original's `town_ship_update` at each load).
    let screen = (sources.screens.iter())
        .find(|(t, _)| *t == id)
        .map(|(_, s)| s);
    if screen.is_some_and(|s| s.ship) {
        standing.push(SHIP);
        standing.sort_unstable();
    }
    let buildings = Buildings {
        standing: &standing,
        every_built: &every_built,
    };
    let creatures = TownCreatures::of(rules, sources.tables, faction).unwrap_or_default();
    // Without an answer (a server's not come yet) the engine's growth with none of the map's
    // inputs, as before the query.
    let inputs = GrowthInputs {
        owned: town.owner.is_some(),
        ..GrowthInputs::NEUTRAL
    };
    let part = rules.towns();
    let mut levels = Vec::new();
    let mut cells = Vec::new();
    let mut growths = Vec::new();
    for level in 0..LEVELS {
        if !dwelling_built(record, built, (level + 1, 0)) {
            levels.push(None);
            continue;
        }
        let upgraded = dwelling_built(record, built, (level + 1, 1));
        // The part's index of the level's line and step (E09 T91e; SoD's the original's
        // `level - 1`, `+ 7`): a level the part lacks shows no creature and grows nothing.
        let index = part.index_of(level + 1, u8::from(upgraded));
        let creature = (index.and_then(|index| part.index_creature(record, index)))
            .map_or(u32::MAX, |c| u32::from(sources.creatures.number(c.raw())));
        // The week the answer's, the growth box's map parts its own (MCL-Q303: the Statue's share,
        // the level's Legion, the owner's dwellings at the index).
        let at = |numbers: &[u16]| index.map_or(0, |index| told(numbers, index));
        let (total, external, (share_bp, legion)) = match screen {
            Some(s) => (
                at(&s.growth),
                at(&s.dwellings),
                (s.share_bp, told(&s.legion, usize::from(level))),
            ),
            None => (
                index.map_or(0, |index| {
                    i32::from(h3_towns::growth(
                        &engine_town,
                        part,
                        rules.core(),
                        index,
                        &inputs,
                    ))
                }),
                0,
                (0, 0),
            ),
        };
        levels.push(Some(Level {
            creature,
            growth: total,
        }));
        cells.push(Some(creature));
        growths.push(
            growth::of(
                rules,
                (faction, level, upgraded),
                buildings,
                (creature, total, external),
            )
            .map(|g| g.with_map(share_bp, legion)),
        );
    }
    // The Portal's cell where the view tells its creature (none while it holds nothing or stands
    // not; E24 M7 T8, R2-4: no faction's code read).
    let portal = (shown.portal).map(|s| u32::from(sources.creatures.number(s.creature)));
    if let Some(creature) = portal {
        cells.push(Some(creature));
        growths.push(Some(Growth {
            creature,
            level: LEVELS,
            total: 0,
            base: 0,
            castle: None,
            statue: 0,
            legion: 0,
            horde: None,
            external: 0,
            grail: false,
        }));
    }
    cells.resize(usize::from(CELLS), None);
    growths.resize(usize::from(CELLS), None);
    let facts = town.owner_facts.as_ref();
    let income = facts.map_or(0, |f| {
        f.income
            .iter()
            .filter(|a| a.resource == GOLD)
            .map(|a| i32::try_from(a.amount).unwrap_or(i32::MAX))
            .sum()
    });
    let mask = standing
        .iter()
        .filter(|&&b| b < 64)
        .fold(0u64, |m, &b| m | 1 << b);
    let art = sources.art;
    let picture = art
        .lists
        .towns
        .frame(KingdomTown {
            faction,
            fort: town.fort > 0,
            built: town.built_today,
        })
        .saturating_sub(art.status.town_list);
    let viewer = observation.adventure.viewer;
    let garrison_hero = observation
        .adventure
        .garrison_heroes
        .iter()
        .find(|g| g.town == id);
    let (upper_picture, upper, garrison_name) = match garrison_hero {
        Some(g) => {
            let (name, portrait) = hero(observation, g.id, sources)?;
            (portrait, army(&g.own.army, sources.creatures), Some(name))
        }
        // stub: MCL-STUB-86 (an ally's garrison hero from afar: not told which)
        None => {
            let stacks = town.garrison.army.as_deref().unwrap_or(&[]);
            let crest = town.owner.map_or(Picture::None, Picture::Crest);
            (crest, army(stacks, sources.creatures), None)
        }
    };
    let visitor = visitor(observation, listed);
    let (lower_picture, lower, visitor_name) = match visitor {
        Some(h) => {
            let (name, portrait) = hero(observation, h.id, sources)?;
            // An ally's army the view's (`HeroInfo::army`, GAM-TEM-004; E24 M7 T8, R3-3; since
            // protocol v146 its quick view's, E12 T32).
            let allied = (observation.heroes.iter())
                .find(|i| i.id == h.id)
                .and_then(|i| i.quick.as_ref())
                .and_then(|quick| quick.army.as_deref());
            let stacks = (h.own.as_ref().map(|o| &o.army[..]))
                .or(allied)
                .unwrap_or_default();
            (portrait, Some(army(stacks, sources.creatures)), Some(name))
        }
        None => (Picture::None, None, None),
    };
    // No draw: the original's [0, -1] (every kept live part's; E24 M7 T3a2, `town-frames --engine`).
    let pond = shown.pond.map_or([0, -1], |a| {
        [
            i32::try_from(a.amount).unwrap_or(i32::MAX),
            i32::from(a.resource),
        ]
    });
    let panel = PanelFacts {
        name: listed.name.clone(),
        viewer,
        status: String::new(),
        picture,
        hall: art.status.hall(mask),
        fort: art.status.fort(mask),
        income,
        levels,
        portal,
        frames: list.iter().map(|l| l.frame).collect(),
        top,
        place,
        garrison: (upper_picture, Some(upper.clone())),
        visitor: (lower_picture, lower.clone()),
    };
    let mut quick_army = [None; 7];
    for (slot, &[creature, count]) in quick_army.iter_mut().zip(&upper) {
        *slot = u16::try_from(creature)
            .ok()
            .map(|creature| Stack { creature, count });
    }
    let quick = QuickView {
        status: TownStatus {
            name: TownName::Own(listed.name.clone()),
            buildings: mask,
            garrison: garrison_hero.is_some(),
            army: quick_army,
            silo: if holds(record, built, |roles| roles.silo) {
                quick::silo(rules, faction)
            } else {
                Vec::new()
            },
            income,
        },
        picture,
        owner: town.owner.unwrap_or(viewer),
    };
    Ok(TownShown {
        faction,
        place,
        top,
        pond,
        recruits: shown.available.iter().map(|&n| i32::from(n)).collect(),
        cells,
        upper,
        lower,
        garrison_hero: garrison_name,
        visitor: visitor_name,
        panel,
        growths,
        creatures,
        quick,
        standing,
        every_built,
        ally: town.owner != Some(viewer),
        visitor_ally: visitor.is_some_and(|h| h.owner != viewer),
    })
}
