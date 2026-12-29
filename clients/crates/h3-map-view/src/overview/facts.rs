//! What the Kingdom Overview shows of the viewer's kingdom ([`Kingdom`]), from the engine's view
//! and answers (E24 L10, `docs/epics/E24-design-last.md` §9.101): nothing of it is the client's.
//!
//! - **The heroes** ([`HeroRow`]): the viewer's on the map in its list's order (a garrison hero in
//!   none, `kingdom_overview_open` 0x51EA2C to 0x51EA6A), each what the hero screen shows of it
//!   ([`crate::hero::of`]) with its whole backpack.
//! - **The towns** ([`TownRow`]): the viewer's in its list's order: the name, the picture, the
//!   hall's and the fort's levels, the day's gold (`TownOwnerFacts::income`), the garrison hero and
//!   the visitor (any player's: an ally's too), both armies, each dwelling ever built with its
//!   week's growth and what it has to sell (the town screen's answer's growths, without one the
//!   engine's of the view's: [`crate::town::fort`]), the Portal of Summoning's creature.
//! - **The rest of the frame**: the mines by resource, the day's gold income (the engine's answer
//!   to `GameQuery::Income`, none until it came), the flagged objects ([`Flag`]) by kind in the
//!   original's order, the treasury and the date of the resource bar.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_adventure::{ObjectKind, ObjectTypeId};
use h3_protocol::wire::game::{
    Amount, ArmyStack, GameObservation, HeroInfo, Object, TownArmy, TownScreen, UpgradeOffer,
};
use h3_render::Bugs;
use h3_ui::text::{Args, Catalogue};

use super::{GOLD, RESOURCES, SLOTS};
use crate::art::MapArt;
use crate::creature::{self, At, Upgrade, Whose};
use crate::engine::dwelling_class;
use crate::hero::{self, HeroLayout, Portraits};
use crate::live::Date;
use crate::town::played::{self, Listed};

/// What the facts are read by: the creatures', the towns' and the hero screen's.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// The game's manifest, rules, creature tables and catalogue.
    pub game: creature::Sources<'a>,
    /// The towns' (their names, entrances and pictures; `screens` their answers).
    pub towns: played::Sources<'a>,
    /// The hero screen's layout (its worn positions).
    pub hero: &'a HeroLayout,
    /// The profile: the original's shows a flagged dwelling of four creatures as one's ([`kind_of`]).
    pub bugs: Bugs,
}

/// A hero's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroRow {
    /// What the hero screen shows of it.
    pub screen: hero::Screen,
    /// Its whole backpack: each artifact's number and a scroll's spell.
    pub backpack: Vec<(u32, Option<u16>)>,
}

/// A town's garrison hero or visitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownHero {
    /// The hero.
    pub hero: u16,
    /// The viewer's own.
    pub own: bool,
    /// Its large portrait.
    pub portrait: String,
    /// Its name.
    pub name: String,
    /// Its class's name.
    pub class: String,
}

/// A stack of a town's army or a creature a town sells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The creature's original number.
    pub creature: u16,
    /// Its count (of a creature sold: what is available).
    pub count: u32,
    /// Its name as the status line gives it: a stack's the plural, one sold's the singular.
    pub name: String,
}

/// A dwelling ever built of a town, or its Portal of Summoning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dwelling {
    /// The building (the original's: 30 to 43, the Portal's 22).
    pub building: u8,
    /// Its creature with what is available.
    pub sold: Stack,
    /// The week's growth (the Portal's 0).
    pub growth: i32,
}

/// A town's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownRow {
    /// The town.
    pub town: u16,
    /// Its entrance's tile, by which its screen is asked; none where the map's art does not know it.
    pub entrance: Option<[i32; 3]>,
    /// Its faction (the original's code).
    pub faction: u8,
    /// Its name.
    pub name: String,
    /// Its picture's frame in `itpt.def`.
    pub picture: u32,
    /// Its hall's level: 0 the Village Hall to 3 the Capitol (`itmtl.def`'s frames).
    pub hall: u32,
    /// Its fort's frame in `itmcl.def`: the Fort, the Citadel, the Castle, 3 none.
    pub fort: u32,
    /// Its day's gold.
    pub income: u32,
    /// The garrison hero and the visitor.
    pub heroes: [Option<TownHero>; 2],
    /// The garrison (its hero's army where one stands) and the visitor's army, by slot.
    pub armies: [[Option<Stack>; SLOTS]; 2],
    /// The dwellings by level, those ever built alone.
    pub dwellings: Vec<Dwelling>,
    /// The Portal of Summoning with a creature.
    pub portal: Option<Dwelling>,
}

/// Flagged objects of one kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    /// Its frame in `FlagPort.def`: a dwelling's subclass, or the kind's ([`kind_of`]).
    pub frame: u32,
    /// How many the viewer owns.
    pub count: u32,
    /// Its name (the status line's).
    pub name: String,
}

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kingdom {
    /// The viewing player's colour.
    pub player: u8,
    /// The heroes on the map, in the list's order.
    pub heroes: Vec<HeroRow>,
    /// The towns, in the list's order.
    pub towns: Vec<TownRow>,
    /// The mines by resource, an abandoned one in none (it is a [`Flag`]).
    pub mines: [u32; RESOURCES],
    /// The day's gold; none until the engine's answer came.
    pub income: Option<u32>,
    /// The other flagged objects.
    pub flags: Vec<Flag>,
    /// The treasury by the original's resources.
    pub resources: [i32; RESOURCES],
    /// The date.
    pub date: Date,
}

/// The frames of `FlagPort.def` past the 80 dwellings of one creature: the two of four
/// (`Elementals`, `Golems`), the Lighthouse, a garrison and an anti-magic one, an abandoned mine, a
/// Shipyard (0x520796 to 0x520B7A).
const FOUR: u32 = 80;
const LIGHTHOUSE: u32 = 82;
const GARRISON: u32 = 83;
const ANTI_MAGIC: u32 = 84;
const ABANDONED: u32 = 85;
const SHIPYARD: u32 = 87;
/// The class of the dwellings of one creature.
const DWELLING: u32 = 17;

/// What an own object is to the window: a mine of a resource, or a flag of a group (the order the
/// executable reads its records in: the mines and Lighthouses, the dwellings, the garrisons, the
/// Shipyards) with its frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Mine(usize),
    Flag { group: u8, frame: u32 },
}

/// What `object` is to the window by the rules' kind of its type; none for any other object. In the
/// original's profile a dwelling of four creatures is the one's of its subclass (0x5208E0: the
/// record's class written 17 where it was to be compared with it, so that an Elemental Conflux and
/// a Golem Factory stand as the first and the second dwelling of one creature; MCL-QUIRK-146).
fn kind_of(sources: &Sources<'_>, object: &Object) -> Option<Kind> {
    let part = sources.game.rules.adventure();
    let of_type = part.object_type(ObjectTypeId::from_raw(object.object_type))?;
    let flag = |group: u8, frame: u32| Some(Kind::Flag { group, frame });
    match &of_type.kind {
        ObjectKind::Mine { resource, .. } => Some(Kind::Mine(resource.index())),
        ObjectKind::AbandonedMine { .. } => flag(0, ABANDONED),
        ObjectKind::Lighthouse { .. } => flag(0, LIGHTHOUSE),
        ObjectKind::Dwelling { .. } => {
            dwelling_class(of_type.key.as_str()).and_then(|(class, subclass)| {
                let one = class == DWELLING || sources.bugs == Bugs::Original;
                let first = if one { 0 } else { FOUR };
                flag(1, subclass.saturating_add(first))
            })
        }
        ObjectKind::Garrison { anti_magic } => {
            flag(2, if *anti_magic { ANTI_MAGIC } else { GARRISON })
        }
        ObjectKind::Shipyard { .. } => flag(3, SHIPYARD),
        _ => None,
    }
}

/// The name of the flag `frame` (0x5215BA to 0x5216A5): a dwelling of one creature its creature's
/// plural, the two of four the executable's own words, a kind its object's name.
fn flag_name(sources: &Sources<'_>, frame: u32) -> String {
    let texts = sources.game.catalogue;
    let plain = |key: &str| texts.text(key, &Args::new());
    match frame {
        0..FOUR => {
            let types = sources.game.rules.adventure().object_types();
            let one = Some((DWELLING, frame));
            let kind = (types.iter()).find(|t| dwelling_class(t.key.as_str()) == one);
            let mut name = String::new();
            if let Some(ObjectKind::Dwelling { creatures, .. }) = kind.map(|t| &t.kind)
                && let Some(first) = creatures.first()
                && let Some(n) = number(sources, first.raw())
            {
                name = creature::plural(texts, n);
            }
            name
        }
        FOUR => plain(super::KEY_ELEMENTALS),
        81 => plain(super::KEY_GOLEMS),
        LIGHTHOUSE => texts.text("map.town.special", &Args::new().context("castle-17")),
        GARRISON | ANTI_MAGIC => plain("object.33"),
        ABANDONED => texts.known("mine.7", &Args::new()).unwrap_or_default(),
        _ => plain(super::KEY_SHIPYARD),
    }
}

/// The original number of the creature `handle`.
fn number(sources: &Sources<'_>, handle: u16) -> Option<u16> {
    (sources
        .game
        .manifest
        .keys
        .creatures
        .get(usize::from(handle)))
    .and_then(|key| sources.game.tables.creatures.get(key))
    .map(|entry| entry.original)
}

/// The place of `object` in the map's list (the order the executable's records stand in): the
/// object at its anchor, for a random dwelling drawn at the game's start one beside it (its shift,
/// at most a tile); past every other where the map tells none.
fn place(map: &MapArt, object: &Object) -> usize {
    let a = object.anchor;
    let at = |shift: u16| {
        map.objects.iter().position(|o| {
            (
                u16::from(o.anchor.x).saturating_add(shift),
                u16::from(o.anchor.y),
            ) == (a.x, a.y)
                && o.anchor.z == a.level
        })
    };
    at(0).or_else(|| at(1)).unwrap_or(usize::MAX)
}

/// The viewer's mines by resource and its other flagged objects by kind.
fn flagged(sources: &Sources<'_>, view: &GameObservation) -> ([u32; RESOURCES], Vec<Flag>) {
    let mut own: Vec<(u8, usize, u32, &Object)> = Vec::new();
    let mut mines = [0_u32; RESOURCES];
    for object in &view.adventure.objects {
        if object.owner != Some(view.adventure.viewer) {
            continue;
        }
        match kind_of(sources, object) {
            Some(Kind::Mine(resource)) => {
                let count = mines.get_mut(resource).into_iter();
                count.for_each(|count| *count = count.saturating_add(1));
            }
            Some(Kind::Flag { group, frame }) => {
                own.push((group, place(sources.towns.map, object), frame, object));
            }
            None => {}
        }
    }
    own.sort_by_key(|&(group, place, frame, object)| (group, place, frame, object.place()));
    let mut flags: Vec<Flag> = Vec::new();
    for (_, _, frame, _) in own {
        match flags.iter_mut().find(|f| f.frame == frame) {
            Some(flag) => flag.count = flag.count.saturating_add(1),
            None => flags.push(Flag {
                frame,
                count: 1,
                name: flag_name(sources, frame),
            }),
        }
    }
    (mines, flags)
}

/// The army `stacks` by slot, a creature the tables lack left out.
fn army(sources: &Sources<'_>, stacks: &[ArmyStack]) -> [Option<Stack>; SLOTS] {
    let mut army: [Option<Stack>; SLOTS] = Default::default();
    for stack in stacks {
        let of = number(sources, stack.creature).map(|creature| Stack {
            creature,
            count: stack.count,
            name: creature::plural(sources.game.catalogue, creature),
        });
        let slot = army.get_mut(usize::from(stack.slot)).into_iter();
        slot.for_each(|slot| slot.clone_from(&of));
    }
    army
}

/// The hero `hero` of a town's bar.
fn town_hero(sources: &Sources<'_>, view: &GameObservation, hero: u16) -> Option<TownHero> {
    let info: &HeroInfo = view.heroes.iter().find(|h| h.id == hero)?;
    let texts: &Catalogue = sources.game.catalogue;
    let look = view.hero_looks.of(info.id, info.hero_type);
    let face = look
        .portrait
        .map_or(usize::from(info.hero_type), usize::from);
    let core = sources.game.rules.core();
    let class = (core.hero_type(h3_kernel::Handle::from_raw(info.hero_type)))?
        .class
        .index();
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let garrisoned = view.adventure.garrison_heroes.iter().any(|g| g.id == hero);
    let own = garrisoned
        || (view.adventure.heroes.iter()).any(|h| h.id == hero && h.owner == view.adventure.viewer);
    Some(TownHero {
        hero,
        own,
        portrait: sources.towns.art.status.portraits.get(face)?.clone(),
        name: (look.name).unwrap_or_else(|| named(format!("hero.{}", info.hero_type))),
        class: named(format!("hero-class.{class}")),
    })
}

/// The row of the town `listed` with its answer `screen`; none for a town whose buildings or
/// owner's facts the view does not show (never the viewer's own).
fn town_row(sources: &Sources<'_>, view: &GameObservation, listed: &Listed) -> Option<TownRow> {
    let screens = sources.towns.screens;
    let of_id = view.towns.iter().find(|t| t.town == listed.town);
    let (town, facts) = of_id.and_then(|t| t.owner_facts.as_ref().map(|facts| (t, facts)))?;
    let screen = screens.iter().find(|(t, _)| *t == listed.town);
    let answer = screen.map(|(_, answer)| answer);
    let of = (sources.game.rules, sources.game.tables);
    let fort = played::fort(view, (listed.town, answer), of, 0).ok()?;
    let singular = |creature: u16| {
        (sources.game.catalogue).text(&format!("creature.{creature}"), &Args::new().count(1))
    };
    let mut dwellings: Vec<Dwelling> = Vec::new();
    let mut portal = None;
    for row in &fort.rows {
        let (Some(count), Some(growth)) = (row.count, row.growth) else {
            continue;
        };
        let dwelling = Dwelling {
            building: row.building,
            sold: Stack {
                creature: row.creature.number,
                count: u32::try_from(count).unwrap_or(0),
                name: singular(row.creature.number),
            },
            growth,
        };
        if row.portal {
            portal = Some(dwelling);
        } else {
            dwellings.push(dwelling);
        }
    }
    let [held, visitor] = played::heroes(view, listed, screens);
    let garrison = held
        .and_then(|hero| creature::own_army(view, hero))
        .or(town.garrison.army.as_deref())
        .unwrap_or_default();
    let visiting = visitor.and_then(|hero| creature::own_army(view, hero));
    let gold = |a: &&Amount| usize::from(a.resource) == GOLD;
    let town_list = sources.towns.art.status.town_list;
    Some(TownRow {
        town: listed.town,
        entrance: listed.entrance,
        faction: fort.faction,
        name: listed.name.clone(),
        picture: listed.frame.saturating_sub(town_list),
        hall: u32::from(facts.hall.saturating_sub(1)),
        fort: if town.fort == 0 {
            3
        } else {
            u32::from(town.fort) - 1
        },
        income: facts.income.iter().find(gold).map_or(0, |a| a.amount),
        heroes: [held, visitor].map(|h| h.and_then(|hero| town_hero(sources, view, hero))),
        armies: [
            army(sources, garrison),
            army(sources, visiting.unwrap_or_default()),
        ],
        dwellings,
        portal,
    })
}

/// The kingdom of `view`'s viewer as the window shows it, read by `sources`: `income` the engine's
/// answer to `GameQuery::Income` (none until it came), `date` and `resources` the resource bar's.
#[must_use]
pub fn of(
    sources: &Sources<'_>,
    view: &GameObservation,
    income: Option<&[Amount]>,
    (resources, date): ([i32; RESOURCES], Date),
) -> Kingdom {
    let portraits = Portraits {
        large: &sources.towns.art.status.portraits,
        small: &sources.towns.art.lists.portraits,
    };
    // An ally's hero visiting a town of the viewer's shows with its army (0x51C6DA to 0x51C953:
    // whoever stands on the entrance).
    let view = &*played::with_allies(view, sources.towns.screens);
    let core = sources.game.rules.core();
    let heroes = (0..usize::MAX)
        .map_while(|k| hero::listed(view, k))
        .filter_map(|id| {
            let shown = (sources.hero, portraits, false);
            let screen = hero::of(&sources.game, view, id, shown)?;
            let details = crate::gained::details(view, id);
            let backpack = (details.iter().flat_map(|d| &d.backpack))
                .map(|a| (u32::from(a.artifact), hero::scroll(core, Some(*a))))
                .collect();
            Some(HeroRow { screen, backpack })
        })
        .collect();
    let towns = (played::list(view, &sources.towns).iter())
        .filter_map(|listed| town_row(sources, view, listed))
        .collect();
    let (mines, flags) = flagged(sources, view);
    let player = (view.players.get(usize::from(view.adventure.viewer))).map_or(0, |p| p.colour);
    let gold = |list: &[Amount]| {
        (list.iter())
            .find(|a| usize::from(a.resource) == GOLD)
            .map_or(0, |a| a.amount)
    };
    Kingdom {
        player,
        heroes,
        towns,
        mines,
        income: income.map(gold),
        flags,
        resources,
        date,
    }
}

/// The Upgrade the creature dialog of the stack `at` of a town's `army` offers from the towns'
/// page (`creature_dialog` 0x4C6C50 with the town and no hero, 0x51F629 and 0x51F683; survey
/// `E09-hero-buildings.md` §8.2): the town's own alone, never the target of the hero's specialty,
/// which the town screen offers first ([`creature::upgrade`]).
#[must_use]
pub fn upgrade(
    rules: &h3_game::GameRuleset,
    view: &GameObservation,
    (at, army): (At, TownArmy),
    answer: Option<&TownScreen>,
) -> Option<Upgrade> {
    let special = match at.whose {
        Whose::Unled(hero, _) => {
            creature::specialty(rules, view, (hero, at.slot).into()).map(|u| u.target)
        }
        _ => None,
    };
    let offers: Vec<UpgradeOffer> = (answer?.upgrades.iter())
        .filter(|offer| Some(offer.target) != special)
        .cloned()
        .collect();
    creature::upgrade(view, (at, army), &offers)
}
