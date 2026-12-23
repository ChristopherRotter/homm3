//! A player's world of the game (E31 T6e4a; ADR-0030 point 14 as amended at T6d,
//! `docs/epics/E31-design.md` §5): a copy of the game in which everything the player may not know
//! ([`crate::observe`]'s list, `docs/06-security.md`) is the observation's fact, a plain guess from
//! public facts, or nothing, built from one part per context: the adventure map's
//! (`h3_adventure`'s `AdventureState::world`, given what the game shows beside the map as
//! [`WorldShown`]), the town store's (`h3_towns::Towns::world`, given each town's level of its
//! view as [`TownShown`]) and the game's own, here. Trusted tooling beside `observe`: **a change of
//! what a viewer may know of the game changes this file in the same change** (the adventure
//! lane's `TRAPS.md`).
//!
//! What the game's part keeps (survey §5.2's rows 4, 11's and 28's details, 19, 25, 27, 31, 39):
//! - **What the viewer is shown, from its observation's parts** (each asked by itself: the whole
//!   observation would be half the world's cost): the heroes' types and the armies the game
//!   shows (an ally's, GAM-TEM-004; its meeting's, GAM-TEM-003; since E12 T32 every other
//!   player's hero's as its quick view shows it, ADV-INF-007, [`quick_army`]; a fringe hero's,
//!   level 0, guessed; since E12 T33 one whose view shows a count of 0, a disguise at Advanced
//!   or better, ADV-INF-008, guessed too), each map garrison's and town's
//!   level by its object index in this game, the window open to it (a hire window or a market's on
//!   the map, the Artifact Merchants' at a town), each town's level of its view; since E31 T6e4b1
//!   its open offer, whose facts the adventure part keeps at the object it names (row 27: a
//!   guarded artifact's or scroll's guards' first stack, a dwelling's guards' creature and word,
//!   a monster's price to join).
//! - **Every other player's heroes' points** (row 31, E31 T6e4b1; never shown, ADV-FOG-006): the
//!   day's maximum of their world's details and army on their surface, as their turn's start
//!   gives it (`AdventureState::start_turn`: no week marks, the world keeping none of theirs; the
//!   sea points and the computer's bonus of their world, another computer's kind its seat's start,
//!   row 46), none spent.
//! - **The heroes' store,** up to the highest hero id the world keeps (the heroes it keeps on the
//!   map and in garrisons, the viewer's tavern heroes, the heroes the scenario's conditions and its
//!   quest log name): each the viewer is shown the details of (its own, its meeting's ally's) as it
//!   is; each tavern hero of the viewer's as its tavern view shows it (its level, experience,
//!   primaries, spell points, skills and worn artifacts; its backpack's first places shown, each
//!   hidden one the last shown again; no learned spells); every other its type's starting record
//!   ([`guessed`]: GAM-HER-001's defaults without a draw); an id below the highest the world keeps
//!   that it does not keep is the first hero type's starting record (a store is read densely). Its
//!   heroes' level seeds are drawn anew, their sexes the map gave kept.
//! - **The pool** (`HeroPool::world`): the types out of the map's game stay out, the world's heroes'
//!   types taken by their owners, the viewer's tavern as it is, every other type free.
//! - **The players:** their public facts; another player's turns without a town none (GAM-END-002
//!   shows the viewer its own only) and its Quick Combat off (GAM-BAT-017, the viewer's own
//!   only); each treasury but the viewer's empty (row 25).
//! - **The decisions:** the viewer's own, the objects they name by index numbered as the world's
//!   (a mine's army dialog, a Hill Fort's or an Altar's visit, a garrison's exchange, a hire window
//!   or a market on the map), a battle as its side may know it (`OpenBattle::world`), since E24 M6
//!   T9 another player's meeting that is a trade with the viewer's hero (GAM-TEM-005); every other
//!   player's none; no rest (never seen).
//! - **The calendar:** the scenario's conditions; of the timed events those that fire for the
//!   viewer today (its observation's), of what the build's turn start told the viewer's
//!   projection, its adventure events left out (E09 T92a: nothing reads them in a world);
//!   whether a town has events, the world's towns' (`h3_towns`' world keeps none).
//! - **The streams:** the master seed `seed`, every stream from it (the game's, the towns', the
//!   taverns', each player's), as a new game's.
//!
//! - **The Grail** (rows 4, 19, E31 T6e4b2, AI-Q88; `world/grail.rs`): its place where the viewer's
//!   puzzle lays it (the one placement its explored terrain leaves, else a fitting one whose view
//!   shows nothing it knows, else the first that fits), none without a view; buried but where the
//!   viewer is shown it as its own (a hero carrying it, a town with its building). The Grail's
//!   finder (GAM-SCO-001, a human's find, told to its team) the viewer alone, else none.
//!
//! **Property 1's gaps** (each stated by the tests): another player's town's garrison-hero mark at
//! the popup's top level (T6e3: no hero id to keep it with); another player's hero's facts at its
//! quick view's top level (E12 T32, ADV-INF-007: its primary skills, spell points, morale and luck
//! derive from details the world guesses); another player's hero disguised to the viewer (E12 T33,
//! ADV-INF-008): its quick view's stacks and army by slot, since the world keeps no other player's
//! day spells (its Disguise among them) and so shows the world's army as it is.

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cell::OnceCell;

use h3_adventure::{
    AdventureRuleset, AdventureState, HireSource, MarketPlace, MarketScreen, Mission, ObjectTypeId,
    Pos, WorldShown,
};
use h3_content::{FRINGE_SHOWS_OBJECTS, HeroTypeId, Ruleset};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactPlace, HeroDetails, Position};
use h3_kernel::{Rng, StreamId};
use h3_towns::TownShown;

use super::{Calendar, Decision, GameState, Holder, NO_GRAIL_FINDER, PlayerState};
use crate::conditions::{Conditions, Goal, Loss, Victory};
use crate::garrisons::{MapGarrisonView, garrison_views};
use crate::glance::quick_view;
use crate::observe::{DecisionView, MarketSeen, Viewer, decision, project};
use crate::setup::{DEFAULT_EXPERIENCE, HeroDetailsSetup, hero_details};
use crate::town::view::{TownView, shows_vortex, views_of};
use crate::treasury::Treasuries;
use crate::{GameEvent, GameRuleset};
use crate::{HeroQuickView, TavernHeroView};

mod grail;

impl GameState {
    /// `viewer`'s world of the game (the module's documentation): what it may know as it is, the
    /// rest a plain guess or none, every stream from `seed`. Its observation of the world is its
    /// observation of the game (but for the gaps the module names); two games that differ only in
    /// what it may not know give one world; the world of a world is that world.
    #[must_use]
    pub fn world(&self, rules: &GameRuleset, viewer: PlayerId, seed: u64) -> Self {
        let (core, part) = (rules.core(), rules.adventure());
        let seen = Seen::of(self, rules, viewer);
        let levels = self.levels(&seen);
        let hero_type = |hero: HeroId| self.hero(hero).map(|details| details.hero_type);
        // The viewer's heroes' Visions, asked by every quick view, looked up at the first.
        let seers = OnceCell::new();
        // E12 T32: the army a quick view shows (ADV-INF-007); a fringe hero's level 0 shows
        // none, so the world guesses it from its type. E12 T33 (ADV-INF-008): a view showing a
        // count of 0 shows a disguise at Advanced or better (a hero's stack is never empty), whose
        // types may be false too: guessed likewise (the view's own fact, so two games the viewer
        // tells apart by nothing give one world). Its facts at the top level are not derived: the
        // world keeps none (property 1's gaps).
        let army = |hero: HeroId| {
            let quick = self.adventure.hero(hero).map(|hero| {
                let seers = seers.get_or_init(|| crate::visions::seers(self, rules, viewer));
                quick_view((self, rules), hero, (viewer, seers), &mut Some(None))
            });
            (quick.filter(|quick| quick.level > 0 && !shows_zero(quick)))
                .map(|quick| quick_army(part, &quick))
        };
        let garrison_level = |index: usize| {
            (levels.binary_search_by_key(&index, |&(at, _)| at)).map_or(0, |at| levels[at].1)
        };
        let shown = WorldShown {
            hero_type: &hero_type,
            army: &army,
            garrison_level: &garrison_level,
            window: self.window(viewer),
            merchants: self.merchants(rules, viewer),
            offer: self.decision(viewer),
            grail: grail::grail(self, rules, viewer),
        };
        let mut adventure = self.adventure.world(core, part, viewer, &shown);
        let towns = self.towns.world(rules.towns(), &|town| {
            self.town_shown(core, (&seen, viewer), (town, &adventure))
        });
        let known = self.known(core, viewer, &adventure);
        let count = known
            .keys()
            .next_back()
            .map_or(0, |id| usize::from(id.raw()) + 1);
        let blank = guessed(core, HeroTypeId::from_raw(0)).map(Arc::new);
        let heroes: Vec<Arc<HeroDetails>> = (0..=u16::MAX)
            .take(count)
            .map(HeroId::new)
            .filter_map(|id| (known.get(&id)).map_or_else(|| blank.clone(), |kept| kept.1.clone()))
            .collect();
        // Every other player's heroes' points (survey §5.2 row 31, E31 T6e4b1; never shown,
        // ADV-FOG-006): the day's maximum of their world's details and army on their surface, as
        // their turn's start gives it (no week marks: the world keeps none of theirs; the sea
        // points and the computer's bonus their world gives), none spent.
        let others = (0..=u8::MAX).take(self.players.len()).map(PlayerId::new);
        for player in others.filter(|&player| player != viewer) {
            adventure.start_turn(core, part, &heroes, player);
        }
        let taken: Vec<(HeroId, HeroTypeId, Option<u8>)> = (known.iter())
            .map(|(&id, &(hero_type, _, owner))| (id, hero_type, owner))
            .collect();
        let mut draws = Rng::for_stream(seed, StreamId::SETUP);
        let progression = self.progression.world(heroes.len(), &mut draws);
        let decisions: Vec<Decision> = (self.decisions.iter().flat_map(|open| open.iter()))
            .filter_map(|decision| decision.world((self, &adventure), rules, viewer, seed))
            .collect();
        let human = self.human(viewer).unwrap_or(false);
        let calendar = (self.calendar.as_deref())
            .and_then(|calendar| calendar.world((viewer, human, self.day), &towns));
        Self {
            seed,
            players: (self.players.iter().zip(0..=u8::MAX))
                .map(|(player, index)| PlayerState {
                    rng: Rng::for_stream(seed, StreamId::player(index)),
                    days_without_town: player.days_without_town.filter(|_| index == viewer.raw()),
                    // GAM-BAT-017: another player's setting is its own (E24 M8 T6c).
                    quick_combat: player.quick_combat && index == viewer.raw(),
                    // GAM-BON-004: another player's bonus's artifact is its own (E24 M6 T9).
                    bonus: (player.bonus)
                        .map(|(bonus, given)| (bonus, given.filter(|_| index == viewer.raw()))),
                    ..player.clone()
                })
                .collect(),
            treasuries: self.world_treasuries(core, viewer),
            decisions: (!decisions.is_empty()).then(|| decisions.into()),
            rests: Vec::new(),
            groups: self.groups.clone(),
            group: self.group,
            day: self.day,
            month: self.month,
            week: self.week,
            roe: self.roe,
            calendar,
            rng: Rng::for_stream(seed, StreamId::GAME),
            towns_rng: Rng::for_stream(seed, StreamId::TOWNS),
            taverns_rng: Rng::for_stream(seed, StreamId::TAVERNS),
            heroes: Arc::new(heroes),
            pool: Arc::new(self.pool.world(viewer, &taken)),
            towns,
            progression: Arc::new(progression),
            adventure,
            result: self.result,
            human_at_build: self.human_at_build,
            switches: self.switches,
            grail_finder: (self.grail_finder().filter(|&finder| finder == viewer))
                .map_or(NO_GRAIL_FINDER, PlayerId::raw),
        }
    }

    /// The level at which `seen`'s viewer sees each map garrison's and town's army, by its object
    /// index in this game, in index order (none at level 0: not listed).
    fn levels(&self, seen: &Seen) -> Vec<(usize, u8)> {
        let map = self.adventure.map();
        let towns = (seen.towns.iter()).filter_map(|view| {
            map.town_object(view.town)
                .map(|at| (at, view.garrison.level))
        });
        // The views are the garrisons' in object order, each named by its type and anchor.
        let mut views = seen.garrisons.iter().peekable();
        let garrisons = crate::garrisons::indices(self).filter_map(|at| {
            let object = &map.objects()[at];
            let named = (object.object_type, object.anchor);
            (views.next_if(|view| (Some(view.object_type), view.anchor) == named))
                .map(|view| (at, view.garrison.level))
        });
        let mut levels: Vec<(usize, u8)> = towns.chain(garrisons).collect();
        // An object is a town or a map garrison, never both.
        let _ = h3_kernel::order::sort_by_unique_key(&mut levels, |&(at, _)| at);
        levels
    }

    /// Whether the Artifact Merchants' window is open to `viewer`: its first open decision a
    /// town's market showing its stock (`WorldShown::merchants`, TWN-STK-001).
    fn merchants(&self, rules: &GameRuleset, viewer: PlayerId) -> bool {
        // The view is built only while the player holds a market open.
        let view = (self.market(viewer)).and_then(|_| decision(self, rules, viewer));
        matches!(view, Some(DecisionView::Market(view))
            if matches!(view.place, MarketSeen::Town(_)) && view.offers.screens.contains(&MarketScreen::Buy))
    }

    /// What `viewer` is shown of `town` (`TownShown`, E31 T6e3) by its views `seen`: its buildings
    /// (the Mana Vortex's flag among them or not, TWN-VEW-004), the popup's top level or its view by its view's parts, its object alone where the map shows only that (a
    /// tile of it on the viewer's fringe, under `ADV-QUIRK-1`; `world` the adventure map's world,
    /// whose tiles near the viewer alone have a terrain); none.
    fn town_shown(
        &self,
        core: &Ruleset,
        (seen, viewer): (&Seen, PlayerId),
        (town, world): (TownId, &AdventureState),
    ) -> Option<TownShown> {
        if let Some(view) = seen.town(town) {
            let owned = view.owner.is_some();
            return Some(if view.buildings.is_some() {
                let owner = (view.owner, viewer);
                TownShown::Buildings {
                    vortex: shows_vortex(&self.adventure, town, owner),
                }
            } else if view.owner_facts.is_some() {
                TownShown::Top { owned }
            } else {
                TownShown::Seen { owned }
            });
        }
        let map = self.adventure.map();
        let near = |pos: Pos| {
            let tile = world.map().tile(pos);
            tile.is_some_and(|tile| usize::from(tile.terrain.raw()) < core.terrains().len())
        };
        (map.town_object(town))
            .filter(|_| core.quirks().is_enabled(FRINGE_SHOWS_OBJECTS))
            .filter(|&at| map.objects()[at].tiles(map).any(near))
            .map(|at| TownShown::Object {
                owned: self.adventure.owner(at).is_some(),
            })
    }

    /// The object whose window is open to `viewer`, by its index in this game: a hire window's or
    /// a market's on the map (`WorldShown::window`); none.
    fn window(&self, viewer: PlayerId) -> Option<usize> {
        let hire = self
            .hire_dialog(viewer)
            .and_then(|dialog| match dialog.source {
                HireSource::Object { index, .. } => Some(index),
                HireSource::Town { .. } | HireSource::Portal { .. } => None,
            });
        let market = self.market(viewer).and_then(|visit| match visit.place {
            MarketPlace::Object { index, .. } => Some(index),
            MarketPlace::Town(_) => None,
        });
        hire.or(market)
    }

    /// The heroes `viewer`'s world keeps (the module's documentation), by id: each one's type, its
    /// details in the world (`None`: none to keep for a ruleset without its type) and, for one on
    /// the world's map or in a garrison, its owner's colour.
    fn known(
        &self,
        core: &Ruleset,
        viewer: PlayerId,
        adventure: &AdventureState,
    ) -> BTreeMap<HeroId, Known> {
        let mut known = BTreeMap::new();
        let ally = self.meeting_ally_of(viewer);
        // The heroes the viewer sees (the world's on the map) and its own garrison heroes.
        let held = (self.adventure.town_heroes().iter()).map(|(_, hero)| hero);
        let held = held.filter(|hero| hero.owner == viewer);
        let recorded = (adventure.heroes().iter().chain(held)).filter_map(|hero| {
            // Every hero on the map or in a garrison has its details in the store, at its id.
            (self.heroes.get(usize::from(hero.id.raw()))).map(|record| (hero, record))
        });
        for (hero, record) in recorded {
            let shown = hero.owner == viewer || ally == Some(hero.id);
            let details = if shown {
                Some(Arc::clone(record))
            } else {
                guessed(core, record.hero_type).map(Arc::new)
            };
            let kept = (record.hero_type, details, self.colour(hero.owner));
            known.insert(hero.id, kept);
        }
        for view in crate::town::tavern::views(self, viewer).iter().flatten() {
            let details = tavern_details(core, view).map(Arc::new);
            known.insert(view.hero.id, (view.hero.hero_type, details, None));
        }
        // The heroes the conditions and the quest log name: their types are shown (by the
        // conditions' view and the log's), so their records are the world's too.
        let named = (adventure.map().objects().iter())
            .filter_map(|object| object.quest())
            .filter_map(|quest| match &quest.mission {
                Mission::DefeatHero(target) => *target,
                _ => None,
            });
        let conditions = [goal_hero(self.victory()), loss_hero(self.loss())];
        for hero in named.chain(conditions.into_iter().flatten()) {
            let hero_type = self.hero(hero).map(|details| details.hero_type);
            if let (Some(hero_type), false) = (hero_type, known.contains_key(&hero)) {
                known.insert(
                    hero,
                    (hero_type, guessed(core, hero_type).map(Arc::new), None),
                );
            }
        }
        known
    }

    /// The world's treasuries: `viewer`'s as it is, every other player's empty (row 25).
    fn world_treasuries(&self, core: &Ruleset, viewer: PlayerId) -> Treasuries {
        let kinds = core.resources().len();
        let rows: Vec<Vec<u32>> = (0..=u8::MAX)
            .take(self.players.len())
            .map(PlayerId::new)
            .map(|player| {
                let own = self.treasury(player).filter(|_| player == viewer);
                own.map_or_else(|| alloc::vec![0; kinds], <[u32]>::to_vec)
            })
            .collect();
        Treasuries::from_rows(kinds, &rows)
    }
}

/// What the viewer is shown of the game that its world asks more than once: its views of the towns
/// and of the map garrisons, as its observation holds them ([`crate::observe::observe`]; the
/// observation itself, its view of every tile and object, cost as much as the rest of the world,
/// so the world asks each thing it needs of what builds that part).
struct Seen {
    /// The towns a tile of which it explored, in `TownId` order (TWN-VEW-001 to -004).
    towns: Vec<TownView>,
    /// The map garrisons a tile of which it explored, in object order (ADV-GAR-006).
    garrisons: Vec<MapGarrisonView>,
}

impl Seen {
    /// What `viewer` is shown of `state`.
    fn of(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Self {
        let towns: Vec<TownId> = (0..=u16::MAX)
            .take(state.adventure.map().towns().len())
            .map(TownId::new)
            .collect();
        Self {
            towns: views_of(state, rules, viewer, &towns),
            garrisons: garrison_views(state, rules, viewer),
        }
    }

    /// The viewer's view of `town`, if it has one.
    fn town(&self, town: TownId) -> Option<&TownView> {
        let at = self.towns.binary_search_by_key(&town, |view| view.town);
        at.ok().map(|at| &self.towns[at])
    }
}

/// A hero the world keeps: its type, its details (`None` for a type the ruleset does not have) and
/// the colour of its owner on the map or in a garrison.
type Known = (HeroTypeId, Option<Arc<HeroDetails>>, Option<u8>);

impl Decision {
    /// The decision in `viewer`'s world (the module's documentation): its own, the objects it
    /// names by index numbered as the world's (`world`'s adventure built from `game`'s), a battle
    /// as its side may know it, a trade as its visited hero's owner sees it; none for another
    /// player's.
    fn world(
        &self,
        (game, world): (&GameState, &AdventureState),
        rules: &GameRuleset,
        viewer: PlayerId,
        seed: u64,
    ) -> Option<Self> {
        let index = |old: usize| renumbered(&game.adventure, world, old);
        match self {
            Self::Battle(battle) => (battle.world(rules.battle(), viewer, seed))
                .map(|battle| Self::Battle(Arc::new(battle))),
            // A trade is both its players' (GAM-TEM-005), the visited hero's owner's too.
            Self::Meeting {
                heroes: [_, visited],
                trade: Some(_),
                ..
            } if (game.adventure.hero(*visited)).is_some_and(|on| on.owner == viewer) => {
                Some(self.clone())
            }
            _ if !self.owned_by(viewer) => None,
            Self::ArmyDialog {
                owner,
                hero,
                group,
                holder: Holder::Mine(mine),
            } => Some(Self::ArmyDialog {
                owner: *owner,
                hero: *hero,
                group: group.clone(),
                holder: Holder::Mine(index(*mine)),
            }),
            Self::HillFort { owner, visit } => {
                let mut visit = *visit;
                visit.index = index(visit.index);
                Some(Self::HillFort {
                    owner: *owner,
                    visit,
                })
            }
            Self::Altar { owner, visit } => {
                let mut visit = *visit;
                visit.index = index(visit.index);
                Some(Self::Altar {
                    owner: *owner,
                    visit,
                })
            }
            Self::Exchange { owner, exchange } => {
                let mut exchange = *exchange;
                let old = super::object_index(exchange.garrison);
                exchange.garrison = u32::try_from(index(old)).unwrap_or(u32::MAX);
                Some(Self::Exchange {
                    owner: *owner,
                    exchange,
                })
            }
            Self::Hire { owner, dialog } => {
                let mut dialog = *dialog;
                if let HireSource::Object { index: at, .. } = &mut dialog.source {
                    *at = index(*at);
                }
                Some(Self::Hire {
                    owner: *owner,
                    dialog,
                })
            }
            Self::Market { owner, visit } => {
                let mut visit = *visit;
                if let MarketPlace::Object { index: at, .. } = &mut visit.place {
                    *at = index(*at);
                }
                Some(Self::Market {
                    owner: *owner,
                    visit,
                })
            }
            other => Some(other.clone()),
        }
    }
}

impl Calendar {
    /// The calendar in the world of `viewer` (human or not, on `day`; the module's documentation)
    /// with the world's `towns`; none for one with no event and the standard conditions.
    fn world(
        &self,
        (viewer, human, day): (PlayerId, bool, u32),
        towns: &h3_towns::Towns,
    ) -> Option<Arc<Self>> {
        let world = Self {
            events: (self.events.iter())
                .filter(|event| event.fires(viewer, human, day))
                .cloned()
                .collect(),
            town_events: (0..=u16::MAX)
                .map(TownId::new)
                .map_while(|town| towns.town_static(town))
                .any(|kept| !kept.events.is_empty()),
            // E09 T92a: the viewer's projection of what the build's turn start told, its
            // adventure events left out (nothing reads them in a world).
            start_events: (self.start_events.iter())
                .filter_map(|event| project(event, Viewer::Player(viewer)))
                .filter(|event| !matches!(event, GameEvent::Adventure(_)))
                .collect(),
            conditions: self.conditions,
        };
        let special = world.conditions != Conditions::default();
        // The world's towns have no events (`h3_towns`' world): the viewer's start events count.
        let events = !world.events.is_empty() || !world.start_events.is_empty();
        (world.town_events || events || special).then(|| Arc::new(world))
    }
}

/// Whether a quick view shows a stack's count as 0 (E12 T33, ADV-INF-008): only Disguise at
/// Advanced or better does, at the view's top level.
fn shows_zero(quick: &HeroQuickView) -> bool {
    (quick.stacks.iter()).any(|stack| stack.count == Some(0))
}

/// The army another player's hero keeps in the world, as its quick view `quick` shows it
/// (ADV-INF-007; E12 T32, survey §5.2's row 11): the team's by slot as it stands (GAM-TEM-004),
/// else its stacks packed from slot 0 at their counts at the top level and at the middle count of
/// their words at level 1 (`h3_adventure::MonsterParams::count_middle`, as a map garrison's).
fn quick_army(part: &AdventureRuleset, quick: &HeroQuickView) -> Vec<ArmyStack> {
    if let Some(army) = &quick.army {
        return army.clone();
    }
    let words = part.params().monsters();
    (quick.stacks.iter().zip(0..))
        .map(|(stack, slot)| ArmyStack {
            slot,
            creature: stack.creature,
            count: stack.count.unwrap_or_else(|| {
                let word = stack.count_word.unwrap_or_default();
                words.map_or(1, |words| words.count_middle(word))
            }),
        })
        .collect()
}

/// The index of the object of `named` (its type and anchor) in `adventure`, the static map's or
/// one added in play; none.
fn index_of(adventure: &AdventureState, named: (Option<ObjectTypeId>, Pos)) -> Option<usize> {
    (0..)
        .map_while(|at| adventure.object(at).map(|object| (at, object)))
        .find(|(_, object)| (object.object_type, object.anchor) == named)
        .map(|(at, _)| at)
}

/// The world's index of `game`'s object `old` (by its type and anchor: an object the decision
/// names is one its viewer sees, so the world keeps it); `usize::MAX` for none.
fn renumbered(game: &AdventureState, world: &AdventureState, old: usize) -> usize {
    let named = game
        .object(old)
        .map(|object| (object.object_type, object.anchor));
    named
        .and_then(|named| index_of(world, named))
        .unwrap_or(usize::MAX)
}

/// The hero the victory's goal names (5: defeat a hero), if any.
const fn goal_hero(victory: Victory) -> Option<HeroId> {
    match victory {
        Victory::Special {
            goal: Goal::Hero(hero),
            ..
        } => hero,
        _ => None,
    }
}

/// The hero the loss names (1: lose a hero), if any.
const fn loss_hero(loss: Loss) -> Option<HeroId> {
    match loss {
        Loss::Hero(hero) => hero,
        _ => None,
    }
}

/// A hero of `hero_type` in a world when nothing more is shown of it (survey §5.2 rows 11, 28; the
/// design's plain guess): its type's starting record, GAM-HER-001's defaults without a draw (level
/// 1, the lowest default experience, the class's primaries, the type's skills and spells, the
/// spell book its type starts with and the Catapult every record wears, its maximum spell
/// points); none for a type the ruleset does not have.
pub(crate) fn guessed(core: &Ruleset, hero_type: HeroTypeId) -> Option<HeroDetails> {
    core.hero_type(hero_type).map(|ty| {
        // The draw is the experience's alone, set below.
        let mut draws = Rng::for_stream(0, StreamId::SETUP);
        let setup = HeroDetailsSetup::default();
        let mut details = hero_details(core, &setup, (hero_type, ty), &[], &mut draws);
        details.experience = DEFAULT_EXPERIENCE.0;
        details
    })
}

/// A tavern hero of the viewer's as its tavern view shows it (row 39; the module's documentation):
/// its type's starting record with the view's level, experience, primaries, spell points, skills
/// and artifacts, each backpack place the view does not show the last shown one again, no
/// learned spells.
fn tavern_details(core: &Ruleset, view: &TavernHeroView) -> Option<HeroDetails> {
    guessed(core, view.hero.hero_type).map(|mut details| {
        let hero = &view.hero;
        (details.level, details.experience) = (hero.level, hero.experience);
        (details.primary, details.mana) = (hero.primary, hero.mana);
        details.skills = view.skills.clone();
        details.spells = Vec::new();
        details.worn.iter_mut().for_each(|place| *place = None);
        details.backpack = Vec::new();
        for &(place, item) in &view.artifacts {
            match place {
                ArtifactPlace::Worn(Position(at)) => {
                    (details.worn.get_mut(at))
                        .into_iter()
                        .for_each(|worn| *worn = Some(item));
                }
                ArtifactPlace::Backpack(_) => details.backpack.push(item),
            }
        }
        let hidden = usize::from(hero.carried).saturating_sub(details.backpack.len());
        let last = details.backpack.last().copied();
        details
            .backpack
            .extend(last.into_iter().cycle().take(hidden));
        details
    })
}
