//! What a viewer sees of the towns (TWN-VEW-001 to -003; E09 T8c1, the town epic's design note
//! §12 and §17; survey `E09-towns.md` §12, the original's map picture, hint and right-click
//! popup): every town a tile of which the viewer has explored, linked from its object on the
//! adventure map ([`h3_adventure::ObjectView::town`]), with its public facts, its garrison by the
//! viewer's level and, for its owner's team or a viewer whose hero sees it by Visions at Expert
//! (E09 T8c2 a Rogue's; since E12 T29b an Expert cast's too, [`crate::visions::top`]), the facts
//! of the popup's top level (`docs/06-security.md`, "Towns"). Since E09
//! T18b2a the day's mark to every viewer and the buildings to the owner (TWN-VEW-004), and each
//! viewer's changed views told ([`Told`], SRV-Q26: a server keeps a viewer's views by events).
//! Since E09 T47b the owner's guild ([`TownBuildingsView::guild`], `aurora`, `vortex`). Since E10
//! T3c2 the buildings also to an ally's visitor's player while it visits ([`Visits`]). Since E09
//! T68b the Mystic Pond's week ([`TownBuildingsView::pond`]). Since E24 M7 T4d1 (MCL-Q305) whether
//! the town has a boat spot ([`TownBuildingsView::water`]). Since E24 M8 (MCL-Q195) the buildings to
//! the owner's whole team at any time: the original opens an ally's town screen from afar.

use alloc::string::String;
use alloc::vec::Vec;

use h3_adventure::{AdventureObservation, AdventureState, Pos, Viewers, VisionsReach};
use h3_content::{CreatureTypeId, FactionId, ResourceId};
use h3_contracts::{ArmyStack, FortLevel, PlayerId, TownId};
use h3_towns::{BuildingSet, Counts, GuildSlots, PondDraw, Summoned, TownRuleset, Towns};

use super::command::ally_visitor;
use crate::command::{GameEvent, Sink};
use crate::visions::{seers, top};
use crate::{GameRuleset, GameState};

/// The garrison's level of a viewer of the town's owner's team or whose hero sees it by Visions
/// (TWN-VEW-003): the popup's top level, the stacks' counts and [`TownView::owner_facts`]; the
/// garrison by slot ([`GarrisonView::army`]) is the owner's team's only.
pub const OWNER_LEVEL: u8 = 3;

/// The most a viewer's taverns give it (TWN-VEW-002): the original counts the viewer's towns with
/// a Tavern up to two.
pub const TAVERN_LEVELS: u8 = 2;

/// The level from which a viewer sees each stack's size word (TWN-VEW-002).
const WORDS_LEVEL: u8 = 2;

/// A town as a viewer sees it (TWN-VEW-001 to -003; E09 T8c1): what the original shows another
/// player on the map, in the hint and in the right-click popup, and its owner's team more. Named
/// by its `TownId` (ADR-0028 point 3), the object's [`h3_adventure::ObjectView::town`]. Never its
/// buildings but to its owner's team (TWN-VEW-004), the defender's bonuses or the Escape Tunnel, nor
/// a draw's values but the counts and the Portal among the buildings. A change of it is told to the
/// viewer ([`GameEvent::TownChanged`], E09 T18b2a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownView {
    /// The town.
    pub town: TownId,
    /// Its object's anchor.
    pub anchor: Pos,
    /// Its owner (its flag), none for a neutral town.
    pub owner: Option<PlayerId>,
    /// Its faction (its picture and hint).
    pub faction: FactionId,
    /// Its name (the hint; TWN-NAM-001, E09 T88): the map's text, else the listed name's text
    /// from the part (`h3_towns::TownName::text`); empty only with a part that has no list.
    pub name: String,
    /// The listed name's place, its record's faction and its index in the list, for a client
    /// that names it from its own catalogue (`h3_towns::TownName::listed`); none for a map's name.
    pub listed: Option<(FactionId, u8)>,
    /// Its fort level (the popup's, a finer fact than the picture's fort).
    pub fort: FortLevel,
    /// Whether it has a Capitol (its picture).
    pub capitol: bool,
    /// Whether it was built in today (TWN-VEW-004; E09 T18b2a): public, as the original's town
    /// list and popup frame a town's portrait at every level (`town_list_frame` 0x5BD700).
    pub built_today: bool,
    /// Its garrison as the viewer's level shows it.
    pub garrison: GarrisonView,
    /// The popup's top level's facts, for a viewer at [`OWNER_LEVEL`] (the owner's team, or a
    /// hero's Visions in reach); none for every other viewer.
    pub owner_facts: Option<TownOwnerView>,
    /// Its buildings, for its owner's team at any time (TWN-VEW-004; E09 T18b2a, the team since
    /// E24 M8, MCL-Q195): the original opens the town screen from its owner's town list and, of any
    /// town of the viewing player's team, by a second click on the map (`hero_move_loop` 0x408204:
    /// no test of the owner). Visions' top level never (the popup shows no buildings). Since E09
    /// T26b with its available creatures and its Portal, the town screen's too; since E09 T47b its
    /// guild (the quick view shows no spells). [`TownBuildingsView::vortex`] alone is not the whole
    /// team's.
    pub buildings: Option<TownBuildingsView>,
}

/// A town's buildings as its owner's team sees them (TWN-VEW-004; E09 T18b2a, the town epic's
/// design note §31), each set over its faction's town record: the standing ones derive from the
/// first with the part (`h3_towns::Town::standing`). Since E09 T26b its available creatures and its
/// Portal of Summoning (design §47: the town screen's). Since E09 T47b its mage guild's shown
/// spells, the Aurora's mark and the Mana Vortex's week flag (design §94: the guild window's).
/// Since E09 T68b its Mystic Pond's week (design §126, §133: the Pond's and the Fountain's
/// descriptions). Since E24 M7 T4d1 (MCL-Q305, the map client's, `cross-lane`) whether it has a
/// boat spot (the hall's). The original's town screen shows each to whoever opens it but the
/// Vortex's flag, which only a visit of the hero it serves shows ([`Self::vortex`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownBuildingsView {
    /// Every building it has had, the superseded ones too (`h3_towns::Town::built`).
    pub built: BuildingSet,
    /// The buildings the map forbids it (`h3_towns::Town::forbidden`).
    pub forbidden: BuildingSet,
    /// Its available creatures at each of the part's creature indexes (`h3_towns::Town::available`,
    /// TWN-GRO-001 to -006; since E09 T91e by the part's length, design §169): index
    /// `line − 1 + lines × step` (`h3_towns::TownRuleset::index_of`), SoD's fourteen the seven
    /// levels' dwellings, then their upgrades.
    pub available: Counts,
    /// What its Portal of Summoning holds (`h3_towns::Town::portal`, TWN-GRO-007).
    pub portal: Option<Summoned>,
    /// What its mage guild shows (TWN-GLD-003; E09 T47b): each level's shown spells in its first
    /// slots, in slot order, every other slot empty (`h3_towns::shown_slots`): nothing above the
    /// guild level, never a slot the guild does not show (the spare without a Library).
    pub guild: GuildSlots,
    /// Whether it has ever built an Aurora Borealis (`h3_towns::has_aurora`, TWN-GLD-004): the
    /// guild window's mark that every spell is taught there.
    pub aurora: bool,
    /// Its Mana Vortex's week flag (`h3_towns::Town::vortex`, TWN-GLD-009), kept in every town as
    /// the original's; it matters only where a Mana Vortex stands. Its owner's, and while it visits
    /// an ally's visitor's player's; false to the rest of the owner's team (E24 M8, MCL-Q195: no
    /// part of the screen shows it, only the box of a hero it serves).
    pub vortex: bool,
    /// What its Mystic Pond drew this week (`h3_towns::Town::pond`, TWN-PND-001; E09 T68b): none
    /// before its first week's draw and in a town without a Pond ever built (the original's
    /// GENRLTXT 678, else 679 with the amount and the resource). Drawn on a week's first day,
    /// paid that day; a capture's new owner sees the week's draw.
    pub pond: Option<PondDraw>,
    /// Whether it has a boat spot (TWN-SET-011, [`h3_adventure::StaticMap::town_boat_spot`]; E24
    /// M7 T4d1, MCL-Q305): the hall names a never buildable Shipyard by it, "not near water"
    /// without one (`hall_dialog_proc` 0x461AB0's `town_has_boat_spot` 0x5BF4E0), as the forbidden
    /// set holds a Shipyard for both causes. Fixed at the start: never told by itself.
    pub water: bool,
}

/// A town's garrison as a viewer sees it (TWN-VEW-002, -003; survey `E09-towns.md` §12.3,
/// `quick_view_army` 0x530990): by the viewer's level, its stacks packed in slot order (how many
/// and of which creatures, never their slots) from level 1, each stack's size word from level 2,
/// its count at [`OWNER_LEVEL`]; nothing at level 0, not even whether it is empty. Since E09
/// T28b2 the town's upper bar (`h3_adventure::AdventureState::upper_bar`): its garrison hero's
/// army while one stands there (whose own changes, `StackChanged` of `ArmyRef::Hero`, then
/// change it). The visiting hero is not in it: it stands on the entrance and is seen as a hero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GarrisonView {
    /// The viewer's level, 0 to [`OWNER_LEVEL`]: [`OWNER_LEVEL`] for the owner's team or a
    /// viewer one of whose heroes sees the town by Visions, else the number of the viewer's towns
    /// with a standing Tavern, at most [`TAVERN_LEVELS`].
    pub level: u8,
    /// The stacks as the level shows them, in slot order; none at level 0.
    pub stacks: Vec<GarrisonStackView>,
    /// The garrison by slot, for a viewer of the owner's team only (the town screen's, which the
    /// garrison's `StackChanged` events change, E09 T8b2b); none for every other viewer.
    pub army: Option<Vec<ArmyStack>>,
}

/// A garrison's stack as a viewer's level shows it ([`GarrisonView`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GarrisonStackView {
    /// The creature (from level 1).
    pub creature: CreatureTypeId,
    /// The word of its count (from level 2; `h3_adventure::MonsterParams::count_word`, E08's
    /// monster words, the original's `creature_quantity_word` 0x44ADE0).
    pub count_word: Option<u8>,
    /// Its count (at [`OWNER_LEVEL`]).
    pub count: Option<u32>,
}

/// The facts of a town the popup shows only at its top level (TWN-VEW-003; survey
/// `E09-towns.md` §12.3): to its owner's team and to a viewer whose hero sees it by Visions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownOwnerView {
    /// Its hall level, 1 the Village Hall to 4 the Capitol (`h3_towns::hall_level`).
    pub hall: u8,
    /// Its day's income, its gold and its silo's resources, by resource in the core's order
    /// (`h3_towns::daily_income`).
    pub income: Vec<(ResourceId, u32)>,
    /// Whether a hero stands in its garrison (TWN-VEW-001; E09 T28b2, the town epic's design
    /// note §54: the popup's mark `townqkgh.pcx`); which hero is its owner's to see, in its
    /// own heroes (`h3_adventure::AdventureObservation::garrison_heroes`).
    pub garrison_hero: bool,
}

/// What the viewer of `observation`, the adventure map of `state` as it sees it
/// ([`AdventureState::observe`]), sees of the towns (TWN-VEW-001 to -004): a view of each town
/// among its objects a tile of which it has explored, in `TownId` order (the objects' order). A
/// town only on its fringe, which the `faithful` profile shows as an object (ADV-QUIRK-1), has
/// none: the original's popup reads an explored tile only (survey `E09-towns.md` §12.3; *agent's
/// call*). Each view is [`Seer::view`]'s, as the told changes' ([`Told`]).
// rule: TWN-VEW-001, TWN-VEW-002, TWN-VEW-003, TWN-VEW-004
pub(crate) fn town_views(
    state: &GameState,
    rules: &GameRuleset,
    observation: &AdventureObservation,
) -> Vec<TownView> {
    let mut seer = Seer::new(state, rules, observation.viewer);
    observation
        .objects
        .iter()
        .filter_map(|object| object.town)
        .filter_map(|town| seer.view(town, |pos| observation.is_explored(pos)))
        .collect()
}

/// `viewer`'s views of `towns`, in their order, each a town a tile of which it has explored
/// (TWN-VEW-001 to -004; the others are left out): [`town_views`]'s for those towns alone, for
/// what a viewer newly sees (SRV-Q26 (a), `crate::reveal`; the adventure lane, `cross-lane`).
pub(crate) fn views_of(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    towns: &[TownId],
) -> Vec<TownView> {
    let adventure = state.adventure();
    let mut seer = Seer::new(state, rules, viewer);
    towns
        .iter()
        .filter_map(|&town| seer.view(town, |pos| adventure.is_explored(viewer, pos)))
        .collect()
}

/// Whether the buildings of `town`, `owner`'s, tell `viewer` of its team its Mana Vortex's flag
/// ([`TownBuildingsView::vortex`]): its owner, and an ally while its hero is the town's visitor.
// rule: TWN-VEW-004
pub(crate) fn shows_vortex(
    adventure: &AdventureState,
    town: TownId,
    (owner, viewer): (Option<PlayerId>, PlayerId),
) -> bool {
    owner == Some(viewer) || ally_visitor(adventure, town, (owner, viewer)).is_some()
}

/// Whether `viewer`'s view of `town` tells its buildings (TWN-VEW-004; [`Seer::view`]'s own two
/// tests, without the view): the town of a player of the viewer's team, a tile of it explored. Who
/// may open its screen, and so ask its facts (`super::screen::town_screen`).
// rule: TWN-VEW-004
pub(super) fn tells_buildings(state: &GameState, viewer: PlayerId, town: TownId) -> bool {
    let adventure = state.adventure();
    let map = adventure.map();
    map.town_object(town).is_some_and(|index| {
        (adventure.owner(index)).is_some_and(|owner| adventure.allied(owner, viewer))
            && (map.objects()[index].tiles(map)).any(|pos| adventure.is_explored(viewer, pos))
    })
}

/// Tells `viewer` its views of `towns` ([`views_of`]'s, each as [`Told`] tells it), in their
/// order: the towns whose top level a change of Visions' reach flipped (E12 T30, increment 3's
/// design note §47; `crate::visions::Moved`). A town it has not explored is left out.
pub(crate) fn tell_views<S: Sink>(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    towns: &[TownId],
    sink: &mut S,
) {
    for view in views_of(state, rules, viewer, towns) {
        tell(viewer, &view, sink);
    }
}

/// A viewer's views of the towns of a game, what they read of the viewer computed once and only
/// when a view needs it: its towns' Taverns and its heroes' Visions (TWN-VEW-002, -003).
struct Seer<'a> {
    state: &'a GameState,
    rules: &'a GameRuleset,
    viewer: PlayerId,
    taverns: Option<u8>,
    seers: Option<Vec<VisionsReach>>,
}

impl<'a> Seer<'a> {
    const fn new(state: &'a GameState, rules: &'a GameRuleset, viewer: PlayerId) -> Self {
        Self {
            state,
            rules,
            viewer,
            taverns: None,
            seers: None,
        }
    }

    /// The viewer's view of `town` if it has explored a tile of it (`explored`), else none
    /// (TWN-VEW-001). Its garrison's level is [`OWNER_LEVEL`] for a town of the viewer's team (a
    /// neutral town is nobody's) or one whose entrance a hero of the viewer's sees by Visions at
    /// Expert ([`top`], E12 T29b), else the number of the viewer's own towns with a standing Tavern
    /// (`h3_towns::has_tavern`), at most [`TAVERN_LEVELS`]; the garrison by slot and, since E24 M8
    /// (MCL-Q195), the buildings are the owner's team's only (TWN-VEW-004), the Vortex's flag among
    /// them the owner's and an ally's visitor's player's.
    // rule: TWN-VEW-001, TWN-VEW-002, TWN-VEW-003, TWN-VEW-004
    fn view(&mut self, town: TownId, explored: impl Fn(Pos) -> bool) -> Option<TownView> {
        let (state, rules, viewer) = (self.state, self.rules, self.viewer);
        let (adventure, towns) = (state.adventure(), state.towns());
        let (part, map) = (rules.towns(), adventure.map());
        // rule: TWN-VEW-001
        let (index, record) = map
            .town_object(town)
            .zip(towns.get(town))
            .filter(|&(index, _)| map.objects()[index].tiles(map).any(&explored))?;
        let object = &map.objects()[index];
        let owner = adventure.owner(index);
        let ours = owner.is_some_and(|owner| adventure.allied(owner, viewer));
        // rule: TWN-VEW-003
        let top = ours
            || object.entrance(map).is_some_and(|entrance| {
                let reaches = self
                    .seers
                    .get_or_insert_with(|| seers(state, rules, viewer));
                top(reaches, entrance)
            });
        // rule: TWN-VEW-002, TWN-VEW-003
        let level = if top {
            OWNER_LEVEL
        } else {
            *self
                .taverns
                .get_or_insert_with(|| tavern_level(adventure, towns, part, viewer))
        };
        // rule: TWN-VEW-002
        // E09 T28b2: the upper bar, its garrison hero's army with one (`town_garrison_army`).
        let army = adventure.upper_bar(town);
        let town_name = towns.town_static(town).map(|s| &s.name);
        Some(TownView {
            town,
            anchor: object.anchor,
            owner,
            faction: record.faction(),
            // rule: TWN-NAM-001
            name: town_name.map_or_else(String::new, |n| n.text(part).into()),
            listed: town_name.and_then(h3_towns::TownName::listed),
            fort: h3_towns::fort_level(record, part),
            capitol: towns.capitol(town, part),
            // rule: TWN-VEW-004
            built_today: record.built_today(),
            garrison: garrison_view(rules, army, level, ours),
            // rule: TWN-VEW-003
            owner_facts: top.then(|| TownOwnerView {
                hall: h3_towns::hall_level(record, part),
                income: h3_towns::daily_income(record, part),
                garrison_hero: adventure.town_hero(town).is_some(),
            }),
            // rule: TWN-VEW-004
            buildings: ours.then(|| TownBuildingsView {
                built: record.built(),
                forbidden: record.forbidden(),
                available: Counts::of(record.counts(), part.indexes()),
                portal: record.portal(),
                // rule: TWN-GLD-003
                guild: h3_towns::shown_slots(record.guild(), record, part),
                aurora: h3_towns::has_aurora(record, part),
                // E10 T3c2: an ally's visitor's player's too, while it stays.
                vortex: record.vortex() && shows_vortex(adventure, town, (owner, viewer)),
                // rule: TWN-PND-001
                pond: record.pond(),
                water: map.town_boat_spot(town).is_some(),
            }),
        })
    }
}

/// The players that see `town`'s garrison hero (E09 T31, decision 101): those whose view of it
/// ([`Seer::view`]) is at TWN-VEW-003's top level, its owner's team (a neutral town's nobody) and
/// a player one of whose heroes sees its entrance by Visions, among those that have explored a
/// tile of it. A garrison move is told to them by name, to the entrance's other viewers as a hero
/// leaving or entering the map (`h3_adventure::AdventureState::move_town_hero`;
/// `docs/06-security.md`, "Towns"). Nobody for a sink that keeps nothing ([`Sink::RECORDS`]):
/// nobody reads the events.
// rule: TWN-VEW-003
pub(crate) fn named<S: Sink>(state: &GameState, rules: &GameRuleset, town: TownId) -> Viewers {
    if !S::RECORDS {
        return Viewers::NONE;
    }
    let adventure = state.adventure();
    (0..state.players())
        .filter_map(|p| u8::try_from(p).ok().map(PlayerId::new))
        .filter(|&viewer| {
            let explored = |pos| adventure.is_explored(viewer, pos);
            let view = Seer::new(state, rules, viewer).view(town, explored);
            view.is_some_and(|view| view.owner_facts.is_some())
        })
        .fold(Viewers::NONE, Viewers::with)
}

/// The number of `viewer`'s own towns with a standing Tavern, at most [`TAVERN_LEVELS`]
/// (TWN-VEW-002; survey `E09-towns.md` §12.3, `player_tavern_count` 0x4CCE30).
// rule: TWN-VEW-002
pub(crate) fn tavern_level(
    adventure: &AdventureState,
    towns: &Towns,
    part: &TownRuleset,
    viewer: PlayerId,
) -> u8 {
    tavern_count(adventure, towns, part, viewer, TAVERN_LEVELS)
}

/// The number of `viewer`'s own towns with a standing Tavern, at most `most` (`player_tavern_count`
/// 0x4CCE30: the popup's level stops at [`TAVERN_LEVELS`], the Thieves' Guild's at
/// [`crate::GUILD_LEVELS`], TWN-TAV-007).
// rule: TWN-VEW-002, TWN-TAV-007
pub(crate) fn tavern_count(
    adventure: &AdventureState,
    towns: &Towns,
    part: &TownRuleset,
    viewer: PlayerId,
    most: u8,
) -> u8 {
    let count = adventure
        .map()
        .towns()
        .iter()
        .zip((0..=u16::MAX).map(TownId::new))
        .filter(|&(&index, _)| adventure.owner(index) == Some(viewer))
        .filter_map(|(_, town)| towns.get(town))
        .filter(|town| h3_towns::has_tavern(town, part))
        .take(usize::from(most))
        .count();
    u8::try_from(count).unwrap_or(most)
}

/// The garrison `army` (by slot) as `level` shows it, its slots to the owner's team (`ours`).
// rule: TWN-VEW-002, TWN-VEW-003
pub(crate) fn garrison_view(
    rules: &GameRuleset,
    army: &[ArmyStack],
    level: u8,
    ours: bool,
) -> GarrisonView {
    let words = rules.adventure().params().monsters();
    let stacks = if level == 0 {
        Vec::new()
    } else {
        army.iter()
            .map(|stack| GarrisonStackView {
                creature: stack.creature,
                count_word: (level >= WORDS_LEVEL)
                    .then(|| words.map_or(0, |w| w.count_word(stack.count))),
                count: (level >= OWNER_LEVEL).then_some(stack.count),
            })
            .collect()
    };
    GarrisonView {
        level,
        stacks,
        army: ours.then(|| army.to_vec()),
    }
}

/// Each viewer's views of some towns before a change, kept to tell each viewer the views the
/// change made (E09 T18b2a; SRV-Q26: a server keeps a viewer's views current by events alone, the
/// server lane's design note `E16-design.md` §14). A change that may move a town's view (a build,
/// a capture, a siege's merge, a garrison's battle, the day's start) takes the views before it
/// ([`Self::before`]) and tells the changed ones after it ([`Self::tell`]); a view that Visions'
/// reach changes is told after the command since E12 T30 (`crate::visions::Moved`, `TWN-STUB-13`
/// lifted). Not told: a town the viewer comes to see by exploring (SRV-Q26's query for newly seen
/// tiles). Since E08 T114b it holds the map garrisons' views of
/// the players of `every` too ([`crate::garrisons::Told`], ADV-GAR-006: the same levels), told
/// after the towns'.
#[derive(Debug, Default)]
pub(crate) struct Told(Vec<(PlayerId, Vec<Seen>)>, crate::garrisons::Told);

/// A town and a viewer's view of it before the change (none: it did not see it).
type Seen = (TownId, Option<TownView>);

impl Told {
    /// The views of `towns` by every player of the game, and of every town by each player of
    /// `every` (one whose Taverns the change may count, TWN-VEW-002: a Tavern's build, a capture's
    /// two owners), in player order, each player's in `TownId` order. Nothing for a sink that
    /// keeps nothing ([`Sink::RECORDS`]): nobody reads what it would tell. Since E08 T114b also
    /// every map garrison's views by each player of `every` ([`crate::garrisons::Told::before`]).
    pub(crate) fn before<S: Sink>(
        state: &GameState,
        rules: &GameRuleset,
        towns: &[TownId],
        every: &[PlayerId],
    ) -> Self {
        if !S::RECORDS {
            return Self::default();
        }
        let adventure = state.adventure();
        let count = adventure.map().towns().len();
        let viewers = (0..state.players()).filter_map(|p| u8::try_from(p).ok().map(PlayerId::new));
        Self(
            viewers
                .map(|viewer| {
                    let all = every.contains(&viewer);
                    let mut seer = Seer::new(state, rules, viewer);
                    let views = (0..count)
                        .filter_map(|t| u16::try_from(t).ok().map(TownId::new))
                        .filter(|town| all || towns.contains(town))
                        .map(|town| {
                            let explored = |pos| adventure.is_explored(viewer, pos);
                            (town, seer.view(town, explored))
                        })
                        .collect();
                    (viewer, views)
                })
                .collect(),
            crate::garrisons::Told::before::<S>(state, rules, &[], every),
        )
    }

    /// Tells each viewer of [`Self::before`] its view of a town that the change made, where it
    /// differs from the one before and the viewer sees the town ([`tell`]), in the same order;
    /// then the map garrisons' (E08 T114b, [`crate::garrisons::Told::tell`]).
    pub(crate) fn tell<S: Sink>(self, state: &GameState, rules: &GameRuleset, sink: &mut S) {
        // E08 T114b: nothing for a sink that keeps nothing (its `before` held nothing either), so
        // the day's start of a `NoopSink` pays no call (`bench-check`: day-start-builds-36).
        if !S::RECORDS {
            return;
        }
        let adventure = state.adventure();
        let Self(towns, garrisons) = self;
        for (viewer, views) in towns {
            let mut seer = Seer::new(state, rules, viewer);
            for (town, before) in views {
                let explored = |pos| adventure.is_explored(viewer, pos);
                let after = seer.view(town, explored);
                if let Some(view) = after.filter(|view| before.as_ref() != Some(view)) {
                    tell(viewer, &view, sink);
                }
            }
        }
        garrisons.tell(state, rules, sink);
    }
}

/// The allies' visits of a game where some player has an ally (TWN-VEW-004; E10 T3c2, E10's
/// design note §7): each town whose visitor (TWN-VIS-002) is a hero of an ally of its owner, with
/// that hero's player, in `TownId` order. Taken before a command ([`Self::of`]) and told after it
/// ([`Self::tell`], `crate::apply`), so that a visit's start and end (a step onto or off the
/// entrance, a hero's loss, any removal) tell the visiting player its view, the Mana Vortex's flag
/// among its buildings given or taken (as `crate::glance::Glances`, E10 T3b2's `TeamArmies` before,
/// for the allies' armies; the buildings themselves are the whole team's at any time since E24 M8,
/// MCL-Q195). A change during the visit is told by the change's own [`Told`], which asks every
/// player's view.
#[derive(Debug, Default)]
pub(crate) struct Visits(Vec<(TownId, PlayerId)>);

impl Visits {
    /// The allies' visits now; none in a game where no player has an ally (nothing to tell, no
    /// work).
    pub(crate) fn of(state: &GameState) -> Option<Self> {
        let adventure = state.adventure();
        adventure.has_allies().then(|| Self(ally_visits(adventure)))
    }

    /// Tells each player whose ally's visit started or ended since [`Self::of`] its view of the
    /// town now ([`tell`]: with the Vortex's flag while it visits, without it after), in `TownId`,
    /// then player order. A view the command's own [`Told`] already told is told again, the same
    /// (*agent's call*: a told view is the viewer's whole view, so a repeat changes nothing).
    // rule: TWN-VEW-004
    pub(crate) fn tell<S: Sink>(self, state: &GameState, rules: &GameRuleset, sink: &mut S) {
        let now = ally_visits(state.adventure());
        let mut changed: Vec<(TownId, PlayerId)> = self
            .0
            .iter()
            .filter(|visit| !now.contains(visit))
            .chain(now.iter().filter(|visit| !self.0.contains(visit)))
            .copied()
            .collect();
        // Unique: a pair left is not in `now`, one started not in `self`.
        let _ = h3_kernel::order::sort_by_unique_key(&mut changed, |&visit| visit);
        for (town, player) in changed {
            for view in views_of(state, rules, player, &[town]) {
                tell(player, &view, sink);
            }
        }
    }
}

/// Each town whose visitor is a hero of an ally of its owner (not the owner's own), with the
/// hero's player, in `TownId` order ([`Visits`]).
fn ally_visits(adventure: &AdventureState) -> Vec<(TownId, PlayerId)> {
    let map = adventure.map();
    map.towns()
        .iter()
        .zip((0..=u16::MAX).map(TownId::new))
        .filter_map(|(&index, town)| {
            let owner = adventure.owner(index)?;
            let visitor = adventure
                .town_visitor(town)
                .and_then(|h| adventure.hero(h))?;
            (visitor.owner != owner && adventure.allied(owner, visitor.owner))
                .then_some((town, visitor.owner))
        })
        .collect()
}

/// Tells `viewer` its view `view` of a town (TWN-VEW-001 to -004; E09 T18b2a): a
/// [`GameEvent::TownChanged`] with its facts, then a [`GameEvent::TownStackSeen`] for each stack
/// its garrison's level shows, in slot order, then a [`GameEvent::TownIncomeSeen`] for each line
/// of the top level's income, in the core's order (`GameEvent` stays `Copy`, as an army's
/// `StackChanged`: *agent's call*). The viewer's view after them is the told one, its anchor,
/// faction and name as they were.
fn tell<S: Sink>(viewer: PlayerId, view: &TownView, sink: &mut S) {
    let (player, town) = (viewer, view.town);
    let army = view.garrison.army.as_deref();
    sink.emit(GameEvent::TownChanged {
        player,
        town,
        owner: view.owner,
        fort: view.fort,
        capitol: view.capitol,
        built_today: view.built_today,
        level: view.garrison.level,
        slots: army.is_some(),
        hall: view.owner_facts.as_ref().map(|facts| facts.hall),
        garrison_hero: view.owner_facts.as_ref().is_some_and(|f| f.garrison_hero),
        buildings: view.buildings,
    });
    for (index, &stack) in view.garrison.stacks.iter().enumerate() {
        let slot = army
            .and_then(|army| army.get(index))
            .map(|stack| stack.slot);
        sink.emit(GameEvent::TownStackSeen {
            player,
            town,
            stack,
            slot,
        });
    }
    let income = view.owner_facts.iter().flat_map(|facts| &facts.income);
    for &(resource, amount) in income {
        sink.emit(GameEvent::TownIncomeSeen {
            player,
            town,
            resource,
            amount,
        });
    }
}
