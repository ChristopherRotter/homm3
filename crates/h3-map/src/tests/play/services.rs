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
}

/// The service towns (E09 T60b): each with the Town Hall and the Fort (bits 0 and 3). A Castle
/// and a Fortress with a Shipyard (16); a Necropolis with a Shipyard, the Cursed Temple (22) and
/// the Skeleton Transformer (20) it requires, visited; a Conflux with the Marketplace (8), the
/// Artifact Merchants (10), Mage Guild level 1 (11), a Shipyard and the Magic University (18) it
/// requires, visited by a hero carrying artifacts (an RoE map's is a Castle, its bit 18 the
/// Lighthouse); a Tower and a Dungeon with the Marketplace and the Artifact Merchants, visited by
/// such a hero.
pub(in crate::tests) const SERVICE_TOWNS: [ServiceTown; 6] = [
    ServiceTown {
        faction: 0,
        built: [0b1001, 0, 0b1, 0, 0, 0],
        shipyard: true,
        visited: false,
        merchants: false,
    },
    ServiceTown {
        faction: 7,
        built: [0b1001, 0, 0b1, 0, 0, 0],
        shipyard: true,
        visited: false,
        merchants: false,
    },
    ServiceTown {
        faction: 4,
        built: [0b1001, 0, 0b0101_0001, 0, 0, 0],
        shipyard: true,
        visited: true,
        merchants: false,
    },
    ServiceTown {
        faction: 8,
        built: [0b1001, 0b1101, 0b101, 0, 0, 0],
        shipyard: true,
        visited: true,
        merchants: true,
    },
    ServiceTown {
        faction: 2,
        built: [0b1001, 0b101, 0, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: true,
    },
    ServiceTown {
        faction: 5,
        built: [0b1001, 0b101, 0, 0, 0, 0],
        shipyard: false,
        visited: true,
        merchants: true,
    },
];

/// The custom set of the service town `kind` ([`SERVICE_TOWNS`]), nothing forbidden.
pub(in crate::tests) fn buildings(kind: usize) -> Buildings {
    Buildings::Custom {
        built: SERVICE_TOWNS[kind].built,
        forbidden: [0; 6],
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
/// trades' backpacks: codes 7 to 40, one to four).
type Drawn = (TownPlan, usize, Vec<u16>);

/// A service town ([`Drawn`]).
fn service_town() -> impl Strategy<Value = Drawn> {
    (town(), 0..SERVICE_TOWNS.len(), vec(7u16..=40, 1..=4))
}

/// A plan's service towns (E09 T60b): none in one plan of two, else one or two.
fn services() -> impl Strategy<Value = Vec<Drawn>> {
    prop_oneof![1 => Just(Vec::new()), 1 => vec(service_town(), 1..=2)]
}

/// `plan` with the service towns `drawn` appended to its towns (laid out after them): each of its
/// kind's faction and custom set, visited at load where its kind is (by the hero its draw names,
/// taken modulo the plan's heroes so that the layout's hero is that one but where two heroes
/// share a tile), the artifacts added to that hero's backpack where its kind's visitor carries
/// some (a hero with a backpack wears nothing but its Spell Book, `lay_out`).
fn served(mut plan: Plan, drawn: Vec<Drawn>) -> Plan {
    for (mut town, kind, artifacts) in drawn {
        let service = SERVICE_TOWNS[kind];
        town.faction = Some(service.faction);
        town.service = Some(kind);
        town.visited |= service.visited;
        if town.visited {
            let hero = usize::from(town.at.1) % plan.heroes.len();
            town.at.1 = u8::try_from(hero).unwrap();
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

/// [`spell_plan`]'s plans with service towns (E09 T60b; [`services`], [`served`]). The properties
/// of `play.rs` and `view.rs` draw these; the cover tests [`plan`]'s (the trades' precedent).
pub(in crate::tests) fn service_plan() -> impl Strategy<Value = Plan> {
    // Boxed: the hygiene property's arguments' value tree, one layer deeper, overflowed a debug
    // test thread's stack (2 MiB) inline.
    (spell_plan().boxed(), services()).prop_map(|(plan, drawn)| served(plan, drawn))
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
