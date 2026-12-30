//! What a viewer may learn on imported maps (E08 T8b2b; `docs/05-testing.md`, "Property tests";
//! `docs/06-security.md`, "Information hiding"), on T8b2a's playable maps and driver
//! ([`super::play`]): observation hygiene (what a viewer is shown or told does not depend on what
//! it cannot see) and the observation's consistency with the events it is told.

use h3_adventure::{
    AdventureCommand, AdventureEvent, AdventureEventKind, AdventureObservation, AdventureSpell,
    CastFailure, GuardsView, KnownPart, ObjectKind, ObjectView, OfferKind, OwnHeroView,
    Pos as TilePos, StaticTile, TileMask, TileView, Viewers,
};
use h3_content::HeroTypeId;
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_game::{
    Actor, ArmyRef, DecisionView, GameCommand, GameEvent, GameObservation, GameRuleset, GameState,
    GarrisonStackView, GarrisonView, HeroInfo, HeroQuickView, HiredPart, LevelUpView,
    MapGarrisonView, OWNER_LEVEL, TAVERN_LEVELS, TavernHeroView, TavernPart, TownBuildingsView,
    TownOwnerView, TownView, Viewer, apply, legal_commands, legal_moves, observe, project,
};
use h3_heroes::{ArtifactPlace, HeroChange, HeroDetails, Position};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;

use super::import::object;
use super::play::{
    BLOCKERS, DWELLINGS, FAITHFUL, HERO_TEMPLATE, KINDS, LEVEL_1, MONSTER_OBJECTS, SHIPYARD_OBJECT,
    STRICT, Slots, Spot, Step, TELEPORTER_OBJECTS, TOWN_BLOCKED, TOWN_BUILDINGS, TOWN_ENTRANCE,
    TownPlan, WHIRLPOOL_OBJECT, add_town, all_objects, army, at_sea, experience, experienced,
    into_the_fog, lay_out, masks, object_index, object_reach, options, plan, player_of, resolve,
    service_plan, slots, spell_steps, start_ending_on, start_on, steps, teleporter_at, tile,
    town_boat_offsets,
};
use crate::model::{
    Body, Buildings, Object, Pos, RawMap, Stack, Text, Tile, TimedEvent, TownEvent,
};

/// The plans whose towns draw nothing a viewer may see, for the hygiene property (E09 T9b2b;
/// decision 34; [`hygienic_town`]). It builds its other game with another seed, and the towns'
/// draws come first in the setup stream (the town epic's design note §14: a random town's faction,
/// a town's buildings and garrison), so that a change of a town the viewer never sees ([`vary`])
/// moves every later draw: a seen random town's faction or a neutral garrison would show another
/// draw in the other game. So made, the towns draw nothing a view shows (an owned standard set's
/// level-2 dwelling with a Fort, TWN-SET-003, is its owner's to see since E09 T18b2a,
/// TWN-VEW-004, so no owned town has that set), and no main town generates a hero, so that the
/// viewer's heroes keep the armies and experience the property gives them. (E08 T106b2) With the
/// plans' teleporters (T106b1's `TELEPORTERS`), which draw nothing at the setup: [`vary`] removes
/// and adds those the viewer never sees, so that a jump's draw or a gate's pair may differ.
fn hygienic() -> impl Strategy<Value = super::play::Plan> {
    service_plan().prop_map(|mut plan| {
        plan.towns.iter_mut().for_each(hygienic_town);
        plan
    })
}

/// A plan's town that draws nothing a viewer may see ([`hygienic`]): a random town made a town of
/// a fixed faction (its hero's index as the code; its alignment then unused), a neutral town's
/// editor garrison (drawn, TWN-SET-004) given as ten of a level-1 creature in its first slot, an
/// owned town's standard set with a Fort (its level-2 dwelling drawn, TWN-SET-003; its buildings
/// its owner's, TWN-VEW-004, and its captor's after a capture) made the one without. A town
/// visited at load is its visitor's owner's whatever its plan's owner (`towns_laid_out`), so it
/// counts as owned here (E09 T26a2: the town lane's inbox note of 2026-11-11, a neutral plan's
/// visited town with a Fort drew a dwelling its new owner sees).
fn hygienic_town(town: &mut TownPlan) {
    if (town.owner.is_some() || town.visited)
        && TOWN_BUILDINGS[town.buildings] == (Buildings::Standard { fort: true })
    {
        town.buildings = 0;
    }
    let faction = *town.faction.get_or_insert(town.at.1);
    if town.owner.is_none() && !town.visited && town.garrison.is_none() {
        let mut slots = vec![None; 7];
        slots[0] = Some((LEVEL_1[usize::from(faction) % LEVEL_1.len()], 10));
        town.garrison = Some(slots);
    }
}

/// Every town of the hygiene's map named (E09 T88; the town lane's `TRAPS.md`, "A public draw
/// under the hygiene property"): an unnamed town's name is drawn at the game's build from the
/// setup stream (TWN-NAM-001), which the other game's seed moves, and every viewer that sees the
/// town sees its name. So each town the map leaves unnamed gets one of its own, by its object's
/// index ([`guildless`] calls it).
fn named(m: &mut RawMap) {
    for (index, o) in m.objects.iter_mut().enumerate() {
        if let Body::Town(town) = &mut o.body {
            town.name
                .get_or_insert_with(|| Text(format!("Town {index}").into_bytes()));
        }
    }
}

/// The hygiene's map with every random artifact a given one (E24 L5): which artifact a random one
/// became is drawn at the game's build (ADV-OBJ-006), which the other game's seed moves, and every
/// viewer that sees it sees which (ADV-PIK-007). So the random templates (classes 65 to 69) are
/// five artifacts', in place: an object's kind is read by its template's number ([`kind`]). Every
/// placed artifact has one type, so of those that now share an anchor the first alone stays
/// (`SetupError::SharedAnchor`, as [`lay_out`] leaves a twin out).
fn given_artifacts(m: &mut RawMap) {
    for template in &mut m.templates {
        if (65..=69).contains(&template.class) {
            (template.class, template.subclass) = (5, template.class - 55);
        }
    }
    let mut anchors = Vec::new();
    let templates = &m.templates;
    m.objects.retain(|o| {
        if templates[o.template as usize].class != 5 {
            return true;
        }
        let twin = anchors.contains(&o.pos);
        anchors.push(o.pos);
        !twin
    });
}

/// The Necropolis' faction code (a town's subclass, `TOWNTYPE.TXT`'s order).
const NECROPOLIS: u32 = 4;

/// The Mage Guild's five levels' bits in a town's sets (11 to 15, the second byte's top five;
/// `docs/formats/h3m.md`, "Town buildings").
const GUILD_BITS: u8 = 0b1111_1000;

/// The hygiene's map without a Mage Guild in any town (E09 T68c, decision 263; the town lane's
/// `TRAPS.md`, "A public draw under the hygiene property"): every town's guild is drawn at the
/// game's build from the towns' stream (TWN-GLD-002), which the other game's seed and an unseen
/// town's change move, and its spells show wherever a guild stands (its town's view, a hero's
/// learning, the opening's listing). So every town's set becomes a custom one with the five levels
/// forbidden and none built, a standard set as its custom equal (TWN-SET-003: an owned town's
/// Tavern, bit 6, a neutral town's level-1 and level-2 dwellings, bits 22 and 25, each with the
/// Fort, bit 3, where its flag is), and no town event builds one (TWN-EVT-003 builds a forbidden
/// building). Since E09 T88 every town is [`named`] first.
fn guildless(m: &mut RawMap) {
    named(m);
    for o in &mut m.objects {
        let Body::Town(town) = &mut o.body else {
            continue;
        };
        let (mut built, mut forbidden) = match town.buildings {
            Buildings::Custom { built, forbidden } => (built, forbidden),
            Buildings::Standard { fort } => {
                let mut built = [0; 6];
                built[0] = u8::from(fort) << 3;
                if town.owner == u8::MAX {
                    built[2] = 1 << 6;
                    built[3] = 1 << 1;
                } else {
                    built[0] |= 1 << 6;
                }
                (built, [0; 6])
            }
        };
        built[1] &= !GUILD_BITS;
        forbidden[1] |= GUILD_BITS;
        town.buildings = Buildings::Custom { built, forbidden };
        for event in &mut town.events {
            event.buildings[1] &= !GUILD_BITS;
        }
    }
}

/// What the hygiene test changes of a game where the viewer cannot see it, drawn as the plan is.
#[derive(Debug, Clone)]
struct Unseen {
    /// Another seed (none: the same).
    seed: Option<u64>,
    /// The army each of the other players' heroes gets instead, in the map's order (none: kept).
    armies: Vec<Option<Slots>>,
    /// Terrain, road and river codes for the tiles the viewer never sees, as many as the largest
    /// map has (none: kept).
    tiles: Vec<Option<(u8, u8, u8)>>,
    /// Which of the blockers the viewer never sees are removed (modulo their number).
    removed: Vec<bool>,
    /// Blockers added where the viewer never sees them: anchor (modulo the map) and template.
    added: Vec<(Spot, usize)>,
    /// Another tile (modulo the map) for each of the other players' heroes, in the map's order
    /// (none: kept): taken where the viewer sees the hero on neither tile, the new one land and
    /// free of heroes and blockers.
    moved: Vec<Option<Spot>>,
    /// Another custom experience for each of the other players' heroes that has one, in the
    /// map's order (none: kept; E08 T31): their levels at load, drawn from their level seeds or
    /// the setup stream after every other draw, and so their level-ups in play. A hero without
    /// one (SoD's plans) keeps its default, drawn from the seed before the objects' contents.
    experience: Vec<Option<u32>>,
    /// (E08 T86b1) Another owner at load for each ownable object the viewer never sees, in the
    /// map's order (cyclically; empty: kept; one the viewer owns is kept, E08 T96b1, [`vary`]): a
    /// playing colour but the viewer's by its index (modulo their number), or none (neutral). Its
    /// owner shows only with the object (ADV-OWN-003), and its reveal at the start is its owner's
    /// (ADV-OWN-001). (E08 T96b1) A dwelling's too (increment 10's design note §10: its owner
    /// shows with it), the random dwellings after every other ownable object; (E09 T9b2b) a
    /// town's after them, one the viewer owns or whose entrance a hero stands on kept.
    owners: Vec<Option<u8>>,
    /// (E09 T9b2b) For each town the viewer never sees and does not own, in the map's order
    /// (cyclically; empty: kept): another garrison (none: kept; the editor's or seven slots) and
    /// other buildings ([`TOWN_BUILDINGS`] by index; none: kept).
    towns: Vec<(Option<Slots>, Option<usize>)>,
    /// (E09 T9b2b) Towns added where the viewer never sees them, after every other object: anchor
    /// (modulo the map) and town (its faction, owner, garrison, formation and buildings as a
    /// plan's, made [`hygienic_town`]; its owner a playing colour but the viewer's by its index).
    added_towns: Vec<(Spot, TownPlan)>,
    /// (E08 T106b2) Teleporters added where the viewer never sees them, after every other object:
    /// anchor (modulo the map) and object ([`TELEPORTER_OBJECTS`] by index), so that a channel the
    /// viewer sees a member of gains a hidden exit or member, or a gate's pair another gate.
    teleporters: Vec<(Spot, usize)>,
}

/// Each kind of change in about half the cases, so that some cases keep the other players'
/// commands' outcomes the same for long (another army or terrain changes a hero's points).
fn unseen() -> impl Strategy<Value = Unseen> {
    let tiles = 2 * 16 * 16;
    (
        proptest::option::of(any::<u64>()),
        prop_oneof![
            Just(Vec::new()),
            vec(proptest::option::weighted(0.5, army()), 1..=6)
        ],
        prop_oneof![
            Just(Vec::new()),
            vec(proptest::option::weighted(0.5, tile()), tiles)
        ],
        prop_oneof![Just(Vec::new()), vec(any::<bool>(), 1..=8)],
        vec((any::<Spot>(), 0..BLOCKERS.len()), 0..=8),
        prop_oneof![
            Just(Vec::new()),
            vec(proptest::option::of(any::<Spot>()), 1..=6)
        ],
        prop_oneof![
            Just(Vec::new()),
            vec(proptest::option::weighted(0.5, experience()), 1..=6)
        ],
        // E08 T86b1, drawn last so that the draws before stay as they were.
        prop_oneof![
            Just(Vec::new()),
            vec(proptest::option::of(any::<u8>()), 1..=4)
        ],
        // E09 T9b2b, after them for the same reason.
        prop_oneof![
            Just(Vec::new()),
            vec(
                (
                    proptest::option::weighted(0.5, army()),
                    proptest::option::weighted(0.5, 0..TOWN_BUILDINGS.len()),
                ),
                1..=4
            )
        ],
        vec((any::<Spot>(), super::play::town()), 0..=2),
        // E08 T106b2, after them for the same reason.
        vec((any::<Spot>(), 0..TELEPORTER_OBJECTS.len()), 0..=4),
    )
        .prop_map(
            |(
                seed,
                armies,
                tiles,
                removed,
                added,
                moved,
                experience,
                owners,
                towns,
                added_towns,
                teleporters,
            )| {
                Unseen {
                    seed,
                    armies,
                    tiles,
                    removed,
                    added,
                    moved,
                    experience,
                    owners,
                    towns,
                    added_towns,
                    teleporters,
                }
            },
        )
}

/// An army of its own for the viewer's heroes: at least one stack (a hero whose slots are all
/// empty gets its type's starting army, drawn from the seed).
fn own_army() -> impl Strategy<Value = Vec<Option<(u16, u16)>>> {
    slots().prop_filter("a stack at least", |slots| {
        slots.iter().any(Option::is_some)
    })
}

/// The tiles a template anchored at `anchor` covers on the map (blocked and visitable; a special
/// ground's, which neither blocks nor is visited, the anchor it lies on: E08 T20b3b1).
fn covers(anchor: Spot, template: usize, side: u8) -> impl Iterator<Item = Spot> {
    let (ax, ay, az) = anchor;
    let (blocked, visitable) = masks(template);
    let lies: &[(u8, u8)] = if blocked.is_empty() && visitable.is_empty() {
        &[(0, 0)]
    } else {
        &[]
    };
    blocked
        .iter()
        .chain(visitable)
        .chain(lies)
        .filter_map(move |&(column, row)| {
            let x = ax.checked_sub(column).filter(|&x| x < side)?;
            let y = ay.checked_sub(row).filter(|&y| y < side)?;
            Some((x, y, az))
        })
}

/// The tiles of the map a plan's object other than a hero covers ([`covers`]; E09 T9b2b: a town's
/// [`town_covers`], since its template is no `KINDS` entry, the town lane's `TRAPS.md`).
fn footprint(o: &Object, side: u8) -> Vec<Spot> {
    let anchor = (o.pos.x, o.pos.y, o.pos.z);
    if matches!(o.body, Body::Town(_)) {
        town_covers(anchor, side).collect()
    } else {
        covers(anchor, usize::try_from(o.template - 1).unwrap(), side).collect()
    }
}

/// The tiles a plan's town anchored at `anchor` covers on the map (E09 T9b2b; `play.rs`'s
/// [`TOWN_BLOCKED`], its entrance among them).
fn town_covers((ax, ay, az): Spot, side: u8) -> impl Iterator<Item = Spot> {
    TOWN_BLOCKED.iter().filter_map(move |&(column, row)| {
        let x = ax.checked_sub(column).filter(|&x| x < side)?;
        Some((x, ay.checked_sub(row)?, az))
    })
}

/// The entrance of a plan's town anchored at `anchor` (E09 T9b2b; `play.rs`'s
/// [`TOWN_ENTRANCE`]), if it lies on the map.
fn town_entrance((ax, ay, az): Spot) -> Option<Spot> {
    Some((
        ax.checked_sub(TOWN_ENTRANCE.0)?,
        ay.checked_sub(TOWN_ENTRANCE.1)?,
        az,
    ))
}

/// A Shipyard's offsets from its entrance where its boat tile may lie (ADV-SHY-001), the packs'
/// (every Shipyard's kind has the original's twelve).
fn shipyard_offsets() -> &'static [(i8, i8)] {
    let types = FAITHFUL.adventure().object_types();
    types
        .iter()
        .find_map(|t| match &t.kind {
            ObjectKind::Shipyard { offsets, .. } => Some(offsets.as_slice()),
            _ => None,
        })
        .unwrap()
}

/// The class of a plan's object by its template (`KINDS`), none for a hero or (E09 T9b2b) a town.
fn kind(o: &Object) -> Option<u32> {
    (o.template != HERO_TEMPLATE && !matches!(o.body, Body::Town(_)))
        .then(|| KINDS[usize::try_from(o.template - 1).unwrap() / BLOCKERS.len()].0)
}

/// Whether a plan's object is a teleporter (E08 T106b2; `play.rs`'s `TELEPORTERS`: the monoliths'
/// classes 43 to 45, the Subterranean Gate's 103 and the Whirlpool's 111).
fn teleporter(o: &Object) -> bool {
    matches!(kind(o), Some(43..=45 | 103 | 111))
}

/// The tiles of the map a plan's object other than a hero or a town is visited from (E08 T106b2:
/// its template's visitable mask at its anchor).
fn visited_from(o: &Object) -> Vec<Spot> {
    let (_, visitable) = masks(usize::try_from(o.template - 1).unwrap());
    visitable
        .iter()
        .filter_map(|&(column, row)| {
            Some((
                o.pos.x.checked_sub(column)?,
                o.pos.y.checked_sub(row)?,
                o.pos.z,
            ))
        })
        .collect()
}

/// The heroes of `m`, in the map's order: each one's owner (a colour) and army.
fn heroes(m: &mut RawMap) -> impl Iterator<Item = (u8, &mut Option<Vec<Option<Stack>>>)> {
    m.objects.iter_mut().filter_map(|o| match &mut o.body {
        Body::Hero(hero) => Some((hero.owner, &mut hero.army)),
        _ => None,
    })
}

/// The tile a hero object stands on: one column left of its anchor.
fn standing_on(o: &Object) -> Spot {
    (o.pos.x - 1, o.pos.y, o.pos.z)
}

fn stacks(slots: &[Option<(u16, u16)>]) -> Vec<Option<Stack>> {
    slots
        .iter()
        .map(|slot| slot.map(|(creature, count)| Stack { creature, count }))
        .collect()
}

/// `m` with `unseen`'s changes where the viewer (`colour`) never sees them: `ground` says whether
/// it never sees a tile's terrain, road and river, `objects` whether it never sees what objects
/// cover there and the heroes standing there; a monster it never sees where it never sees the
/// ground (E08 decision 40: a monster shows on the fringe in either profile). A hero's tile stays
/// land, and no blocker is added over it; (E08 T75b) a boat's tile stays water, and no blocker is
/// added over it (the setup refuses both, ADV-SEA-001), while a boat the viewer never sees may be
/// removed as a blocker is. (E08 T96b1) An object the viewer owns at load stays, and stays its
/// own, wherever it lies: what it owns is its own, and so its income (GAM-RES-003), which the
/// start's reveal does not always show (ADV-OWN-002: an object visited from no tile of the map, as
/// a mine anchored on the map's first column, has no entrance and reveals nothing). A random
/// dwelling (increment 10's objects in the plans) shows as the dwelling the build resolves it to,
/// whose footprint may lie past its template's at a moved anchor: it is removed, or its owner at
/// load changed, only where the viewer sees none of the tiles it may cover once resolved
/// ([`object_reach`]), and no hero is moved onto one of those tiles. (E09 T9b2b) A town the viewer
/// never sees ([`footprint`]) may take another owner (not where a hero stands on its entrance),
/// garrison and buildings, unless it is the viewer's; it is removed only after every town the
/// viewer sees (a seen town's `TownId` counts the towns before it), and towns are added after
/// every other object; its tiles take no hero moved and no object added, its entrance stays land.
/// A Shipyard's offsets where its boat tile may lie (ADV-SHY-001) keep their terrain and objects.
/// (E08 T106b2) A teleporter the viewer never sees is removed as a blocker is (none draws anything
/// at the setup); the tiles every teleporter is visited from keep their surface (A-42, the build's
/// `SetupError::TeleporterSurface`: a monolith's and a gate's land, a Whirlpool's water), and no
/// blocker is added over its tiles; and teleporters are added after every other object where the
/// viewer sees none of their tiles, as a plan's are laid out (on their surface, alone on their
/// tiles, of a kind whose template the map holds), so that a channel it sees a member of may hold
/// other hidden exits or members and a gate it sees another pair: a hidden jump's exit may differ,
/// never what the viewer is shown. (E09 T84) An Obelisk and the Grail's object stay wherever they
/// lie: the count of the numbered Obelisks is every viewer's (TWN-OBL-001), and without the
/// Grail's object its place would be drawn (TWN-GRL-001); a Necropolis stays as it is and none is
/// added: its Cover of Darkness hides the viewer's tiles whoever sees it (TWN-COV-001).
fn vary(
    m: &RawMap,
    colour: u8,
    unseen: &Unseen,
    ground: impl Fn(Spot) -> bool,
    objects: impl Fn(Spot) -> bool,
) -> RawMap {
    let mut m = m.clone();
    let side = u8::try_from(m.terrain.size).unwrap();
    let levels = u8::try_from(m.terrain.levels).unwrap();
    let mut standing: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| o.template == HERO_TEMPLATE)
        .map(standing_on)
        .collect();
    let afloat: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| kind(o) == Some(8))
        .map(|o| (o.pos.x, o.pos.y, o.pos.z))
        .collect();
    // E08 T86b1: an ownable object's entrance stays land, as a hero's tile (the import refuses one
    // on water: `OwnedOnWater`); (E08 T96b1) an abandoned mine's too, which is ownable (`lay_out`'s
    // `OWNABLE`) though neutral at load, with no owner in its body. (E08 T97b1) Not a dwelling's
    // (whose body is `Owned`) nor a random dwelling's: the import builds one entered from water
    // and `lay_out` lays it out there (survey `E08-dwellings.md` §17). (E09 T9b2b) A town's
    // entrance too, as the plans lay them out (`play.rs`'s `towns_laid_out`). (E09 T29b, a gap of
    // `master`'s found by the setup's baseline) A map garrison's, ownable since E08 T116b1
    // (`garrisons_laid_out`).
    let entrances: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| {
            matches!(
                o.body,
                Body::Mine { .. }
                    | Body::AbandonedMine(_)
                    | Body::Owned { .. }
                    | Body::Garrison { .. }
            ) && !(DWELLINGS.0..DWELLINGS.0 + DWELLINGS.1)
                .contains(&(usize::try_from(o.template - 1).unwrap() / BLOCKERS.len()))
        })
        .flat_map(|o| {
            let (_, visitable) = masks(usize::try_from(o.template - 1).unwrap());
            visitable.iter().filter_map(|&(column, row)| {
                Some((
                    o.pos.x.checked_sub(column)?,
                    o.pos.y.checked_sub(row)?,
                    o.pos.z,
                ))
            })
        })
        .chain(
            m.objects
                .iter()
                .filter(|o| matches!(o.body, Body::Town(_)))
                .filter_map(|o| town_entrance((o.pos.x, o.pos.y, o.pos.z))),
        )
        .collect();
    // E08 T106b2: the tiles a teleporter is visited from, each with whether it must stay water (a
    // Whirlpool's, as a boat's tile) or land (a monolith's or a gate's, as an entrance): the build
    // refuses one off its surface (A-42), removed or not.
    let surfaces: Vec<(Spot, bool)> = m
        .objects
        .iter()
        .filter(|o| teleporter(o))
        .flat_map(|o| {
            let water = kind(o) == Some(111);
            visited_from(o).into_iter().map(move |spot| (spot, water))
        })
        .collect();
    // A Shipyard's boat tile is fixed when the game is built: the first of its kind's offsets from
    // its entrance on water that no object blocks or is visited from (ADV-SHY-001), and a boat
    // built there shows it to its builder and to the players that see the tile (ADV-SHY-002), so
    // that these tiles keep their terrain and what objects cover them, from each tile a Shipyard is
    // visited from (a case of `master`'s found by E09 T9b2b's stress: another player's boat built
    // on a tile the viewer sees, as an earlier offset it never saw became land). (E09 T60b) So is
    // a town's spot, of its type's boat offsets from its entrance (TWN-SET-011): its Shipyard's
    // boats lie there (TWN-SHY-001), and a town without a spot stands none (the plans' service
    // towns make water there, `play.rs`' `towns_laid_out`).
    let offsets = |entrance: Option<(u8, u8)>, az: u8, offsets: &'static [(i8, i8)]| {
        offsets.iter().filter_map(move |&(dx, dy)| {
            let (ex, ey) = entrance?;
            let x = ex.checked_add_signed(dx).filter(|&x| x < side)?;
            let y = ey.checked_add_signed(dy).filter(|&y| y < side)?;
            Some((x, y, az))
        })
    };
    let harbour: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| kind(o) == Some(87))
        .flat_map(|o| {
            let (_, visitable) = masks(usize::try_from(o.template - 1).unwrap());
            let (ax, ay, az) = (o.pos.x, o.pos.y, o.pos.z);
            visitable.iter().flat_map(move |&(column, row)| {
                let entrance = ax.checked_sub(column).zip(ay.checked_sub(row));
                offsets(entrance, az, shipyard_offsets())
            })
        })
        .chain(
            m.objects
                .iter()
                .filter(|o| matches!(o.body, Body::Town(_)))
                .flat_map(|o| {
                    let entrance = town_entrance((o.pos.x, o.pos.y, o.pos.z));
                    offsets(
                        entrance.map(|(x, y, _)| (x, y)),
                        o.pos.z,
                        town_boat_offsets(),
                    )
                }),
        )
        .collect();
    let spots =
        (0..levels).flat_map(|z| (0..side).flat_map(move |y| (0..side).map(move |x| (x, y, z))));
    for ((spot, tile), new) in spots.zip(&mut m.terrain.tiles).zip(&unseen.tiles) {
        if let Some((terrain, road, river)) =
            new.filter(|_| ground(spot) && !harbour.contains(&spot))
        {
            let land = standing.contains(&spot)
                || entrances.contains(&spot)
                || surfaces.contains(&(spot, false));
            let water = afloat.contains(&spot) || surfaces.contains(&(spot, true));
            tile.terrain = if terrain >= 8 && land {
                2
            } else if water {
                8
            } else {
                terrain
            };
            tile.road = road;
            tile.river = river;
        }
    }
    // The tiles of the monsters the viewer sees (where it sees the ground, decision 40), which no
    // object added or removed may cover (E08 T31: random cases found one): the last object on a
    // tile takes its visits (ADV-OBJ-003), so the monster would stop guarding (ADV-MON-005), and
    // the viewer's paths would show it.
    let seen_monsters: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| kind(o) == Some(54))
        .flat_map(|o| footprint(o, side))
        .filter(|&spot| !ground(spot))
        .collect();
    let unseen_blocker = |anchor: Spot, template: usize| {
        let monster = KINDS[template / BLOCKERS.len()].0 == 54;
        covers(anchor, template, side).all(|spot| {
            objects(spot)
                && (!monster || ground(spot))
                && !seen_monsters.contains(&spot)
                && !harbour.contains(&spot)
        })
    };
    // E08 T96b1: a random dwelling the viewer owns at load stays too (its body holds its owner);
    // (E09 T9b2b) and a town.
    let own = |o: &Object| match o.body {
        Body::Mine { owner } | Body::Owned { owner } => owner == u32::from(colour),
        Body::RandomDwelling(ref d) => d.owner == u32::from(colour),
        Body::Town(ref t) => t.owner == colour,
        _ => false,
    };
    // E08 T96b1: the tiles a random dwelling may cover once resolved past its template's
    // ([`object_reach`]: its outcomes' footprints at the moved anchor), which the viewer sees of it
    // as of any object (its view is the resolved dwelling's): it is removed only when it sees none
    // of them either, nor a monster there (as [`unseen_blocker`]'s).
    let unseen_reach = |o: &Object| {
        object_reach(o, side)
            .into_iter()
            .all(|spot| objects(spot) && !seen_monsters.contains(&spot) && !harbour.contains(&spot))
    };
    // E09 T9b2b: a town (whose tiles no other object's of a plan cover) is removed only where
    // the viewer sees none of its tiles nor a monster there, as a blocker, and only after every
    // town it sees: a seen town's `TownId`, which its view and its object's show, counts the towns
    // before it (`docs/06-security.md`, "What a viewer may know: a town").
    let unseen_town = |o: &Object| {
        footprint(o, side)
            .into_iter()
            .all(|spot| objects(spot) && !seen_monsters.contains(&spot) && !harbour.contains(&spot))
    };
    let seen: Vec<bool> = m
        .objects
        .iter()
        .filter(|o| matches!(o.body, Body::Town(_)))
        .map(|o| !footprint(o, side).into_iter().all(&objects))
        .collect();
    let last_seen = seen.iter().rposition(|&seen| seen);
    // E09 T84 (a gap of `master`'s met at the raised cases): a Necropolis may stand the Cover of
    // Darkness (the plans' service town, a town event's build), which from day 2 hides a disc of
    // every other team's explored tiles, told to the viewer whoever sees the town (TWN-COV-001):
    // its fog is public, so a Necropolis stays with its owner and buildings, and none is added.
    let templates = m.templates.clone();
    let necropolis = |o: &Object| {
        matches!(o.body, Body::Town(_)) && {
            let t = &templates[usize::try_from(o.template).unwrap()];
            (t.class, t.subclass) == (98, NECROPOLIS)
        }
    };
    let (mut blocker, mut town) = (0, 0);
    m.objects.retain(|o| {
        if o.template == HERO_TEMPLATE {
            return true;
        }
        let index = blocker;
        blocker += 1;
        let removed = unseen.removed.get(index % unseen.removed.len().max(1)) == Some(&true);
        if matches!(o.body, Body::Town(_)) {
            let ordinal = town;
            town += 1;
            let after = last_seen.is_none_or(|seen| ordinal > seen);
            return own(o) || necropolis(o) || !(removed && after && unseen_town(o));
        }
        // E09 T84: an Obelisk and the Grail stay (TWN-OBL-001: the count of the numbered ones is
        // every viewer's; TWN-GRL-001: without the Grail's object the place is drawn).
        if matches!(kind(o), Some(36 | 57)) {
            return true;
        }
        let template = usize::try_from(o.template - 1).unwrap();
        own(o)
            || !(removed
                && unseen_blocker((o.pos.x, o.pos.y, o.pos.z), template)
                && unseen_reach(o))
    });
    // E09 T9b2b: the towns' tiles, which no blocker added covers; (E08 T106b2) nor the
    // teleporters', each alone on its tiles as a plan lays it out (ADV-TEL-002: the last object
    // visited from a tile).
    let apart: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| matches!(o.body, Body::Town(_)) || teleporter(o))
        .flat_map(|o| footprint(o, side))
        .collect();
    for &((x, y, z), template) in &unseen.added {
        let anchor = (x % side, y % side, z % levels);
        if unseen_blocker(anchor, template)
            && covers(anchor, template, side).all(|spot| {
                !standing.contains(&spot) && !afloat.contains(&spot) && !apart.contains(&spot)
            })
        {
            let mut o = object(
                anchor.0,
                anchor.1,
                1 + u32::try_from(template).unwrap(),
                Body::None,
            );
            o.pos.z = anchor.2;
            m.objects.push(o);
        }
    }
    // E08 T86b1: the owners of the ownable objects the viewer never sees.
    let playing: Vec<u8> = (0u8..)
        .zip(&m.players)
        .filter(|&(c, p)| (p.human || p.computer) && c != colour)
        .map(|(c, _)| c)
        .collect();
    // (E08 T96b1) A placed dwelling's owner is among them (its body is `Owned`); a random
    // dwelling's comes after every other's, so that the others keep the owners they drew before,
    // and only when the viewer sees none of the tiles it may cover once resolved
    // ([`object_reach`]).
    let mut ownable = 0;
    let unseen_owner = |o: &Object| {
        o.template != HERO_TEMPLATE
            && footprint(o, side).into_iter().all(&objects)
            && object_reach(o, side).into_iter().all(&objects)
    };
    for random in [false, true] {
        for o in &mut m.objects {
            let unseen_object = unseen_owner(o);
            let owner = match &mut o.body {
                Body::Mine { owner } | Body::Owned { owner } if !random => owner,
                Body::RandomDwelling(d) if random => &mut d.owner,
                _ => continue,
            };
            if !unseen_object {
                continue;
            }
            let index = ownable;
            ownable += 1;
            if *owner == u32::from(colour) {
                continue;
            }
            match unseen.owners.get(index % unseen.owners.len().max(1)) {
                Some(Some(n)) if !playing.is_empty() => {
                    *owner = u32::from(playing[usize::from(*n) % playing.len()]);
                }
                Some(None) => *owner = 0xFF,
                _ => {}
            }
        }
    }
    // E09 T9b2b: the towns the viewer never sees, after every other ownable object: their owners
    // (one a hero stands on the entrance of keeps it: its visitor at load, TWN-VIS-002, whose
    // owner's team the town is), garrisons and buildings. One the viewer owns keeps all three: its
    // view shows them to it (TWN-VEW-003's owner's facts), its Tavern the level of every other
    // town's view (TWN-VEW-002), its garrison its own army.
    let mut changed = 0;
    for o in &mut m.objects {
        if !matches!(o.body, Body::Town(_)) || !unseen_owner(o) {
            continue;
        }
        let visited = town_entrance((o.pos.x, o.pos.y, o.pos.z))
            .is_some_and(|entrance| standing.contains(&entrance));
        let kept = necropolis(o);
        let Body::Town(body) = &mut o.body else {
            continue;
        };
        let index = ownable;
        ownable += 1;
        if body.owner == colour || kept {
            continue;
        }
        match unseen.owners.get(index % unseen.owners.len().max(1)) {
            Some(Some(n)) if !playing.is_empty() && !visited => {
                body.owner = playing[usize::from(*n) % playing.len()];
            }
            Some(None) if !visited => body.owner = u8::MAX,
            _ => {}
        }
        let change = unseen.towns.get(changed % unseen.towns.len().max(1));
        changed += 1;
        let Some((garrison, buildings)) = change else {
            continue;
        };
        if let Some(slots) = garrison {
            body.garrison = slots.as_deref().map(stacks);
        }
        if let Some(buildings) = *buildings {
            body.buildings = TOWN_BUILDINGS[buildings].clone();
        }
    }
    // E09 T9b2b: towns added where the viewer never sees them, after every other object (so
    // after every town, whose `TownId`s stay), as a plan's are laid out: on no tile of a hero, a
    // boat or another object (nor one a random dwelling may cover once resolved), nor a monster
    // the viewer sees, the entrance on the map's land.
    for ((x, y, z), town) in &unseen.added_towns {
        let anchor = (x % side, y % side, z % levels);
        let taken: Vec<Spot> = m
            .objects
            .iter()
            .filter(|o| o.template != HERO_TEMPLATE)
            .flat_map(|o| footprint(o, side).into_iter().chain(object_reach(o, side)))
            .collect();
        let land = town_entrance(anchor).is_some_and(|(ex, ey, ez)| {
            let at = (usize::from(ez) * usize::from(side) + usize::from(ey)) * usize::from(side)
                + usize::from(ex);
            m.terrain.tiles[at].terrain < 8
        });
        let free = town_covers(anchor, side).all(|spot| {
            objects(spot)
                && !seen_monsters.contains(&spot)
                && !standing.contains(&spot)
                && !afloat.contains(&spot)
                && !taken.contains(&spot)
                && !harbour.contains(&spot)
        });
        if land && free {
            let mut town = TownPlan {
                visited: false,
                ..town.clone()
            };
            hygienic_town(&mut town);
            // E09 T84: no Necropolis added (its Cover's fog is public, above).
            let factions = if m.header.version == crate::model::Version::RoE {
                8
            } else {
                9
            };
            if town
                .faction
                .is_some_and(|f| u32::from(f) % factions == NECROPOLIS)
            {
                continue;
            }
            let owner = town
                .owner
                .filter(|_| !playing.is_empty())
                .map_or(u8::MAX, |n| playing[usize::from(n) % playing.len()]);
            add_town(&mut m, anchor, &town, owner, None);
        }
    }
    // E08 T106b2: teleporters added where the viewer never sees them, after every other object, as
    // a plan's are laid out (`play.rs`'s `teleporters_laid_out`): every tile it is visited from on
    // its surface, one at least, and alone on its tiles: on no tile of a hero, a boat or another
    // object (nor one a random dwelling may cover once resolved), nor a monster the viewer sees or
    // a Shipyard's offsets. Only a kind whose template the map holds: `lay_out` writes the typed
    // objects' up to the last one the plan uses, the towns' after them.
    for &((x, y, z), which) in &unseen.teleporters {
        let template = TELEPORTER_OBJECTS[which];
        let (class, subclass, _) = KINDS[template / BLOCKERS.len()];
        let written = (m.templates.get(1 + template))
            .is_some_and(|t| (t.class, t.subclass) == (class, subclass));
        let anchor = (x % side, y % side, z % levels);
        let taken: Vec<Spot> = m
            .objects
            .iter()
            .filter(|o| o.template != HERO_TEMPLATE)
            .flat_map(|o| footprint(o, side).into_iter().chain(object_reach(o, side)))
            .collect();
        let mut o = object(
            anchor.0,
            anchor.1,
            1 + u32::try_from(template).unwrap(),
            Body::None,
        );
        o.pos.z = anchor.2;
        let visits = visited_from(&o);
        let surface = |&(tx, ty, tz): &Spot| {
            let at = (usize::from(tz) * usize::from(side) + usize::from(ty)) * usize::from(side)
                + usize::from(tx);
            let terrain = m.terrain.tiles[at].terrain;
            if template == WHIRLPOOL_OBJECT {
                terrain == 8
            } else {
                terrain < 8
            }
        };
        let free = covers(anchor, template, side).all(|spot| {
            objects(spot)
                && !seen_monsters.contains(&spot)
                && !standing.contains(&spot)
                && !afloat.contains(&spot)
                && !taken.contains(&spot)
                && !harbour.contains(&spot)
        });
        if written && !visits.is_empty() && visits.iter().all(surface) && free {
            m.objects.push(o);
        }
    }
    // E08 T96b1: and the tiles a random dwelling may cover once resolved, whatever it draws (the
    // setup refuses a hero there, `SetupError::RandomDwellingTile`).
    let blocked: Vec<Spot> = m
        .objects
        .iter()
        .filter(|o| o.template != HERO_TEMPLATE)
        .flat_map(|o| footprint(o, side).into_iter().chain(object_reach(o, side)))
        .collect();
    let mut other = 0;
    for o in &mut m.objects {
        let Body::Hero(hero) = &mut o.body else {
            continue;
        };
        if hero.owner == colour {
            continue;
        }
        let index = other;
        other += 1;
        if let Some(Some(slots)) = unseen.armies.get(index % unseen.armies.len().max(1)) {
            hero.army = slots.as_deref().map(stacks);
        }
        let experience = unseen
            .experience
            .get(index % unseen.experience.len().max(1));
        if let (Some(Some(amount)), Some(own)) = (experience, &mut hero.experience) {
            *own = *amount;
        }
        if let Some(Some((x, y, z))) = unseen.moved.get(index % unseen.moved.len().max(1)) {
            let (from, to) = (standing_on(o), (x % side, y % side, z % levels));
            let at = (usize::from(to.2) * usize::from(side) + usize::from(to.1))
                * usize::from(side)
                + usize::from(to.0);
            if objects(from)
                && objects(to)
                && m.terrain.tiles[at].terrain < 8
                && !blocked.contains(&to)
                && !standing.contains(&to)
            {
                o.pos = Pos {
                    x: to.0 + 1,
                    y: to.1,
                    z: to.2,
                };
                standing.retain(|&spot| spot != from);
                standing.push(to);
            }
        }
    }
    m
}

/// The viewer sees the same of `a` and `b`: its observation, its legal commands and the legal
/// moves of every hero it sees, and since E08 T144a1 their casts' targets.
fn check_same(
    a: &GameState,
    b: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
) -> Result<(), TestCaseError> {
    let seen = observe(a, rules, Viewer::Player(viewer));
    prop_assert_eq!(
        without_glances(without_tavern(seen.clone())),
        without_glances(without_tavern(observe(b, rules, Viewer::Player(viewer))))
    );
    let actor = Actor::Player(viewer);
    prop_assert_eq!(
        legal_commands(a, rules, actor),
        legal_commands(b, rules, actor)
    );
    for hero in &seen.adventure.heroes {
        prop_assert_eq!(
            legal_moves(a, rules, actor, hero.id),
            legal_moves(b, rules, actor, hero.id)
        );
        // E08 T144a1: Scuttle Boat's and Dimension Door's targets, per hero (decision 422).
        let targeted = rules
            .adventure()
            .spells()
            .iter()
            .filter(|(_, e)| e.targets());
        for &(spell, _) in targeted {
            prop_assert_eq!(
                h3_game::legal_cast_targets(a, rules, actor, (hero.id, spell)),
                h3_game::legal_cast_targets(b, rules, actor, (hero.id, spell))
            );
        }
    }
    Ok(())
}

/// The viewer's observation without its tavern heroes (E09 T37a, TWN-TAV-002): its own, drawn from
/// the taverns' stream and the pool, which the hygiene's variations change (the seed, the other
/// players' types), as they would its heroes' drawn experience; `h3-game`'s tavern tests check
/// that another player's never show. Since E24 M6 T9 without its own faction either
/// (TWN-SET-001: a Random choice is drawn from the seed), once no other player's shows.
fn without_tavern(mut seen: GameObservation) -> GameObservation {
    seen.tavern = [None, None];
    let own = seen.viewer.index();
    if let Some(player) = seen.players.get_mut(own) {
        player.faction = None;
    }
    assert!(seen.players.iter().all(|p| p.faction.is_none()));
    seen
}

/// The told events without the viewer's tavern heroes' (E09 T37a; [`without_tavern`]).
fn untavern(told: Vec<GameEvent>) -> Vec<GameEvent> {
    told.into_iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::TavernOffered { .. } | GameEvent::TavernPartSeen { .. }
            )
        })
        .collect()
}

/// The viewer's observation with each other player's hero's quick view at its level alone (E12
/// T32, ADV-INF-007): its stacks show that hero's army's creatures and their counts' words, at
/// level 2 the counts and the hero's facts, which the hygiene's variations change by design (the
/// other players' armies, the seed's draws of starting armies, their experience); [`check_told`]
/// checks the views against the events told, `h3-game`'s glance tests their values.
fn without_glances(mut seen: GameObservation) -> GameObservation {
    for quick in seen
        .heroes
        .iter_mut()
        .filter_map(|info| info.quick.as_mut())
    {
        quick.stacks.clear();
        quick.facts = None;
    }
    seen
}

/// The told events without the quick views (E12 T32; [`without_glances`]).
fn unglanced(told: Vec<GameEvent>) -> Vec<GameEvent> {
    told.into_iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::HeroGlanced { .. } | GameEvent::HeroStackGlanced { .. }
            )
        })
        .collect()
}

/// A hero its owner hired (E09 T38a2; decision 141): the slot's view told before its hire, folded
/// with the parts told after it (`HiredPartSeen`, in [`HiredPart`]'s order), is its details in
/// `after` whole: the view's type, level, experience, primary skills, spell points, skills and
/// worn artifacts by position, its first backpack places, then the parts' levels offered, its
/// positions' count, the rest of its backpack and its spells. Since E09 T67a a hero that gained a
/// level after its hire (`levelled`: the Academy's experience, TWN-ONC-001) has the levels at which
/// Wisdom and a school were last offered its level-up's, which no event tells (the level-up's
/// oracles check them), taken as they are.
fn check_hired(
    after: &GameObservation,
    (hero, view): (HeroId, Option<&TavernHeroView>),
    parts: &[HiredPart],
    levelled: bool,
) -> Result<(), TestCaseError> {
    let view =
        view.ok_or_else(|| TestCaseError::fail(format!("{hero:?} hired from an empty slot")))?;
    prop_assert_eq!(view.hero.id, hero);
    let Some(&HiredPart::Details { offered, positions }) = parts.first() else {
        return Err(TestCaseError::fail(format!(
            "{hero:?}'s parts start without its details: {parts:?}"
        )));
    };
    let mut worn = vec![None; usize::from(positions)];
    let mut backpack = Vec::new();
    for &(place, artifact) in &view.artifacts {
        match place {
            ArtifactPlace::Worn(Position(at)) => {
                prop_assert!(at < worn.len(), "{:?}", place);
                worn[at] = Some(artifact);
            }
            ArtifactPlace::Backpack(_) => backpack.push(artifact),
        }
    }
    let mut spells = Vec::new();
    let mut patrol = None;
    for part in &parts[1..] {
        match *part {
            HiredPart::Carried(artifact) => backpack.push(artifact),
            HiredPart::Spell(spell) => spells.push(spell),
            // E12 T40 (GAM-HER-007): its own view's on the map, told when it has one.
            HiredPart::Patrol(held) => patrol = Some(held),
            HiredPart::Details { .. } => {
                return Err(TestCaseError::fail(format!("{part:?} twice")));
            }
        }
    }
    let folded = HeroDetails {
        hero_type: view.hero.hero_type,
        level: view.hero.level,
        experience: view.hero.experience,
        offered,
        primary: view.hero.primary,
        skills: view.skills.clone(),
        worn,
        backpack,
        spells,
        mana: view.hero.mana,
    };
    let info = after.heroes.iter().find(|h| h.id == hero);
    let details = info.and_then(|h| h.details.as_deref());
    let folded = HeroDetails {
        offered: match details {
            Some(details) if levelled => details.offered,
            _ => folded.offered,
        },
        ..folded
    };
    prop_assert_eq!(details, Some(&folded));
    let own = own_view(after, hero);
    prop_assert_eq!(own.and_then(|own| own.patrol), patrol);
    Ok(())
}

/// How many objects `viewer` knows what it learned of (E08 T64b; ADV-VIS-006: its `known`).
fn known(state: &GameState, viewer: PlayerId) -> usize {
    let visits = state.adventure().visits();
    let objects = 0..state.adventure().map().objects().len();
    objects
        .filter(|&i| visits.is_some_and(|v| v.knows(viewer, i)))
        .count()
}

/// The events as `viewer` is told them.
fn told(events: &[GameEvent], viewer: PlayerId) -> Vec<GameEvent> {
    events
        .iter()
        .filter_map(|event| project(event, Viewer::Player(viewer)))
        .collect()
}

/// Whether the viewer sees what stands on the tile at `pos`: objects and heroes (ADV-FOG-004,
/// ADV-FOG-005).
fn sees(view: &GameObservation, pos: TilePos) -> bool {
    matches!(view.adventure.tile(pos), Some(TileView::Seen(_)))
}

/// How much the viewer sees of a tile: nothing, its ground, everything.
fn depth(view: &TileView) -> u8 {
    match view {
        TileView::Hidden => 0,
        TileView::Ground { .. } => 1,
        TileView::Seen(_) => 2,
    }
}

/// What `viewer` is told of the jumps among a command's `events` in `game` (E08 T106b2; ADV-FOG-004
/// amended, increment 11's design note §10; A-41 not reproduced): a jump is told to its hero's
/// owner with both ends, and to another viewer exactly when it sees the entrance or the exit
/// (`seen`, its observation after the command: no viewer's sight shrinks, and in a command that
/// jumps none grows but the jumper's owner's), with the ends it sees alone, so that no viewer is
/// told an end it does not see.
fn check_jump_ends(
    game: &GameState,
    viewer: PlayerId,
    seen: &GameObservation,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let alone = Viewers::NONE.with(viewer);
    for event in events {
        let GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroTeleported { hero, from, to, .. },
            ..
        }) = *event
        else {
            continue;
        };
        let owner = game.adventure().hero(hero).map(|h| h.owner);
        prop_assert!(owner.is_some(), "{:?} off the map", event);
        let end = |tile: Option<TilePos>| tile.filter(|&t| owner == Some(viewer) || sees(seen, t));
        let (from, to) = (end(from), end(to));
        let told = (from.is_some() || to.is_some()).then(|| {
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTeleported {
                    hero,
                    from,
                    to,
                    seen_from: if from.is_some() { alone } else { Viewers::NONE },
                    seen_to: if to.is_some() { alone } else { Viewers::NONE },
                },
                seen_by: alone,
            })
        });
        prop_assert_eq!(project(event, Viewer::Player(viewer)), told, "{:?}", event);
    }
    Ok(())
}

/// What `viewer` is told of the garrison moves among a command's `events` (E09 T31, decision 101;
/// TWN-ROW-002 to -004): a viewer of the entrance whose view of the town is at its top level
/// (TWN-VEW-003; `seen`, its observation after the command: a move changes no viewer's level of
/// its town) is told the move by name, as the viewer alone; any other is told a hero leaving the
/// map or coming into sight on the entrance, so that the name reaches nobody who does not see
/// the town's garrison hero.
fn check_garrison_moves(
    viewer: PlayerId,
    seen: &GameObservation,
    events: &[GameEvent],
) -> Result<(), TestCaseError> {
    let alone = Viewers::NONE.with(viewer);
    for event in events {
        let GameEvent::Adventure(AdventureEvent { kind, seen_by }) = *event else {
            continue;
        };
        let top = |town| {
            let top = |view: &TownView| view.town == town && view.owner_facts.is_some();
            seen.towns.iter().any(top)
        };
        let kind = match kind {
            AdventureEventKind::GarrisonEntered {
                hero, town, pos, ..
            } => {
                if top(town) {
                    AdventureEventKind::GarrisonEntered {
                        hero,
                        town,
                        pos,
                        named: alone,
                    }
                } else {
                    AdventureEventKind::HeroRemoved { hero, pos }
                }
            }
            AdventureEventKind::GarrisonLeft {
                hero, town, pos, ..
            } => {
                if top(town) {
                    AdventureEventKind::GarrisonLeft {
                        hero,
                        town,
                        pos,
                        named: alone,
                    }
                } else {
                    AdventureEventKind::HeroStepped {
                        hero,
                        from: None,
                        to: Some(pos),
                        seen_from: Viewers::NONE,
                        seen_to: alone,
                        points: None,
                        owner: Viewers::NONE,
                    }
                }
            }
            _ => continue,
        };
        let told = seen_by
            .contains(viewer)
            .then_some(GameEvent::Adventure(AdventureEvent {
                kind,
                seen_by: alone,
            }));
        prop_assert_eq!(project(event, Viewer::Player(viewer)), told, "{:?}", event);
    }
    Ok(())
}

/// What `viewer` is shown of the creature banks from `before` to `after` given what it is `told`
/// (E08 T125b2a; ADV-BNK-006, ADV-VIS-006; increment 13's design note §10, §16): a bank's mark
/// (`visited`) is never lost and set only as told (`ObjectMarked`); its hint (`guards`) only with
/// the mark and never with the army, changed only as told (`GuardsChanged`: the creature and the
/// word, none when no word, looted or with none standing), the last told shown.
fn check_bank_views(
    rules: &GameRuleset,
    viewer: PlayerId,
    (before, after): (&GameObservation, &GameObservation),
    told: &[GameEvent],
) -> Result<(), TestCaseError> {
    let part = rules.adventure();
    let bank = |o: &ObjectView| {
        matches!(
            part.object_type(o.object_type).map(|t| &t.kind),
            Some(ObjectKind::Bank(_))
        )
    };
    let named = |o: &ObjectView| (o.object_type, o.anchor);
    for now in after.adventure.objects.iter().filter(|o| bank(o)) {
        prop_assert!(
            now.guards.is_none() || now.visited,
            "{:?}'s hint unmarked for {:?}",
            named(now),
            viewer
        );
        prop_assert!(
            now.guards.as_ref().is_none_or(|g| g.army.is_none()),
            "{:?}",
            now
        );
        let marked = told.iter().any(|e| {
            matches!(
                *e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::ObjectMarked { object_type, anchor },
                    ..
                }) if (object_type, anchor) == named(now)
            )
        });
        let hint = told.iter().rev().find_map(|e| match *e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::GuardsChanged {
                        object_type,
                        anchor,
                        creature,
                        count_word,
                    },
                ..
            }) if (object_type, anchor) == named(now) => {
                Some(count_word.map(|count_word| GuardsView {
                    creature,
                    count_word,
                    army: None,
                }))
            }
            _ => None,
        });
        let was = before
            .adventure
            .objects
            .iter()
            .find(|o| named(o) == named(now));
        if let Some(was) = was {
            prop_assert!(!was.visited || now.visited, "{:?} unmarked", named(now));
            prop_assert_eq!(
                now.visited,
                was.visited || marked,
                "{:?} for {:?}",
                named(now),
                viewer
            );
            prop_assert_eq!(
                &now.guards,
                hint.as_ref().unwrap_or(&was.guards),
                "{:?}",
                told
            );
        } else if let Some(hint) = &hint {
            prop_assert_eq!(&now.guards, hint, "{:?}", told);
        }
    }
    Ok(())
}

/// What a viewer is shown of the teleporters (E08 T106b2; increment 11's design note §10): each
/// kind is public where the viewer sees it, so its type (a monolith's channel, the picture's
/// colour) and its own tiles, and nothing else: no owner, guards, mark or tile of another object,
/// so neither its channel's exits nor its pair.
fn check_teleporter_views(
    rules: &GameRuleset,
    view: &GameObservation,
) -> Result<(), TestCaseError> {
    for o in &view.adventure.objects {
        let kind = rules
            .adventure()
            .object_type(o.object_type)
            .map(|t| &t.kind);
        if matches!(
            kind,
            Some(
                ObjectKind::Monolith { .. }
                    | ObjectKind::SubterraneanGate
                    | ObjectKind::Whirlpool { .. }
            )
        ) {
            let bare = ObjectView {
                monster: None,
                owner: None,
                production: None,
                guards: None,
                visited: false,
                boat_tile: None,
                artifact: None,
                town: None,
                ..o.clone()
            };
            prop_assert_eq!(o, &bare);
        }
    }
    Ok(())
}

/// Whether `command` visits a teleporter in `game`, before it applies (E08 T106b2): a move whose
/// path ends on a tile a monolith, a Subterranean Gate or a Whirlpool is visited from, or a revisit
/// of a hero standing on one (`play.rs`'s `teleporter_at`).
fn enters_teleporter(game: &GameState, rules: &GameRuleset, command: &GameCommand) -> bool {
    let tile = match command {
        GameCommand::Adventure(AdventureCommand::MoveHero { path, .. }) => path.last().copied(),
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
            game.adventure().hero(*hero).map(|h| h.pos)
        }
        _ => None,
    };
    tile.is_some_and(|tile| teleporter_at(game, rules, tile).is_some())
}

/// The observation's consistency with the events: `after` is `before` with what `viewer` was `told`
/// applied as a client would. The day, the acting players and the turn group follow the game's
/// events; the heroes it sees move as the projected steps say (a step names the viewer alone and
/// tells at least one tile; a step's tile it leaves is where the viewer last saw the hero, a step
/// it is not told the tile entered takes the hero out of its sight); a hero shows without a step
/// only on a tile the viewer did not see before, by its own command or a new day's reveal (E08
/// T58b). The viewer forgets nothing: a tile's view only deepens, and keeps what it showed; an
/// object it saw leaves its view only as an object removal it is told (E08 T13b), and a monster's
/// word of its count changes only as it is told (E08 T20b3b1); its treasury changes only by the
/// gains and payments it is told, which are its own. Its open decision and its purchases change
/// only as its offers' events say: an offer it is told opened is its decision, an answer closes it,
/// an accepted Cartographer's adds the type to its purchases (E08 T14b); a level-up it is told
/// opened is its decision, and the level it is told it gained closes it (E08 T30); (E09 T67c) one
/// told opened while a decision shows waits in `later`, the viewer's queue that outlives the
/// command (GAM-DEC-002: after its open ones), and shows once the decisions before it closed, unless
/// the closed level-up's hero's next took its place (a build's two visitors' levels, TWN-ONC-001);
/// a reveal it is
/// told explores at least that many more tiles; its keys change only by the keys it is told it
/// gained (T15a); its heroes' details only by the changes it is told, each of a hero it saw as its
/// own (T19a2a). Its planes change only by its own command (`own`), and its explored tiles grow at
/// a new day's start too (E08 T40: in `strict-fixed`, `ADV-QUIRK-18` off, each hero reveals around
/// it to its owner then, so another player's last end of turn of the day can widen a radius grown
/// since the hero's last step), and at a capture told to it as the town's new owner, whose reveal
/// a siege's last command brings, another player's or the system's (E09 T9b2a: as at a new day,
/// they only grow, and heroes and boats may show in them). (E09 T9b2a) A town's capture is told
/// to its new owner and to a viewer that saw its object, whose owner it changes; a Capitol's
/// change only after the town's capture; a town's view stays, its anchor, faction, name and fort
/// as they were, its owner and Capitol as it is told, its garrison by slot (the owner's) as the
/// merge's slots it is told say but after a battle of its own or the town's capture, and a town
/// shows only where its explored tiles grew (the garrison by its level and the top level's facts:
/// [`check_town_views`]).
/// An open decision as [`check_told`] follows it: an offer by its hero and object, a level-up,
/// a meeting's two heroes, or an army dialog's hero and group (E08 T51b).
#[derive(Debug, PartialEq)]
enum Open {
    Offer(HeroId, h3_adventure::ObjectTypeId, TilePos),
    LevelUp(LevelUpView),
    Meeting([HeroId; 2]),
    Dialog(HeroId, Vec<ArmyStack>),
    // E08 T63a: a choice and a University, named by the hero and the object.
    Choice(HeroId, h3_adventure::ObjectTypeId, TilePos),
    University(HeroId, h3_game::UniversityPlace),
    // E08 T95b: a hire dialog, named by its army and its source.
    Hire(h3_game::HireTarget, h3_game::HireSeen),
    // E08 T114a2: a map garrison's exchange, its hero, the garrison by type and anchor (E12 T44:
    // never by index) and its army.
    Exchange(
        HeroId,
        (h3_adventure::ObjectTypeId, TilePos),
        Vec<ArmyStack>,
    ),
    // E09 T39a: a map Tavern, named by the hero and the object.
    Tavern(HeroId, h3_adventure::ObjectTypeId, TilePos),
    // E08 T133b: a market, named by the hero and the object.
    Market(Option<HeroId>, h3_game::MarketSeen),
    // E08 T134a: an Altar of Sacrifice, named by the hero and the object.
    Altar(HeroId, h3_adventure::ObjectTypeId, TilePos),
    // E08 T134b1: a Hill Fort, named by the hero and the object.
    HillFort(HeroId, h3_adventure::ObjectTypeId, TilePos),
    // F5: a walk in progress, named by its hero.
    Walk(HeroId),
}

/// Whether one of `viewer`'s heroes on the map flies (E08 T142b): by its levels (the worn Angel
/// Wings) or its day's Fly (ADV-SPL-005).
fn flies(game: &GameState, rules: &GameRuleset, viewer: PlayerId) -> bool {
    let adventure = game.adventure();
    adventure
        .heroes()
        .iter()
        .filter(|h| h.owner == viewer)
        .any(|h| {
            let levels = game
                .hero(h.id)
                .map(|d| h3_heroes::movement(d, rules.core()));
            levels.is_some_and(|m| m.flying.is_some()) || adventure.day_spells(h.id).fly.is_some()
        })
}

/// Whether one of `viewer`'s heroes on the map may cast a spell with a target, Scuttle Boat or
/// Dimension Door (E08 T144a1; `h3_heroes::available_spells` among the adventure part's bound
/// spells): with `ADV-QUIRK-51` and `ADV-QUIRK-52` on (`faithful`) their listed targets read the
/// window's hidden tiles (the original's cursor; increment 15's design note §11.2, §11.3).
fn targets_hidden(game: &GameState, rules: &GameRuleset, viewer: PlayerId) -> bool {
    let part = rules.adventure();
    game.adventure()
        .heroes()
        .iter()
        .filter(|h| h.owner == viewer)
        .filter_map(|h| game.hero(h.id))
        .any(|d| {
            let known = h3_heroes::available_spells(d, rules.core()).unwrap_or_default();
            part.spells().iter().any(|&(spell, effect)| {
                // E09 T78: Town Portal's targets are its team's towns, never hidden.
                effect.targets() && effect != AdventureSpell::TownPortal && known.contains(&spell)
            })
        })
}

/// The owner's own view of `hero` in `view`: on the map, or (E09 T28a) in one of its towns'
/// garrisons, whose points (E09 T28b1: refilled at the owner's turn start, TWN-ROW-005) and marks
/// (the day's and the week's drops) change too.
fn own_view(view: &GameObservation, hero: HeroId) -> Option<&OwnHeroView> {
    let garrisoned = || {
        let mut all = view.adventure.garrison_heroes.iter();
        all.find(|h| h.id == hero).map(|h| &h.own)
    };
    let on_map = view.adventure.hero(hero).and_then(|h| h.own.as_ref());
    on_map.or_else(garrisoned)
}

fn check_told(
    viewer: PlayerId,
    (before, after): (&GameObservation, &GameObservation),
    (told, later): (&[GameEvent], &mut Vec<LevelUpView>),
    own: bool,
) -> Result<(), TestCaseError> {
    let mut day = before.day;
    // E08 T85b: the month's kind, public, told by its start.
    let mut month = before.month;
    // E09 T26a2: and the week's kind.
    let mut week = before.week;
    // E24 L5: and their names.
    let (mut month_name, mut week_name) = (before.month_name, before.week_name);
    let mut acting: Vec<bool> = before.players.iter().map(|p| p.acting).collect();
    // The turn group: the players whose turns start after the last turn that ended, if any did.
    let mut group = before.turn_group.clone();
    let mut started = false;
    // The heroes told coming into sight with no view of them yet (`HeroSighted`).
    let mut sighted: Vec<(HeroId, TilePos)> = Vec::new();
    let mut heroes: Vec<(HeroId, TilePos)> = before
        .adventure
        .heroes
        .iter()
        .map(|h| (h.id, h.pos))
        .collect();
    let mut stepped = Vec::new();
    let mut removed = Vec::new();
    let mut words = Vec::new();
    // E08 T75b: the empty boats the viewer sees, and the heroes it is told boarded (their boat's
    // type) or landed or left (none); (E08 T97b2) the heroes told stepping into its sight, whose
    // boat shows as it stands.
    let mut boats = before.adventure.boats.clone();
    let mut aboard: Vec<(HeroId, Option<u8>)> = Vec::new();
    let mut returned: Vec<HeroId> = Vec::new();
    let mut treasury = before.treasury.clone();
    // E12 T32 (ADV-INF-007): the quick views told, by hero, each as its head and stacks made it.
    let mut glanced: Vec<(HeroId, HeroQuickView)> = Vec::new();
    // E09 T84: the Obelisks' count (TWN-VEW-007), its v grown by the first visits told.
    let mut obelisks = before.obelisks;
    // E08 T85b: the timed events that fired at the viewer's turn start today, told by their
    // firing; a new day starts with none.
    let mut today = before.events_today.clone();
    let named = |d: &DecisionView| match d {
        DecisionView::Offer { offer: o, .. } => Open::Offer(o.hero, o.object_type, o.anchor),
        DecisionView::LevelUp(view) => Open::LevelUp(*view),
        DecisionView::Meeting { heroes } => Open::Meeting(*heroes),
        DecisionView::ArmyDialog { hero, group, .. } => Open::Dialog(*hero, group.clone()),
        DecisionView::Choice(c) => Open::Choice(c.hero, c.object_type, c.anchor),
        DecisionView::University { visit: v, .. } => Open::University(v.hero, v.place),
        DecisionView::Hire(view) => Open::Hire(view.target, view.source),
        DecisionView::Exchange {
            hero, object, army, ..
        } => Open::Exchange(*hero, *object, army.clone()),
        DecisionView::Tavern {
            hero,
            object_type,
            anchor,
        } => Open::Tavern(*hero, *object_type, *anchor),
        DecisionView::Market(view) => Open::Market(view.hero, view.place),
        DecisionView::Altar(view) => Open::Altar(view.hero, view.object_type, view.anchor),
        DecisionView::HillFort(view) => Open::HillFort(view.hero, view.object_type, view.anchor),
        DecisionView::Walk { hero } => Open::Walk(*hero),
    };
    // E08 T51b: the group of the army dialog the viewer is told closed, whose stacks are lost.
    let mut lost: Vec<ArmyStack> = Vec::new();
    // E08 T86b1: the mine of the viewer's open Leave Guards dialog, whose close makes the group
    // its guards (ADV-MIN-002), which the viewer's team sees whole (ADV-OWN-003).
    let mut guarding = match &before.decision {
        Some(DecisionView::ArmyDialog { mine, .. }) => *mine,
        _ => None,
    };
    // E08 T84a: the objects the viewer is told were flagged or whose guards' hint changed.
    let mut flagged = Vec::new();
    // E08 T85a: the monsters a creature month added that the viewer is told of (the game emits
    // them from T85b).
    let mut added = Vec::new();
    // E09 T82: the Holes the viewer is told were dug, by type and tile (TWN-DIG-001).
    let mut dug = Vec::new();
    let mut decision = before.decision.as_ref().map(named);
    let mut bought = before.adventure.bought.clone();
    let mut keys = before.adventure.keys;
    let mut revealed = 0;
    // E09 T69b (TWN-COV-001): the tiles a Cover's hide took from the viewer's team.
    let mut hidden = 0;
    // E08 T19a: whether the viewer is in a battle, by its start and end.
    let mut fighting = before.battle.is_some();
    // E08 T19a2a: the viewer's heroes whose details it is told changed.
    let mut changed = Vec::new();
    // E09 T9b2a: the towns it is told were captured and by whom, and the Capitols it is told
    // changed (TWN-CAP-001, -002), in order; the garrisons by slot it sees (its own towns',
    // TWN-VEW-003) as the merge's slots it is told change them (TWN-SIE-002); whether a battle of
    // its own ended, whose sides' armies, a siege's garrison among them, it changes.
    let mut captured: Vec<(TownId, PlayerId)> = Vec::new();
    // E09 T18b2a (SRV-Q26): the views of the towns it is told, each the last `TownChanged` of its
    // town with the stacks and income lines that follow it.
    let mut views: Vec<TownView> = Vec::new();
    // E08 T114b (ADV-GAR-006): the views of the map garrisons it is told, as the towns'.
    let mut garrison_views: Vec<MapGarrisonView> = Vec::new();
    let mut garrisons: Vec<(TownId, Vec<ArmyStack>)> = before
        .towns
        .iter()
        .filter_map(|t| Some((t.town, t.garrison.army.clone()?)))
        .collect();
    let mut ended = false;
    // E09 T37a: the viewer's tavern heroes as told, each slot's head then its parts.
    let mut tavern = before.tavern.clone();
    // E09 T38a2: the heroes it hired, each with its slot's view as it was told and the parts told
    // after its `HeroHired`.
    let mut hired: Vec<(HeroId, Option<TavernHeroView>, Vec<HiredPart>)> = Vec::new();
    // E09 T67a: those of them a level gained after the hire (the Academy's, TWN-ONC-001).
    let mut levelled: Vec<HeroId> = Vec::new();
    let alone = Viewers::NONE.with(viewer);
    for event in told {
        match *event {
            // E09 T37a (TWN-TAV-002): a slot's new hero, its lists following, the viewer's alone.
            GameEvent::TavernOffered { player, slot, hero } => {
                prop_assert_eq!(player, viewer);
                let view = tavern.get_mut(usize::from(slot));
                prop_assert!(view.is_some(), "{:?} of no slot", event);
                *view.unwrap() = hero.map(|hero| TavernHeroView {
                    hero,
                    army: Vec::new(),
                    skills: Vec::new(),
                    artifacts: Vec::new(),
                });
            }
            GameEvent::TavernPartSeen { player, slot, part } => {
                prop_assert_eq!(player, viewer);
                let view = tavern.get_mut(usize::from(slot)).and_then(Option::as_mut);
                prop_assert!(view.is_some(), "{:?} without its slot's hero", event);
                let view = view.unwrap();
                match part {
                    TavernPart::Stack(stack) => view.army.push(stack),
                    TavernPart::Skill { skill, level } => view.skills.push((skill, level)),
                    TavernPart::Artifact { place, artifact } => {
                        view.artifacts.push((place, artifact));
                    }
                }
            }
            // E09 T38a1 (TWN-TAV-003): a hire takes its slot's hero out of the owner's tavern,
            // the slot named to it alone; its slot's refill follows as a `TavernOffered`, its
            // details' parts to the owner alone. Since E09 T38a2 (the plans hire): the hero
            // shows on its tile to every player told, which sees it; the owner's slot's view
            // folded with the parts is its details ([`check_hired`]).
            GameEvent::HeroHired {
                player,
                hero,
                slot,
                pos,
                seen_by,
                ..
            } => {
                prop_assert_eq!(slot.is_some(), player == viewer, "{:?}", event);
                prop_assert!(seen_by.contains(viewer), "{:?}", event);
                prop_assert!(!heroes.iter().any(|&(id, _)| id == hero), "{:?}", event);
                heroes.push((hero, pos));
                if let Some(view) = slot.and_then(|slot| tavern.get_mut(usize::from(slot))) {
                    hired.push((hero, view.take(), Vec::new()));
                }
            }
            GameEvent::HiredPartSeen { player, hero, part } => {
                prop_assert_eq!(player, viewer);
                let at = hired.iter_mut().rev().find(|(id, ..)| *id == hero);
                prop_assert!(at.is_some(), "{:?} without its hire", event);
                at.unwrap().2.push(part);
            }
            // E08 T141a (ADV-PRI-002, -003): a freed prisoner as a hire, its view the owner's
            // alone and its lists following.
            GameEvent::PrisonerFreed {
                player,
                hero,
                pos,
                seen_by,
                view,
                ..
            } => {
                prop_assert_eq!(view.is_some(), player == viewer, "{:?}", event);
                prop_assert!(seen_by.contains(viewer), "{:?}", event);
                prop_assert!(!heroes.iter().any(|&(id, _)| id == hero), "{:?}", event);
                heroes.push((hero, pos));
                if let Some(view) = view {
                    let view = TavernHeroView {
                        hero: view,
                        army: Vec::new(),
                        skills: Vec::new(),
                        artifacts: Vec::new(),
                    };
                    hired.push((hero, Some(view), Vec::new()));
                }
            }
            GameEvent::PrisonerPartSeen { player, hero, part } => {
                prop_assert_eq!(player, viewer);
                let at = hired.iter_mut().rev().find(|(id, ..)| *id == hero);
                let view = at.and_then(|(_, view, _)| view.as_mut());
                prop_assert!(view.is_some(), "{:?} without its freeing", event);
                let view = view.unwrap();
                match part {
                    TavernPart::Stack(stack) => view.army.push(stack),
                    TavernPart::Skill { skill, level } => view.skills.push((skill, level)),
                    TavernPart::Artifact { place, artifact } => {
                        view.artifacts.push((place, artifact));
                    }
                }
            }
            GameEvent::PrisonFull { player, .. }
            | GameEvent::PrisonEmptied { player, .. }
            | GameEvent::SpellCast { player, .. }
            | GameEvent::CastFailed { player, .. }
            | GameEvent::VisitResumed { player, .. } => {
                prop_assert_eq!(player, viewer);
            }
            GameEvent::HeroChanged { player, hero, .. }
            | GameEvent::CreaturesRaised { player, hero, .. }
            | GameEvent::LevelGained { player, hero, .. } => {
                prop_assert_eq!(player, viewer);
                // Since E09 T48a a hire's hero learns the town's guild spells at once
                // (TWN-GLD-005): one hired by this command is the viewer's own too, each spell
                // folded after its parts as the details learn it ([`check_hired`]).
                let at = hired.iter_mut().rev().find(|(id, ..)| *id == hero);
                let own = before
                    .heroes
                    .iter()
                    .any(|h| h.id == hero && h.details.is_some())
                    || at.is_some();
                // Since E09 T49a1 the hire's Mana Vortex (TWN-GLD-009) sets its spell points
                // after them, as the details do.
                match (at, *event) {
                    (
                        Some(at),
                        GameEvent::HeroChanged {
                            change: HeroChange::LearnSpell(spell),
                            ..
                        },
                    ) => at.2.push(HiredPart::Spell(spell)),
                    (
                        Some(at),
                        GameEvent::HeroChanged {
                            change: HeroChange::SetSpellPoints(points),
                            ..
                        },
                    ) => {
                        if let Some(view) = at.1.as_mut() {
                            view.hero.mana = points;
                        }
                    }
                    // E09 T67a: and its visit of the town's buildings, after the Vortex, a
                    // primary skill or experience (TWN-ONC-001) with the levels it brings.
                    (
                        Some(at),
                        GameEvent::HeroChanged {
                            change: HeroChange::GainPrimary(gains),
                            ..
                        },
                    ) => {
                        if let Some(view) = at.1.as_mut() {
                            for (skill, gain) in view.hero.primary.iter_mut().zip(gains) {
                                *skill = skill.saturating_add(gain);
                            }
                        }
                    }
                    (
                        Some(at),
                        GameEvent::HeroChanged {
                            change: HeroChange::GainExperience(points),
                            ..
                        },
                    ) => {
                        if let Some(view) = at.1.as_mut() {
                            view.hero.experience = view.hero.experience.saturating_add(points);
                        }
                    }
                    (
                        Some(at),
                        GameEvent::LevelGained {
                            level,
                            primary,
                            skill,
                            ..
                        },
                    ) => {
                        if let Some(view) = at.1.as_mut() {
                            view.hero.level = level;
                            let raised = &mut view.hero.primary[primary.index()];
                            *raised = raised.saturating_add(1);
                            match skill.map(|s| (s, view.skills.iter_mut().find(|k| k.0 == s))) {
                                Some((_, Some(known))) => known.1 += 1,
                                Some((skill, None)) => view.skills.push((skill, 1)),
                                None => {}
                            }
                        }
                        levelled.push(hero);
                    }
                    _ => {}
                }
                prop_assert!(
                    own,
                    "{:?} of a hero the viewer did not see as its own",
                    event
                );
                changed.push(hero);
                // E08 T30: a level gained closes its open level-up, if it was one.
                if let GameEvent::LevelGained { level, .. } = *event {
                    let answered = |open: &Open| matches!(open, Open::LevelUp(v) if (v.hero, v.level) == (hero, level));
                    if decision.as_ref().is_some_and(answered) {
                        decision = None;
                    }
                }
            }
            GameEvent::LevelUpOpened {
                player,
                hero,
                level,
                primary,
                offers,
                levels,
            } => {
                prop_assert_eq!(player, viewer);
                let view = LevelUpView {
                    hero,
                    level,
                    primary,
                    offers,
                    levels,
                };
                // E09 T67c: behind a shown decision it waits (a build's garrison hero's, then its
                // visitor's; TWN-ONC-001), the closed level-up's next taking its place first.
                match decision {
                    Some(_) => later.push(view),
                    None => decision = Some(Open::LevelUp(view)),
                }
            }
            GameEvent::BattleStarted { seen_by, .. } => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(!fighting);
                fighting = true;
            }
            GameEvent::Battle { seen_by, .. } => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(fighting);
            }
            GameEvent::BattleEnded { seen_by, .. } => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(fighting);
                fighting = false;
                ended = true;
                // E08 T86b1: the guards' side of one of its mines is the viewer's (ADV-MIN-002,
                // GAM-BAT-001): their survivors stay as the guards, which it sees whole, told by
                // the battle's events (their hint's change by `GuardsChanged`).
                let own = before
                    .adventure
                    .objects
                    .iter()
                    .filter(|o| o.guards.as_ref().is_some_and(|g| g.army.is_some()));
                flagged.extend(own.map(|o| (o.object_type, o.anchor)));
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::CreaturesJoined { .. },
                seen_by,
            }) => prop_assert_eq!(seen_by, alone),
            // SRV-Q26 (b): a hero's movement points, day's maximum and (E24 M6 T9, ADV-MOV-018)
            // whether it can still move after the command, told to its owner alone, as the viewer's observation shows them after it (ADV-FOG-006).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::MovementChanged {
                        hero,
                        movement,
                        max_movement,
                        can_move,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let shown =
                    own_view(after, hero).map(|o| (o.movement, o.max_movement, o.can_move));
                let told = (movement, max_movement, can_move);
                prop_assert_eq!(shown, Some(told), "{:?}", event);
            }
            // E08 T142a: a hero's day spells after the command, its owner's alone.
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::DaySpellsChanged { hero, spells },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let shown = own_view(after, hero).map(|o| o.spells);
                prop_assert_eq!(shown, Some(spells), "{:?}", event);
            }
            // E08 T115a: a hero's battle bonuses and timed marks after the command, told to its
            // owner alone, as the viewer's observation shows them after it (ADV-FOG-006).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    kind @ (AdventureEventKind::BonusChanged { hero, .. }
                    | AdventureEventKind::OnceMarkChanged { hero, .. }
                    | AdventureEventKind::TimedMarkChanged { hero, .. }),
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let own = own_view(after, hero);
                prop_assert!(own.is_some(), "{:?}", event);
                let own = own.unwrap();
                let shown = match kind {
                    AdventureEventKind::BonusChanged { morale, luck, .. } => {
                        (own.bonuses.morale, own.bonuses.luck) == (morale, luck)
                    }
                    AdventureEventKind::OnceMarkChanged { bonus, held, .. } => {
                        own.bonuses.once.contains(&bonus) == held
                    }
                    AdventureEventKind::TimedMarkChanged {
                        object_type, held, ..
                    } => own.timed.contains(&object_type) == held,
                    _ => false,
                };
                prop_assert!(shown, "{:?}", event);
            }
            // E08 T105a2: a Whirlpool's loss, told to the hero's owner alone, as its army is
            // (ADV-TEL-006). E08 T115b: the Sirens' and the Stables' (ADV-BON-005, -008) and a
            // bonus visitable's visit that gave nothing (ADV-BON-002 to -008) likewise.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::WhirlpoolLoss { hero, .. }
                    | AdventureEventKind::SirensLoss { hero, .. }
                    | AdventureEventKind::CreaturesUpgraded { hero, .. }
                    | AdventureEventKind::NothingGained { hero, .. },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let own = before
                    .heroes
                    .iter()
                    .any(|h| h.id == hero && h.details.is_some());
                prop_assert!(own, "{:?} of a hero not the viewer's", event);
            }
            // E08 T95a1: a dwelling's free creatures refused for want of room, told to the hero's
            // owner alone, as its army is; none of a free creature at its dwelling, told to the
            // dwelling's owner alone (ADV-HIR-001): nothing the viewer sees changes.
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::JoinRefused { hero, .. },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let own = before
                    .heroes
                    .iter()
                    .any(|h| h.id == hero && h.details.is_some());
                prop_assert!(own, "{:?} of a hero not the viewer's", event);
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::NoneToRecruit { .. },
                seen_by,
            }) => prop_assert_eq!(seen_by, alone),
            // E08 T115b: a kind mark the viewer's team learned (ADV-BON-009), as its observation
            // shows it after the command; the visitor alone, the plans' players each on a team of
            // its own (an ally's share: `h3-adventure`'s kind mark tests, E10 T3a).
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::KindKnown { object_type },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(after.adventure.kinds.contains(&object_type), "{:?}", event);
                prop_assert!(
                    !before.adventure.kinds.contains(&object_type),
                    "{:?}",
                    event
                );
            }
            // E10 T3b2: a part of what a visit taught the viewer (ADV-VIS-006), an ally's or, since
            // E24 L5, its own: what it knows of the object after the command it did not before, a
            // find emptied since among them (the plans' players are each on a team of its own: an
            // ally's in `h3-adventure`'s team tests).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectKnown {
                        object_type,
                        anchor,
                        ..
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let known = |view: &AdventureObservation| {
                    let mut known = view.known.iter();
                    known
                        .find(|k| (k.object_type, k.anchor) == (object_type, anchor))
                        .cloned()
                };
                let now = known(&after.adventure);
                prop_assert!(now.is_some(), "{:?}", event);
                prop_assert_ne!(known(&before.adventure), now, "{:?}", event);
            }
            // E24 L5: a once-per-hero mark of a hero of the viewer's (ADV-TCH-001), which it holds
            // after the command and did not before.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::HeroMarked {
                        hero,
                        object_type,
                        anchor,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let holds = |view: &AdventureObservation| {
                    let own = view.heroes.iter().find(|h| h.id == hero);
                    own.and_then(|h| h.own.as_ref())
                        .is_some_and(|own| own.marks.contains(&(object_type, anchor)))
                };
                prop_assert!(!holds(&before.adventure), "{:?}", event);
                let there = after.adventure.heroes.iter().any(|h| h.id == hero);
                prop_assert!(!there || holds(&after.adventure), "{:?}", event);
            }
            // E24 L5: what the team of a flagged object's new owner sees of it (ADV-OWN-003), as
            // the object shows it after the command.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectOwned {
                        object_type,
                        anchor,
                        production,
                        boat_tile,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(flagged.contains(&(object_type, anchor)), "{:?}", event);
                let mut objects = after.adventure.objects.iter();
                let shown = objects.find(|o| (o.object_type, o.anchor) == (object_type, anchor));
                let shown = shown.map(|o| (o.production, o.boat_tile));
                prop_assert_eq!(shown, Some((production, boat_tile)), "{:?}", event);
            }
            // E08 T73: a boarding and a landing, told where the viewer sees heroes on the boat's
            // tile, as it sees the empty boat there (ADV-FOG-008); E08 T74b: a boat leaving with
            // its hero likewise (ADV-SEA-006). E08 T75b follows the boats: a boarding takes the
            // empty boat the viewer saw, a landing leaves one, facing the landing's way.
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::Boarded { hero, boat, at },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let i = boats.iter().position(|b| b.tile == at && b.kind == boat);
                prop_assert!(i.is_some(), "{:?} boards no boat the viewer saw", event);
                boats.remove(i.unwrap());
                aboard.push((hero, Some(boat)));
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::Landed {
                        hero,
                        boat,
                        at,
                        facing,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                boats.push(h3_adventure::BoatView {
                    tile: at,
                    kind: boat,
                    facing,
                });
                aboard.push((hero, None));
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::BoatRemoved { hero, .. },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                aboard.push((hero, None));
            }
            // E08 T62b2: an event's firing, told to its visitor's owner alone (ADV-FOG-007); E08
            // T74a: a message read likewise (ADV-PIK-017; the plans' bottles since T75b); E08
            // T105a1: a teleporter that leads nowhere likewise (ADV-TEL-004, ADV-TEL-005). E09
            // T80a: an Obelisk's visit, told to the visitor's team (TWN-OBL-001): the plans'
            // players each on a team of its own, the visitor alone; (E09 T84) a first visit adds
            // one to its count (TWN-VEW-007).
            // E12 T15a: a quest's text and completion, told to the visitor's owner alone
            // (ADV-QST-004).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::EventFired { hero, .. }
                    | AdventureEventKind::MessageRead { hero, .. }
                    | AdventureEventKind::QuestShown { hero, .. }
                    | AdventureEventKind::QuestCompleted { hero, .. }
                    | AdventureEventKind::LeadsNowhere { hero, .. }
                    | AdventureEventKind::ObeliskVisited { hero, .. }
                    // E12 T34b: a world view, the caster's owner's alone; the view keeps none.
                    | AdventureEventKind::WorldViewed { hero, .. },
                seen_by,
            }) => {
                let first = |kind: &AdventureEventKind| {
                    matches!(kind, AdventureEventKind::ObeliskVisited { first: true, .. })
                };
                if matches!(event, GameEvent::Adventure(e) if first(&e.kind)) {
                    obelisks.visited += 1;
                }
                prop_assert_eq!(seen_by, alone);
                let own = before
                    .heroes
                    .iter()
                    .any(|h| h.id == hero && h.details.is_some());
                prop_assert!(own, "{:?} of a hero not the viewer's", event);
            }
            // E08 T84a: a flag and a mine's guards' hint, told to the players that see the object
            // (and the flag to its new owner): its owner, production and guards may change. E08
            // T84b1: a weekly object's mark, told to the players whose mark it set: its visited
            // mark changes. E10 T4: an ownable freed by its owner's defeat, as a flag.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectFlagged {
                        object_type,
                        anchor,
                        ..
                    }
                    | AdventureEventKind::ObjectFreed {
                        object_type,
                        anchor,
                    }
                    | AdventureEventKind::GuardsChanged {
                        object_type,
                        anchor,
                        ..
                    }
                    | AdventureEventKind::ObjectMarked {
                        object_type,
                        anchor,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                flagged.push((object_type, anchor));
            }
            // E09 T8a2: a town's capture, told to the players that see the town and to its new
            // owner (TWN-CAP-001; the town epic's design note §11, §12): its object's owner
            // changes.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::TownCaptured {
                        town,
                        anchor,
                        owner,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let seen = before
                    .adventure
                    .objects
                    .iter()
                    .find(|o| o.town == Some(town));
                prop_assert!(
                    owner == viewer || seen.is_some_and(|o| o.anchor == anchor),
                    "{:?} of a town the viewer did not see",
                    event
                );
                flagged.extend(seen.map(|o| (o.object_type, o.anchor)));
                captured.push((town, owner));
            }
            // E09 T18b2a (SRV-Q26): the viewer's view of a town it sees, told whole by its facts,
            // then a stack its level shows each, then an income line of the top level each.
            GameEvent::TownChanged {
                player,
                town,
                owner,
                fort,
                capitol,
                built_today,
                level,
                slots,
                hall,
                garrison_hero,
                buildings,
            } => {
                prop_assert_eq!(player, viewer);
                let seen = before
                    .towns
                    .iter()
                    .chain(&after.towns)
                    .find(|t| t.town == town);
                prop_assert!(
                    seen.is_some(),
                    "{:?} of a town the viewer does not see",
                    event
                );
                let seen = seen.unwrap();
                // E09 T28b2: the told garrison by slot (its upper bar, a garrison hero's army with
                // one) replaces what the slots told before said; the stacks that follow fill it.
                garrisons.retain(|(t, _)| *t != town);
                if slots {
                    garrisons.push((town, Vec::new()));
                }
                views.retain(|t| t.town != town);
                views.push(TownView {
                    town,
                    anchor: seen.anchor,
                    owner,
                    faction: seen.faction,
                    name: seen.name.clone(),
                    listed: seen.listed,
                    fort,
                    capitol,
                    built_today,
                    garrison: GarrisonView {
                        level,
                        stacks: Vec::new(),
                        army: slots.then(Vec::new),
                    },
                    owner_facts: hall.map(|hall| TownOwnerView {
                        hall,
                        income: Vec::new(),
                        garrison_hero,
                    }),
                    buildings,
                });
            }
            GameEvent::TownStackSeen {
                player,
                town,
                stack,
                slot,
            } => {
                prop_assert_eq!(player, viewer);
                let view = views.last_mut().filter(|t| t.town == town);
                prop_assert!(view.is_some(), "{:?} without its town's change", event);
                let garrison = &mut view.unwrap().garrison;
                garrison.stacks.push(stack);
                prop_assert_eq!(slot.is_some(), garrison.army.is_some(), "{:?}", event);
                if let (Some(army), Some(slot), Some(count)) =
                    (&mut garrison.army, slot, stack.count)
                {
                    let stack = ArmyStack {
                        slot,
                        creature: stack.creature,
                        count,
                    };
                    army.push(stack);
                    if let Some((_, army)) = garrisons.iter_mut().find(|(t, _)| *t == town) {
                        army.push(stack);
                    }
                }
            }
            GameEvent::GarrisonChanged {
                player,
                object_type,
                anchor,
                owner,
                level,
                slots,
                removable,
            } => {
                prop_assert_eq!(player, viewer);
                let named =
                    |g: &MapGarrisonView| (g.object_type, g.anchor) == (object_type, anchor);
                let seen = before.garrisons.iter().chain(&after.garrisons).any(named);
                prop_assert!(seen, "{:?} of a garrison the viewer does not see", event);
                garrison_views.retain(|g| !named(g));
                garrison_views.push(MapGarrisonView {
                    object_type,
                    anchor,
                    owner,
                    garrison: GarrisonView {
                        level,
                        stacks: Vec::new(),
                        army: slots.then(Vec::new),
                    },
                    removable,
                });
            }
            GameEvent::GarrisonStackSeen {
                player,
                object_type,
                anchor,
                stack,
                slot,
            } => {
                prop_assert_eq!(player, viewer);
                let view = (garrison_views.last_mut())
                    .filter(|g| (g.object_type, g.anchor) == (object_type, anchor));
                prop_assert!(view.is_some(), "{:?} without its garrison's view", event);
                let garrison = &mut view.unwrap().garrison;
                garrison.stacks.push(stack);
                prop_assert_eq!(slot.is_some(), garrison.army.is_some(), "{:?}", event);
                if let (Some(army), Some(slot), Some(count)) =
                    (&mut garrison.army, slot, stack.count)
                {
                    army.push(ArmyStack {
                        slot,
                        creature: stack.creature,
                        count,
                    });
                }
            }
            GameEvent::TownIncomeSeen {
                player,
                town,
                resource,
                amount,
            } => {
                prop_assert_eq!(player, viewer);
                let view = views.last_mut().filter(|t| t.town == town);
                let facts = view.and_then(|t| t.owner_facts.as_mut());
                prop_assert!(facts.is_some(), "{:?} without its town's top level", event);
                facts.unwrap().income.push((resource, amount));
            }
            // E08 T84b1: a weekly object found empty, told to its visitor's owner alone; nothing
            // it sees changes. E08 T84b2: a Shipyard that makes no boat offer likewise.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectEmpty { .. } | AdventureEventKind::ShipyardBlocked { .. },
                seen_by,
            }) => prop_assert_eq!(seen_by, alone),
            // E08 T84b2: a boat built, told where the viewer sees heroes on its tile and to its
            // builder (ADV-SHY-002, ADV-FOG-008): an empty boat facing 2, as the map's.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::BoatBuilt { tile, boat_type }
                    | AdventureEventKind::BoatCreated { tile, boat_type },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                boats.push(h3_adventure::BoatView {
                    tile,
                    kind: boat_type,
                    facing: 2,
                });
            }
            // E08 T143a: Summon Boat's boat leaves the tile the viewer saw it on (an end it does
            // not see is `None`) and lies where it sees it now, its facing kept (ADV-SPL-003);
            // Scuttle Boat's sunk boat goes from where the viewer saw it (ADV-SPL-004).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::BoatSummoned {
                        boat,
                        from,
                        to,
                        facing,
                        ..
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(from.is_some() || to.is_some(), "{:?}", event);
                if let Some(from) = from {
                    let i = boats.iter().position(|b| b.tile == from && b.kind == boat);
                    prop_assert!(i.is_some(), "{:?} moves no boat the viewer saw", event);
                    boats.remove(i.unwrap());
                }
                if let Some(to) = to {
                    boats.push(h3_adventure::BoatView {
                        tile: to,
                        kind: boat,
                        facing,
                    });
                }
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::BoatScuttled { tile, boat },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let i = boats.iter().position(|b| b.tile == tile && b.kind == boat);
                prop_assert!(i.is_some(), "{:?} sinks no boat the viewer saw", event);
                boats.remove(i.unwrap());
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::MonsterChanged {
                        object_type,
                        anchor,
                        count_word,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                words.push(((object_type, anchor), count_word));
            }
            // E08 T85a: a creature month's monster, told to the players that see it as a placed
            // one: it shows with its creature and word, its one tile blocked and visited from.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::MonsterAdded {
                        object_type,
                        anchor,
                        creature,
                        count_word,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                added.push(((object_type, anchor), creature, count_word));
            }
            // E09 T82 (TWN-DIG-001): a dig told to the players that see its tile, its Hole lying
            // there from now on, what it found to the hero's team alone.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::Dug {
                        hero,
                        hole,
                        at,
                        found,
                        team,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert_eq!(found.is_some(), team == alone, "{:?} of {:?}", event, hero);
                if let Some(ty) = hole {
                    dug.push((ty, at));
                }
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::HeroRemoved { hero, pos }
                    | AdventureEventKind::GarrisonEntered { hero, pos, .. },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                let at = heroes.iter().position(|&(id, _)| id == hero);
                // E09 T28a, T28b2: a garrison hero leaving the game (at its town's capture,
                // `TWN-QUIRK-11`, or by its siege) was not on the map.
                let garrisoned = before
                    .adventure
                    .garrison_heroes
                    .iter()
                    .any(|g| g.id == hero);
                // E31's quick battle (GAM-BAT-018): nor was a hero a jump's exit showed, told into
                // sight just before the battle that beat it in the same command.
                let shown = ended && sighted.contains(&(hero, pos));
                if !((garrisoned || shown) && at.is_none()) {
                    prop_assert_eq!(at.map(|i| heroes[i].1), Some(pos), "{:?}", event);
                    heroes.remove(at.unwrap());
                }
            }
            // E09 T28a: a garrison hero comes out onto its town's entrance (TWN-ROW-003, -004).
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::GarrisonLeft { hero, pos, .. },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(!heroes.iter().any(|&(id, _)| id == hero), "{:?}", event);
                heroes.push((hero, pos));
            }
            GameEvent::OfferOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Offer(hero, object_type, anchor));
            }
            GameEvent::OfferRefused { player, .. } => prop_assert_eq!(player, viewer),
            // E09 T18b1: a town's build, its owner's; no plan builds before E09 T18b2, which
            // folds the views it changes (the mark, the owner's buildings, the Tavern's levels).
            GameEvent::TownBuilt { player, .. } => prop_assert_eq!(player, viewer),
            // E09 T18c: a town event, its owner's; no plan's town has one before E09 T19 (the
            // writer's events), what it gives and builds told around it as above.
            GameEvent::TownEventFired { player, .. }
            | GameEvent::TownCreaturesAdded { player, .. } => prop_assert_eq!(player, viewer),
            // E09 T39b2: a Den of Thieves' Thieves' Guild, the visitor's owner's alone; a snapshot
            // no view holds. Since E09 T40b the plans lay out Dens (`taverns`): the comparison
            // ends when the viewer is shown one (below).
            GameEvent::ThievesGuildSeen { player, .. }
            | GameEvent::GuildPartSeen { player, .. } => {
                prop_assert_eq!(player, viewer);
            }
            // E08 T63a: a choice and a University open as the viewer's decision.
            GameEvent::ChoiceOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Choice(hero, object_type, anchor));
            }
            GameEvent::UniversityOpened {
                player,
                hero,
                place,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::University(hero, place));
            }
            GameEvent::HireOpened {
                player,
                target,
                source,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Hire(target, source));
            }
            // E08 T51a: the management's events are the owner's (the plans manage since T52); a
            // slot of an army dialog's group changes its group (T51b).
            GameEvent::StackChanged { player, at, stack } => {
                prop_assert_eq!(player, viewer);
                if let (ArmyRef::Group, Some(Open::Dialog(_, group))) = (at.army, &mut decision) {
                    group.retain(|s| s.slot != at.slot);
                    group.extend(stack);
                    group.sort_by_key(|s| s.slot);
                }
                // E08 T114a2: a slot of the open exchange's garrison, at its opening and by its
                // commands.
                if at.army == ArmyRef::MapGarrison {
                    let open = match &mut decision {
                        Some(Open::Exchange(_, _, army)) => Some(army),
                        _ => None,
                    };
                    prop_assert!(open.is_some(), "{:?} without its open exchange", event);
                    let army = open.unwrap();
                    army.retain(|s| s.slot != at.slot);
                    army.extend(stack);
                    army.sort_by_key(|s| s.slot);
                }
                // E09 T8b2b: a garrison's slot at a siege's merge (TWN-SIE-002), told to the
                // garrison's owner, which sees it by slot (TWN-VEW-003).
                if let ArmyRef::Garrison(town) = at.army {
                    let army = garrisons.iter_mut().find(|(t, _)| *t == town);
                    prop_assert!(
                        army.is_some(),
                        "{:?} of a garrison the viewer did not see as its own",
                        event
                    );
                    let (_, army) = army.unwrap();
                    army.retain(|s| s.slot != at.slot);
                    army.extend(stack);
                    army.sort_by_key(|s| s.slot);
                }
            }
            GameEvent::FormationSet { player, .. } | GameEvent::TacticsSet { player, .. } => {
                prop_assert_eq!(player, viewer);
            }
            // E08 T51b: a meeting and an army dialog open and close as the viewer's decision;
            // what an army dialog's group held when it closed is lost.
            GameEvent::MeetingOpened { player, heroes } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Meeting(heroes));
            }
            // E10 T3b1 (GAM-TEM-003): an ally's hero's parts follow its meeting's opening; the
            // plans' players are each on a team of their own, so none is told here (the game's
            // unit tests and `h3-protocol`'s fold test them).
            GameEvent::MeetingPartSeen { player, .. } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(matches!(decision, Some(Open::Meeting(_))));
            }
            // E24 M6 T9 (HER-SPL-007): an ally's hero's lesson, before its meeting's opening.
            GameEvent::MeetingTaught { player, .. } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
            }
            // E24 M6 T9 (ADV-MKT-004): who sent the resources it gained, told to the receiver.
            GameEvent::ResourceSent { player, from, .. }
            | GameEvent::ResourceAsked { player, from, .. } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(from != viewer);
            }
            // E24 M6 T9 (GAM-TEM-005): a network game's alone.
            GameEvent::TradeOpened { .. }
            | GameEvent::TradePassed { .. }
            | GameEvent::TradeClosed { .. } => prop_assert!(false, "{:?}", event),
            // E12 T32 (ADV-INF-007, GAM-TEM-004): another player's hero's quick view, told to
            // the viewer, its stacks following (E10 T3b2's `HeroStackSeen` replaced); checked
            // against the observation after the command once all are told.
            GameEvent::HeroGlanced {
                player,
                hero,
                level,
                facts,
                slots,
            } => {
                prop_assert_eq!(player, viewer);
                glanced.retain(|&(seen, _)| seen != hero);
                let view = HeroQuickView {
                    level,
                    stacks: Vec::new(),
                    facts,
                    army: slots.then(Vec::new),
                };
                glanced.push((hero, view));
            }
            GameEvent::HeroStackGlanced {
                player,
                hero,
                stack,
                slot,
            } => {
                prop_assert_eq!(player, viewer);
                let view = glanced.last_mut().filter(|&&mut (seen, _)| seen == hero);
                prop_assert!(view.is_some(), "{:?} without its head", event);
                if let Some((_, view)) = view {
                    view.stacks.push(stack);
                    if let (Some(army), Some(slot)) = (view.army.as_mut(), slot) {
                        let count = stack.count.unwrap_or_default();
                        let creature = stack.creature;
                        army.push(ArmyStack {
                            slot,
                            creature,
                            count,
                        });
                    }
                }
            }
            // E08 T62b1: one event per stack of the group at its opening, in slot order.
            GameEvent::ArmyDialogOpened {
                player,
                hero,
                stack,
            } => {
                prop_assert_eq!(player, viewer);
                match &mut decision {
                    Some(Open::Dialog(open, group))
                        if *open == hero && group.last().is_none_or(|s| s.slot < stack.slot) =>
                    {
                        group.push(stack);
                    }
                    _ => {
                        prop_assert!(decision.is_none());
                        decision = Some(Open::Dialog(hero, vec![stack]));
                    }
                }
            }
            // E08 T84a: an own mine's Leave Guards dialog opens as the viewer's army dialog, its
            // guards following as its stacks (none for a mine without guards).
            GameEvent::LeaveGuardsOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Dialog(hero, Vec::new()));
                guarding = Some((object_type, anchor));
            }
            // E08 T114a2: a map garrison's exchange opens as the viewer's decision, its army's
            // stacks following as `StackChanged`.
            GameEvent::ExchangeOpened {
                player,
                hero,
                object_type,
                anchor,
                ..
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Exchange(hero, (object_type, anchor), Vec::new()));
            }
            GameEvent::TavernOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Tavern(hero, object_type, anchor));
            }
            GameEvent::MarketOpened {
                player,
                hero,
                place,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Market(hero, place));
            }
            GameEvent::AltarOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Altar(hero, object_type, anchor));
            }
            GameEvent::HillFortOpened {
                player,
                hero,
                object_type,
                anchor,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::HillFort(hero, object_type, anchor));
            }
            // F5: a walk in progress, its owner's alone (the plans never walk).
            GameEvent::WalkOpened { player, hero } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(decision.is_none());
                decision = Some(Open::Walk(hero));
            }
            // E08 T86b1: a Leave Guards dialog's close loses nothing: its group, which the viewer
            // was told stack by stack, is the mine's guards now.
            GameEvent::DecisionClosed { player } => {
                prop_assert_eq!(player, viewer);
                match decision.take() {
                    Some(Open::Dialog(..)) if guarding.is_some() => {
                        flagged.extend(guarding.take());
                    }
                    Some(Open::Dialog(_, group)) => lost = group,
                    open => prop_assert!(
                        matches!(
                            open,
                            Some(
                                Open::Meeting(_)
                                    | Open::Choice(..)
                                    | Open::University(..)
                                    | Open::Hire(..)
                                    | Open::Exchange(..)
                                    | Open::Tavern(..)
                                    | Open::Market(..)
                                    | Open::Altar(..)
                                    | Open::HillFort(..)
                            )
                        ),
                        "{:?}",
                        open
                    ),
                }
            }
            GameEvent::GroupLost { player, stack, .. } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(lost.contains(&stack), "{:?} was not in the group", stack);
            }
            GameEvent::OfferAnswered {
                player,
                object_type,
                anchor,
                accepted,
            } => {
                prop_assert_eq!(player, viewer);
                let open = decision.take();
                prop_assert!(
                    matches!(open, Some(Open::Offer(_, ty, at)) if (ty, at) == (object_type, anchor))
                );
                // The offer was open before the answer: the observation showed its kind.
                let kind = before
                    .decision
                    .as_ref()
                    .and_then(DecisionView::offer)
                    .map(|o| &o.kind);
                if accepted && matches!(kind, Some(OfferKind::Reveal { .. })) {
                    bought.push(object_type);
                    bought.sort();
                }
            }
            GameEvent::ResourcePaid {
                player,
                resource,
                amount,
            }
            | GameEvent::ResourceLost {
                player,
                resource,
                amount,
            } => {
                prop_assert_eq!(player, viewer);
                treasury[usize::from(resource.raw())] -= amount;
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TilesRevealed { count, .. },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, Viewers::NONE.with(viewer));
                revealed += count;
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::TilesHidden { count },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, Viewers::NONE.with(viewer));
                prop_assert!(count > 0, "{:?}", event);
                hidden += count;
            }
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::KeyGained { key },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, Viewers::NONE.with(viewer));
                keys |= 1 << key;
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectRemoved {
                        object_type,
                        anchor,
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, Viewers::NONE.with(viewer));
                removed.push((object_type, anchor));
            }
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => {
                prop_assert_eq!(player, viewer);
                treasury[usize::from(resource.raw())] += amount;
            }
            GameEvent::DayStarted { day: started } => {
                day = started;
                today.clear();
            }
            // E08 T85b: a timed event is told to its player alone, at its turn's start.
            GameEvent::TimedEventFired { player, event } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(group.contains(&viewer) && started, "{:?}", event);
                today.push(event);
            }
            // E08 T85b: a week and a month start only on a new day, told to every viewer.
            GameEvent::WeekStarted { kind, name, .. } => {
                prop_assert!(day != before.day);
                (week, week_name) = (kind, name);
            }
            GameEvent::MonthStarted { kind, name, .. } => {
                prop_assert!(day != before.day);
                (month, month_name) = (kind, name);
            }
            GameEvent::TurnEnded { player } => {
                acting[usize::from(player.raw())] = false;
                started = false;
            }
            GameEvent::TurnStarted { player } => {
                acting[usize::from(player.raw())] = true;
                if !started {
                    group.clear();
                    started = true;
                }
                group.push(player);
            }
            // E10 T4: the days without a town are the viewer's own (GAM-END-002); a defeat is
            // public, its turn's end told apart (GAM-END-003); the game's end too, ending every
            // turn without `TurnEnded` (GAM-END-007).
            GameEvent::LastTownLost { player } | GameEvent::DaysLeft { player, .. } => {
                prop_assert_eq!(player, viewer);
            }
            // A defeated viewer's open decision is dropped (`h3_game`'s `state/end.rs`).
            // its timed events too (`GameState::events_today`).
            GameEvent::PlayerDefeated { player, .. } => {
                if player == viewer {
                    decision = None;
                    later.clear();
                    today.clear();
                }
            }
            // E10 T6a (GAM-END-008), E12 T9b (GAM-END-009): the host's hand-over and take-over
            // change no piece; the plans issue none.
            GameEvent::PlayerHandedOver { .. } | GameEvent::PlayerTakenOver { .. } => {}
            // E24 M8 T6c (GAM-BAT-017): a player's setting, its own; the plans issue none.
            GameEvent::QuickCombatSet { player, .. } => {
                prop_assert_eq!(player, viewer);
            }
            GameEvent::GameOver { .. } => {
                acting.iter_mut().for_each(|acts| *acts = false);
                started = false;
                decision = None;
                later.clear();
                today.clear();
            }
            // E24 M5 T11b: a hero coming into the viewer's sight is told first, another
            // player's that the viewer did not see; the step, jump or garrison exit that follows
            // puts it on the map (E31's quick battle: or the battle that follows takes it off).
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::HeroSighted {
                        hero, owner, pos, ..
                    },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(owner != viewer, "{:?}", event);
                prop_assert!(!heroes.iter().any(|&(id, _)| id == hero), "{:?}", event);
                sighted.push((hero, pos));
            }
            // E24 M8 T10 (ADV-MOV-017): a turn without a step, of a hero the viewer sees.
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTurned { hero, facing },
                seen_by,
            }) => {
                prop_assert_eq!(seen_by, alone);
                prop_assert!(heroes.iter().any(|&(id, _)| id == hero), "{:?}", event);
                prop_assert!(facing < 8, "{:?}", event);
            }
            // E08 T105a1: a jump's end is told a viewer only where it sees the hero (ADV-FOG-004,
            // A-41 not reproduced). E24 L6 (ADR-0016 point 6 as amended, MCL-Q44 (a)): a step it sees
            // the hero on one tile of is told whole, the other a neighbour, and which it sees.
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::HeroStepped {
                        hero,
                        from,
                        to,
                        seen_from,
                        seen_to,
                        ..
                    }
                    | AdventureEventKind::HeroTeleported {
                        hero,
                        from,
                        to,
                        seen_from,
                        seen_to,
                    },
                seen_by,
            }) => {
                let alone = Viewers::NONE.with(viewer);
                prop_assert_eq!(seen_by, alone);
                // F5 (MCL-Q39 (a)): a step's points to the hero's owner alone.
                if let GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroStepped { points, owner, .. },
                    ..
                }) = *event
                {
                    let own = own_view(before, hero).or(own_view(after, hero)).is_some();
                    prop_assert_eq!(points.is_some(), own, "{:?}", event);
                    prop_assert_eq!(owner, if own { alone } else { Viewers::NONE });
                    if let (Some(from), Some(to)) = (from, to) {
                        let apart = from.x.abs_diff(to.x).max(from.y.abs_diff(to.y));
                        prop_assert_eq!((apart, from.level), (1, to.level), "{:?}", event);
                        prop_assert!(seen_from == alone || seen_from.is_empty());
                        prop_assert!(seen_to == alone || seen_to.is_empty());
                    }
                    prop_assert!(to.is_some(), "{:?}", event);
                }
                // The ends it sees the hero on.
                let step = matches!(
                    event,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::HeroStepped { .. },
                        ..
                    })
                );
                let from = from.filter(|_| !(step && seen_from.is_empty()));
                let to = to.filter(|_| !(step && seen_to.is_empty()));
                prop_assert_eq!(
                    (seen_from, seen_to),
                    (
                        if from.is_some() { alone } else { Viewers::NONE },
                        if to.is_some() { alone } else { Viewers::NONE },
                    )
                );
                prop_assert!(from.is_some() || to.is_some(), "{:?} tells no tile", event);
                let at = heroes.iter().position(|&(id, _)| id == hero);
                prop_assert_eq!(at.map(|i| heroes[i].1), from, "{:?}", event);
                match (at, to) {
                    (Some(i), Some(to)) => heroes[i].1 = to,
                    (Some(i), None) => {
                        heroes.remove(i);
                    }
                    (None, to) => heroes.push((hero, to.unwrap())),
                }
                // E08 T97b2: a hero stepping into the viewer's sight shows its boat as it stands
                // (ADV-FOG-006): a boarding or a landing on a water tile the viewer does not see
                // is told only to those that see that tile (`Landed`, ADV-FOG-008), so what it was
                // told of the hero's boat before stops holding.
                if from.is_none() {
                    aboard.retain(|&(id, _)| id != hero);
                    returned.push(hero);
                }
                stepped.push(hero);
            }
        }
    }
    prop_assert_eq!(after.battle.is_some(), fighting);
    // Its heroes' details change only as it is told (E08 T19a2a), but their spell points at a
    // new day's regain, which no event tells (HER-MAN-002, E08 T85b).
    let regained = |details: Option<&HeroDetails>| {
        details.map(|d| HeroDetails {
            mana: if after.day == before.day { d.mana } else { 0 },
            ..d.clone()
        })
    };
    for hero in &after.heroes {
        let was = before.heroes.iter().find(|h| h.id == hero.id);
        let differ =
            |was: &&HeroInfo| regained(was.details.as_deref()) != regained(hero.details.as_deref());
        if let Some(was) = was.filter(differ) {
            prop_assert!(changed.contains(&hero.id), "{:?} changed untold", was);
        }
    }
    // E09 T37a: its tavern heroes as told, but for a new day's spell points (no event, as its
    // heroes' above).
    let rested = |view: &Option<TavernHeroView>| {
        view.clone().map(|mut view| {
            if after.day != before.day {
                view.hero.mana = 0;
            }
            view
        })
    };
    let (seen, folded): (Vec<_>, Vec<_>) = (
        after.tavern.iter().map(rested).collect(),
        tavern.iter().map(rested).collect(),
    );
    prop_assert_eq!(seen, folded, "the tavern heroes changed untold");
    for (hero, view, parts) in &hired {
        check_hired(
            after,
            (*hero, view.as_ref()),
            parts,
            levelled.contains(hero),
        )?;
    }
    prop_assert_eq!(after.month, month);
    prop_assert_eq!(after.week, week);
    prop_assert_eq!((after.month_name, after.week_name), (month_name, week_name));
    prop_assert_eq!(after.day, day);
    let now: Vec<bool> = after.players.iter().map(|p| p.acting).collect();
    prop_assert_eq!(now, acting);
    prop_assert_eq!(&after.turn_group, &group);
    for &(id, pos) in &heroes {
        let now = after.adventure.hero(id).map(|h| h.pos);
        // E09 T69b: a hero on a tile a Cover's hide took from the viewer leaves its view.
        if now.is_none() && hidden > 0 && !sees(after, pos) {
            continue;
        }
        prop_assert_eq!(now, Some(pos));
    }
    // A hero shows without a step only where the viewer's sight grew: by its own command, or by
    // a new day's reveal (E08 T40, below; T58b: a hero standing in the radius a Scouting grown
    // since its owner's last step widened at the day's start), or (E09 T9b2a) by a capture's
    // reveal to its new owner, which a siege's last command, another player's or the system's,
    // may bring (TWN-CAP-001, TWN-CAP-003).
    // (E08 T106b1) Or by a jump of its own hero held after a battle at the exit, which the
    // battle's last command gives it, another player's or the system's (GAM-DEC-007 amended,
    // ADV-TEL-007): the arrival explores around the exit.
    let jumper = told.iter().any(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroTeleported { hero, .. },
            ..
        }) if after.adventure.heroes.iter().any(|h| h.id == *hero && h.owner == viewer))
    });
    let captor = captured.iter().any(|&(_, owner)| owner == viewer) || jumper;
    // (E12 T43, the inbox's seed of 2026-12-07) Or by any reveal it is told of in another's
    // command (`TilesRevealed`): its own town's Lookout Tower, built by a town event at its turn
    // start the same day (TWN-SGT-001, TWN-EVT-003), or a visit held after a battle (GAM-DEC-007).
    // The hero then stands on one of the tiles told, no more of them explored than told. Two cases
    // no command of the plans makes today: (1) a Cover of Darkness object's visit (ADV-INF-003)
    // hides tiles, then explores around every hero again with its Scouting now, untold: who adds
    // the object to the plans allows the tiles a grown Scouting explores then; (2) another
    // player's hero stepping onto a tile told revealed earlier in the same command passes as shown
    // by the reveal, were its step not told.
    let shown = own || after.day != before.day || captor;
    let explored: u32 = (before.adventure.explored.iter())
        .zip(&after.adventure.explored)
        .map(|(was, is)| (is & !was).count_ones())
        .sum();
    prop_assert!(
        shown || explored <= revealed,
        "{} tiles explored, {} told",
        explored,
        revealed
    );
    let revealing = shown || revealed > 0;
    for hero in &after.adventure.heroes {
        if !heroes.iter().any(|&(id, _)| id == hero.id) {
            prop_assert!(
                revealing && !stepped.contains(&hero.id),
                "{:?} shows untold",
                hero
            );
            prop_assert!(!sees(before, hero.pos) && sees(after, hero.pos));
        }
    }
    // E08 T75b: the empty boats change only as told, but where the viewer's sight grew; a hero's
    // boat only by a boarding, a landing or its leaving (ADV-FOG-006, ADV-FOG-008), or (E08
    // T97b2) as it stands once the hero steps into the viewer's sight (the boat plans found a
    // hero that sailed out of it, landed where the viewer does not see the boat's tile and walked
    // back into it).
    for boat in &boats {
        let lost = hidden > 0 && !sees(after, boat.tile);
        prop_assert!(
            after.adventure.boats.contains(boat) || lost,
            "{:?} left untold",
            boat
        );
    }
    for boat in after.adventure.boats.iter().filter(|b| !boats.contains(b)) {
        let grew = revealing && !sees(before, boat.tile) && sees(after, boat.tile);
        prop_assert!(grew, "{:?} shows untold", boat);
    }
    for hero in &after.adventure.heroes {
        let told = aboard.iter().rev().find(|&&(id, _)| id == hero.id);
        let was = before.adventure.hero(hero.id).map(|h| h.boat);
        if let Some(&(_, boat)) = told {
            prop_assert_eq!(hero.boat, boat, "{:?}", hero);
        } else if let Some(was) = was.filter(|_| !returned.contains(&hero.id)) {
            prop_assert_eq!(hero.boat, was, "{:?} changed boats untold", hero);
        }
    }
    // E12 T32 (ADV-INF-007): another player's hero's quick view changes only as told, and a hero
    // newly in the view (stepped into sight, hired, explored) is told its view.
    for info in &after.heroes {
        let told = glanced.iter().find(|&&(seen, _)| seen == info.id);
        let was = before.heroes.iter().find(|was| was.id == info.id);
        match (told, was) {
            (Some((_, told)), _) => prop_assert_eq!(info.quick.as_ref(), Some(told)),
            (None, Some(was)) => {
                prop_assert_eq!(&info.quick, &was.quick, "{:?} changed untold", info.id);
            }
            (None, None) => prop_assert!(info.quick.is_none(), "{:?} shows untold", info.id),
        }
    }
    prop_assert_eq!(&after.treasury, &treasury);
    prop_assert_eq!(after.obelisks, obelisks);
    prop_assert_eq!(&after.events_today, &today);
    // E09 T67c: the first waiting level-up shows once the decisions before it closed.
    if decision.is_none() && !later.is_empty() {
        decision = Some(Open::LevelUp(later.remove(0)));
    }
    prop_assert_eq!(after.decision.as_ref().map(named), decision);
    prop_assert_eq!(&after.adventure.bought, &bought);
    prop_assert_eq!(after.adventure.keys, keys);
    let ones = |planes: &[u64]| planes.iter().map(|w| w.count_ones()).sum::<u32>();
    prop_assert!(
        ones(&after.adventure.explored) + hidden >= ones(&before.adventure.explored) + revealed
    );
    // E09 T69b (TWN-COV-001): the tiles the viewer's team had explored and has not now are the
    // ones it was told it lost, no more, no fewer.
    let lost_tiles: u32 = (before.adventure.explored.iter())
        .zip(&after.adventure.explored)
        .map(|(was, is)| (was & !is).count_ones())
        .sum();
    prop_assert_eq!(lost_tiles, hidden);
    // E09 T9b2a: the towns it sees (TWN-VEW-001; design note §12, §17). A view stays (an explored
    // tile stays explored); since E09 T18b2a (SRV-Q26) a town it is told of shows the told view,
    // and every other town's view is as it was: its owner's capture, its Capitol's limit, its
    // garrison's merge and battle and its mark are told, and since E12 T30 a change of Visions'
    // reach that flips its top level (`TWN-STUB-13` lifted). Its garrison by slot is as the
    // merge's slots it is told say too. What its level shows of the garrison and the top level's
    // facts are [`check_town_views`]' (the state's).
    for was in &before.towns {
        let now = after.towns.iter().find(|t| t.town == was.town);
        // E09 T69b: a town a Cover's hide took from the viewer leaves its view.
        if now.is_none() && hidden > 0 {
            continue;
        }
        prop_assert!(now.is_some(), "{:?} left the view", was);
        let now = now.unwrap();
        if let Some(told) = views.iter().find(|t| t.town == was.town) {
            prop_assert_eq!(now, told, "{:?}'s view is not the told one", was.town);
        } else {
            prop_assert_eq!(now, was, "{:?} changed untold", was.town);
        }
        let owner = captured.iter().rev().find(|&&(t, _)| t == was.town);
        prop_assert_eq!(
            now.owner,
            owner.map_or(was.owner, |&(_, o)| Some(o)),
            "{:?}",
            was
        );
        let told = garrisons.iter().find(|(t, _)| *t == was.town);
        if let (Some(army), Some((_, told))) = (&now.garrison.army, told)
            && !ended
            && owner.is_none()
        {
            prop_assert_eq!(army, told, "{:?}'s garrison changed untold", was);
        }
    }
    for told in &views {
        let now = after.towns.iter().find(|t| t.town == told.town);
        // E09 T69b: a town told by the day's start and then taken from the viewer by a Cover's
        // hide, later in the same command, leaves its view.
        if now.is_none() && hidden > 0 {
            continue;
        }
        prop_assert_eq!(now, Some(told), "{:?} told but not seen so", told.town);
    }
    let grew = ones(&after.adventure.explored) > ones(&before.adventure.explored) || hidden > 0;
    for now in &after.towns {
        let new = before.towns.iter().all(|t| t.town != now.town);
        prop_assert!(grew || !new, "{:?} shows untold", now);
    }
    // E08 T114b (ADV-GAR-006): the map garrisons it sees, as the towns: a told one shows its told
    // view, every other is as it was (since E12 T30 Visions' reach too, `TWN-STUB-13` lifted).
    let place = |g: &MapGarrisonView| (g.object_type, g.anchor);
    for was in &before.garrisons {
        let now = after.garrisons.iter().find(|g| place(g) == place(was));
        // E09 T69b: a map garrison a Cover's hide took from the viewer leaves its view.
        if now.is_none() && hidden > 0 {
            continue;
        }
        prop_assert!(now.is_some(), "{:?} left the view", was);
        let now = now.unwrap();
        if let Some(told) = garrison_views.iter().find(|g| place(g) == place(was)) {
            prop_assert_eq!(now, told, "{:?}'s view is not the told one", place(was));
        } else {
            prop_assert_eq!(now, was, "{:?} changed untold", place(was));
        }
    }
    for told in &garrison_views {
        let now = after.garrisons.iter().find(|g| place(g) == place(told));
        if now.is_none() && hidden > 0 {
            continue;
        }
        prop_assert_eq!(now, Some(told), "{:?} told but not seen so", place(told));
    }
    for now in &after.garrisons {
        let new = before.garrisons.iter().all(|g| place(g) != place(now));
        prop_assert!(grew || !new, "{:?} shows untold", now);
    }
    let named = |o: &ObjectView| (o.object_type, o.anchor);
    for object in &after.adventure.objects {
        prop_assert!(!removed.contains(&named(object)), "{:?} removed", object);
    }
    for object in &before.adventure.objects {
        // A monster it was told changed shows its new word, and nothing else changed.
        let told = words
            .iter()
            .rev()
            .find(|(name, _)| *name == named(object))
            .map(|&(_, word)| {
                let mut now = object.clone();
                if let Some(monster) = &mut now.monster {
                    monster.count_word = word;
                }
                now
            });
        prop_assert!(
            told.as_ref().map_or_else(
                || after.adventure.objects.contains(object),
                |now| after.adventure.objects.contains(now)
            ) || removed.contains(&named(object))
                || flagged.contains(&named(object))
                // E09 T69b: an object a Cover's hide took from the viewer leaves its view.
                || (hidden > 0 && !after.adventure.objects.iter().any(|o| named(o) == named(object))),
            "{:?} left untold",
            object
        );
    }
    for &(name, creature, count_word) in &added {
        let shown = after.adventure.objects.iter().any(|o| {
            named(o) == name
                && o.monster
                    == Some(h3_adventure::MonsterView {
                        creature,
                        count_word,
                    })
        });
        // A later event of the same batch may have changed its word or taken it off the map.
        let later = removed.contains(&name) || words.iter().any(|(n, _)| *n == name);
        // A Cover's hide of the same new day took it from the viewer again (TWN-COV-001: the
        // month's monsters come before the Covers); the server's reveal names it lost.
        let lost = hidden > 0 && !sees(after, name.1);
        prop_assert!(shown || later || lost, "{:?} added untold", name);
    }
    // The tiles a removed object the viewer saw covered: what covers there may thin out.
    let (width, height) = (
        usize::from(before.adventure.width),
        usize::from(before.adventure.height),
    );
    let mut freed = vec![false; before.adventure.tiles.len()];
    // An added monster's tile, which it now blocks and is visited from (E08 T85a).
    let mut covered = vec![false; before.adventure.tiles.len()];
    for &((_, a), _, _) in &added {
        covered[(usize::from(a.level) * height + usize::from(a.y)) * width + usize::from(a.x)] =
            true;
    }
    // A dug Hole's tile, which holds a hole now and is covered as before (E09 T82).
    let mut holed = vec![false; before.adventure.tiles.len()];
    for &(ty, a) in &dug {
        holed[(usize::from(a.level) * height + usize::from(a.y)) * width + usize::from(a.x)] = true;
        let shown = after.adventure.objects.iter().any(|o| named(o) == (ty, a));
        prop_assert!(shown || hidden > 0, "{:?} dug untold", (ty, a));
    }
    for object in before
        .adventure
        .objects
        .iter()
        .filter(|o| removed.contains(&named(o)))
    {
        let mask = TileMask::from_bits(object.blocked.bits() | object.visitable.bits());
        for (column, row) in mask.offsets() {
            let a = object.anchor;
            if let (Some(x), Some(y)) = (
                usize::from(a.x).checked_sub(usize::from(column)),
                usize::from(a.y).checked_sub(usize::from(row)),
            ) {
                freed[(usize::from(a.level) * height + y) * width + x] = true;
            }
        }
    }
    for ((((was, is), freed), covered), holed) in before
        .adventure
        .tiles
        .iter()
        .zip(&after.adventure.tiles)
        .zip(freed)
        .zip(covered)
        .zip(holed)
    {
        // E09 T69b: a tile a Cover's hide took shows less.
        prop_assert!(depth(was) <= depth(is) || hidden > 0);
        match (was, is) {
            (TileView::Seen(was), TileView::Seen(is)) if holed => {
                prop_assert!(is.hole);
                prop_assert_eq!(StaticTile { hole: true, ..*was }, *is);
            }
            (TileView::Seen(was), TileView::Seen(is)) if covered => {
                prop_assert_eq!(
                    (was.terrain, was.road, was.river),
                    (is.terrain, is.road, is.river)
                );
                prop_assert!(is.blocked && is.visitable);
            }
            (TileView::Seen(was), TileView::Seen(is)) if freed => {
                prop_assert_eq!(
                    (was.terrain, was.road, was.river),
                    (is.terrain, is.road, is.river)
                );
                prop_assert!(is.blocked <= was.blocked && is.visitable <= was.visitable);
            }
            _ if depth(was) == depth(is) => prop_assert_eq!(was, is),
            _ => {}
        }
    }
    let kept = |(was, is): (&u64, &u64)| was & !is == 0;
    let grown = before
        .adventure
        .explored
        .iter()
        .zip(&after.adventure.explored)
        .all(kept);
    // E12 T27 (ADV-INF-003): a Cover of Darkness's visit in another's command (a move, or held
    // after a battle) hides tiles from the viewer's team on the same day: the third arm.
    if !own && after.day == before.day && !captor && revealed == 0 && hidden == 0 {
        prop_assert_eq!(&before.adventure.explored, &after.adventure.explored);
        prop_assert_eq!(&before.adventure.fringe, &after.adventure.fringe);
    } else if !own && after.day == before.day && !captor && hidden == 0 {
        // A visit held after a battle, which the battle's last command makes, another player's
        // or the system's (GAM-DEC-007; the town lane's seed of E09 T56: a guarded observatory's
        // disk after the monster's retaliation ended the battle): its reveal (ADV-VIS-002, a
        // flag's ADV-OWN-001) told to the visitor's owner alone, the explored tiles grown by its
        // count and no more, the fringe following them.
        prop_assert!(grown);
        prop_assert_eq!(
            ones(&after.adventure.explored),
            ones(&before.adventure.explored) + revealed
        );
    } else if !own {
        // A new day's reveal (E08 T40), or (E09 T9b2a) a capture's in another's command: the
        // explored tiles only grow, the fringe follows them; (E09 T69b) but for a Cover's hide
        // (since E12 T27 also the object's visit, the lost tiles checked above against the count).
        prop_assert!(grown || hidden > 0);
    }
    Ok(())
}

/// Whether objects of type `object_type` hire out creatures (E08 T96b1, increment 10's objects):
/// some(false) for a dwelling or a random dwelling (which the build resolves to a dwelling,
/// ADV-DWL-005), some(true) for a Refugee Camp and (E08 T135b2) a War Machine Factory (unowned:
/// ADV-WMF-001, its hire question at every visit), none for every other type.
fn hire_source(rules: &GameRuleset, object_type: h3_adventure::ObjectTypeId) -> Option<bool> {
    match rules.adventure().object_type(object_type).map(|t| &t.kind) {
        Some(ObjectKind::Dwelling { .. } | ObjectKind::RandomDwelling) => Some(false),
        Some(ObjectKind::RefugeeCamp { .. } | ObjectKind::WarMachineFactory(_)) => Some(true),
        _ => None,
    }
}

/// What `viewer` is shown of the dwellings and the Refugee Camps of `state` (E08 T96b1; increment
/// 10's design note §10, ADV-OWN-003 amended; §14's "Properties"): `view` its observation and
/// `told` the events of the command that led there as it is told them. Each one it sees shows its
/// type, anchor and footprint and, a dwelling, its owner as the state holds it, a camp none:
/// nothing else (no monster, production, guards, visited mark or boat tile), so never a
/// dwelling's counts or guards nor a camp's creature or count; and none is among what it knows
/// by its visits. Those show only to the visitor's owner, by its decision and its own events: an
/// open hire or guards' question and a hire dialog (its counts and costs) are of a hero of its own
/// on the source's entrance, as an offer's and a dialog's opening there (`OfferOpened`,
/// `HireOpened`); the free creatures joined or refused and the purchases' joins (`CreaturesJoined`,
/// `JoinRefused`) are of a hero of its own; a free creature missing (`NoneToRecruit`) is at a
/// dwelling of its own on whose entrance a hero of its own stands, and a deserted camp
/// (`ObjectEmpty`) is one a hero of its own stands on.
/// Of a source any viewer that sees it is told only the flag, with the owner the state holds
/// (`ObjectFlagged`, never a camp's), and never a change of guards, of a monster's word or of a
/// mark (`GuardsChanged`, `MonsterChanged`, `ObjectMarked`: §10, "a battle's change of a
/// dwelling's guards needs no event"). The guards' battle shows as any battle (§10, ADR-0016
/// point 6), which [`check_told`] follows. The view properties check every player after every
/// command, so each of those is told to the visitor's owner alone.
fn check_hire_sources(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    view: &GameObservation,
    told: &[GameEvent],
) -> Result<(), TestCaseError> {
    let adventure = state.adventure();
    let map = adventure.map();
    let public: Vec<ObjectView> = all_objects(state)
        .filter(|&(i, _)| !adventure.is_removed(i))
        .filter_map(|(i, o)| {
            let object_type = o.object_type?;
            let camp = hire_source(rules, object_type)?;
            o.tiles(map).any(|pos| sees(view, pos)).then(|| ObjectView {
                object_type,
                anchor: o.anchor,
                blocked: o.blocked,
                visitable: o.visitable,
                drawn: o.drawn,
                monster: None,
                owner: if camp { None } else { adventure.owner(i) },
                production: None,
                guards: None,
                visited: false,
                boat_tile: None,
                artifact: None,
                town: None,
            })
        })
        .collect();
    let shown: Vec<ObjectView> = view
        .adventure
        .objects
        .iter()
        .filter(|o| hire_source(rules, o.object_type).is_some())
        .cloned()
        .collect();
    prop_assert_eq!(shown, public);
    let known = &view.adventure.known;
    prop_assert!(
        known
            .iter()
            .all(|k| hire_source(rules, k.object_type).is_none()),
        "a dwelling or a camp known by a visit: {:?}",
        known
    );
    // The source of this type and anchor still on the map, if it is one.
    let source = |object_type, anchor| {
        hire_source(rules, object_type)?;
        let index = object_index(state, object_type, anchor)?;
        let object = adventure
            .object(index)
            .filter(|_| !adventure.is_removed(index));
        object.map(|o| (index, o))
    };
    let own = |hero: HeroId| adventure.hero(hero).filter(|h| h.owner == viewer);
    // Whether the viewer's hero `hero` stands on an entrance of the source.
    let visits = |hero: HeroId, object_type, anchor| {
        own(hero)
            .zip(source(object_type, anchor))
            .is_some_and(|(h, (_, o))| o.covers(h.pos).1)
    };
    // E09 T27: a hire dialog is the visitor's of a map source (its hero's visit), or a town's
    // owner's, its target the town's garrison (TWN-REC-001, -002).
    let opens = |target: h3_game::HireTarget, source: h3_game::HireSeen| match (target, source) {
        (
            h3_game::HireTarget::Hero(hero),
            h3_game::HireSeen::Object {
                object_type,
                anchor,
            },
        ) => visits(hero, object_type, anchor),
        (
            h3_game::HireTarget::Garrison(town),
            h3_game::HireSeen::Town { town: t, .. } | h3_game::HireSeen::Portal { town: t },
        ) => {
            t == town
                && adventure
                    .map()
                    .town_object(town)
                    .and_then(|index| adventure.owner(index))
                    == Some(viewer)
        }
        _ => false,
    };
    // Whether one of the viewer's heroes stands on an entrance of the source.
    let stands = |object_type, anchor| {
        let source = source(object_type, anchor);
        adventure
            .heroes()
            .iter()
            .any(|h| h.owner == viewer && source.is_some_and(|(_, o)| o.covers(h.pos).1))
    };
    let hiring =
        |kind: &OfferKind| matches!(kind, OfferKind::Hire { .. } | OfferKind::Guarded { .. });
    match &view.decision {
        Some(DecisionView::Offer { offer, .. }) if hiring(&offer.kind) => prop_assert!(
            visits(offer.hero, offer.object_type, offer.anchor),
            "{:?} open for the viewer without its visit",
            offer
        ),
        Some(DecisionView::Hire(hire)) => prop_assert!(
            opens(hire.target, hire.source),
            "{:?} open for the viewer without its visit or its town",
            hire
        ),
        _ => {}
    }
    for event in told {
        match *event {
            // A question's content is the decision's, above.
            GameEvent::OfferOpened {
                player,
                hero,
                object_type,
                anchor,
            } if hire_source(rules, object_type).is_some() => {
                prop_assert_eq!(player, viewer);
                prop_assert!(
                    visits(hero, object_type, anchor),
                    "{:?} told without the viewer's visit",
                    event
                );
            }
            GameEvent::HireOpened {
                player,
                target,
                source,
            } => {
                prop_assert_eq!(player, viewer);
                prop_assert!(
                    opens(target, source),
                    "{:?} told without the viewer's visit or its town",
                    event
                );
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::CreaturesJoined { hero, .. }
                    | AdventureEventKind::JoinRefused { hero, .. },
                ..
            }) => prop_assert!(
                own(hero).is_some(),
                "{:?} of a hero not the viewer's",
                event
            ),
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::NoneToRecruit {
                        object_type,
                        anchor,
                        ..
                    },
                ..
            }) => {
                let owner = source(object_type, anchor).and_then(|(i, _)| adventure.owner(i));
                prop_assert_eq!(owner, Some(viewer), "{:?}", event);
                prop_assert!(
                    stands(object_type, anchor),
                    "{:?} told without the viewer's visit",
                    event
                );
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectEmpty {
                        object_type,
                        anchor,
                    },
                ..
            }) if hire_source(rules, object_type).is_some() => prop_assert!(
                stands(object_type, anchor),
                "{:?} told without the viewer's visit",
                event
            ),
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::ObjectFlagged {
                        object_type,
                        anchor,
                        owner,
                    },
                ..
            }) if hire_source(rules, object_type).is_some() => {
                let flagged = source(object_type, anchor).map(|(i, _)| adventure.owner(i));
                prop_assert_eq!(flagged, Some(Some(owner)), "{:?}", event);
                prop_assert_eq!(hire_source(rules, object_type), Some(false), "{:?}", event);
            }
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::GuardsChanged { object_type, .. }
                    | AdventureEventKind::MonsterChanged { object_type, .. }
                    | AdventureEventKind::ObjectMarked { object_type, .. },
                ..
            }) => prop_assert!(
                hire_source(rules, object_type).is_none(),
                "{:?} of a dwelling or a camp",
                event
            ),
            _ => {}
        }
    }
    Ok(())
}

/// What `viewer` is shown of the towns of `state` (E09 T9b2a; the town epic's design note §12,
/// §17; TWN-VEW-001 to -003; `docs/06-security.md`, "What a viewer may know: a town"), `view` its
/// observation, read apart from the game's views, from the state, the store and the town part:
/// each object it sees names its town if it is one; each town's object it sees, as any object (an
/// explored tile, or under ADV-QUIRK-1 its fringe), shows its type, anchor, footprint, owner and
/// `TownId` and nothing else (no monster, production, guards, visited mark or boat tile); and each
/// town a tile of which it has explored has a view, in `TownId` order, with the town's anchor,
/// owner, faction, name, fort level, Capitol and day's mark as they stand (E09 T18b2a: the mark
/// public, the record's sets to the owner's team, its Mana Vortex's flag to the owner and an ally's
/// visitor's player, TWN-VEW-004) and its garrison by the viewer's
/// level. The level is the top one ([`OWNER_LEVEL`]) for a town of the viewer's team, or whose
/// entrance one of its own heroes with a Visions creature in its army sees (on the entrance's
/// level, nearer than the part's factor times the hero's Power, at least the part's least
/// radius); else the number of its own towns with a standing Tavern, at most [`TAVERN_LEVELS`].
/// By the level: no stack (0), each stack's creature in slot order (1), its count's word (2), its
/// count (the top); the garrison by slot to the owner's team alone, the hall and the day's income
/// at the top alone. A town only on the fringe has its object but no view.
fn check_town_views(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    view: &GameObservation,
) -> Result<(), TestCaseError> {
    let adventure = state.adventure();
    let map = adventure.map();
    let (towns, part) = (state.towns(), rules.towns());
    for o in &view.adventure.objects {
        let index = object_index(state, o.object_type, o.anchor);
        prop_assert_eq!(o.town, index.and_then(|i| map.town_id(i)), "{:?}", o);
    }
    let ids = (0..map.towns().len()).map(|t| TownId::new(u16::try_from(t).unwrap()));
    let own = |town: TownId| map.town_object(town).and_then(|i| adventure.owner(i)) == Some(viewer);
    let taverns = ids
        .clone()
        .filter(|&town| own(town))
        .filter(|&town| {
            towns
                .get(town)
                .is_some_and(|t| h3_towns::has_tavern(t, part))
        })
        .count();
    let taverns = u8::try_from(taverns.min(usize::from(TAVERN_LEVELS))).unwrap();
    // Its own heroes that see towns at the top level by Visions, each with its radius (TWN-VEW-003;
    // since E12 T29b the adventure part's Visions, ADV-INF-005): the level the day's cast set,
    // raised to 3 by a Visions creature; the top level only at 3 (the best of the holders), the
    // radius the bound spell's effect at 3 times the Power, at least the least radius.
    let (core, adventure_part) = (rules.core(), rules.adventure());
    let expert = adventure_part
        .spells()
        .iter()
        .find(|&&(_, effect)| effect == AdventureSpell::Visions)
        .and_then(|&(spell, _)| core.spell(spell))
        .map(|spell| spell.effect[3]);
    let least = adventure_part
        .params()
        .spells()
        .map_or(0, |p| p.visions_min_radius);
    let seers: Vec<(TilePos, u32)> = adventure
        .heroes()
        .iter()
        .filter(|h| h.owner == viewer)
        .filter(|h| {
            let creatures = adventure_part.visions_creatures();
            let raised = h.army.iter().any(|s| creatures.contains(&s.creature));
            raised || adventure.day_spells(h.id).visions == Some(3)
        })
        .filter_map(|h| {
            let power = state.hero(h.id).map_or(0, |d| h3_heroes::power(d, core));
            let radius = u32::from(expert?) * u32::from(power);
            Some((h.pos, radius.max(u32::from(least))))
        })
        .collect();
    let sighted = |entrance: TilePos| {
        seers.iter().any(|&(pos, radius)| {
            let (dx, dy) = (
                u32::from(pos.x.abs_diff(entrance.x)),
                u32::from(pos.y.abs_diff(entrance.y)),
            );
            pos.level == entrance.level && dx * dx + dy * dy < radius * radius
        })
    };
    let visitor = |town| {
        let hero = adventure
            .town_visitor(town)
            .and_then(|id| adventure.hero(id));
        hero.map(|hero| hero.owner)
    };
    let words = rules.adventure().params().monsters();
    let mut expected = Vec::new();
    for town in ids {
        let index = map.town_object(town);
        prop_assert!(index.is_some(), "{:?} has no object", town);
        let index = index.unwrap();
        let object = &map.objects()[index];
        let owner = adventure.owner(index);
        let public = ObjectView {
            object_type: object.object_type.unwrap(),
            anchor: object.anchor,
            blocked: object.blocked,
            visitable: object.visitable,
            drawn: object.drawn,
            monster: None,
            owner,
            production: None,
            guards: None,
            visited: false,
            boat_tile: None,
            artifact: None,
            town: Some(town),
        };
        let shown = object.tiles(map).any(|pos| sees(view, pos));
        let listed = view.adventure.objects.iter().find(|o| o.town == Some(town));
        prop_assert_eq!(listed, shown.then_some(&public), "{:?}", town);
        if !object
            .tiles(map)
            .any(|pos| adventure.is_explored(viewer, pos))
        {
            continue;
        }
        let record = towns.get(town);
        prop_assert!(record.is_some(), "{:?} has no record", town);
        let record = record.unwrap();
        let ours = owner.is_some_and(|o| adventure.allied(o, viewer));
        let top = ours || object.entrance(map).is_some_and(sighted);
        let level = if top { OWNER_LEVEL } else { taverns };
        // E09 T28b2: the upper bar, the garrison hero's army with one (TWN-VEW-002).
        let held = adventure.town_hero(town);
        let army = match held {
            Some(hero) => &hero.army[..],
            None => adventure.town_garrison(index).unwrap_or_default(),
        };
        let stacks = army
            .iter()
            .filter(|_| level > 0)
            .map(|s| GarrisonStackView {
                creature: s.creature,
                count_word: (level >= 2).then(|| words.map_or(0, |w| w.count_word(s.count))),
                count: (level == OWNER_LEVEL).then_some(s.count),
            })
            .collect();
        expected.push(TownView {
            town,
            anchor: object.anchor,
            owner,
            faction: record.faction(),
            // E09 T88 (TWN-NAM-001): the text by the part, the place by the state.
            name: towns
                .town_static(town)
                .map_or_else(String::new, |s| s.name.text(part).into()),
            listed: towns.town_static(town).and_then(|s| s.name.listed()),
            fort: h3_towns::fort_level(record, part),
            capitol: towns.capitol(town, part),
            built_today: record.built_today(),
            garrison: GarrisonView {
                level,
                stacks,
                army: ours.then(|| army.to_vec()),
            },
            owner_facts: top.then(|| TownOwnerView {
                hall: h3_towns::hall_level(record, part),
                income: h3_towns::daily_income(record, part),
                garrison_hero: held.is_some(),
            }),
            // E09 T26b: the owner's counts and Portal; E09 T47b: its guild; E09 T68b: its Pond's
            // week (TWN-VEW-004); its team's since E24 M8 (MCL-Q195).
            buildings: ours.then(|| TownBuildingsView {
                built: record.built(),
                forbidden: record.forbidden(),
                available: h3_towns::Counts::of(record.counts(), part.indexes()),
                portal: record.portal(),
                guild: h3_towns::shown_slots(record.guild(), record, part),
                aurora: h3_towns::has_aurora(record, part),
                vortex: record.vortex() && [owner, visitor(town)].contains(&Some(viewer)),
                pond: record.pond(),
                // E24 M7 T4d1 (MCL-Q305): the town's boat spot.
                water: map.town_boat_spot(town).is_some(),
            }),
        });
    }
    prop_assert_eq!(&view.towns, &expected);
    Ok(())
}

/// The tiles of `player`'s heroes, by id.
fn tiles(game: &GameState, player: PlayerId) -> Vec<(HeroId, TilePos)> {
    let heroes = game.adventure().heroes().iter();
    heroes
        .filter(|h| h.owner == player)
        .map(|h| (h.id, h.pos))
        .collect()
}

/// Whether a command was accepted, each hero's move (id, columns, rows, levels), the steps told,
/// the offers opened (0), refused (1), declined (2) or accepted (3) and (E09 T18c's inbox) the
/// other decisions opened (4 to 10, by kind) or closed (11), (E08 T19a) every
/// battle event, start and end, and the heroes removed, (E08 T31) whom the game waits for,
/// (E09 T9b2a) the guards' hints it changed and (E09 T9b2b) the towns' Capitols it changed; (E08
/// T106b2) a move none for a hero that jumped where the viewer does not see the exit.
/// The spell a cast on the map names, by its code (E08 T144b); none for any other command.
fn command_of(command: &GameCommand) -> Option<u16> {
    match command {
        GameCommand::Cast { spell, .. } => Some(spell.raw()),
        _ => None,
    }
}

type Outcome = (
    bool,
    Vec<(HeroId, Option<(i32, i32, i32)>)>,
    usize,
    Vec<u8>,
    Vec<GameEvent>,
    Option<PlayerId>,
    Vec<AdventureEventKind>,
    Vec<(TownId, bool)>,
    Vec<Hired>,
    Vec<u8>,
);

/// A hero a command hired, as it joined the map (E09 T38a2): its id and type, its army and its
/// details.
type Hired = (
    HeroId,
    HeroTypeId,
    Option<Vec<ArmyStack>>,
    Option<HeroDetails>,
);

/// What a command of `player` did in a game, as the hygiene test compares it between two games
/// (E08 T14b's review): whether it was accepted, how far each of the player's heroes moved from
/// its tile `before` (columns, rows, levels), how many steps the game told, and the decisions it
/// opened, refused or closed, every kind (a case of `master` found by CI, 2026-11-10: another
/// player's hero accepted a monster's offer to join beside a mine the viewer saw; its army, which
/// the test changes where the viewer never sees it, had room in one game, where the creatures
/// joined and the mine's visit flagged it at once, and not in the other, where an army dialog
/// opened and held the visit, as the original's does); and whom the game then waits for (E08 T31: a level-up open holds
/// the game, which every player learns, never the level-up, ADR-0017 point 6). Where the heroes
/// stand is left out: the test may put them on other tiles in the other game from the start.
/// (E09 T9b2a) And the guards' hints it changed (`GuardsChanged`'s kind, not who sees it): guards
/// a hero leaves at its mine come from its army, which the test may change where the viewer never
/// sees it, and their hint is every viewer's that sees the mine (ADV-OWN-003), as a battle shows
/// its side the other's stacks (a case of `master` before T9b2a: another player's hero left
/// guards of another creature in the other game at a mine the viewer saw); (E09 T19b) and the
/// objects it removed (`ObjectRemoved`'s kind): a monster's answer to a declined offer follows
/// from the visitor's army and the seed, which the test changes, and its flight removes it for
/// every viewer that sees it (a case of `master`'s that T19b's draws found: another player's hero
/// declined a monster's offer to join, and the monster fled in one game and asked again in the
/// other); (E24 M8 T10) and the monsters' words it changed (`MonsterChanged`'s kind): a battle
/// decided at its start (GAM-BAT-018) leaves a monster by the army that attacked it, in the command
/// that began it, so no fought command tells the two games apart before. (E09 T9b2b) And the
/// Capitols it changed (`TownChanged`'s town and Capitol, since E09 T18b2a those told to `viewer`,
/// each viewer's: the events tell every viewer's views): a capture takes the town's Capitol away
/// when its new owner holds another (TWN-CAP-002), which may stand in a town the viewer never
/// sees, whose owner and buildings the test may change, and the change is told to every viewer
/// that sees the town. (E08 T106b2) A hero that jumped to an exit `viewer` does not see has its
/// move left out (none): the exit is drawn from its owner's stream among its channel's (ADV-TEL-003)
/// or is its gate's pair, which the test may change where the viewer never sees them, and the
/// viewer is told the entrance alone or nothing (A-41 not reproduced), so that the comparison goes
/// on past another player's hidden jump; one it sees land in one game only ends it. (E09 T38a2)
/// And the heroes it hired as they joined the map (their types, armies and details): a tavern hero
/// is a draw of the taverns' stream, which the hidden differences move, and a hire the viewer does
/// not see puts on the map a hero that may walk into its sight later (a case the plans' hires
/// found at 240 cases: the same record another type in the other game). (E08 T144b) And what its
/// casts drew: Summon Boat's and Scuttle Boat's chance is a draw of the caster's player's stream
/// (ADV-SPL-003, -004), which the other game's seed moves, so a cast that failed on it in one game
/// and summoned, made or sank a boat in the other ends the comparison.
fn outcome(
    (player, viewer, accepted): (PlayerId, PlayerId, bool),
    before: &[(HeroId, TilePos)],
    after: &GameState,
    events: &[GameEvent],
) -> Outcome {
    let hidden = |id: HeroId| {
        events.iter().any(|e| {
            matches!(*e, GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroTeleported { hero, seen_to, .. },
                ..
            }) if hero == id && !seen_to.contains(viewer))
        })
    };
    let moved = before
        .iter()
        .zip(tiles(after, player))
        .map(|(&(id, from), (_, to))| {
            let d = |a: u16, b: u16| i32::from(b) - i32::from(a);
            let moved = (
                d(from.x, to.x),
                d(from.y, to.y),
                i32::from(to.level) - i32::from(from.level),
            );
            (id, (!hidden(id)).then_some(moved))
        })
        .collect();
    let steps = events
        .iter()
        .filter(|e| {
            matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroStepped { .. },
                    ..
                })
            )
        })
        .count();
    let decisions = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::OfferOpened { .. } => Some(0),
            GameEvent::OfferRefused { .. } => Some(1),
            GameEvent::OfferAnswered { accepted, .. } => Some(2 + u8::from(*accepted)),
            GameEvent::LevelUpOpened { .. } => Some(4),
            GameEvent::MeetingOpened { .. } => Some(5),
            GameEvent::ArmyDialogOpened { .. } => Some(6),
            GameEvent::LeaveGuardsOpened { .. } => Some(7),
            GameEvent::ChoiceOpened { .. } => Some(8),
            GameEvent::UniversityOpened { .. } => Some(9),
            GameEvent::HireOpened { .. } => Some(10),
            GameEvent::DecisionClosed { .. } => Some(11),
            GameEvent::ExchangeOpened { .. } => Some(12),
            _ => None,
        })
        .collect();
    let battles = events
        .iter()
        .filter(|e| {
            matches!(
                e,
                GameEvent::BattleStarted { .. }
                    | GameEvent::Battle { .. }
                    | GameEvent::BattleEnded { .. }
                    | GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::HeroRemoved { .. },
                        ..
                    })
            )
        })
        .copied()
        .collect();
    let guards = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    kind @ (AdventureEventKind::GuardsChanged { .. }
                    | AdventureEventKind::MonsterChanged { .. }
                    | AdventureEventKind::ObjectRemoved { .. }),
                ..
            }) => Some(*kind),
            _ => None,
        })
        .collect();
    let capitols = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::TownChanged {
                player,
                town,
                capitol,
                ..
            } if player == viewer => Some((town, capitol)),
            _ => None,
        })
        .collect();
    let hired = events
        .iter()
        .filter_map(|e| match *e {
            GameEvent::HeroHired {
                hero, hero_type, ..
            } => Some((
                hero,
                hero_type,
                after.adventure().hero(hero).map(|h| h.army.clone()),
                after.hero(hero).cloned(),
            )),
            _ => None,
        })
        .collect();
    let drawn = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::CastFailed { reason, .. } => Some(match reason {
                CastFailure::Chance => 0,
                CastFailure::NoBoat => 1,
                CastFailure::Target => 2,
            }),
            GameEvent::Adventure(AdventureEvent { kind, .. }) => match kind {
                AdventureEventKind::BoatSummoned { .. } => Some(3),
                AdventureEventKind::BoatCreated { .. } => Some(4),
                AdventureEventKind::BoatScuttled { .. } => Some(5),
                _ => None,
            },
            _ => None,
        })
        .collect();
    (
        accepted,
        moved,
        steps,
        decisions,
        battles,
        after.waiting_for(),
        guards,
        capitols,
        hired,
        drawn,
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Observation hygiene: two games that differ only in what a viewer never sees (the seed,
    /// the other players' armies and so their points (since E12 T32 but what their quick views
    /// show, ADV-INF-007: [`without_glances`]), the tiles it never sees and what objects
    /// cover there, the objects' contents) show it the same observation, legal commands and moves
    /// after the same commands, accept or reject its own commands alike and tell it the same
    /// events, as long as the other players' commands have the same outcome in both ([`outcome`]:
    /// accepted in both or in neither, their heroes moved alike, the same steps and decisions; a
    /// move that one hero can pay and the other cannot, or that visits a pile from its neighbour
    /// in one game and walks onto the pile's tile in the other, which lacks it, ends where the
    /// viewer may see it), and until
    /// the viewer picks up an object: a pickup tells its visitor the contents (E08 T13b; survey
    /// `E08-objects.md` §8), so the two games may then tell it other gains, and nothing else; or
    /// until it accepts an offer: a Cartographer reveals tiles by their terrain, hidden ones
    /// included, so the two games may then tell it other counts (E08 T14b). An offer opened,
    /// refused or declined tells it nothing hidden, nor does a key or a guard's passage, and an
    /// observatory's disk (T15a) is the same tiles in both games: the comparison goes on. A battle
    /// of the viewer's shows it the other side's stacks: the comparison ends when one starts (E08
    /// T19a); another player's battle must go alike in both games ([`outcome`]). Since E08 T31 the
    /// other players' heroes may have another custom experience in the other game, so other levels
    /// at load (their level seeds' draws, or the setup stream's) that never show; that the game
    /// waits for a player's level-up does show, so the game must wait alike ([`outcome`]). Random
    /// play seldom gets another player's battle out of sight to its end with the comparison still
    /// running: [`another_players_level_up_shows_nothing_of_its_offers`] plays one whose offers
    /// differ. Since E08 T85b a month's start ends the comparison: its kind and a creature
    /// month's monsters are public draws of the game's stream, which the hidden differences move.
    /// Since E08 T96b1 the other game may hold other owners at load of the dwellings the viewer
    /// never sees, fewer of them and of the camps, other camps' creatures (the seed) and, seldom,
    /// other counts after another player's visit (its free creatures joined in one game and
    /// refused for want of room in the other, its army changed); never other guards (another
    /// player's battle goes alike in both games, [`outcome`]; nothing else sets them). A question
    /// of the viewer's at a camp, or at a dwelling whose counts differ between the two games, ends
    /// the comparison when the two games' differ; at any other dwelling the two are the same. And
    /// every step checks what the viewer is shown of them in both games
    /// ([`check_hire_sources`]). Since E09 T9b2b the plans hold towns that draw nothing the viewer
    /// may see ([`hygienic`]), and the other game may hold other owners, garrisons and buildings
    /// of the towns the viewer never sees, fewer of them after every town it sees, more after
    /// every other ([`vary`]); a capture's Capitol taken away (TWN-CAP-002) must go alike in both
    /// games ([`outcome`]); and at the start and every step, what the viewer is shown of the towns
    /// in both games ([`check_town_views`]). Since E08 T106b2 the plans hold teleporters, and the
    /// other game may hold fewer or more of those the viewer never sees ([`vary`]): another
    /// player's jump to an exit the viewer sees in neither game goes on ([`outcome`]), the viewer
    /// told its entrance alone or nothing in both; the viewer's own visit of a teleporter shows
    /// it the exit drawn, which ends the comparison when the two games' differ (below); and every
    /// step checks what it is told of the jumps in both games ([`check_jump_ends`]). Since E08
    /// T125b2a the plans hold creature banks, whose draws (their levels, guards and artifacts, from
    /// the seed: ADV-BNK-002) the viewer never sees but by its team's mark (ADV-BNK-006): the hint
    /// its own visit or yes tells it ends the comparison as a visit's contents do, its battle as
    /// any battle, and another player's bank battle must go alike in both games ([`outcome`]).
    /// Since E09 T38a2 the plans hire: a hire the viewer is told ends the comparison (the hired
    /// hero is a draw of the taverns' stream, below), and another player's must hire alike in both
    /// games ([`outcome`]). Since E09 T47b a Thieves' Guild the viewer is shown (a Den of
    /// Thieves') ends it too: its rows show the players' heroes the differences change. Since E08
    /// T136 the viewer's own visit of a Black Market shows it, in its decision, the stock the
    /// build drew from the seed (ADV-MKT-006): a market opened by its own command whose decisions
    /// differ between the two games ends the comparison, the events it is told the same. Since
    /// E09 T28b2 a garrison hero's army is its town's garrison as a viewer sees it (TWN-VEW-002):
    /// a town told to the viewer whose upper bar differs between the two games (another player's
    /// hero's army moved into it) ends the comparison, the events it is told the same but the
    /// garrisons' stacks. Since E08 T142b a flight crosses the tiles its player has not explored
    /// (`ADV-QUIRK-15`): under `strict-fixed` over what the viewer knows, so the comparison runs
    /// on (exit criterion 8 of increment 15); under `faithful` its reach reads them (the
    /// original's leak), so the comparison ends while one of the viewer's heroes flies. Since
    /// E08 T144a1 the casts are listed and Scuttle Boat's and Dimension Door's targets queried
    /// (`legal_cast_targets`): under `faithful` those targets read the hidden tiles of their
    /// window (`ADV-QUIRK-52`, `ADV-QUIRK-51`), so the comparison ends while one of the viewer's
    /// heroes may cast either; under `strict-fixed` it runs on (exit criterion 8). Since E12 T36b
    /// another player's hero that jumped unseen to another tile in the other game ends it where
    /// the viewer comes upon it, the walks told the same as far as both go. Since E12 T38 a
    /// viewer whose seat is no human's ends it by asking for a move into the fog under `faithful`
    /// (ADV-MOV-015: checked against what lies there, offered by nothing; `docs/06-security.md`).
    #[test]
    fn a_viewer_learns_nothing_it_cannot_see(
        plan in hygienic(),
        strict in any::<bool>(),
        seed in any::<u64>(),
        steps in spell_steps(),
        viewer in any::<u8>(),
        own in own_army(),
        unseen in unseen(),
    ) {
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut m = lay_out(&plan);
        // E09 T68c: no town's seeded guild shows ([`guildless`]); E24 L5: nor a drawn artifact.
        guildless(&mut m);
        given_artifacts(&mut m);
        let game = start_on(&m, rules, seed);
        let viewer = PlayerId::new(viewer % u8::try_from(game.players()).unwrap());
        let colour = game.colour(viewer).unwrap();
        // The viewer's heroes get armies and experience of their own: a starting army (also for a
        // hero whose slots are all empty) and a default experience are drawn from the seed (E08
        // T18b), and the viewer sees its heroes' details.
        for o in &mut m.objects {
            let Body::Hero(hero) = &mut o.body else { continue };
            if hero.owner == colour {
                if hero.army.iter().flatten().all(Option::is_none) {
                    hero.army = Some(stacks(&own));
                }
                hero.experience = Some(500);
            }
        }
        // What the viewer never sees, from the tiles it has explored at any point of the game by
        // the rules, not by the observation under test: a tile neither explored nor next to an
        // explored one shows nothing; one next to one (the fringe) its ground, and what objects
        // cover there only under ADV-QUIRK-1 (ADV-FOG-005). E09 T71b: at any point, not at the
        // end: a Cover of Darkness hides explored tiles at a new day (TWN-COV-001, E09 T69b), so
        // a tile seen before stays seen (met at five times the cases).
        let mut end = start_on(&m, rules, seed);
        let side = usize::from(end.adventure().map().width());
        let levels = usize::from(end.adventure().map().levels());
        let mut ever = vec![false; side * side * levels];
        let mut mark = |game: &GameState| {
            for (i, seen) in ever.iter_mut().enumerate() {
                let (x, y, z) = (i % side, i / side % side, i / side / side);
                let pos = TilePos::new(
                    u16::try_from(x).unwrap(),
                    u16::try_from(y).unwrap(),
                    u8::try_from(z).unwrap(),
                );
                *seen |= game.adventure().is_explored(viewer, pos);
            }
        };
        mark(&end);
        for step in &steps {
            let legal = options(&end, rules);
            let (actor, command) = resolve(&end, rules, &legal, step);
            let _ = apply(&mut end, rules, actor, command, &mut Vec::new());
            mark(&end);
        }
        let explored = |x: i16, y: i16, z: u8| {
            let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
                return false;
            };
            x < side && y < side && ever[(usize::from(z) * side + y) * side + x]
        };
        let near = |(x, y, z): Spot| {
            let (x, y) = (i16::from(x), i16::from(y));
            (-1..=1).any(|dy| (-1..=1).any(|dx| explored(x + dx, y + dy, z)))
        };
        let other = vary(
            &m,
            colour,
            &unseen,
            |spot| !near(spot),
            |(x, y, z)| !explored(x.into(), y.into(), z) && (strict || !near((x, y, z))),
        );
        // E10 decision 26: the other game is endless as the first is (and as `end` was, which
        // chose what the viewer never sees): `vary` gives the towns the viewer never sees other
        // owners, which [`start_on`] would read. Where the first ends by the rules, a player of
        // the other left without a town is defeated or counts its days there alone: a defeat is
        // public and ends the comparison (below).
        let mut a = start_on(&m, rules, seed);
        let mut b = start_ending_on(&other, rules, unseen.seed.unwrap_or(seed));
        if a.is_endless() {
            b = b.endless();
        }
        // E08 T142b: with `ADV-QUIRK-15` on (`faithful`) a flight's reach and prices read the
        // tiles it has not explored (the original's leak, increment 15's design note §4), so the
        // comparison holds there only while none of the viewer's heroes flies; off, throughout
        // (the compromise, §11.1: the reach and its moves over what the viewer knows, exit
        // criterion 8). E08 T144a1: so too while one of them may cast Scuttle Boat or Dimension
        // Door, whose listed targets read the hidden tiles under `faithful` (§11.2, §11.3).
        let leaks = |game: &GameState| {
            !strict && (flies(game, rules, viewer) || targets_hidden(game, rules, viewer))
        };
        if leaks(&a) {
            return Ok(());
        }
        // E31 T5h (GAM-SET-005, ADV-MOV-014): a computer viewer's kind is the build's draw from
        // the setup stream, which the other game's seed and its unseen draws move, and its bonus
        // shows in its heroes' day's maximum: the comparison holds where both give it the same.
        let bonus = |game: &GameState| {
            (game.adventure()).computer_points(rules.core(), rules.adventure(), viewer)
        };
        if bonus(&a) != bonus(&b) {
            return Ok(());
        }
        check_same(&a, &b, rules, viewer)?;
        // E09 T9b2b: what the viewer is shown of the towns, in both games.
        for game in [&a, &b] {
            check_town_views(game, rules, viewer, &observe(game, rules, Viewer::Player(viewer)))?;
        }
        // E12 T36b: the other players' heroes that jumped to an exit the viewer did not see, in
        // either game ([`outcome`] goes on past them): each may stand on another tile in the other.
        let mut strayed: Vec<HeroId> = Vec::new();
        for step in &steps {
            let legal = options(&a, rules);
            let (actor, command) = resolve(&a, rules, &legal, step);
            // E12 T38: the viewer's own move into the fog is answered by what lies there.
            if actor == Actor::Player(viewer) && into_the_fog(&a, rules, &command) {
                break;
            }
            let (mut ea, mut eb) = (Vec::new(), Vec::new());
            // The system's commands play a monster's battle against `player`'s hero (E08
            // T20b3b1): they count as that player's.
            let player = player_of(&a, actor);
            let (from_a, from_b) = (tiles(&a, player), tiles(&b, player));
            let known_before = (known(&a, viewer), known(&b, viewer));
            // E08 T106b2: whether the viewer's own command visits a teleporter (below).
            let entering = actor == Actor::Player(viewer) && enters_teleporter(&a, rules, &command);
            // E08 T144b: whether it is a cast with a chance (below).
            let chance = matches!(command_of(&command), Some(0 | 1));
            let ra = apply(&mut a, rules, actor, command.clone(), &mut ea);
            let visit = !matches!(command, GameCommand::Manage(_));
            let rb = apply(&mut b, rules, actor, command, &mut eb);
            if actor == Actor::Player(viewer) {
                prop_assert_eq!(ra, rb);
            } else if outcome((player, viewer, ra.is_ok()), &from_a, &a, &ea)
                != outcome((player, viewer, rb.is_ok()), &from_b, &b, &eb)
            {
                // The other player's command did not do the same in both games.
                break;
            }
            let (ta, tb) = (
                unglanced(untavern(told(&ea, viewer))),
                unglanced(untavern(told(&eb, viewer))),
            );
            // E08 T96b1: what the viewer is shown of the dwellings and the camps, in both games
            // (the other's owners at load, armies and seed differ); (E09 T9b2b) and of the towns;
            // (E08 T106b2) and what it is told of the jumps.
            for (game, raw, events) in [(&a, &ea, &ta), (&b, &eb, &tb)] {
                let seen = observe(game, rules, Viewer::Player(viewer));
                check_hire_sources(game, rules, viewer, &seen, events)?;
                check_town_views(game, rules, viewer, &seen)?;
                check_jump_ends(game, viewer, &seen, raw)?;
            }
            // E08 T144b: Summon Boat's and Scuttle Boat's chance (ADV-SPL-003, -004) is a draw of
            // the caster's player's stream, which the other game's seed moves (`unseen.seed`):
            // the viewer's own cast told otherwise in the other game ends the comparison, as every
            // public draw it is shown does; another player's must go alike ([`outcome`]).
            if actor == Actor::Player(viewer) && chance && ta != tb {
                break;
            }
            // A battle shows its side the other's stacks (survey `E08-battles.md` §9; E08
            // T19a): the comparison ends when the viewer's starts.
            let battle = |events: &[GameEvent]| {
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::BattleStarted { .. }))
            };
            if battle(&ta) || battle(&tb) {
                break;
            }
            // E09 T38a2: a hire shows the viewer a tavern hero (its own slot's, or another
            // player's on a tile it sees: TWN-TAV-003), a draw of the taverns' stream that the
            // hidden differences move ([`without_tavern`]): the comparison ends when the viewer is
            // told one, as at a battle.
            let hired = |events: &[GameEvent]| {
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::HeroHired { .. }))
            };
            if hired(&ta) || hired(&tb) {
                break;
            }
            // E09 T47b (the adventure lane's report of E08 T135a): a Den of Thieves shows its
            // visitor's owner every player's best hero and creature (TWN-TAV-008), facts the hidden
            // differences change (an unseen hero's experience, and so its primary skills): the
            // comparison ends when the viewer is shown a guild, as at a hire.
            let guild = |events: &[GameEvent]| {
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::ThievesGuildSeen { .. }))
            };
            if guild(&ta) || guild(&tb) {
                break;
            }
            // A monster's answer follows from its aggression, drawn from the seed and never
            // shown (ADV-MON-002, ADV-MON-007; E08 T20b3b1): the comparison ends when the viewer
            // is told a monster's offer, as at a battle (a dwelling's or a camp's question: below).
            let answered = |events: &[GameEvent]| {
                events.iter().any(|e| match *e {
                    GameEvent::OfferOpened { object_type, .. } => matches!(
                        rules.adventure().object_type(object_type).map(|t| &t.kind),
                        Some(ObjectKind::Monster { .. })
                    ),
                    _ => false,
                })
            };
            if answered(&ta) || answered(&tb) {
                break;
            }
            // E08 T85b: a month's kind and a creature month's monsters are public draws of the
            // game's stream (GAM-CAL-003, ADV-MON-014), whose seed and position the differences
            // hidden from the viewer change (the seed, the weekly objects' draws on its unseen
            // tiles): the comparison ends at a month's start, as at a battle.
            let month = |events: &[GameEvent]| {
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::MonthStarted { .. }))
            };
            if month(&ta) || month(&tb) {
                break;
            }
            // E09 T26a2: a week's kind is a public draw of the towns' stream (TWN-GRO-002), whose
            // seed the other game's changes; (E09 T26b) after it the stream draws the neutral
            // towns' garrison weeks (a seen garrison shows them, TWN-GRO-006) and the Portals
            // (TWN-GRO-007), whose positions an unseen town's draws move: the comparison ends at
            // every week's start, as at a month's.
            let week = |events: &[GameEvent]| {
                events
                    .iter()
                    .any(|e| matches!(e, GameEvent::WeekStarted { .. }))
            };
            if week(&ta) || week(&tb) {
                break;
            }
            // E12 T36b (CI on `master` a01932e): another player's hero that jumped out of the
            // viewer's sight stands where its own stream drew (ADV-TEL-003), so on another tile in
            // the other game, a Whirlpool's two cells among them. The viewer comes upon it once a
            // move of its own reveals the tile, which may also end the move sooner: under
            // `strict-fixed` a flight over tiles its player has not explored stops before the first
            // that forbids it once revealed (decision 407), and a hero there lets it pass where the
            // Whirlpool's bare cell does not (D-46). When the viewer sees such a hero in either game
            // and it stands on other tiles in the two, the walks told are the same as far as both
            // go and the comparison ends, as at a jump it sees land in one game only.
            strayed.extend(ea.iter().chain(&eb).filter_map(|e| match *e {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::HeroTeleported { hero, seen_to, .. },
                    ..
                }) if player != viewer && !seen_to.contains(viewer) => Some(hero),
                _ => None,
            }));
            let come_upon = |seen: &GameState, twin: &GameState| {
                let view = observe(seen, rules, Viewer::Player(viewer));
                view.adventure.heroes.iter().any(|hero| {
                    strayed.contains(&hero.id)
                        && (twin.adventure().heroes().iter())
                            .any(|h| h.id == hero.id && h.pos != hero.pos)
                })
            };
            if !strayed.is_empty() && (come_upon(&a, &b) || come_upon(&b, &a)) {
                let steps = |events: &[GameEvent]| -> Vec<GameEvent> {
                    (events.iter())
                        .take_while(|e| {
                            matches!(
                                e,
                                GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::HeroStepped { .. },
                                    ..
                                })
                            )
                        })
                        .copied()
                        .collect()
                };
                let (sa, sb) = (steps(&ta), steps(&tb));
                let both = sa.len().min(sb.len());
                prop_assert_eq!(&sa[..both], &sb[..both]);
                break;
            }
            // E08 T106b2: a visit of a teleporter of the viewer's own shows it where the jump
            // went: an exit drawn from its stream (the seed's) among its channel's (ADV-TEL-003) or
            // its gate's pair (ADV-TEL-005), which may lie where it never saw, or none (a one-way
            // exit or a gate without a pair leads nowhere, a monolith or a Whirlpool without a
            // candidate tells nothing), or a meeting at the pair. When the two games tell it other
            // events, they tell the same up to the visit's (the walk, and a Whirlpool's loss, its
            // army the same in both) and the comparison ends, as at a pickup's contents. The
            // movement's changes come last (SRV-Q26 (b)), after the visit's events, so a visit that
            // tells nothing (no candidate in one game) ends its prefix there (E08 T116b: the
            // inbox's two-way monolith, its pair removed in one game and kept in the other).
            if entering && ta != tb {
                let visit = |events: &[GameEvent]| {
                    let at = events.iter().position(|e| {
                        matches!(
                            e,
                            GameEvent::MeetingOpened { .. }
                                | GameEvent::Adventure(AdventureEvent {
                                    kind: AdventureEventKind::HeroTeleported { .. }
                                        | AdventureEventKind::LeadsNowhere { .. }
                                        | AdventureEventKind::MovementChanged { .. },
                                    ..
                                })
                        )
                    });
                    at.unwrap_or(events.len())
                };
                prop_assert_eq!(&ta[..visit(&ta)], &tb[..visit(&tb)]);
                break;
            }
            // E09 T28b2: a town's garrison as a viewer sees it is the town's upper bar, its
            // garrison hero's army while one stands there, by the viewer's level (TWN-VEW-002,
            // -003): another player's hero's army, which the test changes where the viewer never
            // sees it (no hero's army shows on the map, ADV-FOG-006), shows there once the hero
            // enters a garrison the viewer sees, or a swap or the rows move its stacks into one (the
            // town lane's inbox of 2026-11-21: another player's hero entered its town's garrison,
            // and the viewer was told five stacks in one game and two in the other). When the
            // upper bars of the towns the viewer is told differ between the two games, the events
            // it is told are the same but the garrisons' stacks, and the comparison ends, as at a
            // battle.
            let bars = |game: &GameState, events: &[GameEvent]| -> Vec<Vec<ArmyStack>> {
                (events.iter())
                    .filter_map(|e| match *e {
                        GameEvent::TownChanged { town, .. } => {
                            Some(game.adventure().upper_bar(town).to_vec())
                        }
                        _ => None,
                    })
                    .collect()
            };
            if ta != tb && bars(&a, &ta) != bars(&b, &tb) {
                let unstacked = |events: &[GameEvent]| -> Vec<GameEvent> {
                    (events.iter())
                        .filter(|e| !matches!(e, GameEvent::TownStackSeen { .. }))
                        .copied()
                        .collect()
                };
                prop_assert_eq!(unstacked(&ta), unstacked(&tb));
                break;
            }
            // The rmg lane's inbox of 2026-11-25 (E14 T2b's CI seed, failing on `master` too): a
            // town's guild is drawn once, at the game's build, from the towns' stream
            // (`h3_towns::draw_guild`, E09 decision 179), whose seed the other game's changes and
            // whose positions an unseen town's draws move; the viewer sees its own town's spells
            // once the town has a Mage Guild (TWN-VEW-004), and its heroes there learn them
            // (TWN-GLD-005). When the events it is told differ only in the guilds shown and the
            // spells learned, the comparison ends, as at a week's draw.
            let unguilded = |events: &[GameEvent]| -> Vec<GameEvent> {
                (events.iter())
                    .filter(|e| {
                        !matches!(
                            e,
                            GameEvent::HeroChanged {
                                change: HeroChange::LearnSpell(_),
                                ..
                            }
                        )
                    })
                    .map(|&e| {
                        let mut e = e;
                        if let GameEvent::TownChanged {
                            buildings: Some(view),
                            ..
                        } = &mut e
                        {
                            view.guild = h3_towns::GuildSlots::EMPTY;
                        }
                        e
                    })
                    .collect()
            };
            if ta != tb && unguilded(&ta) == unguilded(&tb) {
                break;
            }
            let bought = ta
                .iter()
                .any(|e| matches!(e, GameEvent::OfferAnswered { accepted: true, .. }));
            // E08 T64b: a visit of increment 7's objects shows the visitor what the build drew
            // (a chest's gold, a Shrine's spell, a Tree's price, a University's skills, a random
            // artifact; increment 7's design note §13): its gains, a choice or University opened, a
            // price refused, or what its owner now knows.
            let shows = |events: &[GameEvent]| {
                visit
                    && events.iter().any(|e| {
                        matches!(
                            e,
                            GameEvent::HeroChanged { .. }
                                | GameEvent::ChoiceOpened { .. }
                                | GameEvent::UniversityOpened { .. }
                                | GameEvent::OfferRefused { .. }
                                | GameEvent::LevelUpOpened { .. }
                        )
                    })
            };
            let learned =
                known(&a, viewer) != known_before.0 || known(&b, viewer) != known_before.1;
            if actor == Actor::Player(viewer)
                && (ta != tb || bought || shows(&ta) || shows(&tb) || learned)
            {
                // The viewer learned a pickup's contents or bought a reveal: only what it gained
                // and how many tiles it explored may differ; (E08 T64b) or a visit's contents:
                // what its hero gained and what the visit asked, opened (a chest's choice of
                // gold, not of an artifact) or refused for its price, so also how many of those
                // it was told; (E08 T116b2) a Fountain of Fortune's value, its hero's once-mark,
                // which the build drew from the seed (ADV-BON-003; the other game's differs), and
                // whether a Magic Spring's entrance was emptied, by a visit of another player's
                // hero the viewer never saw, in one game alone (ADV-BON-007: nothing told, or the
                // spell points, a hero's change); (E08 T125b2a) a creature bank's hint told at its
                // mark, the creature and word of its guards, which the build drew from the seed
                // (ADV-BNK-002, ADV-BNK-006; the other game's differ); (E24 L5, told since then
                // after the command) what its own hero's visit taught it of the build's draw: a
                // Tree of Knowledge's price, a Shrine's spell, a Witch Hut's skill, a University's
                // skills (ADV-VIS-006), the mark its hero took at a gift whose price was drawn
                // (given in one game, too dear in the other; ADV-TCH-001), and the resource a freed
                // abandoned mine makes (ADV-OWN-003). Only here, at the viewer's own command that
                // may visit: the same events of another player's visit are a leak.
                let drawn = |e: &GameEvent| match *e {
                    GameEvent::Adventure(AdventureEvent {
                        kind:
                            AdventureEventKind::ObjectKnown {
                                part:
                                    KnownPart::Price(_)
                                    | KnownPart::Spell(_)
                                    | KnownPart::Skill(_)
                                    | KnownPart::Offered(_),
                                ..
                            },
                        ..
                    }) => visit,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::HeroMarked { object_type, .. },
                        ..
                    }) => {
                        visit
                            && matches!(
                                rules.adventure().object_type(object_type).map(|t| &t.kind),
                                Some(ObjectKind::Gift(gift)) if gift.prices.len() > 1
                            )
                    }
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::ObjectOwned { object_type, .. },
                        ..
                    }) => {
                        visit
                            && matches!(
                                rules.adventure().object_type(object_type).map(|t| &t.kind),
                                Some(ObjectKind::AbandonedMine { .. })
                            )
                    }
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::OnceMarkChanged { bonus, .. },
                        ..
                    }) => (rules.adventure().object_types().iter()).any(|ty| {
                        matches!(ty.kind, ObjectKind::FountainOfFortune { mark, .. } if mark == bonus.mark)
                    }),
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::NothingGained { object_type, .. },
                        ..
                    }) => matches!(
                        rules.adventure().object_type(object_type).map(|t| &t.kind),
                        Some(ObjectKind::MagicSpring)
                    ),
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::GuardsChanged { object_type, .. },
                        ..
                    }) => matches!(
                        rules.adventure().object_type(object_type).map(|t| &t.kind),
                        Some(ObjectKind::Bank(_))
                    ),
                    _ => false,
                };
                let blind = |events: Vec<GameEvent>| -> Vec<GameEvent> {
                    events
                        .into_iter()
                        .filter(|e| !drawn(e))
                        .filter(|e| {
                            !matches!(
                                e,
                                GameEvent::ResourceGained { .. }
                                    | GameEvent::ResourcePaid { .. }
                                    | GameEvent::ResourceLost { .. }
                                    | GameEvent::HeroChanged { .. }
                                    | GameEvent::LevelUpOpened { .. }
                                    | GameEvent::LevelGained { .. }
                                    | GameEvent::OfferOpened { .. }
                                    | GameEvent::OfferRefused { .. }
                                    | GameEvent::ChoiceOpened { .. }
                                    | GameEvent::Adventure(AdventureEvent {
                                        kind: AdventureEventKind::TilesRevealed { .. },
                                        ..
                                    })
                            )
                        })
                        .collect()
                };
                prop_assert_eq!(blind(ta), blind(tb));
                break;
            }
            // E08 T96b1: a dwelling's or a Refugee Camp's question shows its visitor's owner, in
            // its decision, what the source holds: a camp's week's creature, a draw of the game's
            // stream (ADV-RFG-001) that the hidden differences move, or a dwelling's guards'
            // creature and word, the same in both games by construction (above). When the
            // viewer's own at a camp, or at a dwelling whose counts differ between the two games
            // (another player's visit, above), names another in the other game the comparison
            // ends, as at a visit's contents (its events, the same, name the object only); at any
            // other dwelling the two games' decisions are the same (a difference is a leak). One
            // that names the same goes on (a decline keeps the rest hidden, an acceptance ends
            // it, `bought`). Another player's is told to that player alone (`OfferOpened`): the
            // comparison goes on past it, its answer compared by [`outcome`] (a purchase of a
            // creature the other game's camp lacks is refused there, which ends it).
            let question = ta.iter().find_map(|e| match *e {
                GameEvent::OfferOpened {
                    object_type,
                    anchor,
                    ..
                } => hire_source(rules, object_type).map(|camp| (camp, object_type, anchor)),
                _ => None,
            });
            if let Some((camp, object_type, anchor)) = question {
                let decision =
                    |game: &GameState| observe(game, rules, Viewer::Player(viewer)).decision;
                let counts = |game: &GameState| {
                    let index = object_index(game, object_type, anchor)?;
                    game.adventure().dwelling_counts(index).map(<[u32]>::to_vec)
                };
                if camp || counts(&a) != counts(&b) {
                    if decision(&a) != decision(&b) {
                        prop_assert_eq!(ta, tb);
                        break;
                    }
                } else {
                    prop_assert_eq!(decision(&a), decision(&b), "{:?}", question);
                }
            }
            // E08 T136: a Black Market's window shows its visitor's owner the stock the build drew
            // from the seed (ADV-MKT-006, ADV-MKT-008), which the other game's may change. When
            // the viewer's own command opens a market (`MarketOpened`, the object named only)
            // whose decisions differ between the two games, the told events are the same and the
            // comparison ends, as at a camp's question.
            let market = ta.iter().any(|e| matches!(e, GameEvent::MarketOpened { .. }));
            if actor == Actor::Player(viewer) && market {
                let decision =
                    |game: &GameState| observe(game, rules, Viewer::Player(viewer)).decision;
                if decision(&a) != decision(&b) {
                    prop_assert_eq!(ta, tb);
                    break;
                }
            }
            // E10 T4: a defeat and the game's end are public (GAM-END-003, -007) and follow what
            // the viewer may not see (another player's heroes and towns): where the two games'
            // differ, the comparison ends.
            let ended = |told: &[GameEvent]| {
                told.iter().any(|e| {
                    matches!(
                        e,
                        GameEvent::PlayerDefeated { .. } | GameEvent::GameOver { .. }
                    )
                })
            };
            if (ended(&ta) || ended(&tb)) && ta != tb {
                break;
            }
            prop_assert_eq!(ta, tb);
            if leaks(&a) || leaks(&b) {
                break;
            }
            check_same(&a, &b, rules, viewer)?;
        }
    }

    /// The observation's consistency with the events, for every player at every step of random
    /// play on imported maps, in both profiles ([`check_told`]); (E08 T96b1) and what each is
    /// shown of the dwellings and the camps ([`check_hire_sources`]), at the start too; (E09
    /// T9b2a) on the plans' towns, and what each is shown of them ([`check_town_views`]); (E08
    /// T106b2) on the plans' teleporters, what each is told of the jumps ([`check_jump_ends`]) and
    /// shown of the teleporters ([`check_teleporter_views`]); (E09 T31) and of the garrison moves
    /// ([`check_garrison_moves`]); (E08 T125b2a) and of the creature banks' marks and hints
    /// ([`check_bank_views`]).
    #[test]
    fn views_move_as_the_events_say(
        plan in service_plan(),
        strict in any::<bool>(),
        seed in any::<u64>(),
        steps in spell_steps(),
    ) {
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start_on(&lay_out(&plan), rules, seed);
        let players: Vec<PlayerId> =
            (0..u8::try_from(state.players()).unwrap()).map(PlayerId::new).collect();
        let mut views: Vec<GameObservation> = players
            .iter()
            .map(|&p| observe(&state, rules, Viewer::Player(p)))
            .collect();
        // E09 T67c: each viewer's level-ups waiting behind its shown decision ([`check_told`]).
        let mut later = vec![Vec::new(); players.len()];
        for (&player, view) in players.iter().zip(&views) {
            check_hire_sources(&state, rules, player, view, &[])?;
            check_town_views(&state, rules, player, view)?;
            check_teleporter_views(rules, view)?;
        }
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command, &mut events);
            for ((&player, view), later) in players.iter().zip(&mut views).zip(&mut later) {
                let after = observe(&state, rules, Viewer::Player(player));
                let own = Actor::Player(player) == actor && result.is_ok();
                let told = told(&events, player);
                check_told(player, (view, &after), (&told, later), own)?;
                // E08 T96b1: the dwellings and the camps, to every player.
                check_hire_sources(&state, rules, player, &after, &told)?;
                // E09 T9b2a: the towns, to every player.
                check_town_views(&state, rules, player, &after)?;
                // E08 T106b2: the jumps' ends and the teleporters, to every player.
                check_jump_ends(&state, player, &after, &events)?;
                check_teleporter_views(rules, &after)?;
                // E09 T31: the garrison moves, by name only to a viewer that sees the garrison.
                check_garrison_moves(player, &after, &events)?;
                // E08 T125b2a: the creature banks' marks and hints, as told.
                check_bank_views(rules, player, (view, &after), &told)?;
                *view = after;
            }
        }
    }
}

/// What the town views' checks met (E09 T9b2a; [`town_views_move_as_the_events_say`]), over
/// every player's views after every command.
#[derive(Debug, Default)]
struct TownsMet {
    /// Views by the garrison's level, 0 to [`OWNER_LEVEL`].
    levels: [usize; 4],
    /// Views of a neutral town with its stacks (a level from the viewer's taverns).
    neutral: usize,
    /// Captures told to their captor, and to another viewer that saw the town.
    captures: [usize; 2],
    /// Capitols' changes told (TWN-CAP-002).
    capitols: usize,
    /// Changes of another team's or a neutral town's garrison told (E09 T18b2a, SRV-Q26: a
    /// siege's merge or battle the viewer does not fight).
    garrisons: usize,
    /// A merge's garrison slots told to the garrison's owner (TWN-SIE-002).
    merges: usize,
    /// Towns coming into a view.
    new: usize,
    /// (E09 T19b) A day's mark coming into a view of the town's owner and of another viewer
    /// (TWN-VEW-004: the mark public), and the owner told its buildings after a build.
    marks: [usize; 2],
    buildings: usize,
    /// (E09 T19b) Town events told to their owner (TWN-EVT-001).
    fired: usize,
}

impl TownsMet {
    fn count(
        &mut self,
        viewer: PlayerId,
        (before, after): (&GameObservation, &GameObservation),
        told: &[GameEvent],
    ) {
        for now in &after.towns {
            self.levels[usize::from(now.garrison.level)] += 1;
            self.neutral += usize::from(now.owner.is_none() && !now.garrison.stacks.is_empty());
            self.new += usize::from(before.towns.iter().all(|t| t.town != now.town));
        }
        for event in told {
            match *event {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::TownCaptured { owner, .. },
                    ..
                }) => self.captures[usize::from(owner != viewer)] += 1,
                GameEvent::TownChanged {
                    town,
                    owner,
                    capitol,
                    slots,
                    built_today,
                    buildings,
                    ..
                } => {
                    let was = before.towns.iter().find(|t| t.town == town);
                    let now = after.towns.iter().find(|t| t.town == town);
                    self.capitols += usize::from(was.is_some_and(|t| t.capitol != capitol));
                    let garrison = was.zip(now).is_some_and(|(w, n)| w.garrison != n.garrison);
                    self.garrisons += usize::from(garrison && !slots);
                    if built_today && was.is_some_and(|t| !t.built_today) {
                        self.marks[usize::from(owner != Some(viewer))] += 1;
                    }
                    let built = told
                        .iter()
                        .any(|e| matches!(*e, GameEvent::TownBuilt { town: t, .. } if t == town));
                    self.buildings += usize::from(built && buildings.is_some());
                }
                GameEvent::TownEventFired { .. } => self.fired += 1,
                GameEvent::StackChanged { at, .. } => {
                    self.merges += usize::from(matches!(at.army, ArmyRef::Garrison(_)));
                }
                _ => {}
            }
        }
    }
}

/// The town views over plans of three to six towns (E09 T9b2a; the draw of `play.rs`'s
/// `the_plans_capture_and_besiege_towns`): over the first 512 cases of proptest's deterministic
/// runner (256 before E09 T19b, whose draws met no view at the taverns' second level in them),
/// each player's view moves as the events say ([`check_told`]) and shows the towns as they stand
/// ([`check_town_views`]), and the cases meet each of what those follow ([`TownsMet`]):
/// views at every level, a neutral garrison seen with its stacks, captures told to their captor
/// and to another viewer, a Capitol's change, a merge's garrison slots and a town coming into
/// view; since E09 T19b (the plans' towns' events, [`super::play::Step::Build`]'s runs) a day's
/// mark coming into its owner's view and another viewer's, the owner's buildings told after a
/// build, and a town event told to its owner. (A siege's effects on a garrison a third viewer sees by its taverns, which show untold,
/// `docs/06-security.md`, were met in none of these cases: a lost siege at a town such a viewer
/// sees is rare in random play.)
#[test]
fn town_views_move_as_the_events_say() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // The first two towns the first player's, the first of the standard set (with its Tavern), so
    // that the player often sees others' towns at the taverns' second level, or holds a Capitol.
    let towns = (plan(), vec(super::play::town(), 3..=6)).prop_map(|(plan, mut towns)| {
        for town in towns.iter_mut().take(2) {
            town.owner = Some(0);
            town.visited = false;
        }
        towns[0].buildings %= 2;
        super::play::Plan { towns, ..plan }
    });
    let strategy = (towns, any::<bool>(), any::<u64>(), steps());
    let mut met = TownsMet::default();
    for _ in 0..768 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start_on(&lay_out(&plan), rules, seed);
        let players: Vec<PlayerId> = (0..u8::try_from(state.players()).unwrap())
            .map(PlayerId::new)
            .collect();
        let mut views: Vec<GameObservation> = players
            .iter()
            .map(|&p| observe(&state, rules, Viewer::Player(p)))
            .collect();
        // E09 T67c: each viewer's level-ups waiting behind its shown decision ([`check_told`]).
        let mut later = vec![Vec::new(); players.len()];
        for (&player, view) in players.iter().zip(&views) {
            check_town_views(&state, rules, player, view).unwrap();
        }
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command, &mut events);
            for ((&player, view), later) in players.iter().zip(&mut views).zip(&mut later) {
                let after = observe(&state, rules, Viewer::Player(player));
                let own = Actor::Player(player) == actor && result.is_ok();
                let told = told(&events, player);
                check_told(player, (view, &after), (&told, later), own).unwrap();
                check_town_views(&state, rules, player, &after).unwrap();
                met.count(player, (view, &after), &told);
                *view = after;
            }
        }
    }
    eprintln!("{met:?}");
    let m = &met;
    assert!(m.levels.iter().all(|&n| n > 0) && m.neutral > 0, "{m:?}");
    assert!(m.captures.iter().all(|&n| n > 0) && m.capitols > 0, "{m:?}");
    assert!(m.garrisons > 0, "{m:?}");
    assert!(m.merges > 0 && m.new > 0, "{m:?}");
    assert!(m.marks.iter().all(|&n| n > 0), "{m:?}");
    assert!(m.buildings > 0 && m.fired > 0, "{m:?}");
}

/// An ally's towns over plans of three to six towns with their players in teams of two, no end (E24
/// M8, MCL-Q195; TWN-VEW-004; the plans' players are each on a team of its own
/// everywhere else): over 128 cases of proptest's deterministic runner each player's views show the
/// towns as they stand ([`check_town_views`]: the buildings to the owner's whole team, to nobody
/// else) and move as the events say, the last told of a town's buildings being the view's and none
/// told a view as it was; the cases meet an ally's buildings changed and an ally's town lost.
#[test]
fn an_ally_s_town_shows_its_buildings_to_the_team_and_tells_their_changes() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let towns = (plan(), vec(super::play::town(), 3..=6))
        .prop_map(|(plan, towns)| super::play::Plan { towns, ..plan });
    let strategy = (towns, any::<bool>(), any::<u64>(), steps());
    let (mut changed, mut lost) = (0, 0);
    for _ in 0..128 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let bytes = crate::tests::encode(&lay_out(&plan));
        let map = crate::parse(&bytes, &crate::Limits::default()).unwrap();
        let mut setup = crate::import(&map, rules).unwrap();
        for (index, player) in (0_u8..).zip(&mut setup.players) {
            player.team = index / 2;
        }
        let mut state = GameState::new(rules, &setup, seed).unwrap().endless();
        let players: Vec<PlayerId> = (0..u8::try_from(state.players()).unwrap())
            .map(PlayerId::new)
            .collect();
        let mut views: Vec<GameObservation> = (players.iter())
            .map(|&p| observe(&state, rules, Viewer::Player(p)))
            .collect();
        for step in &steps {
            let legal = options(&state, rules);
            let (actor, command) = resolve(&state, rules, &legal, step);
            let mut events = Vec::new();
            let _ = apply(&mut state, rules, actor, command, &mut events);
            for (&player, view) in players.iter().zip(&mut views) {
                let after = observe(&state, rules, Viewer::Player(player));
                check_town_views(&state, rules, player, &after).unwrap();
                let events = told(&events, player);
                for now in &after.towns {
                    // A town newly seen comes with the reveal.
                    let Some(was) = view.towns.iter().find(|t| t.town == now.town) else {
                        continue;
                    };
                    let told = events.iter().rev().find_map(|event| match *event {
                        GameEvent::TownChanged {
                            town, buildings, ..
                        } if town == now.town => Some(buildings),
                        _ => None,
                    });
                    assert_eq!(told.unwrap_or(was.buildings), now.buildings, "{player:?}");
                    let moved = was.buildings.is_some() && was.buildings != now.buildings;
                    let own = [was.owner, now.owner].contains(&Some(player));
                    let kept = now.buildings.is_some();
                    changed += usize::from(moved && !own && kept);
                    lost += usize::from(moved && !own && !kept);
                }
                *view = after;
            }
        }
    }
    eprintln!("{changed} changes of an ally's buildings, {lost} towns an ally lost");
    assert!(changed > 0 && lost > 0, "{changed} {lost}");
}

/// [`vary`] changes what it may and nothing else: with every tile unseen, each kind of change
/// shows on a known plan; with none, only the other players' armies change, and (E08 T31) their
/// heroes' custom experience, where they have one (not on SoD's plans).
#[test]
fn vary_changes_what_the_viewer_never_sees_only() {
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 8,
        two_levels: false,
        tiles: vec![(0, 0, 0); 64],
        players: vec![(0, true), (1, true)],
        heroes: vec![((1, 1, 0), None), ((6, 6, 0), None)],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: vec![((4, 1, 0), 0), ((1, 5, 0), 1)],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        teleporters: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    let unseen = Unseen {
        seed: None,
        armies: vec![Some(Some(vec![Some((10, 3))]))],
        tiles: vec![Some((4, 1, 2)); 64],
        removed: vec![true],
        added: vec![((3, 6, 0), 0)],
        moved: vec![Some((6, 2, 0))],
        experience: vec![Some(3_000)],
        owners: Vec::new(),
        towns: Vec::new(),
        added_towns: Vec::new(),
        teleporters: Vec::new(),
    };
    let other = vary(&m, 0, &unseen, |_| true, |_| true);
    // Every tile is swamp with a road and a river but the heroes', which stay land as swamp is.
    assert!(
        other
            .terrain
            .tiles
            .iter()
            .all(|t| (t.terrain, t.road, t.river) == (4, 1, 2))
    );
    let blockers = |m: &RawMap| -> Vec<(u8, u8, u32)> {
        m.objects
            .iter()
            .filter(|o| o.template != HERO_TEMPLATE)
            .map(|o| (o.pos.x, o.pos.y, o.template))
            .collect()
    };
    assert_eq!(blockers(&m), [(4, 1, 1), (1, 5, 2)]);
    assert_eq!(blockers(&other), [(3, 6, 1)]);
    let mut seen = other.clone();
    let mine: Vec<_> = heroes(&mut seen)
        .map(|(owner, army)| (owner, army.clone()))
        .collect();
    assert_eq!(mine[0], (0, None));
    assert_eq!(mine[1], (1, Some(stacks(&[Some((10, 3))]))));
    let tiles: Vec<Spot> = other
        .objects
        .iter()
        .filter(|o| o.template == HERO_TEMPLATE)
        .map(standing_on)
        .collect();
    assert_eq!(tiles, [(1, 1, 0), (6, 2, 0)]);
    // Nothing unseen: only the other player's army changes (armies never show).
    let same = vary(&m, 0, &unseen, |_| false, |_| false);
    assert_eq!(same.terrain.tiles, m.terrain.tiles);
    assert_eq!(blockers(&same), blockers(&m));
    let mut kept = same.clone();
    let armies: Vec<_> = heroes(&mut kept).map(|(_, army)| army.clone()).collect();
    assert_eq!(armies, [None, Some(stacks(&[Some((10, 3))]))]);
    // The heroes' experience: none of their own on SoD's plans, kept; RoE's write 0 for every
    // hero, and the other player's gets its new one.
    let experience = |m: &RawMap| -> Vec<Option<u32>> {
        m.objects
            .iter()
            .filter_map(|o| match &o.body {
                Body::Hero(hero) => Some(hero.experience),
                _ => None,
            })
            .collect()
    };
    assert_eq!(experience(&other), [None, None]);
    let roe = lay_out(&super::play::Plan {
        version: crate::model::Version::RoE,
        ..plan
    });
    let varied = vary(&roe, 0, &unseen, |_| false, |_| false);
    assert_eq!(experience(&varied), [Some(0), Some(3_000)]);
}

/// [`vary`] and a random dwelling (E08 T96b1): the build resolves it to a dwelling whose tiles may
/// lie past its template's, at a moved anchor ([`object_reach`]), and the viewer sees it wherever
/// it sees one of those. Red's at load: with every tile unseen by Blue it is removed or made
/// neutral; with one tile past its template's seen it stays, Red's; Red's own stays its own.
#[test]
fn vary_keeps_a_random_dwelling_whose_resolved_tiles_may_show() {
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 8,
        two_levels: false,
        tiles: vec![(0, 0, 0); 64],
        players: vec![(0, true), (1, true)],
        heroes: vec![((1, 1, 0), None), ((6, 6, 0), None)],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        // A random dwelling of 216 (one faction, one level), visited on the left.
        blockers: vec![((5, 3, 0), BLOCKERS.len() * 92 + 1)],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: vec![Some(0)],
        teleporters: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    let random = |m: &RawMap| -> Vec<(Spot, u32)> {
        m.objects
            .iter()
            .filter_map(|o| match &o.body {
                Body::RandomDwelling(d) => Some(((o.pos.x, o.pos.y, o.pos.z), d.owner)),
                _ => None,
            })
            .collect()
    };
    assert_eq!(random(&m), [((5, 3, 0), 0)]);
    let o = m
        .objects
        .iter()
        .find(|o| matches!(o.body, Body::RandomDwelling(_)));
    let o = o.unwrap();
    let template = usize::try_from(o.template - 1).unwrap();
    let past: Vec<Spot> = object_reach(o, 8)
        .into_iter()
        .filter(|&spot| covers((5, 3, 0), template, 8).all(|c| c != spot))
        .collect();
    assert!(!past.is_empty(), "{:?}", object_reach(o, 8));
    let unseen = |removed: bool| Unseen {
        seed: None,
        armies: Vec::new(),
        tiles: Vec::new(),
        removed: vec![removed],
        added: Vec::new(),
        moved: Vec::new(),
        experience: Vec::new(),
        owners: vec![None],
        towns: Vec::new(),
        added_towns: Vec::new(),
        teleporters: Vec::new(),
    };
    let blue = |removed: bool, objects: &dyn Fn(Spot) -> bool| {
        random(&vary(&m, 1, &unseen(removed), |_| true, objects))
    };
    assert_eq!(blue(true, &|_| true), []);
    assert_eq!(blue(false, &|_| true), [((5, 3, 0), 0xFF)]);
    for removed in [true, false] {
        assert_eq!(blue(removed, &|spot| spot != past[0]), [((5, 3, 0), 0)]);
    }
    let red = vary(&m, 0, &unseen(true), |_| true, |_| true);
    assert_eq!(random(&red), [((5, 3, 0), 0)]);
}

/// [`vary`] keeps the tiles where a Shipyard's boat tile may lie (ADV-SHY-001; a case of
/// `master`'s found by E09 T9b2b's stress): with every tile unseen, the twelve offsets from the
/// entrance of a Shipyard anchored at (4, 4), visited from (3, 4), keep their dirt while the other
/// tiles turn to water (the heroes' and the entrance's to grass), a blocker on one of them stays
/// and none is added over one, while elsewhere a blocker is removed and another added.
#[test]
fn vary_keeps_a_shipyard_s_boat_tiles() {
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 8,
        two_levels: false,
        tiles: vec![(0, 0, 0); 64],
        players: vec![(0, true), (1, true)],
        heroes: vec![((1, 1, 0), None), ((6, 6, 0), None)],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: vec![((4, 4, 0), SHIPYARD_OBJECT), ((2, 3, 0), 0), ((7, 0, 0), 0)],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        teleporters: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    let unseen = Unseen {
        seed: None,
        armies: Vec::new(),
        tiles: vec![Some((8, 0, 0)); 64],
        removed: vec![true],
        added: vec![((1, 4, 0), 0), ((0, 7, 0), 0)],
        moved: Vec::new(),
        experience: Vec::new(),
        owners: Vec::new(),
        towns: Vec::new(),
        added_towns: Vec::new(),
        teleporters: Vec::new(),
    };
    let other = vary(&m, 0, &unseen, |_| true, |_| true);
    let dirt: Vec<(usize, usize)> = (0..64)
        .filter(|&i| other.terrain.tiles[i].terrain == 0)
        .map(|i| (i % 8, i / 8))
        .collect();
    let mut offsets: Vec<(usize, usize)> = shipyard_offsets()
        .iter()
        .map(|&(dx, dy)| {
            (
                3usize.wrapping_add_signed(dx.into()),
                4usize.wrapping_add_signed(dy.into()),
            )
        })
        .collect();
    offsets.sort_by_key(|&(x, y)| (y, x));
    assert_eq!(dirt, offsets);
    let grass = (0..64).filter(|&i| other.terrain.tiles[i].terrain == 2);
    assert_eq!(
        grass.map(|i| (i % 8, i / 8)).collect::<Vec<_>>(),
        [(1, 1), (3, 4), (6, 6)]
    );
    let blockers = |m: &RawMap| -> Vec<(u8, u8)> {
        let objects = m.objects.iter().filter(|o| o.template == 1);
        objects.map(|o| (o.pos.x, o.pos.y)).collect()
    };
    assert_eq!(blockers(&m), [(2, 3), (7, 0)]);
    assert_eq!(blockers(&other), [(2, 3), (0, 7)]);
}

/// [`vary`] keeps the tiles where a town's spot may lie (TWN-SET-011; E09 T60b): on an 8 × 8 map
/// of dirt, a Castle with a Shipyard (the plans' first service town) entered at (3, 4) from Red's
/// hero below it makes water of its two boat offsets, (2, 6) and (4, 6); with every tile unseen
/// and turned to dirt, those two stay water, and no blocker is added over one while one is added
/// elsewhere.
#[test]
fn vary_keeps_a_town_s_boat_spots() {
    let town = TownPlan {
        at: ((2, 0), 0),
        faction: Some(0),
        owner: Some(0),
        alignment: None,
        garrison: None,
        buildings: 0,
        tight: false,
        visited: false,
        events: Vec::new(),
        service: Some(0),
    };
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 8,
        two_levels: false,
        tiles: vec![(0, 0, 0); 64],
        players: vec![(0, true), (1, true)],
        heroes: vec![((3, 5, 0), None), ((7, 1, 0), None)],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: Vec::new(),
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        teleporters: Vec::new(),
        towns: vec![town],
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    let water = |m: &RawMap| -> Vec<(usize, usize)> {
        let tiles = (0..64).filter(|&i| m.terrain.tiles[i].terrain == 8);
        tiles.map(|i| (i % 8, i / 8)).collect()
    };
    assert_eq!(water(&m), [(2, 6), (4, 6)]);
    let unseen = Unseen {
        seed: None,
        armies: Vec::new(),
        tiles: vec![Some((0, 0, 0)); 64],
        removed: Vec::new(),
        added: vec![((2, 6, 0), 0), ((0, 7, 0), 0)],
        moved: Vec::new(),
        experience: Vec::new(),
        owners: Vec::new(),
        towns: Vec::new(),
        added_towns: Vec::new(),
        teleporters: Vec::new(),
    };
    let other = vary(&m, 0, &unseen, |_| true, |_| true);
    assert_eq!(water(&other), [(2, 6), (4, 6)]);
    let blockers = |m: &RawMap| -> Vec<(u8, u8)> {
        let objects = m.objects.iter().filter(|o| o.template == 1);
        objects.map(|o| (o.pos.x, o.pos.y)).collect()
    };
    assert_eq!(blockers(&m), []);
    assert_eq!(blockers(&other), [(0, 7)]);
}

/// [`vary`] and the teleporters (E08 T106b2): on an 8 × 8 map of dirt with a column of water,
/// where Red sees the four left columns, the entrance it sees stays, of those it never sees one is
/// removed; the tiles they are visited from keep their surface under rock (the exit's grass, the
/// Whirlpool's water), a blocker is added on another tile but not on the exit; teleporters are
/// added after every other object on free tiles of their surface where Red sees none of their
/// tiles, not where it sees one, on rock, on another object or on a hero; the game builds on the
/// map so changed (A-42 never met), and with nothing unseen nothing changes.
#[test]
fn vary_changes_the_teleporters_the_viewer_never_sees_only() {
    let water = |i: usize| if i % 8 == 7 { (8, 0, 0) } else { (0, 0, 0) };
    let t = |n: usize| 1 + u32::try_from(TELEPORTER_OBJECTS[n]).unwrap();
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 8,
        two_levels: false,
        tiles: (0..64).map(water).collect(),
        players: vec![(0, true), (1, true)],
        heroes: vec![((1, 1, 0), None), ((6, 6, 0), None)],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: Vec::new(),
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        // Channel 0's entrance, exit and two-way monolith, and a Whirlpool on the water.
        teleporters: vec![
            ((2, 3, 0), TELEPORTER_OBJECTS[0]),
            ((5, 2, 0), TELEPORTER_OBJECTS[2]),
            ((5, 5, 0), TELEPORTER_OBJECTS[3]),
            ((7, 4, 0), WHIRLPOOL_OBJECT),
        ],
        towns: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    let objects = |m: &RawMap| -> Vec<(u8, u8, u32)> {
        m.objects
            .iter()
            .filter(|o| o.template != HERO_TEMPLATE)
            .map(|o| (o.pos.x, o.pos.y, o.template))
            .collect()
    };
    assert_eq!(
        objects(&m),
        [(2, 3, t(0)), (5, 2, t(2)), (5, 5, t(3)), (7, 4, t(6))]
    );
    let unseen = Unseen {
        seed: None,
        armies: Vec::new(),
        // Rock on the first four rows.
        tiles: (0..64).map(|i| (i < 32).then_some((9, 0, 0))).collect(),
        removed: vec![true, false],
        added: vec![((5, 2, 0), 0), ((4, 4, 0), 0)],
        moved: Vec::new(),
        experience: Vec::new(),
        owners: Vec::new(),
        towns: Vec::new(),
        added_towns: Vec::new(),
        // Channel 1's two-way monolith, a Whirlpool and a gate on free tiles Red never sees; an
        // entrance where it sees, one on rock, one on the exit, an exit on Blue's hero.
        teleporters: vec![
            ((6, 5, 0), 4),
            ((2, 6, 0), 0),
            ((6, 2, 0), 1),
            ((5, 2, 0), 1),
            ((7, 6, 0), 6),
            ((6, 7, 0), 5),
            ((6, 6, 0), 2),
        ],
    };
    let right = |spot: Spot| spot.0 >= 4;
    let other = vary(&m, 0, &unseen, right, right);
    assert_eq!(
        objects(&other),
        [
            (2, 3, t(0)),
            (5, 2, t(2)),
            (7, 4, t(6)),
            (4, 4, 1),
            (6, 5, t(4)),
            (7, 6, t(6)),
            (6, 7, t(5)),
        ]
    );
    let terrain = |x: usize, y: usize| other.terrain.tiles[y * 8 + x].terrain;
    let not_rock: Vec<(usize, usize, u8)> = (0..4)
        .flat_map(|y| (4..8).map(move |x| (x, y)))
        .filter(|&(x, y)| terrain(x, y) != 9)
        .map(|(x, y)| (x, y, terrain(x, y)))
        .collect();
    assert_eq!(not_rock, [(5, 2, 2), (7, 3, 8)]);
    assert!((0..4).all(|y| (0..4).all(|x| terrain(x, y) == 0)));
    assert!((32..64).all(|i| other.terrain.tiles[i].terrain == water(i).0));
    let game = start_on(&other, &FAITHFUL, 1);
    // The two Whirlpools' two tiles each.
    assert_eq!(game.adventure().map().channels().whirlpools().len(), 4);
    // Nothing unseen: nothing changes but the armies (none here).
    let same = vary(&m, 0, &unseen, |_| false, |_| false);
    assert_eq!(objects(&same), objects(&m));
    assert_eq!(same.terrain.tiles, m.terrain.tiles);
}

/// [`vary`] and the towns (E09 T9b2b): Red's own town at (4, 12) keeps everything; where Red sees
/// none of its tiles, Blue's at (15, 12), the neutral one at (4, 2) and Blue's at (15, 3), whose
/// entrance Blue's hero stands on (its visitor at load), take another garrison and buildings and
/// the first two another owner, Blue's visited one keeping its own; a town is removed only after
/// every town Red sees; a town is added after every other where Red sees none of its tiles, on
/// none of another object's; the games build on every map so changed.
#[test]
fn vary_changes_the_towns_the_viewer_never_sees_only() {
    let town = |(at, hero): ((u8, u8), u8), owner, faction, visited| TownPlan {
        at: (at, hero),
        faction: Some(faction),
        owner,
        alignment: None,
        garrison: None,
        buildings: 0,
        tight: false,
        visited,
        events: Vec::new(),
        service: None,
    };
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 16,
        two_levels: false,
        tiles: vec![(0, 0, 0); 256],
        players: vec![(0, true), (1, true)],
        // Red's, Blue's, Red's and Blue's.
        heroes: vec![
            ((2, 13, 0), None),
            ((13, 13, 0), None),
            ((2, 3, 0), None),
            ((13, 3, 0), None),
        ],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: vec![],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        teleporters: Vec::new(),
        // Each entrance a row above its hero, the last one on its hero's tile.
        towns: vec![
            town(((2, 0), 0), Some(0), 0, false),
            town(((2, 0), 1), Some(1), 1, false),
            town(((2, 0), 2), None, 2, false),
            town(((2, 0), 3), None, 3, true),
        ],
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    // Each town's anchor, owner, garrison and buildings.
    type Town = (Spot, u8, Option<Vec<Option<Stack>>>, Buildings);
    let towns = |m: &RawMap| -> Vec<Town> {
        m.objects
            .iter()
            .filter_map(|o| match &o.body {
                Body::Town(t) => Some((
                    (o.pos.x, o.pos.y, o.pos.z),
                    t.owner,
                    t.garrison.clone(),
                    t.buildings.clone(),
                )),
                _ => None,
            })
            .collect()
    };
    let standard = TOWN_BUILDINGS[0].clone();
    let at = [(4, 12, 0), (15, 12, 0), (4, 2, 0), (15, 3, 0)];
    let owners = [0, 1, u8::MAX, 1];
    let laid: Vec<Town> = at
        .iter()
        .zip(owners)
        .map(|(&at, owner)| (at, owner, None, standard.clone()))
        .collect();
    assert_eq!(towns(&m), laid);
    let pikemen = vec![Some((0, 5)), None, None, None, None, None, None];
    let unseen = |removed: bool, added_towns| Unseen {
        seed: None,
        armies: Vec::new(),
        tiles: Vec::new(),
        removed: vec![removed],
        added: Vec::new(),
        moved: Vec::new(),
        experience: Vec::new(),
        owners: vec![None],
        towns: vec![(Some(Some(pikemen.clone())), Some(2))],
        added_towns,
        teleporters: Vec::new(),
    };
    let build = |m: &RawMap| assert_eq!(start_on(m, &FAITHFUL, 1).players(), 2);
    // Nothing unseen: every town kept.
    assert_eq!(
        towns(&vary(
            &m,
            0,
            &unseen(true, Vec::new()),
            |_| false,
            |_| false
        )),
        laid
    );
    // Everything unseen: Red's kept, the others changed, Blue's visited one still Blue's.
    let changed = (Some(stacks(&pikemen)), TOWN_BUILDINGS[2].clone());
    let other = vary(&m, 0, &unseen(false, Vec::new()), |_| true, |_| true);
    let mut expected = vec![laid[0].clone()];
    for (&at, owner) in at[1..].iter().zip([u8::MAX, u8::MAX, 1]) {
        expected.push((at, owner, changed.0.clone(), changed.1.clone()));
    }
    assert_eq!(towns(&other), expected);
    build(&other);
    // Removed where unseen: all but Red's; with the neutral town seen, only the town after it.
    let seen = |town: Spot| move |spot: Spot| !town_covers(town, 16).any(|t| t == spot);
    let removed = vary(&m, 0, &unseen(true, Vec::new()), |_| true, |_| true);
    assert_eq!(towns(&removed), [laid[0].clone()]);
    build(&removed);
    let removed = vary(&m, 0, &unseen(true, Vec::new()), |_| true, seen(at[2]));
    assert_eq!(
        towns(&removed),
        [laid[0].clone(), expected[1].clone(), laid[2].clone()]
    );
    build(&removed);
    // Added after every other object, Blue's (the only playing colour but Red's), where Red sees
    // none of its tiles and no other object covers one.
    let added = |at: Spot| {
        let mut town = town(((0, 0), 0), Some(0), 3, true);
        town.buildings = 1;
        vec![(at, town)]
    };
    let other = vary(&m, 0, &unseen(false, added((8, 8, 0))), |_| true, |_| true);
    let mut with = expected.clone();
    // Its standard set with a Fort made the one without (`hygienic_town`: an owned town's
    // level-2 dwelling is drawn, its owner's to see, TWN-VEW-004).
    with.push(((8, 8, 0), 1, None, TOWN_BUILDINGS[0].clone()));
    assert_eq!(towns(&other), with);
    assert!(matches!(other.objects.last().unwrap().body, Body::Town(_)));
    build(&other);
    let other = vary(
        &m,
        0,
        &unseen(false, added((8, 8, 0))),
        |_| true,
        seen((8, 8, 0)),
    );
    assert_eq!(towns(&other), expected);
    let other = vary(
        &m,
        0,
        &unseen(false, added((16 + 15, 11, 0))),
        |_| true,
        |_| true,
    );
    assert_eq!(towns(&other), expected);
}

// covers: ADV-FOG-004, ADV-PIK-001, ADV-PIK-003
#[test]
fn a_typed_object_in_sight_shows_its_type_never_its_drawn_contents() {
    // Red's hero at (1, 1), with an army of its own, sees a wood pile of a drawn amount (object 3:
    // shape 0, kind 1) at (3, 1) and a campfire (object 9) at (1, 3); blue's hero is far away.
    let plan = super::play::Plan {
        version: crate::model::Version::Sod,
        side: 16,
        two_levels: false,
        tiles: vec![(0, 0, 0); 256],
        players: vec![(0, true), (1, true)],
        heroes: vec![
            (
                (1, 1, 0),
                Some(vec![Some((0, 10)), None, None, None, None, None, None]),
            ),
            ((14, 14, 0), None),
        ],
        hero_types: 0,
        backpacks: vec![],
        skills: vec![],
        kits: vec![],
        nomads: None,
        blockers: vec![((3, 1, 0), 3), ((1, 3, 0), 9)],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        teleporters: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let m = lay_out(&plan);
    let red = PlayerId::new(0);
    let contents = |seed| -> Vec<Vec<(h3_content::ResourceId, u32)>> {
        let game = start_on(&m, &FAITHFUL, seed);
        let objects = game.adventure().map().objects();
        objects.iter().map(|o| o.contents.clone()).collect()
    };
    let view = |seed| {
        let game = start_on(&m, &FAITHFUL, seed);
        observe(&game, &FAITHFUL, Viewer::Player(red)).adventure
    };
    let base = view(0);
    assert_eq!(base.objects.len(), 2);
    let part = FAITHFUL.adventure();
    assert_eq!(
        base.objects[0].object_type,
        part.object_type_by_key("base:pile_wood").unwrap()
    );
    assert_eq!(
        base.objects[1].object_type,
        part.object_type_by_key("base:campfire").unwrap()
    );
    // Some seeds draw other contents; the observation is the same for each.
    let drawn: Vec<_> = (0..20).map(contents).collect();
    assert!(drawn.iter().any(|c| *c != drawn[0]));
    for seed in 0..20 {
        assert_eq!(view(seed), base, "seed {seed}");
    }
}

/// Another player's level-up shows nothing of its draws (E08 T31, increment 4's design note §14;
/// GAM-DEC-002, ADR-0017 points 5 and 6), in both profiles: red's hero, at 990 experience, beats
/// eight savage wolf riders beside it, out of the sight of blue's hero underground, and levels; in
/// the other game it also knows Scholar, which no battle or move reads, so the same battle opens a
/// level-up with other offers for some seeds (drawn from its level seed in `faithful`, for most of
/// them; from red's stream in `strict-fixed`, for two of these sixteen). Blue is shown the same
/// observation, legal commands and moves and told the same events at every step: that the game
/// waits for red, never what red is offered or takes.
// covers: GAM-DEC-002
#[test]
fn another_players_level_up_shows_nothing_of_its_offers() {
    let plan = |scholar: bool| super::play::Plan {
        version: crate::model::Version::RoE,
        side: 12,
        two_levels: true,
        tiles: vec![(0, 0, 0); 2 * 12 * 12],
        players: vec![(0, true), (1, true)],
        heroes: vec![
            (
                (2, 2, 0),
                Some(vec![Some((13, 20)), None, None, None, None, None, None]),
            ),
            ((9, 9, 1), None),
        ],
        hero_types: 0,
        backpacks: vec![],
        // Estates, and Scholar in the other game.
        skills: vec![Some(if scholar {
            vec![(13, 1), (18, 1)]
        } else {
            vec![(13, 1)]
        })],
        kits: vec![],
        nomads: None,
        blockers: vec![((3, 2, 0), MONSTER_OBJECTS[3])],
        difficulty: 1,
        exchange: None,
        events: Vec::new(),
        owners: Vec::new(),
        teleporters: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        bonuses: Vec::new(),
        banks: Vec::new(),
        taverns: Vec::new(),
        trades: Vec::new(),
        casters: Vec::new(),
        travel: Default::default(),
    };
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let attack = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: vec![TilePos::new(3, 2, 0)],
    });
    let filter = |events: &[GameEvent], keep: fn(&GameEvent) -> bool| -> Vec<GameEvent> {
        events.iter().filter(|e| keep(e)).copied().collect()
    };
    for (rules, profile) in [(&*FAITHFUL, "faithful"), (&*STRICT, "strict-fixed")] {
        let mut differ = 0;
        for seed in 0..16 {
            let [mut a, mut b] = [false, true].map(|scholar| {
                start_on(&experienced(&plan(scholar), Some(&[990, 500])), rules, seed)
            });
            let mut levels = [Vec::new(), Vec::new()];
            check_same(&a, &b, rules, blue).unwrap();
            for turn in 0..40 {
                let (actor, command) = if turn == 0 {
                    (Actor::Player(red), attack.clone())
                } else {
                    resolve(&a, rules, &options(&a, rules), &Step::Fight(0))
                };
                let (mut ea, mut eb) = (Vec::new(), Vec::new());
                let ra = apply(&mut a, rules, actor, command.clone(), &mut ea);
                let rb = apply(&mut b, rules, actor, command, &mut eb);
                assert_eq!(ra, rb, "{profile}, seed {seed}");
                // The battle goes alike in both games.
                let battle = |e: &GameEvent| {
                    matches!(
                        e,
                        GameEvent::BattleStarted { .. }
                            | GameEvent::Battle { .. }
                            | GameEvent::BattleEnded { .. }
                    )
                };
                assert_eq!(filter(&ea, battle), filter(&eb, battle));
                let level = |e: &GameEvent| {
                    matches!(
                        e,
                        GameEvent::LevelUpOpened { .. } | GameEvent::LevelGained { .. }
                    )
                };
                levels[0].extend(filter(&ea, level));
                levels[1].extend(filter(&eb, level));
                assert_eq!(
                    untavern(told(&ea, blue)),
                    untavern(told(&eb, blue)),
                    "{profile}, seed {seed}"
                );
                assert_eq!(a.waiting_for(), b.waiting_for());
                check_same(&a, &b, rules, blue).unwrap();
            }
            assert!(!levels[0].is_empty(), "{profile}, seed {seed}: no level");
            differ += usize::from(levels[0] != levels[1]);
        }
        assert!(differ > 0, "{profile}");
    }
}

/// Increment 9's objects on an imported map (E08 T83b2b, ADR-0016 point 6, `docs/06-security.md`):
/// the economy map with Red's hero between the mines, a second Red hero by the Shipyard (moved one
/// column toward the sea, so that it has a boat tile) and Blue's hero below the mines. Every
/// viewer sees the owners and the abandoned mines' guards as the original's hint shows them; a
/// mine's production and a Shipyard's boat tile only their owner (E08 decision 229); nothing of
/// what the build drew for the abandoned mines, whatever the seed.
// covers: ADV-OWN-003, ADV-FOG-006
#[test]
fn increment_9_s_objects_show_their_owners_never_their_draws() {
    use super::economy::{economy_map, hero, read_back};
    let mut map = economy_map();
    map.objects[0] = hero((9, 7), 0, 0);
    map.objects[1] = hero((9, 13), 1, 1);
    map.objects.push(hero((26, 19), 0, 2));
    let crate::writer::MapObject::Owned(shipyard) = &mut map.objects[8] else {
        panic!("the Shipyard is the economy map's ninth object");
    };
    shipyard.tile = (29, 16);
    let m = read_back(&crate::writer::write(&map).unwrap());
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let part = FAITHFUL.adventure();
    let view = |game: &GameState, player| {
        observe(game, &FAITHFUL, Viewer::Player(player))
            .adventure
            .objects
    };
    let at = |views: &[ObjectView], x, y| {
        views
            .iter()
            .find(|o| o.anchor == TilePos::new(x, y, 0))
            .cloned()
            .unwrap()
    };
    let game = start_on(&m, &FAITHFUL, 0);
    let state = game.adventure();
    let (reds, blues) = (view(&game, red), view(&game, blue));
    // The owners, to every viewer that sees the object: Red's sawmill and Lighthouse, Blue's
    // crystal cavern, the neutral abandoned mines and Shipyard.
    for (views, x, y, owner) in [
        (&reds, 6, 4, Some(red)),
        (&reds, 12, 4, Some(blue)),
        (&blues, 12, 4, Some(blue)),
        (&reds, 29, 10, Some(red)),
        (&reds, 6, 10, None),
        (&blues, 6, 10, None),
        (&reds, 29, 16, None),
    ] {
        assert_eq!(at(views, x, y).owner, owner, "({x}, {y})");
    }
    // A mine's production to its owner alone.
    assert!(state.production(part, 0).is_some() && state.production(part, 1).is_some());
    assert_eq!(at(&reds, 6, 4).production, state.production(part, 0));
    assert_eq!(at(&reds, 12, 4).production, None);
    assert_eq!(at(&blues, 12, 4).production, state.production(part, 1));
    // The abandoned mines' guards: their creature and the word of their count, never the count;
    // no production, the mines being neutral.
    let words = part.params().monsters().unwrap();
    for (index, x) in [(3, 6), (4, 12)] {
        let guards = state.mine_guards(part, index);
        let expected = Some(GuardsView {
            creature: Some(guards[0].creature),
            count_word: words.count_word(guards[0].count),
            army: None,
        });
        for views in [&reds, &blues] {
            let mine = at(views, x, 10);
            assert_eq!((mine.guards, mine.production), (expected.clone(), None));
        }
    }
    // The Shipyard's boat tile, on the sea, to its owner's team alone (E08 decision 229): nobody's
    // while it is neutral, Red's once it is Red's, never Blue's.
    let tile = state.map().objects()[6].resolved.boat_tile();
    assert_eq!(tile, Some(TilePos::new(30, 16, 0)));
    assert_eq!(at(&reds, 29, 16).boat_tile, None);
    let mut reds_yard = map.clone();
    let crate::writer::MapObject::Owned(shipyard) = &mut reds_yard.objects[8] else {
        panic!("the Shipyard is the economy map's ninth object");
    };
    shipyard.body = crate::writer::OwnedBody::Owner(Some(0));
    let reds_yard = start_on(
        &read_back(&crate::writer::write(&reds_yard).unwrap()),
        &FAITHFUL,
        0,
    );
    assert_eq!(at(&view(&reds_yard, red), 29, 16).boat_tile, tile);
    assert!(view(&reds_yard, blue).iter().all(|o| o.boat_tile.is_none()));
    // Other seeds draw other resources and guards; neither player's view changes.
    let mut drawn = std::collections::BTreeSet::new();
    for seed in 0..16 {
        let game = start_on(&m, &FAITHFUL, seed);
        drawn.insert(game.adventure().map().objects()[3].resolved.mine());
        assert_eq!(view(&game, red), reds, "seed {seed}");
        assert_eq!(view(&game, blue), blues, "seed {seed}");
    }
    assert!(drawn.len() > 1);
}

/// What the viewers are told of the boat plans' games (E08 T97b2; survey `E08-dwellings.md`
/// §17): over the first 128 cases of `play.rs`'s `afloat_plans` (proptest's deterministic runner,
/// as `the_plans_visit_dwellings_from_a_boat`'s), each player's view moves as the events it is
/// told say ([`check_told`]) and shows the dwellings and camps as they stand
/// ([`check_hire_sources`]), dwellings visited from a boat among them, and (E09 T9b2a) the towns
/// ([`check_town_views`]). Its 117th case, while the plans' towns were left out (before E09
/// T9b2a), was a hero that sails out of a viewer's sight, lands where the viewer does not see its
/// boat's tile and walks back into it: its boat shows as it stands (`check_told`'s heroes stepping
/// into sight).
#[test]
fn boat_visits_are_told_as_they_happen() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // E09 T9b2a: with the plans' towns (T9b1's), whose views follow the events too.
    let strategy = super::play::afloat_plans();
    for _ in 0..128 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start_on(&lay_out(&plan), rules, seed);
        let players: Vec<PlayerId> = (0..u8::try_from(state.players()).unwrap())
            .map(PlayerId::new)
            .collect();
        let mut views: Vec<GameObservation> = players
            .iter()
            .map(|&p| observe(&state, rules, Viewer::Player(p)))
            .collect();
        // E09 T67c: each viewer's level-ups waiting behind its shown decision ([`check_told`]).
        let mut later = vec![Vec::new(); players.len()];
        for (&player, view) in players.iter().zip(&views) {
            check_hire_sources(&state, rules, player, view, &[]).unwrap();
            check_town_views(&state, rules, player, view).unwrap();
        }
        for (step, sea) in &steps {
            let mut legal = options(&state, rules);
            if *sea {
                legal = at_sea(&state, legal);
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command, &mut events);
            for ((&player, view), later) in players.iter().zip(&mut views).zip(&mut later) {
                let after = observe(&state, rules, Viewer::Player(player));
                let own = Actor::Player(player) == actor && result.is_ok();
                let told = told(&events, player);
                check_told(player, (view, &after), (&told, later), own).unwrap();
                check_hire_sources(&state, rules, player, &after, &told).unwrap();
                check_town_views(&state, rules, player, &after).unwrap();
                *view = after;
            }
        }
    }
}

/// A town event's Lookout Tower at its owner's turn start, which another player's `EndTurn`
/// brings on the same day (E12 T43: the latent case `cc aac79f7c…` of 2026-12-07, whose draws have
/// moved since, built again): red's hero, out of blue's sight, shows to blue by the reveal blue is
/// told of and by nothing else; the same views with that reveal left out of the told events are
/// refused.
// covers: TWN-SGT-001, TWN-EVT-003, ADV-FOG-004
#[test]
fn a_town_event_s_lookout_shows_a_hero_by_the_reveal_it_tells() {
    let mut m = super::towns::town_map(crate::model::Version::Sod);
    (m.header.size, m.terrain.size) = (36, 36);
    m.terrain.tiles = vec![Tile::default(); 36 * 36];
    m.players[1] = m.players[0].clone();
    // Blue's Tower, its entrance (28, 30), with a day-1 event building its Lookout Tower (bit 20,
    // a radius of 20); red's hero on (17, 30), eleven tiles from it.
    let tower = u32::try_from(m.templates.len()).unwrap();
    m.templates.push(super::towns::town_template(98, 2));
    let mut town = super::towns::town_body(1);
    if let Body::Town(body) = &mut town {
        body.events = vec![TownEvent {
            event: TimedEvent {
                players: 0b10,
                human: true,
                computer: true,
                ..TimedEvent::default()
            },
            buildings: [0, 0, 1 << 4, 0, 0, 0],
            ..TownEvent::default()
        }];
    }
    m.objects.push(object(30, 30, tower, town));
    m.objects
        .push(object(18, 30, 2, super::towns::hero_body(0, 0)));
    let blue = PlayerId::new(1);
    for rules in [&*FAITHFUL, &*STRICT] {
        // Each player holds a town: no days without one.
        let setup = crate::import(&m, rules).unwrap();
        let mut state = GameState::new(rules, &setup, 1).unwrap();
        let before = observe(&state, rules, Viewer::Player(blue));
        let mut events = Vec::new();
        let red = Actor::Player(PlayerId::new(0));
        apply(&mut state, rules, red, GameCommand::EndTurn, &mut events).unwrap();
        let after = observe(&state, rules, Viewer::Player(blue));
        assert_eq!((before.day, before.adventure.heroes.len()), (after.day, 0));
        assert_eq!(after.adventure.heroes[0].pos, TilePos::new(17, 30, 0));
        let mut told = told(&events, blue);
        let check = |told: &[GameEvent]| {
            check_told(blue, (&before, &after), (told, &mut Vec::new()), false)
        };
        check(&told).unwrap();
        told.retain(|e| {
            !matches!(
                e,
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::TilesRevealed { .. },
                    ..
                })
            )
        });
        let refused = check(&told).unwrap_err().to_string();
        assert!(refused.contains("tiles explored, 0 told"), "{refused}");
    }
}
