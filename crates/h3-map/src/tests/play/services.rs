//! The town's services in the plans (E09 T60b; the town epic's design note §117, §118's round 8,
//! decision 231): service towns ([`SERVICE_TOWNS`]) drawn apart from [`plan`] ([`services`],
//! [`service_plan`], the town lane's `TRAPS.md`: a draw added to `plan()` shifts every cover
//! test's cases), each of a faction with a custom set standing a Shipyard with water at its spot
//! (TWN-SET-011, TWN-SHY-001), a Skeleton Transformer with a visitor (TWN-TRF-001), a Magic
//! University with a visitor (TWN-UNI-001) or the Artifact Merchants with a visitor carrying
//! artifacts (TWN-MKT-004, -005), so that the plans' games build boats, transform a visitor's
//! stacks, learn at a town's University and sell artifacts there, which the plans of T58b to T59b2
//! met thinly or never. The properties of `play.rs` and `view.rs` draw [`service_plan`]; the cover
//! test [`the_plans_use_the_towns_services`] counts what the games meet. The oracles are the
//! services' own (T59a to T59b2: the listing's probe, each command's check) and the trades' (T58).

use super::*;
use h3_adventure::{MarketPlace, UniversityPlace};
use h3_game::MarketAnswer;

/// A service town's kind ([`SERVICE_TOWNS`]): its faction's code (modulo the version's factions,
/// as [`add_town`] takes it), its custom set's built bits (`docs/formats/h3m.md`, "Town
/// buildings"), whether it stands a Shipyard (water at its spot, `towns_laid_out`), whether its
/// plan's hero visits it at load (its stacks transformed, its skills learned, its artifacts sold)
/// and whether that hero carries artifacts to sell (its backpack).
#[derive(Debug, Clone, Copy)]
pub(in crate::tests) struct ServiceTown {
    faction: u8,
    built: [u8; 6],
    shipyard: bool,
    visited: bool,
    merchants: bool,
    /// (E09 T71b) The base creature of level 1, by code, where the kind stands the level's
    /// upgraded dwelling: a stack of it in the garrison's first slot and the visitor's last, so
    /// that the town upgrades both armies (TWN-UPG-001).
    upgrade: Option<u16>,
}

/// The service towns (E09 T60b): each with the Town Hall and the Fort (bits 0 and 3). A Castle
/// and a Fortress with a Shipyard (16); a Necropolis with a Shipyard, the Cursed Temple (22) and
/// the Skeleton Transformer (20) it requires, visited; a Conflux with the Marketplace (8), the
/// Artifact Merchants (10), Mage Guild level 1 (11), a Shipyard and the Magic University (18) it
/// requires, visited by a hero carrying artifacts (an RoE map's is a Castle, its bit 18 the
/// Lighthouse); a Tower and a Dungeon with the Marketplace and the Artifact Merchants, visited by
/// such a hero.
///
/// (E09 T71b) Then the buildings for heroes ([`TRADE_KINDS`] on; increment 7, the town epic's
/// design note §136), each visited, with the Town Hall, the Fort and the level-1 dwelling (22)
/// and its upgrade (23), a stack of the level's base creature in its garrison and its visitor's
/// army ([`ServiceTown::upgrade`]): a Castle with the Blacksmith (7, the Ballista), a Shipyard,
/// the Lighthouse (18) and the Stables (20); a Rampart with the Mystic Pond (18) and the Treasury
/// (20); a Tower with the Blacksmith (the Ammo Cart), Mage Guild 1, the Wall of Knowledge (19) and
/// the Lookout Tower (20); an Inferno with Mage Guild 1 and the Order of Fire (20); a Necropolis
/// with Mage Guild 1, the Cover of Darkness (18) and the Necromancy Amplifier (19); a Dungeon with
/// the Blacksmith (the Ballista) and the Academy of Battle Scholars (20); a Stronghold with the
/// Hall of Valhalla (21); a Fortress with the Tavern (6, which its upgraded dwelling requires) and
/// the Cage of Warlords (18). The other requirements are left out (a map's custom set may hold a
/// building without them).
///
/// (E09 T84) Then travel's and the Grail's ([`HERO_KINDS`] on; increment 8, the town epic's design
/// note §156), which [`travel::travelled`] lays out, never [`services`]: an Inferno
/// with the Town Hall, the Fort and the Castle Gate (19; TWN-CGT-001), and a Castle and a Rampart
/// with the Town Hall and the Fort, whose halls offer the Colossus and the Spirit Guardian (17) to
/// a visitor carrying the Grail (TWN-GRB-001, -002).
pub(in crate::tests) const SERVICE_TOWNS: [ServiceTown; 17] = [
    ServiceTown {
        faction: 0,
        built: [0b1001, 0, 0b1, 0, 0, 0],
        shipyard: true,
        visited: false,
        merchants: false,
        upgrade: None,
    },
    ServiceTown {
        faction: 7,
        built: [0b1001, 0, 0b1, 0, 0, 0],
        shipyard: true,
        visited: false,
        merchants: false,
        upgrade: None,
    },
    ServiceTown {
        faction: 4,
        built: [0b1001, 0, 0b0101_0001, 0, 0, 0],
        shipyard: true,
        visited: true,
        merchants: false,
        upgrade: None,
    },
    ServiceTown {
        faction: 8,
        built: [0b1001, 0b1101, 0b101, 0, 0, 0],
        shipyard: true,
        visited: true,
        merchants: true,
        upgrade: None,
    },
    ServiceTown {
        faction: 2,
        built: [0b1001, 0b101, 0, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: true,
        upgrade: None,
    },
    ServiceTown {
        faction: 5,
        built: [0b1001, 0b101, 0, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: true,
        upgrade: None,
    },
    ServiceTown {
        faction: 0,
        built: [0b1000_1001, 0, 0b1101_0101, 0, 0, 0],
        shipyard: true,
        visited: true,
        merchants: false,
        upgrade: Some(0),
    },
    ServiceTown {
        faction: 1,
        built: [0b1001, 0, 0b1101_0100, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(14),
    },
    ServiceTown {
        faction: 2,
        built: [0b1000_1001, 0b1000, 0b1101_1000, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(28),
    },
    ServiceTown {
        faction: 3,
        built: [0b1001, 0b1000, 0b1101_0000, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(42),
    },
    ServiceTown {
        faction: 4,
        built: [0b1001, 0b1000, 0b1100_1100, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(56),
    },
    ServiceTown {
        faction: 5,
        built: [0b1000_1001, 0, 0b1101_0000, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(70),
    },
    ServiceTown {
        faction: 6,
        built: [0b1001, 0, 0b1110_0000, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(84),
    },
    ServiceTown {
        faction: 7,
        built: [0b0100_1001, 0, 0b1100_0100, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: Some(98),
    },
    ServiceTown {
        faction: 3,
        built: [0b1001, 0, 0b1000, 0, 0, 0],
        shipyard: false,
        visited: false,
        merchants: false,
        upgrade: None,
    },
    ServiceTown {
        faction: 0,
        built: [0b1001, 0, 0, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: None,
    },
    ServiceTown {
        faction: 1,
        built: [0b1001, 0, 0, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: false,
        upgrade: None,
    },
];

/// The service towns of the trades and services (E09 T60b), the first of [`SERVICE_TOWNS`]; the
/// buildings for heroes' follow (E09 T71b).
const TRADE_KINDS: usize = 6;
/// The end of the buildings for heroes' kinds in [`SERVICE_TOWNS`] (E09 T71b), the first of travel's
/// (E09 T84): [`hero_town`] draws below it, so that its cover test keeps its draws.
const HERO_KINDS: usize = 14;
/// Travel's gated Inferno in [`SERVICE_TOWNS`] (E09 T84).
pub(in crate::tests) const GATED_INFERNO: usize = HERO_KINDS;
/// Travel's Castle and Rampart whose halls offer the Grail's building (E09 T84).
pub(in crate::tests) const GRAIL_TOWNS: [usize; 2] = [HERO_KINDS + 1, HERO_KINDS + 2];

/// The custom set of the service town `kind` ([`SERVICE_TOWNS`]), nothing forbidden.
pub(in crate::tests) fn buildings(kind: usize) -> Buildings {
    Buildings::Custom {
        built: SERVICE_TOWNS[kind].built,
        forbidden: [0; 6],
    }
}

/// A plan's town of the service town `kind` (E09 T84: travel's, [`GATED_INFERNO`] and
/// [`GRAIL_TOWNS`]): of its faction and custom set, its entrance at `at` (as [`TownPlan::at`]),
/// owned by `owner` (a playing colour by its index; a visited town is its visitor's owner's), its
/// garrison the editor's, no event.
pub(in crate::tests) fn town_of(
    kind: usize,
    at: ((u8, u8), u8),
    owner: Option<u8>,
    visited: bool,
) -> TownPlan {
    TownPlan {
        at,
        faction: Some(SERVICE_TOWNS[kind].faction),
        owner,
        alignment: None,
        garrison: None,
        buildings: 0,
        tight: false,
        visited,
        events: Vec::new(),
        service: Some(kind),
    }
}

/// Whether the service town `kind` stands a Shipyard ([`SERVICE_TOWNS`]).
pub(in crate::tests) fn shipyard(kind: usize) -> bool {
    SERVICE_TOWNS[kind].shipyard
}

/// A town's boat offsets from its entrance (TWN-SET-011), the packs' (every town's type has the
/// original's two: one column left, then right, two rows below).
pub(in crate::tests) fn boat_offsets() -> &'static [(i8, i8)] {
    let types = FAITHFUL.adventure().object_types();
    types
        .iter()
        .find_map(|t| match &t.kind {
            ObjectKind::Town { boat_offsets } => Some(boat_offsets.as_slice()),
            _ => None,
        })
        .unwrap()
}

/// A service town as drawn ([`services`]): a plan's town ([`town`]), its kind
/// ([`SERVICE_TOWNS`]), and the artifacts its visitor carries when its kind's does (as the
/// trades' backpacks: codes 7 to 40, one to four); (E09 T71b) the first of them, 7 to 40, the
/// count of the stacks a hero town's upgrade meets ([`ServiceTown::upgrade`]).
type Drawn = (TownPlan, usize, Vec<u16>);

/// A service town of the trades and services ([`Drawn`]; [`TRADE_KINDS`]).
fn service_town() -> impl Strategy<Value = Drawn> {
    (town(), 0..TRADE_KINDS, vec(7u16..=40, 1..=4))
}

/// A service town of the buildings for heroes ([`Drawn`]; E09 T71b).
fn hero_town() -> impl Strategy<Value = Drawn> {
    (town(), TRADE_KINDS..HERO_KINDS, vec(7u16..=40, 1..=4))
}

/// A plan's service towns (E09 T60b): none in one plan of two, else one or two, (E09 T71b) each
/// of the trades' kinds or the buildings for heroes' in one draw of two.
fn services() -> impl Strategy<Value = Vec<Drawn>> {
    let any = prop_oneof![service_town(), hero_town()];
    prop_oneof![1 => Just(Vec::new()), 1 => vec(any, 1..=2)]
}

/// `plan` with the service towns `drawn` appended to its towns (laid out after them): each of its
/// kind's faction and custom set, visited at load where its kind is (by the hero its draw names,
/// taken modulo the plan's heroes so that the layout's hero is that one but where two heroes
/// share a tile), the artifacts added to that hero's backpack where its kind's visitor carries
/// some (a hero with a backpack wears nothing but its Spell Book, `lay_out`); (E09 T71b) a stack
/// of the kind's upgraded level's base creature in the garrison's first slot and the visitor's
/// last ([`ServiceTown::upgrade`]; a visitor of the type's starting army then has that stack
/// alone).
fn served(mut plan: Plan, drawn: Vec<Drawn>) -> Plan {
    for (mut town, kind, artifacts) in drawn {
        let service = SERVICE_TOWNS[kind];
        town.faction = Some(service.faction);
        town.service = Some(kind);
        town.visited |= service.visited;
        let stack = service
            .upgrade
            .map(|code| (code, artifacts.first().copied().unwrap_or(1)));
        if let Some(stack) = stack {
            let mut slots = town.garrison.take().unwrap_or_else(|| vec![None; 7]);
            slots[0] = Some(stack);
            town.garrison = Some(slots);
        }
        if town.visited {
            let hero = usize::from(town.at.1) % plan.heroes.len();
            town.at.1 = u8::try_from(hero).unwrap();
            if let Some(stack) = stack {
                let army = plan.heroes[hero].1.get_or_insert_with(|| vec![None; 7]);
                army[6] = Some(stack);
            }
            if service.merchants {
                if plan.backpacks.len() <= hero {
                    plan.backpacks.resize(hero + 1, Vec::new());
                }
                plan.backpacks[hero].extend(artifacts);
            }
        }
        plan.towns.push(town);
    }
    plan
}

/// [`spell_plan`]'s plans with service towns (E09 T60b; [`services`], [`served`]) and (E09 T84)
/// travel's and the Grail's ([`travel::travel`], drawn after them: [`travel::travelled`]). The
/// properties of `play.rs` and `view.rs` draw these; the cover tests [`plan`]'s (the trades'
/// precedent).
pub(in crate::tests) fn service_plan() -> impl Strategy<Value = Plan> {
    // Boxed: the hygiene property's arguments' value tree, one layer deeper, overflowed a debug
    // test thread's stack (2 MiB) inline; (E09 T84) travel's boxed beside it.
    (spell_plan().boxed(), services(), travel::travel().boxed())
        .prop_map(|(plan, drawn, travel)| travel::travelled(served(plan, drawn), travel))
}

/// What the plans' games did at the towns' services (E09 T60b): the towns laid out, the boats
/// built at a town's Shipyard (TWN-SHY-001), the Universities opened at a town and the skills
/// bought there (TWN-UNI-001), the transformations of a visitor's stack and of the upper bar's
/// (TWN-TRF-001), the market windows opened at a town and the artifacts sold there (TWN-MKT-005).
#[derive(Debug, Default)]
struct Served {
    towns: usize,
    boats: usize,
    universities: usize,
    learned: usize,
    visitors: usize,
    garrisons: usize,
    windows: usize,
    sold: usize,
}

impl Served {
    /// Counts what the accepted `command` of `player` did, from `before`.
    fn count(&mut self, before: &GameState, player: PlayerId, command: &GameCommand) {
        match command {
            GameCommand::Town(TownCommand::BuildBoat { .. }) => self.boats += 1,
            GameCommand::Town(TownCommand::University { .. }) => self.universities += 1,
            GameCommand::Town(TownCommand::Transform { army, .. }) => match army {
                h3_towns::TownArmy::Visitor => self.visitors += 1,
                h3_towns::TownArmy::Garrison => self.garrisons += 1,
            },
            GameCommand::Town(TownCommand::Market { .. }) => self.windows += 1,
            GameCommand::Answer(Answer::University(UniversityAnswer::Buy(_))) => {
                let place = before.university(player).map(|u| u.place);
                self.learned += usize::from(matches!(place, Some(UniversityPlace::Town(_))));
            }
            GameCommand::Answer(Answer::Market(MarketAnswer::SellArtifact { .. })) => {
                let place = before.market(player).map(|m| m.place);
                self.sold += usize::from(matches!(place, Some(MarketPlace::Town(_))));
            }
            _ => {}
        }
    }
}

/// Whether `command` is one of the towns' services or their market window (E09 T60b).
fn serves(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Town(
            TownCommand::BuildBoat { .. }
                | TownCommand::University { .. }
                | TownCommand::Transform { .. }
                | TownCommand::Market { .. }
        )
    )
}

/// Whether `player` has a University or a market's window open (E09 T60b).
fn settling(state: &GameState, player: PlayerId) -> bool {
    state.university(player).is_some() || state.market(player).is_some()
}

/// The plans use the towns' services (E09 T60b; the town epic's design note §117, exit criteria
/// 4, 6 to 9): over a fixed set of cases (proptest's deterministic runner), [`plan`]'s plans with
/// two to four service towns ([`served`]) in place of their towns and of the objects they lay out
/// around the heroes, and runs of [`Step::Town`] with ends of turn and other
/// steps among them build boats at the towns' Shipyards, open the towns' Universities and learn
/// there, transform a visitor's stacks and the upper bar's, and sell artifacts at the towns'
/// windows, with the oracles the services meet ([`check_invariants`] at every step,
/// [`check_legal`]'s probe of every town command on every fourth step and wherever a service is
/// listed or a window open, and after every accepted command [`check_decisions`],
/// [`check_isolation`], [`check_conservation`], [`check_towns`] and the trades' answers), so that
/// the properties' checks see each.
// covers: TWN-SET-011, TWN-SHY-001, TWN-UNI-001, TWN-TRF-001, TWN-MKT-002, TWN-MKT-005
#[test]
fn the_plans_use_the_towns_services() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // The plans lay out objects around the heroes (blockers, garrisons, teleporters, bonuses,
    // banks), where a visited town's tiles lie: without them, and without the plan's own towns,
    // about two service towns of five are laid out (one of eleven with them).
    let plan = (plan(), vec(service_town(), 2..=4)).prop_map(|(mut plan, drawn)| {
        plan.towns.clear();
        plan.blockers.clear();
        plan.garrisons.clear();
        plan.teleporters.clear();
        plan.bonuses.clear();
        plan.banks.clear();
        served(plan, drawn)
    });
    let steps = vec(
        prop_oneof![
            12 => any::<u16>().prop_map(Step::Town),
            1 => any::<u16>().prop_map(Step::Legal),
            1 => Just(Step::EndTurn),
        ],
        0..200,
    );
    let strategy = (plan, any::<bool>(), any::<u64>(), steps);
    let mut served = Served::default();
    for _ in 0..256 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        served.towns += state.towns().len();
        for (i, step) in steps.iter().enumerate() {
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            let player = acting(&state);
            // The listing's oracle probes every town command (`check_town_builds`): on every
            // fourth step, and wherever a service is listed or a window is open.
            if i % 4 == 0 || legal.iter().any(serves) || settling(&state, player) {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            let after = (&before, &state);
            if result.is_ok() {
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                check_towns(rules, after, &command, &events).unwrap();
                trades::check_trades(rules, after, (player, &command), &events).unwrap();
                served.count(&before, player, &command);
            } else {
                assert_eq!(state, before);
            }
        }
    }
    let s = &served;
    eprintln!("{s:?}");
    assert!(s.towns > 0 && s.boats > 0, "{s:?}");
    assert!(s.universities > 0 && s.learned > 0, "{s:?}");
    assert!(s.visitors > 0 && s.garrisons > 0, "{s:?}");
    assert!(s.windows > 0 && s.sold > 0, "{s:?}");
}

/// What the plans' games did at the buildings for heroes (E09 T71b; the town epic's design note
/// §136): the hero towns laid out, the marks of the buildings visited once taken (each a gain,
/// TWN-ONC-001), the Ponds' draws (TWN-PND-001), the tiles hidden by the Covers as told to the
/// teams (`TilesHidden`, TWN-COV-001), the upgrades of a visitor's stack and of the upper bar's
/// (TWN-UPG-001) and the war machines bought at a town (TWN-SMT-001, T61's note).
#[derive(Debug, Default)]
struct Visited {
    towns: usize,
    gains: usize,
    ponds: usize,
    hides: usize,
    visitors: usize,
    garrisons: usize,
    machines: usize,
}

impl Visited {
    /// Counts what the accepted `command` did, from `before` to `after` with its `events`.
    fn count(
        &mut self,
        rules: &GameRuleset,
        (before, after): (&GameState, &GameState),
        command: &GameCommand,
        events: &[GameEvent],
    ) {
        match command {
            GameCommand::Town(TownCommand::Upgrade { army, .. }) => match army {
                h3_towns::TownArmy::Visitor => self.visitors += 1,
                h3_towns::TownArmy::Garrison => self.garrisons += 1,
            },
            GameCommand::Town(TownCommand::BuyWarMachine { .. }) => self.machines += 1,
            _ => {}
        }
        let was = marks(rules, before);
        self.gains += (marks(rules, after).iter())
            .filter(|mark| !was.contains(mark))
            .count();
        self.ponds += (0..after.towns().len())
            .map(town_id)
            .filter(|&t| {
                let pond = |state: &GameState| state.towns().get(t).and_then(|town| town.pond());
                pond(after).is_some() && pond(after) != pond(before)
            })
            .count();
        self.hides += (events.iter())
            .filter_map(|e| match e {
                GameEvent::Adventure(AdventureEvent {
                    kind: AdventureEventKind::TilesHidden { count },
                    ..
                }) => usize::try_from(*count).ok(),
                _ => None,
            })
            .sum::<usize>();
    }
}

/// The marks of the buildings visited once in `state` (TWN-ONC-001): each town standing one, with
/// each hero on the map or in a garrison holding its mark.
fn marks(rules: &GameRuleset, state: &GameState) -> Vec<(TownId, HeroId)> {
    let adventure = state.adventure();
    let heroes: Vec<HeroId> = (adventure.heroes().iter().map(|hero| hero.id))
        .chain(adventure.town_heroes().iter().map(|(_, hero)| hero.id))
        .collect();
    (0..state.towns().len())
        .map(town_id)
        .filter(|&t| {
            (state.towns().get(t))
                .is_some_and(|town| h3_towns::building_visit(town, rules.towns()).once.is_some())
        })
        .flat_map(|t| heroes.iter().map(move |&hero| (t, hero)))
        .filter(|&(t, hero)| adventure.holds_town_mark(t, hero))
        .collect()
}

/// Whether `command` is one the buildings for heroes' towns serve (E09 T71b): an upgrade, a war
/// machine, an opening (the visit's gains).
fn visits(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Town(
            TownCommand::Upgrade { .. }
                | TownCommand::BuyWarMachine { .. }
                | TownCommand::Open { .. }
        )
    )
}

/// The plans use the buildings for heroes (E09 T71b; the town epic's design note §136, exit
/// criteria 2, 5, 7, 9): over a fixed set of cases (proptest's deterministic runner), [`plan`]'s
/// plans with two to four hero towns ([`SERVICE_TOWNS`] from [`TRADE_KINDS`], [`served`]) in
/// place of their towns and of the objects they lay out around the heroes, and runs of
/// [`Step::Town`] with ends of turn (more than the services' test's, so that games reach a
/// week's second start, the Ponds' first draw) and other steps among them take the gains of the
/// buildings visited once, draw the Ponds, hide the Covers' discs from the other teams, upgrade a
/// visitor's stacks and the upper bar's and buy war machines at the towns' Blacksmiths, with the
/// oracles they meet ([`check_invariants`] and [`check_progression`] at every step,
/// [`check_legal`]'s probe of every town command on every fourth step and wherever an upgrade, a
/// machine or an opening is listed, and after every accepted command [`check_decisions`],
/// [`check_isolation`], [`check_conservation`] (the income with the Treasury and the Pond),
/// [`check_week`], [`check_towns`] and the trades' answers), so that the properties' checks see
/// each.
// covers: TWN-ONC-001, TWN-PND-001, TWN-COV-001, TWN-UPG-001, TWN-SMT-001
#[test]
fn the_plans_use_the_hero_buildings() {
    use proptest::strategy::ValueTree;
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    // As the services' test: without the layers laid out around the heroes, more of the visited
    // towns are laid out.
    let plan = (plan(), vec(hero_town(), 2..=4)).prop_map(|(mut plan, drawn)| {
        plan.towns.clear();
        plan.blockers.clear();
        plan.garrisons.clear();
        plan.teleporters.clear();
        plan.bonuses.clear();
        plan.banks.clear();
        served(plan, drawn)
    });
    let steps = vec(
        prop_oneof![
            12 => any::<u16>().prop_map(Step::Town),
            1 => any::<u16>().prop_map(Step::Legal),
            4 => Just(Step::EndTurn),
        ],
        0..300,
    );
    let strategy = (plan, any::<bool>(), any::<u64>(), steps);
    let mut visited = Visited::default();
    for _ in 0..256 {
        let (plan, strict, seed, steps) = strategy.new_tree(&mut runner).unwrap().current();
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let mut state = start(&plan, rules, seed);
        visited.towns += state.towns().len();
        for (i, step) in steps.iter().enumerate() {
            check_progression(rules, &state).unwrap();
            check_invariants(rules, &state).unwrap();
            let legal = options(&state, rules);
            if i % 4 == 0 || legal.iter().any(visits) {
                let reaches = reaches(&state, rules);
                check_legal(&state, rules, &legal, &reaches).unwrap();
            }
            let (actor, command) = resolve(&state, rules, &legal, step);
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            unglance(&mut events);
            let player = player_of(&before, actor);
            let after = (&before, &state);
            if result.is_ok() {
                check_decisions(rules, after, player, &events).unwrap();
                check_isolation(&before, &state, player, &events).unwrap();
                check_conservation(rules, after, &command, &events).unwrap();
                check_week(rules, after, &events).unwrap();
                check_towns(rules, after, &command, &events).unwrap();
                trades::check_trades(rules, after, (player, &command), &events).unwrap();
                visited.count(rules, after, &command, &events);
            } else {
                assert_eq!(state, before);
            }
        }
    }
    let v = &visited;
    eprintln!("{v:?}");
    assert!(v.towns > 0 && v.gains > 0, "{v:?}");
    assert!(v.ponds > 0 && v.hides > 0, "{v:?}");
    assert!(v.visitors > 0 && v.garrisons > 0, "{v:?}");
    assert!(v.machines > 0, "{v:?}");
}
