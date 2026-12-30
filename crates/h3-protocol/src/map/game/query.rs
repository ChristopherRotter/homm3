//! The whole game's queries on the wire (E16 M5 T11): a seat's question answered by the engine's
//! own queries for the seat's player ([`answer`]), a hero's reachable tiles packed as a path tree
//! ([`moves`]). What leaves is the player's by construction: the engine answers a player's
//! question about its own heroes, towns and battle side only, and since v74 the Thieves' Guild
//! its Taverns open (every player's places and parts, as the original's window shows them), since
//! v149 the tavern's rumour they tell, since v161 what its screens show with an artifact held.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::Reach;
use h3_content::SpellId;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{Actor, GameRuleset, GameState};
use h3_heroes::{ArtifactPlace, Position};

use super::command::{army_to_wire, artifact_place, held_step_to_engine, place_to_engine};
use super::ways::ways;
use super::{
    ally_hero, amounts, artifact_sales, hero_details, hero_facts, pos, stock_entries, thieves_guild,
};
use crate::map::{castable, query as battle_query};
use crate::wire::game::{
    Amount, ArtifactAt, BegunPlayer, BookSpell, FactsTold, FirstHero, GameAnswer, GameQuery,
    GlanceAnswer, GuardKind, Held, HeldDetails, HeldLift, HeldRefusal, LeaderStatistic, Merchants,
    MonsterGlance, Moves, NamedMonster, NamedTown, PUZZLE_COVERED, PUZZLE_OUTSIDE, PUZZLE_TERRAIN,
    Pos, Puzzle, PuzzlePictures, Route, Rumour, Scenario, SpellTargets, TileGlance, TownOffer,
    TownScreen, TradeHeld, UpgradeOffer,
};
use crate::wire::{Query, WireU64};

/// The answer to `player`'s `query` now: its hero's moves (`h3_game::legal_moves`), its town's
/// hall (`h3_game::GameState::town_offer`), its battle's targets for the side it owns there (the
/// battle's [`crate::map::query`]; none without a battle of its own; since v163 its battle turn's
/// whole, [`battle_targets`]), its Thieves' Guild
/// (`h3_game::thieves_guild`, v74), its hero's route (`h3_game::legal_route`, v111) or all of them
/// (`h3_game::legal_ways`, v172), its puzzle
/// map (`h3_game::puzzle`, v125), its hero's book (`h3_game::GameState::book_spells`, v135), its
/// town's screen (`h3_game::town_screen`, v139), a monster by its hero's Visions
/// (`h3_game::monster_glance`, v144), its hero's targets for a spell
/// (`h3_game::legal_cast_targets` and `h3_game::cast_target_refusal`, v145), the tavern's rumour
/// (`h3_game::rumour`, v149), an artifact held off its hero (`h3_game::held_artifact`, v161), the
/// map's biography of its hero (`h3_game::biography`, v171), what a tile tells beside the view
/// (`h3_game::tile_glance`, v171).
pub fn answer(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    query: GameQuery,
) -> GameAnswer {
    match query {
        GameQuery::Moves { hero } => GameAnswer::Moves {
            hero,
            moves: h3_game::legal_moves(state, rules, Actor::Player(player), HeroId::new(hero))
                .map(|reach| moves(&reach, state, rules)),
        },
        GameQuery::TownOffer { town } => GameAnswer::TownOffer {
            town,
            offer: state
                .town_offer(rules, player, TownId::new(town))
                .map(town_offer),
        },
        GameQuery::Battle { query } => GameAnswer::Battle {
            targets: state
                .battle(player)
                .and_then(|battle| battle.side_of(player).map(|side| (battle, side)))
                .map(|(battle, side)| battle_query(battle.state(), rules.battle(), side, query))
                .unwrap_or_default(),
        },
        GameQuery::BattleTargets => battle_targets(state, rules, player),
        // rule: GAM-RUM-005
        GameQuery::Rumour => GameAnswer::Rumour {
            rumour: h3_game::rumour(state, rules, player).map(rumour),
        },
        // rule: TWN-TAV-007
        GameQuery::ThievesGuild => GameAnswer::ThievesGuild {
            guild: h3_game::thieves_guild(state, rules, player).map(|view| thieves_guild(&view)),
        },
        // rule: ADV-MOV-012
        GameQuery::Route { hero, to } => {
            let Pos { x, y, level } = to;
            let asked = (HeroId::new(hero), h3_adventure::Pos::new(x, y, level));
            GameAnswer::Route {
                hero,
                to,
                route: h3_game::legal_route(state, rules, Actor::Player(player), asked)
                    .map(|route| route_of(&route)),
            }
        }
        // rule: ADV-MOV-012
        GameQuery::Ways { hero } => GameAnswer::Ways {
            hero,
            ways: h3_game::legal_ways(state, rules, Actor::Player(player), HeroId::new(hero))
                .map(|found| ways(&found)),
        },
        // rule: TWN-PUZ-001, TWN-PUZ-002, TWN-VEW-007
        GameQuery::Puzzle => GameAnswer::Puzzle {
            puzzle: h3_game::puzzle(state, rules, player).map(|view| puzzle(&view)),
        },
        // rule: GAM-SCN-001
        GameQuery::Scenario => GameAnswer::Scenario {
            scenario: (state.colour(player))
                .map(|_| Box::new(scenario(&h3_game::scenario(state, rules)))),
        },
        // rule: GAM-SPL-002
        GameQuery::Book { hero, moved } => {
            let moved: Vec<_> = (moved.iter())
                .map(|m| {
                    let to = m.to.map(|at| Position(usize::from(at)));
                    (place_to_engine(m.from), to)
                })
                .collect();
            GameAnswer::Book {
                hero,
                spells: h3_game::book_with(state, rules, player, HeroId::new(hero), &moved)
                    .map(|spells| spells.iter().map(book_spell).collect()),
            }
        }
        // rule: GAM-HER-008
        GameQuery::Biography { hero } => GameAnswer::Biography {
            hero,
            text: h3_game::biography(state, player, HeroId::new(hero)).map(String::from),
        },
        // rule: TWN-VEW-008
        GameQuery::TownScreen { town } => GameAnswer::TownScreen {
            town,
            screen: h3_game::town_screen(state, rules, player, TownId::new(town))
                .map(|view| town_screen(&view)),
        },
        // rule: GAM-SPL-001
        GameQuery::CastTargets { hero, spell } => {
            let (actor, asked) = (
                Actor::Player(player),
                (HeroId::new(hero), SpellId::from_raw(spell)),
            );
            GameAnswer::CastTargets {
                hero,
                spell,
                targets: h3_game::legal_cast_targets(state, rules, actor, asked)
                    .into_iter()
                    .map(pos)
                    .collect(),
                refused: h3_game::cast_target_refusal(state, rules, actor, asked)
                    .map(super::cast_reject),
            }
        }
        // rule: ADV-INF-006
        GameQuery::Monster { hero, at } => {
            let Pos { x, y, level } = at;
            let asked = (HeroId::new(hero), h3_adventure::Pos::new(x, y, level));
            GameAnswer::Monster {
                hero,
                at,
                glance: h3_game::monster_glance(state, rules, Actor::Player(player), asked)
                    .map(glance),
            }
        }
        // rule: ADV-INF-009
        GameQuery::Tile { at } => {
            let Pos { x, y, level } = at;
            let asked = h3_adventure::Pos::new(x, y, level);
            GameAnswer::Tile {
                at,
                glance: h3_game::tile_glance(state, rules, Actor::Player(player), asked)
                    .map(|glance| tile_glance(&glance)),
            }
        }
        // rule: GAM-HER-004, HER-ART-001
        GameQuery::Held {
            hero,
            place,
            onto,
            ref steps,
        } => {
            let off = (HeroId::new(hero), place_to_engine(place));
            let steps: Vec<_> = steps
                .iter()
                .map(|&step| held_step_to_engine(step))
                .collect();
            GameAnswer::Held {
                hero,
                place,
                onto,
                held: h3_game::held_artifact(state, rules, player, off, HeroId::new(onto), &steps)
                    .map(|view| held(&view)),
            }
        }
        // rule: GAM-RES-003, GAM-RES-004, TWN-INC-001, TWN-INC-002, GAM-HCP-002
        GameQuery::Income => GameAnswer::Income {
            income: (player.index() < state.players())
                .then(|| income(&state.day_income(rules, player, false))),
        },
    }
}

/// A day's income on the wire ([`GameAnswer::Income`], v171; E24 L10): the engine's amounts by
/// resource, those of 0 left out.
#[must_use]
pub fn income(amounts: &[u32]) -> Vec<Amount> {
    (0..=u16::MAX)
        .zip(amounts)
        .filter(|&(_, &amount)| amount > 0)
        .map(|(resource, &amount)| Amount { resource, amount })
        .collect()
}

/// A held artifact on the wire ([`Held`], v161; E24 M6 T9): the engine's.
#[must_use]
pub fn held(view: &h3_game::HeldArtifact) -> Held {
    Held {
        details: (view.details.iter())
            .map(|(hero, details)| HeldDetails {
                hero: hero.raw(),
                details: hero_details(details),
            })
            .collect(),
        facts: (view.facts.iter())
            .map(|(hero, facts)| FactsTold {
                hero: hero.raw(),
                facts: Some(hero_facts(facts)),
            })
            .collect(),
        takes: (view.takes.iter())
            .filter_map(|at| u16::try_from(at.0).ok())
            .collect(),
        lifts: (view.lifts.iter())
            .filter_map(|lift| {
                u16::try_from(lift.at.0).ok().map(|position| HeldLift {
                    position,
                    to: lift.to.map(|(bag, index)| ArtifactAt {
                        hero: bag.raw(),
                        place: artifact_place(ArtifactPlace::Backpack(index)),
                    }),
                })
            })
            .collect(),
        refusal: view.refusal.map(|refusal| match refusal {
            h3_game::HeldRefusal::Full => HeldRefusal::Full,
            h3_game::HeldRefusal::Large => HeldRefusal::Large,
        }),
        back: artifact_place(view.back),
    }
}

/// A trade's hero without the artifact on its player's cursor on the wire ([`TradeHeld`], v166; E24
/// M6 T9): the engine's.
#[must_use]
pub fn trade_held(view: &h3_game::TradeHeld) -> TradeHeld {
    TradeHeld {
        hero: view.hero.raw(),
        details: hero_details(&view.details),
        facts: view.facts.as_ref().map(hero_facts),
    }
}

/// `player`'s battle turn's targets whole ([`GameAnswer::BattleTargets`], v163; E24 M8 T10,
/// MCL-Q171 (b)): the battle's own queries for each spell `GameTurn` lists castable and for the
/// active stack's own cast; none without a battle of the player's whose side is to act. Bounded: the
/// battle's castable spells, each at most `h3_battle::MAX_CAST_TARGETS`.
#[must_use]
pub fn battle_targets(state: &GameState, rules: &GameRuleset, player: PlayerId) -> GameAnswer {
    let own = state
        .battle(player)
        .and_then(|battle| battle.side_of(player).map(|side| (battle.state(), side)))
        .filter(|(battle, side)| battle.side_to_act() == Some(*side));
    let Some((battle, side)) = own else {
        return GameAnswer::BattleTargets {
            spells: Vec::new(),
            creature: Vec::new(),
        };
    };
    let targets = |query| battle_query(battle, rules.battle(), side, query);
    let spells = castable(battle, rules.battle(), side);
    GameAnswer::BattleTargets {
        spells: (spells.into_iter())
            .map(|spell| SpellTargets {
                spell,
                targets: targets(Query::CastTargets { spell }),
            })
            .collect(),
        creature: targets(Query::CreatureCastTargets {}),
    }
}

/// What Visions shows of a monster on the wire ([`MonsterGlance`], v144; E12 T31): the engine's.
#[must_use]
pub fn glance(glance: h3_game::MonsterGlance) -> MonsterGlance {
    MonsterGlance {
        count: glance.count,
        answer: match glance.answer {
            h3_game::GlanceAnswer::Fight => GlanceAnswer::Fight,
            h3_game::GlanceAnswer::Flee => GlanceAnswer::Flee,
            h3_game::GlanceAnswer::Join => GlanceAnswer::Join,
            h3_game::GlanceAnswer::JoinForGold { price } => GlanceAnswer::JoinForGold { price },
        },
    }
}

/// What a tile tells beside the view on the wire ([`TileGlance`], v171; E24 L3): the engine's.
#[must_use]
pub fn tile_glance(glance: &h3_game::TileGlance) -> TileGlance {
    TileGlance {
        diggable: glance.diggable,
        guards: (glance.guards.iter())
            .map(|kind| GuardKind {
                creature: kind.creature.raw(),
                count_word: kind.count_word,
            })
            .collect(),
        seer: glance.seer,
    }
}

/// A town screen's facts on the wire ([`TownScreen`], v139; E09 T90a): the engine's, its arrays
/// as vectors; since v158 its bars' stacks' upgrades (E24 M7 R6), since v159 its Artifact
/// Merchants (MCL-Q315), since v165 an ally's heroes there (E24 M7 T9).
#[must_use]
pub fn town_screen(view: &h3_game::TownScreenView) -> TownScreen {
    TownScreen {
        ship: view.ship,
        growth: view.growth.as_slice().to_vec(),
        share_bp: view.inputs.share_bp,
        legion: view.inputs.legion.as_slice().to_vec(),
        dwellings: view.inputs.dwellings.as_slice().to_vec(),
        upgrades: view.upgrades.iter().map(upgrade_offer).collect(),
        merchants: view.merchants.as_ref().map(merchants),
        allies: view.allies.iter().map(ally_hero).collect(),
    }
}

/// A town's Artifact Merchants on the wire ([`Merchants`], v159; MCL-Q315 (a)): the engine's, each
/// part as the market window's.
#[must_use]
pub fn merchants(view: &h3_game::MerchantsView) -> Merchants {
    Merchants {
        hero: view.hero.raw(),
        stock: stock_entries(&view.stock),
        artifact_sales: artifact_sales(&view.artifacts),
    }
}

/// An upgrade of a town's bars' stack on the wire ([`UpgradeOffer`], v158; E24 M7 R6): the
/// engine's.
#[must_use]
pub fn upgrade_offer(offer: &h3_game::UpgradeOffer) -> UpgradeOffer {
    UpgradeOffer {
        army: army_to_wire(offer.army),
        slot: offer.slot,
        creature: offer.creature.raw(),
        count: offer.count,
        target: offer.target.raw(),
        price: amounts(&offer.price),
        payable: offer.payable,
    }
}

/// A spell of a hero's book on the wire ([`BookSpell`], v135; E24 M6 T5b): the engine's, by its
/// handle; since v138 (E24 M6 T5c1) with a damage spell's damage.
#[must_use]
pub fn book_spell(spell: &h3_game::BookSpell) -> BookSpell {
    BookSpell {
        spell: spell.spell.raw(),
        mastery: spell.mastery,
        cost: spell.cost,
        damage: spell.damage,
    }
}

/// The tavern's rumour on the wire ([`Rumour`], v149; E24 M6 T6c1a): the engine's, a player by
/// its id, a region by its place in the names' order, a terrain by its handle; a map's own without
/// its text, which the session tells (`session::game::texts`).
#[must_use]
pub fn rumour(rumour: h3_game::Rumour) -> Rumour {
    match rumour {
        h3_game::Rumour::Text { row } => Rumour::Text { row },
        h3_game::Rumour::Map { index } => Rumour::Map { index, text: None },
        h3_game::Rumour::Leader { statistic, player } => Rumour::Leader {
            statistic: match statistic {
                h3_game::LeaderStatistic::Obelisks => LeaderStatistic::Obelisks,
                h3_game::LeaderStatistic::Artifacts => LeaderStatistic::Artifacts,
                h3_game::LeaderStatistic::Army => LeaderStatistic::Army,
                h3_game::LeaderStatistic::Income => LeaderStatistic::Income,
            },
            player: player.raw(),
        },
        h3_game::Rumour::GrailRegion {
            region,
            underground,
        } => Rumour::GrailRegion {
            region: region.index(),
            underground,
        },
        h3_game::Rumour::GrailTerrain { terrain } => Rumour::GrailTerrain {
            terrain: terrain.raw(),
        },
    }
}

/// A player's puzzle on the wire ([`Puzzle`], v125; E09 T81b1): the engine's projection, each
/// tile by its place in the view as a code (decision 284: no place on the map).
pub fn puzzle(view: &h3_game::PuzzleView) -> Puzzle {
    Puzzle {
        obelisks: view.obelisks,
        visited: view.visited,
        faction: view.faction.raw(),
        pieces: WireU64(view.pieces),
        columns: view.columns,
        tiles: view
            .tiles
            .iter()
            .map(|tile| match *tile {
                h3_game::PuzzleTile::Covered => PUZZLE_COVERED,
                h3_game::PuzzleTile::Outside => PUZZLE_OUTSIDE,
                h3_game::PuzzleTile::Terrain(terrain) => {
                    terrain.raw().saturating_add(PUZZLE_TERRAIN)
                }
            })
            .collect(),
        // The session's to add (E09 T81b2): the engine keeps no picture.
        pictures: PuzzlePictures::default(),
    }
}

/// The scenario information's facts on the wire ([`Scenario`], v173; E24 L8b), the map's header the
/// session's to add.
pub fn scenario(view: &h3_game::ScenarioView) -> Scenario {
    let town = |town: &Option<h3_game::NamedTown>| {
        town.as_ref().map(|t| NamedTown {
            town: t.town.raw(),
            name: t.name.clone(),
            listed: t.listed.map(super::listed_name),
            fortified: t.fortified,
        })
    };
    Scenario {
        map: None,
        difficulty: view.difficulty,
        players: (view.players.iter())
            .map(|player| BegunPlayer {
                faction: player.faction.map(|faction| faction.raw()),
                hero: player.hero.map(|(hero, hero_type)| FirstHero {
                    hero: hero.raw(),
                    hero_type: hero_type.raw(),
                }),
            })
            .collect(),
        victory_town: town(&view.victory_town),
        loss_town: town(&view.loss_town),
        victory_hero: view.victory_hero.map(HeroId::raw),
        loss_hero: view.loss_hero.map(HeroId::raw),
        monster: view.monster.map(|monster| NamedMonster {
            creature: monster.creature.raw(),
            direction: monster.direction,
            underground: monster.underground,
        }),
    }
}

/// A hero's route on the wire ([`Route`], v111): each step's direction and day.
fn route_of(route: &h3_adventure::Route) -> Route {
    Route {
        origin: pos(route.origin),
        steps: route.steps.iter().map(|step| step.direction).collect(),
        days: route.steps.iter().map(|step| step.day).collect(),
    }
}

/// A hero's reachable tiles as a path tree ([`Moves`]): each tile's path from `reach`
/// (`Reach::path`, the tiles in `Reach::tiles`' order) entered step by step, a step that some
/// earlier path took shared, a new one a new node; the tile's last node carries its points, and
/// is listed guarded when a monster of `state`'s map guards the tile (v109, E24 M5 T11d:
/// `h3_adventure::AdventureState::guard_of`, ADV-MON-005, by `rules`).
pub fn moves(reach: &Reach, state: &GameState, rules: &GameRuleset) -> Moves {
    let origin = pos(reach.origin());
    let (adventure, part) = (state.adventure(), rules.adventure());
    // The guarded tiles' nodes, ascending (each reachable tile is one node's).
    let mut guarded = BTreeSet::new();
    let mut tree = Tree {
        children: BTreeMap::new(),
        steps: Vec::new(),
        // Node 0's, the hero's tile, dropped below.
        left: vec![0],
    };
    for (tile, points) in reach.tiles() {
        // Every listed tile but the hero's own has a path of at least one step.
        let path = reach.path(tile).unwrap_or_default();
        let (mut node, mut at) = (0, origin);
        for step in path.into_iter().map(pos) {
            node = tree.step(node, direction(at, step));
            at = step;
        }
        // A node the tree made: within `left`.
        tree.left[usize::try_from(node).unwrap_or_default()] = points.saturating_add(1);
        // rule: ADV-MON-005
        if adventure.guard_of(part, tile).is_some() {
            guarded.insert(node);
        }
    }
    let mut left = tree.left;
    left.remove(0);
    Moves {
        origin,
        points: reach.points_left(reach.origin()).unwrap_or_default(),
        steps: tree.steps,
        left,
        guarded: guarded.into_iter().collect(),
        // rule: TWN-VEW-010
        defended: (adventure.heroes().iter())
            .find(|hero| hero.pos == reach.origin())
            .map_or_else(Vec::new, |hero| h3_game::defended(state, hero.owner))
            .into_iter()
            .map(pos)
            .collect(),
    }
}

/// A path tree being built: each node's step (from node 1) and points (from node 0), and its
/// children by direction.
struct Tree {
    children: BTreeMap<(u32, u32), u32>,
    steps: Vec<u32>,
    left: Vec<u32>,
}

impl Tree {
    /// The node one step in `direction` from `node`: an earlier path's, or a new one.
    fn step(&mut self, node: u32, direction: u32) -> u32 {
        let Self {
            children,
            steps,
            left,
        } = self;
        *children.entry((node, direction)).or_insert_with(|| {
            steps.push(node.saturating_mul(8).saturating_add(direction));
            left.push(0);
            u32::try_from(steps.len()).unwrap_or(u32::MAX)
        })
    }
}

/// The direction ([`crate::wire::game::DIRECTIONS`]) of the step from `from` to `to`, a tile
/// next to it: by the signs of the column's and the row's change.
fn direction(from: Pos, to: Pos) -> u32 {
    // By the row's sign, then the column's: north-west, north, north-east; west, none, east;
    // south-west, south, south-east.
    const BY_SIGNS: [u32; 9] = [7, 0, 1, 6, 0, 2, 5, 4, 3];
    let dx = (i32::from(to.x) - i32::from(from.x)).signum();
    let dy = (i32::from(to.y) - i32::from(from.y)).signum();
    let index = usize::try_from((dy + 1) * 3 + dx + 1).unwrap_or(4);
    BY_SIGNS[index]
}

/// A town's hall on the wire.
pub(crate) const fn town_offer(
    h3_game::TownOffer {
        possible,
        buildable,
        payable,
    }: h3_game::TownOffer,
) -> TownOffer {
    TownOffer {
        possible: WireU64(possible.bits()),
        buildable: WireU64(buildable.bits()),
        payable: WireU64(payable.bits()),
    }
}
