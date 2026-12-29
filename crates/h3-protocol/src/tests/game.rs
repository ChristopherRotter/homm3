//! The whole game's wire (E16 M5 T2): the observation maps every field of the engine's,
//! losslessly (a test-only inverse gives the engine's observation back), for a hand-built one
//! with every variant and for every viewer of games played at random on the fixture maps; its
//! parts round-trip.

use std::boxed::Box;
use std::sync::{Arc, LazyLock};
use std::vec;
use std::vec::Vec;

use h3_adventure::{
    AdventureObservation, BoatView, ChoiceKind as EngineChoiceKind, GarrisonHeroView, GuardsView,
    HeroView, Known as EngineKnown, KnownObject, MissionView, MonsterView, ObjectView,
    OfferKind as EngineOfferKind, OwnHeroView, Patrol as EnginePatrol, StaticTile, TileMask,
    TileView,
};
use h3_battle::BattleSide;
use h3_content::Formation as EngineFormation;
use h3_contracts::{ArmyStack as EngineStack, FortLevel, HeroId, PlayerId, TownId};
use h3_game::{
    BuildingId, BuildingSet, DecisionView, GameRuleset, GarrisonStackView, GarrisonView, GoalView,
    GuildSlots, HireView, LevelUpView, LossView, MapGarrisonView, MonthKind, PlayerView,
    SlotState as EngineSlot, TownBuildingsView, TownOwnerView, TownView, VictoryView, Viewer,
    WeekKind,
};
use h3_heroes::PrimarySkill as EnginePrimary;
use h3_kernel::handle::Handle;
use h3_kernel::rng::{Rng, StreamId};
use h3_sim::adventure::AdventureEnv;
use h3_sim::adventure::rollout::choose;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::map::game::{adventure_view, observation, observe};
use crate::wire::WireU64;
use crate::wire::game::*;

pub(super) static RULES: LazyLock<GameRuleset> = LazyLock::new(|| {
    let profile = "base:faithful";
    let (core, part) =
        h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, profile).unwrap();
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ],
        profile,
    )
    .unwrap();
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile).unwrap();
    GameRuleset::new(
        Arc::new(core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(towns),
    )
    .unwrap()
});

pub(super) fn round_trips<T: Serialize + DeserializeOwned + PartialEq + core::fmt::Debug>(
    value: &T,
) {
    let json = serde_json::to_vec(value).unwrap();
    assert_eq!(&serde_json::from_slice::<T>(&json).unwrap(), value);
    let binary = postcard::to_allocvec(value).unwrap();
    assert_eq!(&postcard::from_bytes::<T>(&binary).unwrap(), value);
}

// The inverse: the wire back to the engine's types, field by field (test code, independent of
// the mapping it checks).

fn pos_back(p: Pos) -> h3_adventure::Pos {
    h3_adventure::Pos::new(p.x, p.y, p.level)
}

/// A hire dialog's army back (E09 T27: a town's garrison too).
pub(super) const fn hire_target_back(target: HireTarget) -> h3_adventure::HireTarget {
    match target {
        HireTarget::Hero { hero } => h3_adventure::HireTarget::Hero(HeroId::new(hero)),
        HireTarget::Garrison { town } => h3_adventure::HireTarget::Garrison(TownId::new(town)),
    }
}

/// A hire dialog's source back (E09 T27).
pub(super) fn hire_seen_back(source: HireSeen) -> h3_game::HireSeen {
    use HireSeen as W;
    match source {
        W::Object {
            object_type,
            anchor,
        } => h3_game::HireSeen::Object {
            object_type: Handle::from_raw(object_type),
            anchor: pos_back(anchor),
        },
        W::Town { town, index } => h3_game::HireSeen::Town {
            town: TownId::new(town),
            index,
        },
        W::Portal { town } => h3_game::HireSeen::Portal {
            town: TownId::new(town),
        },
    }
}

fn army_back(stacks: &[ArmyStack]) -> Vec<EngineStack> {
    stacks
        .iter()
        .map(|s| EngineStack {
            slot: s.slot,
            creature: Handle::from_raw(s.creature),
            count: s.count,
        })
        .collect()
}

fn tile_back(t: Tile) -> TileView {
    match t {
        Tile::Hidden {} => TileView::Hidden,
        Tile::Ground {
            terrain,
            road,
            river,
        } => TileView::Ground {
            terrain: Handle::from_raw(terrain),
            road: road.map(Handle::from_raw),
            river: river.map(Handle::from_raw),
        },
        Tile::Seen {
            terrain,
            road,
            river,
            blocked,
            visitable,
            no_native,
            winds,
            hole,
        } => TileView::Seen(StaticTile {
            terrain: Handle::from_raw(terrain),
            road: road.map(Handle::from_raw),
            river: river.map(Handle::from_raw),
            blocked,
            visitable,
            no_native,
            winds,
            hole,
        }),
    }
}

fn inverse(a: &Adventure) -> AdventureObservation {
    AdventureObservation {
        viewer: PlayerId::new(a.viewer),
        width: a.width,
        height: a.height,
        levels: a.levels,
        stride: usize::from(a.stride),
        explored: a.explored.iter().map(|w| w.0).collect(),
        fringe: a.fringe.iter().map(|w| w.0).collect(),
        tiles: (0..a.tiles.len())
            .map(|i| tile_back(*a.tile(i).unwrap()))
            .collect(),
        heroes: a.heroes.iter().map(hero_back).collect(),
        objects: a.objects.iter().map(object_back).collect(),
        bought: a.bought.iter().copied().map(Handle::from_raw).collect(),
        keys: a.keys,
        known: a
            .known
            .iter()
            .map(|k| KnownObject {
                object_type: Handle::from_raw(k.object_type),
                anchor: pos_back(k.anchor),
                known: match &k.known {
                    Known::Spell { spell } => EngineKnown::Spell(spell.map(Handle::from_raw)),
                    Known::Skill { skill } => EngineKnown::Skill(skill.map(Handle::from_raw)),
                    Known::Price { price } => EngineKnown::Price(
                        price
                            .iter()
                            .map(|p| (Handle::from_raw(p.resource), p.amount))
                            .collect(),
                    ),
                    Known::Skills { skills } => {
                        EngineKnown::Skills(skills.iter().copied().map(Handle::from_raw).collect())
                    }
                    Known::Emptied { emptied } => EngineKnown::Emptied(*emptied),
                    Known::Visited => EngineKnown::Visited,
                    Known::Seer { seer } => EngineKnown::Seer(*seer),
                },
            })
            .collect(),
        boats: a.boats.iter().map(boat_back).collect(),
        kinds: a.kinds.iter().copied().map(Handle::from_raw).collect(),
        garrison_heroes: a
            .garrison_heroes
            .iter()
            .map(|g| GarrisonHeroView {
                town: TownId::new(g.town),
                id: HeroId::new(g.id),
                own: own_back(&g.own),
            })
            .collect(),
    }
}

fn hero_back(h: &MapHero) -> HeroView {
    HeroView {
        id: HeroId::new(h.id),
        owner: PlayerId::new(h.owner),
        pos: pos_back(h.pos),
        boat: h.boat,
        facing: h.facing,
        own: h.own.as_ref().map(own_back),
    }
}

fn own_back(o: &OwnMapHero) -> OwnHeroView {
    OwnHeroView {
        army: army_back(&o.army),
        movement: o.movement,
        max_movement: o.max_movement,
        can_move: o.can_move,
        formation: match o.formation {
            Formation::Loose => EngineFormation::Loose,
            Formation::Tight => EngineFormation::Tight,
        },
        tactics: o.tactics,
        marks: o
            .marks
            .iter()
            .map(|m| (Handle::from_raw(m.object_type), pos_back(m.anchor)))
            .collect(),
        bonuses: h3_adventure::HeroBonuses {
            morale: o.bonuses.morale,
            luck: o.bonuses.luck,
            once: o
                .bonuses
                .once
                .iter()
                .map(|b| h3_heroes::VisitBonus {
                    mark: b.mark,
                    morale: b.morale,
                    luck: b.luck,
                })
                .collect(),
        },
        timed: o.timed.iter().copied().map(Handle::from_raw).collect(),
        spells: h3_adventure::DaySpells {
            fly: o.spells.fly,
            water_walk: o.spells.water_walk,
            doors: o.spells.doors,
            visions: o.spells.visions,
            disguise: o.spells.disguise,
        },
        patrol: o.patrol.map(patrol_back),
    }
}

pub(super) fn patrol_back(p: Patrol) -> EnginePatrol {
    EnginePatrol {
        centre: pos_back(p.centre),
        radius: p.radius,
    }
}

fn object_back(o: &Object) -> ObjectView {
    ObjectView {
        object_type: Handle::from_raw(o.object_type),
        anchor: pos_back(o.anchor),
        blocked: TileMask::from_bits(o.blocked.0),
        visitable: TileMask::from_bits(o.visitable.0),
        drawn: TileMask::from_bits(o.drawn.0),
        monster: o.monster.map(|m| MonsterView {
            creature: Handle::from_raw(m.creature),
            count_word: m.count_word,
        }),
        owner: o.owner.map(PlayerId::new),
        production: o
            .production
            .map(|p| (Handle::from_raw(p.resource), p.amount)),
        guards: o.guards.as_ref().map(|g| GuardsView {
            creature: g.creature.map(Handle::from_raw),
            count_word: g.count_word,
            army: g.army.as_deref().map(army_back),
        }),
        visited: o.visited,
        boat_tile: o.boat_tile.map(pos_back),
        artifact: o.artifact.map(Handle::from_raw),
        town: o.town.map(TownId::new),
    }
}

fn boat_back(b: &Boat) -> BoatView {
    BoatView {
        tile: pos_back(b.tile),
        kind: b.kind,
        facing: b.facing,
    }
}

/// The engine's objects in the wire's order (`Object::place`, E16 M5 T5c): the wire leaves out
/// the map's.
/// `garrisons` in the wire's order, their places' (E08 T114b; the engine's is object order).
pub(super) fn in_place_order(garrisons: &mut [MapGarrisonView]) {
    garrisons.sort_by_key(|g| (g.anchor.level, g.anchor.y, g.anchor.x, g.object_type.raw()));
}

pub(super) fn in_tile_order(objects: &mut [ObjectView]) {
    objects.sort_by_key(|o| {
        let a = o.anchor;
        (
            a.level,
            a.y,
            a.x,
            o.object_type.raw(),
            o.blocked.bits(),
            o.visitable.bits(),
            o.drawn.bits(),
        )
    });
}

fn info_back(h: &HeroInfo) -> h3_game::HeroInfo {
    h3_game::HeroInfo {
        id: HeroId::new(h.id),
        hero_type: Handle::from_raw(h.hero_type),
        details: h.details.as_ref().map(|d| Arc::new(details_back(d))),
        quick: h.quick.as_ref().map(quick_back),
        facts: h.facts.as_ref().map(facts_back),
    }
}

/// Another player's hero's quick view back in the engine's types (v146, E12 T32).
fn quick_back(q: &HeroQuickView) -> h3_game::HeroQuickView {
    h3_game::HeroQuickView {
        level: q.level,
        stacks: (q.stacks.iter())
            .map(|s| GarrisonStackView {
                creature: Handle::from_raw(s.creature),
                count_word: s.count_word,
                count: s.count,
            })
            .collect(),
        facts: q.facts.map(|f| h3_game::QuickFacts {
            primary: f.primary,
            mana: f.mana,
            morale: f.morale,
            luck: f.luck,
        }),
        army: q.army.as_deref().map(army_back),
    }
}

/// An own hero's facts back in the engine's types (v108).
fn facts_back(f: &HeroFacts) -> h3_game::HeroFacts {
    h3_game::HeroFacts {
        primary: f.primary,
        morale: f.morale,
        luck: f.luck,
        mana_max: f.mana_max,
        morale_luck: f.morale_luck.iter().map(morale_luck_back).collect(),
        alliance: f.alliance,
        stacks: f
            .stacks
            .iter()
            .map(|s| h3_game::StackFacts {
                slot: s.slot,
                attack: s.attack,
                defense: s.defense,
                damage: s.damage,
                health: s.health,
                speed: s.speed,
                morale: s.morale,
                luck: s.luck,
            })
            .collect(),
    }
}

/// A hero's morale or luck change or cap back in the engine's types.
fn morale_luck_back(m: &crate::wire::MoraleLuck) -> h3_contracts::BattleEffect {
    use crate::wire::{Affects as A, MoraleLuck as M, Source as S};
    use h3_contracts::{BattleEffect as E, EffectSource};
    let affects = |a: &A| match a {
        A::Own => h3_content::Affects::Own,
        A::Enemy => h3_content::Affects::Enemy,
        A::Both => h3_content::Affects::Both,
    };
    let source = |s: &S| match *s {
        S::Skill { skill, level } => EffectSource::Skill {
            skill: Handle::from_raw(skill),
            level,
        },
        S::Artifact { artifact } => EffectSource::Artifact(Handle::from_raw(artifact)),
        S::Specialty => EffectSource::Specialty,
        S::Visit { mark } => EffectSource::Visit { mark },
        S::Building { faction, index } => EffectSource::Building {
            faction: Handle::from_raw(faction),
            index,
        },
        S::Temporary => EffectSource::Temporary,
    };
    match m {
        M::Morale {
            amount,
            affects: a,
            source: s,
        } => E::Morale {
            amount: *amount,
            affects: affects(a),
            source: source(s),
        },
        M::Luck {
            amount,
            affects: a,
            source: s,
        } => E::Luck {
            amount: *amount,
            affects: affects(a),
            source: source(s),
        },
        M::MoraleAtMost {
            value,
            affects: a,
            source: s,
        } => E::MoraleAtMost {
            value: *value,
            affects: affects(a),
            source: source(s),
        },
        M::LuckAtMost {
            value,
            affects: a,
            source: s,
        } => E::LuckAtMost {
            value: *value,
            affects: affects(a),
            source: source(s),
        },
        M::AlignmentGroup { .. } => panic!("an alignment group is no hero's fact"),
    }
}

/// The palette holds each view once, in the order the tiles first use them.
fn check_palette(a: &Adventure) {
    let mut next = 0u32;
    for &i in &a.tiles {
        assert!(i <= next, "index {i} before {next}");
        if i == next {
            next += 1;
        }
    }
    assert_eq!(next as usize, a.palette.len());
    let distinct: std::collections::BTreeSet<_> = a.palette.iter().collect();
    assert_eq!(distinct.len(), a.palette.len());
}

fn stacks(n: u8) -> Vec<EngineStack> {
    (0..n)
        .map(|slot| EngineStack {
            slot,
            creature: Handle::from_raw(10 + u16::from(slot)),
            count: 5 * u32::from(slot) + 1,
        })
        .collect()
}

/// An observation with every variant and every optional part both present and absent.
fn every_part() -> AdventureObservation {
    let p = h3_adventure::Pos::new;
    let seen = |blocked| {
        TileView::Seen(StaticTile {
            terrain: Handle::from_raw(2),
            road: Some(Handle::from_raw(1)),
            river: Some(Handle::from_raw(3)),
            blocked,
            visitable: !blocked,
            no_native: true,
            winds: false,
            hole: true,
        })
    };
    let ground = TileView::Ground {
        terrain: Handle::from_raw(7),
        road: Some(Handle::from_raw(0)),
        river: None,
    };
    let object = |town: bool| ObjectView {
        object_type: Handle::from_raw(40),
        anchor: p(3, 1, 0),
        blocked: TileMask::from_bits(0b0110 << 40),
        visitable: TileMask::from_bits(1 << 47),
        drawn: TileMask::from_bits(0xffff_ffff_ffff),
        monster: town.then_some(MonsterView {
            creature: Handle::from_raw(12),
            count_word: 4,
        }),
        owner: town.then_some(PlayerId::new(1)),
        production: town.then_some((Handle::from_raw(6), 1000)),
        guards: town.then(|| GuardsView {
            creature: None,
            count_word: 2,
            army: Some(stacks(2)),
        }),
        visited: town,
        boat_tile: town.then_some(p(4, 2, 0)),
        // E24 L5 (v170): an artifact lying on the map.
        artifact: (!town).then_some(Handle::from_raw(55)),
        town: town.then_some(TownId::new(3)),
    };
    AdventureObservation {
        viewer: PlayerId::new(1),
        width: 3,
        height: 2,
        levels: 1,
        stride: 1,
        explored: vec![0b11_0100],
        fringe: vec![0b00_1010],
        tiles: vec![
            TileView::Hidden,
            ground,
            seen(true),
            seen(true),
            seen(false),
            TileView::Hidden,
        ],
        heroes: vec![
            HeroView {
                id: HeroId::new(4),
                owner: PlayerId::new(1),
                pos: p(2, 1, 0),
                boat: None,
                facing: 2,
                own: Some(OwnHeroView {
                    army: stacks(3),
                    movement: 1500,
                    max_movement: 2000,
                    // E24 M6 T9 (v166).
                    can_move: true,
                    formation: EngineFormation::Tight,
                    tactics: false,
                    marks: vec![(Handle::from_raw(9), p(1, 1, 0))],
                    // E08 T115a (v57): the battle bonuses with their once-marks, the timed marks.
                    bonuses: h3_adventure::HeroBonuses {
                        morale: -3,
                        luck: 2,
                        once: vec![
                            h3_heroes::VisitBonus {
                                mark: 0,
                                morale: -3,
                                luck: 0,
                            },
                            h3_heroes::VisitBonus {
                                mark: 13,
                                morale: 0,
                                luck: 0,
                            },
                        ],
                    },
                    timed: vec![Handle::from_raw(48), Handle::from_raw(94)],
                    // E08 T142a (v82): Fly at Expert, a door cast; E12 T28b (v142): Disguise at
                    // Advanced.
                    spells: h3_adventure::DaySpells {
                        fly: Some(3),
                        water_walk: None,
                        doors: 1,
                        visions: None,
                        disguise: Some(2),
                    },
                    // E12 T40 (v154): a patrol around a tile it left.
                    patrol: Some(EnginePatrol {
                        centre: p(1, 0, 0),
                        radius: 10,
                    }),
                }),
            },
            HeroView {
                id: HeroId::new(5),
                owner: PlayerId::new(1),
                pos: p(0, 1, 0),
                boat: Some(2),
                facing: 5,
                own: Some(OwnHeroView {
                    army: Vec::new(),
                    movement: 0,
                    max_movement: 1300,
                    can_move: false,
                    formation: EngineFormation::Loose,
                    tactics: true,
                    marks: Vec::new(),
                    bonuses: h3_adventure::HeroBonuses::NONE,
                    timed: Vec::new(),
                    spells: h3_adventure::DaySpells::NONE,
                    patrol: None,
                }),
            },
            HeroView {
                id: HeroId::new(9),
                owner: PlayerId::new(0),
                pos: p(1, 0, 0),
                boat: None,
                facing: 7,
                own: None,
            },
        ],
        // Not in tile order, which the wire's is (E16 M5 T5c).
        objects: vec![
            object(true),
            ObjectView {
                anchor: p(5, 1, 0),
                ..object(false)
            },
            ObjectView {
                anchor: p(4, 1, 0),
                guards: Some(GuardsView {
                    creature: Some(Handle::from_raw(8)),
                    count_word: 0,
                    army: None,
                }),
                ..object(false)
            },
        ],
        bought: vec![Handle::from_raw(30), Handle::from_raw(31)],
        keys: 0b1000_0001,
        known: [
            EngineKnown::Spell(Some(Handle::from_raw(17))),
            EngineKnown::Spell(None),
            EngineKnown::Skill(Some(Handle::from_raw(5))),
            EngineKnown::Skill(None),
            EngineKnown::Price(vec![(Handle::from_raw(6), 2000), (Handle::from_raw(2), 5)]),
            EngineKnown::Skills(vec![Handle::from_raw(1), Handle::from_raw(11)]),
            EngineKnown::Emptied(true),
            // E08 T115b: a Fountain's or a Spring's.
            EngineKnown::Visited,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, known)| KnownObject {
            object_type: Handle::from_raw(50),
            anchor: p(u16::try_from(i).unwrap(), 0, 0),
            known,
        })
        .collect(),
        boats: vec![BoatView {
            tile: p(1, 1, 0),
            kind: 1,
            facing: 6,
        }],
        // E08 T115b: the kind marks the viewer's team holds.
        kinds: vec![Handle::from_raw(4), Handle::from_raw(30)],
        // E09 T28a (v64).
        garrison_heroes: vec![GarrisonHeroView {
            town: TownId::new(3),
            id: HeroId::new(7),
            own: OwnHeroView {
                army: stacks(2),
                movement: 40,
                max_movement: 1500,
                can_move: false,
                formation: EngineFormation::Tight,
                tactics: false,
                marks: Vec::new(),
                bonuses: h3_adventure::HeroBonuses::NONE,
                timed: Vec::new(),
                spells: h3_adventure::DaySpells::NONE,
                patrol: Some(EnginePatrol {
                    centre: p(1, 1, 1),
                    radius: 0,
                }),
            },
        }],
    }
}

#[test]
fn every_part_of_the_adventure_map_maps_back_and_round_trips() {
    let mut o = every_part();
    let wire = adventure_view(&o);
    assert_eq!(
        wire.objects[1].anchor,
        Pos {
            x: 4,
            y: 1,
            level: 0
        }
    );
    in_tile_order(&mut o.objects);
    assert_eq!(inverse(&wire), o);
    assert_eq!(wire.tiles, [0, 1, 2, 2, 3, 0]);
    assert_eq!(wire.palette.len(), 4);
    check_palette(&wire);
    assert_eq!(wire.tile(6), None);
    round_trips(&wire);
}

fn text<T: Serialize>(value: &T) -> std::string::String {
    serde_json::to_string(value).unwrap()
}

#[test]
fn the_adventure_maps_json_is_serdes_default_form() {
    assert_eq!(text(&Tile::Hidden {}), r#"{"Hidden":{}}"#);
    assert_eq!(
        text(&Tile::Ground {
            terrain: 7,
            road: Some(0),
            river: None
        }),
        r#"{"Ground":{"terrain":7,"road":0,"river":null}}"#
    );
    assert_eq!(text(&Formation::Tight), r#""Tight""#);
    assert_eq!(
        text(&Known::Spell { spell: None }),
        r#"{"Spell":{"spell":null}}"#
    );
    // A plane's word and a mask are 64-bit values: decimal strings.
    let wire = adventure_view(&every_part());
    assert_eq!(text(&wire.explored), r#"["52"]"#);
    assert_eq!(text(&wire.objects[0].visitable), r#""140737488355328""#);
    assert_eq!(text(&wire.objects[0].anchor), r#"{"x":3,"y":1,"level":0}"#);
    // Unknown fields are refused.
    let extra = r#"{"x":3,"y":1,"level":0,"z":1}"#;
    assert!(serde_json::from_str::<Pos>(extra).is_err());
    assert_eq!(WireU64(52), wire.explored[0]);
}

/// Plays `steps` random steps of `map` and checks every viewer's observation after each.
fn check_played(map: &[u8], seed: u64, steps: usize) -> (usize, usize) {
    let rules = &*RULES;
    let m = h3_map::read(map, &h3_map::Limits::default()).unwrap();
    let setup = Arc::new(h3_map::import(&m, rules).unwrap());
    // The fixtures' switch (E10 decision 26): the maps' players start without a town.
    let mut env = AdventureEnv::new(rules.clone(), setup, seed, 28)
        .unwrap()
        .endless();
    let mut rng = Rng::for_stream(seed, StreamId::AGENT);
    let (mut largest, mut checked) = (0, 0);
    let players = env.state().players();
    let explored = |state: &h3_game::GameState, p: u8| {
        state
            .adventure()
            .explored(PlayerId::new(p))
            .unwrap()
            .clone()
    };
    let mut grids: Vec<_> = (0..=u8::MAX)
        .take(players)
        .map(|p| explored(env.state(), p))
        .collect();
    for step in 0..steps {
        for (player, grid) in (0..=u8::MAX).zip(&mut grids) {
            let viewer = PlayerId::new(player);
            // What the viewer newly sees maps back too (E16 M5 T5c).
            let now = explored(env.state(), player);
            if now != *grid {
                let r = h3_game::reveal(env.state(), rules, Viewer::Player(viewer), grid);
                let wire =
                    crate::map::game::reveal(env.state(), rules, Viewer::Player(viewer), grid);
                assert_eq!(inverse_reveal(&wire), sorted_reveal(&r));
                *grid = now;
            }
            let o = h3_game::observe(env.state(), rules, Viewer::Player(viewer));
            let wire = observe(env.state(), rules, Viewer::Player(viewer));
            assert_eq!(wire, observation(&o));
            let mut sorted = o.clone();
            in_tile_order(&mut sorted.adventure.objects);
            assert_eq!(
                inverse_game(&wire, o.battle.clone()),
                sorted,
                "step {step}, player {player}"
            );
            check_palette(&wire.adventure);
            if step % 50 == 0 || wire.decision.is_some() || wire.battle.is_some() {
                round_trips(&wire);
            }
            largest = largest.max(wire.adventure.palette.len());
            checked += 1;
        }
        let Some(seat) = env.to_move().next() else {
            break;
        };
        let action = choose(&env, seat, &mut rng);
        env.step(seat, action).unwrap();
    }
    (largest, checked)
}

#[test]
fn a_played_games_observations_map_back_for_every_viewer() {
    let maps: [(&[u8], u64); 5] = [
        (
            include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m"),
            1,
        ),
        (
            include_bytes!("../../../../fixtures/maps/e09-towns-36.h3m"),
            2,
        ),
        (
            include_bytes!("../../../../fixtures/maps/e08-rewards-36.h3m"),
            3,
        ),
        (
            include_bytes!("../../../../fixtures/maps/e08-economy-36.h3m"),
            4,
        ),
        (
            include_bytes!("../../../../fixtures/maps/e08-sea-36.h3m"),
            5,
        ),
    ];
    for (map, seed) in maps {
        let (largest, checked) = check_played(map, seed, 400);
        assert!(checked >= 300, "{checked}");
        // A map's distinct tile views are few: 4 to 64 on these maps of 2 592 tiles.
        assert!((2..200).contains(&largest), "{largest}");
    }
}

// The whole observation's inverse (T2b); the battle's own mapping is the battle wire's
// (`tests/mapping.rs`), so the battle is passed in and compared on the wire.

fn amounts_back(a: &[Amount]) -> Vec<(h3_content::ResourceId, u32)> {
    a.iter()
        .map(|p| (Handle::from_raw(p.resource), p.amount))
        .collect()
}

// E12 T15a (v134): a Seer's Hut's reward record.
fn reward_back(r: &Reward) -> h3_adventure::RewardRecord {
    h3_adventure::RewardRecord {
        hero: h3_heroes::HeroReward {
            experience: r.experience,
            primary: r.primary,
            skills: r
                .skills
                .iter()
                .map(|s| (Handle::from_raw(s.skill), s.level))
                .collect(),
            mana: r.mana,
            morale: r.morale,
            luck: r.luck,
            artifacts: r.artifacts.iter().copied().map(Handle::from_raw).collect(),
            spells: r.spells.iter().copied().map(Handle::from_raw).collect(),
        },
        resources: r
            .resources
            .iter()
            .map(|c| (Handle::from_raw(c.resource), c.amount))
            .collect(),
        creatures: army_back(&r.creatures),
    }
}

fn primary_back(p: PrimarySkill) -> EnginePrimary {
    match p {
        PrimarySkill::Attack => EnginePrimary::Attack,
        PrimarySkill::Defense => EnginePrimary::Defense,
        PrimarySkill::Power => EnginePrimary::Power,
        PrimarySkill::Knowledge => EnginePrimary::Knowledge,
    }
}

fn decision_back(d: &Decision) -> DecisionView {
    match d {
        Decision::Offer { offer } => DecisionView::Offer {
            guards: match &offer.kind {
                OfferKind::Fight { guards, .. } => guards.map(|g| h3_game::GuardsSeen {
                    creature: Handle::from_raw(g.creature),
                    count_word: g.count_word,
                }),
                _ => None,
            },
            asking: match &offer.kind {
                OfferKind::JoinForGold { asking, .. } => {
                    asking.map(|a| (Handle::from_raw(a.creature), a.count))
                }
                _ => None,
            },
            experience: match &offer.kind {
                OfferKind::Quest { experience, .. } => *experience,
                _ => 0,
            },
            offer: h3_adventure::Offer {
                hero: HeroId::new(offer.hero),
                object_type: Handle::from_raw(offer.object_type),
                anchor: pos_back(offer.anchor),
                kind: match &offer.kind {
                    OfferKind::Reveal { price } => EngineOfferKind::Reveal {
                        price: amounts_back(price),
                    },
                    OfferKind::Pass {} => EngineOfferKind::Pass,
                    OfferKind::Join {} => EngineOfferKind::Join,
                    OfferKind::JoinForGold { price, .. } => EngineOfferKind::JoinForGold {
                        price: amounts_back(price),
                    },
                    OfferKind::Pursue {} => EngineOfferKind::Pursue,
                    OfferKind::Fight { .. } => EngineOfferKind::Fight,
                    OfferKind::Gift { price } => EngineOfferKind::Gift {
                        price: amounts_back(price),
                    },
                    OfferKind::Search {} => EngineOfferKind::Search,
                    OfferKind::OpenBox { .. } => EngineOfferKind::OpenBox,
                    OfferKind::SearchPyramid {} => EngineOfferKind::SearchPyramid,
                    OfferKind::Boat { price } => EngineOfferKind::Boat {
                        price: amounts_back(price),
                    },
                    OfferKind::Hire { creatures } => EngineOfferKind::Hire {
                        creatures: creatures.iter().copied().map(Handle::from_raw).collect(),
                    },
                    OfferKind::Guarded {
                        creature,
                        count_word,
                    } => EngineOfferKind::Guarded {
                        creature: Handle::from_raw(*creature),
                        count_word: *count_word,
                    },
                    // Its map's own text the session's alone (v170).
                    OfferKind::Quest {
                        text: _,
                        experience: _,
                        reward,
                        price,
                    } => EngineOfferKind::Quest {
                        reward: reward.as_ref().map(|r| Box::new(reward_back(r))),
                        price: amounts_back(price),
                    },
                },
            },
        },
        Decision::LevelUp { level_up } => DecisionView::LevelUp(LevelUpView {
            hero: HeroId::new(level_up.hero),
            level: level_up.level,
            primary: primary_back(level_up.primary),
            offers: level_up.offers.map(Handle::from_raw),
            levels: level_up.levels,
        }),
        Decision::Meeting { heroes } => DecisionView::Meeting {
            heroes: heroes.map(HeroId::new),
        },
        Decision::ArmyDialog { hero, group, mine } => DecisionView::ArmyDialog {
            hero: HeroId::new(*hero),
            group: army_back(group),
            mine: mine.map(|m| (Handle::from_raw(m.object_type), pos_back(m.anchor))),
        },
        Decision::Choice { choice } => DecisionView::Choice(h3_adventure::Choice {
            hero: HeroId::new(choice.hero),
            object_type: Handle::from_raw(choice.object_type),
            anchor: pos_back(choice.anchor),
            kind: match &choice.kind {
                ChoiceKind::Chest { gold, experience } => EngineChoiceKind::Chest {
                    gold: (Handle::from_raw(gold.resource), gold.amount),
                    experience: *experience,
                },
                ChoiceKind::Primary {
                    skills,
                    amount,
                    price,
                    leave,
                } => EngineChoiceKind::Primary {
                    skills: skills.map(primary_back),
                    amount: *amount,
                    price: amounts_back(price),
                    leave: *leave,
                },
            },
        }),
        Decision::University { visit, slots } => DecisionView::University {
            visit: h3_adventure::UniversityVisit {
                hero: HeroId::new(visit.hero),
                place: match visit.place {
                    UniversitySeen::Object { object } => h3_adventure::UniversityPlace::Object {
                        object_type: Handle::from_raw(object.object_type),
                        anchor: pos_back(object.anchor),
                    },
                    UniversitySeen::Town { town } => {
                        h3_adventure::UniversityPlace::Town(TownId::new(town))
                    }
                },
                skills: visit.skills.iter().copied().map(Handle::from_raw).collect(),
                price: amounts_back(&visit.price),
            },
            slots: slots
                .iter()
                .map(|s| match s {
                    SlotState::Known => EngineSlot::Known,
                    SlotState::NoRoom => EngineSlot::NoRoom,
                    SlotState::Barred => EngineSlot::Barred,
                    SlotState::Open => EngineSlot::Open,
                })
                .collect(),
        },
        Decision::Hire { hire } => DecisionView::Hire(HireView {
            target: hire_target_back(hire.target),
            source: hire_seen_back(hire.source),
            creatures: hire
                .creatures
                .iter()
                .map(|c| h3_game::HireCreature {
                    creature: Handle::from_raw(c.creature),
                    count: c.count,
                    cost: amounts_back(&c.cost),
                })
                .collect(),
        }),
        Decision::Exchange {
            hero,
            object,
            removable,
            army,
        } => DecisionView::Exchange {
            hero: HeroId::new(*hero),
            object: (
                Handle::from_raw(object.object_type),
                pos_back(object.anchor),
            ),
            removable: *removable,
            army: army_back(army),
        },
        Decision::Tavern { hero, object } => DecisionView::Tavern {
            hero: HeroId::new(*hero),
            object_type: Handle::from_raw(object.object_type),
            anchor: pos_back(object.anchor),
        },
        Decision::Market { market } => DecisionView::Market(market_back(market)),
        Decision::Altar { altar } => DecisionView::Altar(altar_back(altar)),
        Decision::HillFort { fort } => DecisionView::HillFort(hill_fort_back(fort)),
        // F5 (v112).
        Decision::Walk { hero } => DecisionView::Walk {
            hero: HeroId::new(*hero),
        },
    }
}

/// A Hill Fort's window back in the engine's types (E08 T134b1, v77).
fn hill_fort_back(f: &HillFortWindow) -> h3_game::HillFortView {
    let state = |s: HillFortState| match s {
        HillFortState::NoUpgrade {} => h3_game::HillFortState::NoUpgrade,
        HillFortState::Affordable {} => h3_game::HillFortState::Affordable,
        HillFortState::TooDear {} => h3_game::HillFortState::TooDear,
    };
    h3_game::HillFortView {
        hero: HeroId::new(f.hero),
        object_type: Handle::from_raw(f.object.object_type),
        anchor: pos_back(f.object.anchor),
        rows: f
            .rows
            .iter()
            .map(|row| h3_game::HillFortRowView {
                row: h3_game::HillFortRow {
                    slot: row.slot,
                    creature: Handle::from_raw(row.creature),
                    count: row.count,
                    upgrade: row.upgrade.map(Handle::from_raw),
                    price: amounts_back(&row.price),
                },
                state: state(row.state),
            })
            .collect(),
        all: amounts_back(&f.all),
        all_state: state(f.all_state),
    }
}

/// An Altar's window back in the engine's types (E08 T134a, v76).
fn altar_back(a: &AltarWindow) -> h3_game::AltarView {
    let place = |p: ArtifactPlace| match p {
        ArtifactPlace::Worn { position } => {
            h3_game::ArtifactPlace::Worn(h3_game::Position(position.into()))
        }
        ArtifactPlace::Backpack { index } => h3_game::ArtifactPlace::Backpack(index.into()),
    };
    h3_game::AltarView {
        hero: HeroId::new(a.hero),
        object_type: Handle::from_raw(a.object.object_type),
        anchor: pos_back(a.object.anchor),
        offers: h3_game::AltarOffers {
            screens: h3_game::AltarScreens {
                artifacts: a.artifacts,
                creatures: a.creatures,
            },
            places: a.places,
            artifacts: a
                .items
                .iter()
                .map(|item| h3_game::AltarArtifact {
                    place: place(item.place),
                    artifact: Handle::from_raw(item.artifact),
                    experience: item.experience,
                })
                .collect(),
            stacks: a
                .stacks
                .iter()
                .map(|s| h3_game::AltarStack {
                    slot: s.slot,
                    each: s.each,
                    most: s.most,
                    experience: s.experience,
                })
                .collect(),
            to_next_level: a.to_next_level,
        },
    }
}

/// A market's window back in the engine's types (E08 T133b, v75).
fn market_back(m: &MarketWindow) -> h3_game::MarketView {
    let lot = |l: &Lot| h3_game::Lot {
        give: l.give,
        take: l.take,
    };
    h3_game::MarketView {
        hero: m.hero.map(HeroId::new),
        place: match m.place {
            MarketSeen::Object { object } => h3_game::MarketSeen::Object {
                object_type: Handle::from_raw(object.object_type),
                anchor: pos_back(object.anchor),
            },
            MarketSeen::Town { town } => h3_game::MarketSeen::Town(TownId::new(town)),
        },
        offers: h3_game::MarketOffers {
            screens: m
                .screens
                .iter()
                .map(|screen| match screen {
                    MarketScreen::Trade => h3_game::MarketScreen::Trade,
                    MarketScreen::Transfer => h3_game::MarketScreen::Transfer,
                    MarketScreen::Sell => h3_game::MarketScreen::Sell,
                    MarketScreen::Buy => h3_game::MarketScreen::Buy,
                    MarketScreen::SellArtifact => h3_game::MarketScreen::SellArtifact,
                })
                .collect(),
            count: m.count,
            trades: m
                .trades
                .iter()
                .map(|t| h3_game::TradeOffer {
                    give: Handle::from_raw(t.give),
                    take: Handle::from_raw(t.take),
                    lot: lot(&t.lot),
                })
                .collect(),
            sales: m
                .sales
                .iter()
                .map(|s| h3_game::SaleOffer {
                    slot: s.slot,
                    lots: s
                        .lots
                        .iter()
                        .map(|l| (Handle::from_raw(l.resource), lot(&l.lot)))
                        .collect(),
                })
                .collect(),
            stock: m
                .stock
                .iter()
                .map(|e| h3_game::StockEntry {
                    artifact: e.artifact.map(Handle::from_raw),
                    prices: amounts_back(&e.prices),
                })
                .collect(),
            artifacts: m
                .artifact_sales
                .iter()
                .map(|a| h3_game::ArtifactSaleOffer {
                    place: match a.place {
                        ArtifactPlace::Worn { position } => {
                            h3_game::ArtifactPlace::Worn(h3_game::Position(position.into()))
                        }
                        ArtifactPlace::Backpack { index } => {
                            h3_game::ArtifactPlace::Backpack(index.into())
                        }
                    },
                    artifact: Handle::from_raw(a.artifact),
                    prices: amounts_back(&a.prices),
                })
                .collect(),
        },
        recipients: m.recipients.iter().copied().map(PlayerId::new).collect(),
    }
}

fn artifact_back(a: Artifact) -> h3_heroes::ArtifactInstance {
    h3_heroes::ArtifactInstance {
        artifact: Handle::from_raw(a.artifact),
        spell: a.spell.map(Handle::from_raw),
    }
}

fn details_back(d: &HeroDetails) -> h3_heroes::HeroDetails {
    h3_heroes::HeroDetails {
        hero_type: Handle::from_raw(d.hero_type),
        level: d.level,
        experience: d.experience,
        offered: h3_heroes::OfferLevels {
            wisdom: d.offered.wisdom,
            school: d.offered.school,
        },
        primary: d.primary,
        skills: d
            .skills
            .iter()
            .map(|s| (Handle::from_raw(s.skill), s.level))
            .collect(),
        worn: d.worn.iter().map(|a| a.map(artifact_back)).collect(),
        backpack: d.backpack.iter().copied().map(artifact_back).collect(),
        spells: d.spells.iter().copied().map(Handle::from_raw).collect(),
        mana: d.mana,
    }
}

fn town_back(t: &Town) -> TownView {
    TownView {
        town: TownId::new(t.town),
        anchor: pos_back(t.anchor),
        owner: t.owner.map(PlayerId::new),
        faction: Handle::from_raw(t.faction),
        name: t.name.clone(),
        listed: t.listed.map(|l| (Handle::from_raw(l.faction), l.index)),
        fort: [
            FortLevel::None,
            FortLevel::Fort,
            FortLevel::Citadel,
            FortLevel::Castle,
        ][usize::from(t.fort)],
        capitol: t.capitol,
        built_today: t.built_today,
        garrison: garrison_back(&t.garrison),
        owner_facts: t.owner_facts.as_ref().map(|f| TownOwnerView {
            hall: f.hall,
            income: amounts_back(&f.income),
            garrison_hero: f.garrison_hero,
        }),
        buildings: t.buildings.as_ref().map(|b| TownBuildingsView {
            built: set_back(b.built.0),
            forbidden: set_back(b.forbidden.0),
            available: h3_game::Counts::of(&b.available, b.available.len()),
            portal: b.portal.map(|p| h3_game::Summoned {
                creature: Handle::from_raw(p.creature),
                count: p.count,
            }),
            guild: guild_back(&b.guild),
            aurora: b.aurora,
            vortex: b.vortex,
            pond: b.pond.map(pond_back),
            water: b.water,
        }),
    }
}

/// A Mystic Pond's week back from the wire's amount (E09 T68b).
pub(super) fn pond_back(pond: Amount) -> h3_game::PondDraw {
    h3_game::PondDraw {
        resource: Handle::from_raw(pond.resource),
        amount: u8::try_from(pond.amount).unwrap(),
    }
}

/// A town's shown guild back from the wire's levels (E09 T47b).
pub(super) fn guild_back(levels: &[Vec<u16>; 5]) -> GuildSlots {
    levels
        .iter()
        .enumerate()
        .fold(GuildSlots::EMPTY, |slots, (index, spells)| {
            spells
                .iter()
                .enumerate()
                .fold(slots, |slots, (slot, &spell)| {
                    slots.with(index, slot, Handle::from_raw(spell))
                })
        })
}

/// A garrison as a viewer's level shows it back in the engine's types (a town's, a map
/// garrison's).
fn garrison_back(g: &Garrison) -> GarrisonView {
    GarrisonView {
        level: g.level,
        stacks: g
            .stacks
            .iter()
            .map(|s| GarrisonStackView {
                creature: Handle::from_raw(s.creature),
                count_word: s.count_word,
                count: s.count,
            })
            .collect(),
        army: g.army.as_deref().map(army_back),
    }
}

/// A map garrison back in the engine's types (E08 T114b).
fn map_garrison_back(g: &MapGarrison) -> MapGarrisonView {
    MapGarrisonView {
        object_type: Handle::from_raw(g.object_type),
        anchor: pos_back(g.anchor),
        owner: g.owner.map(PlayerId::new),
        garrison: garrison_back(&g.garrison),
        removable: g.removable,
    }
}

/// A set of buildings back from its bits.
pub(super) fn set_back(bits: u64) -> BuildingSet {
    (0..64)
        .filter(|i| bits >> i & 1 == 1)
        .filter_map(BuildingId::from_index)
        .fold(BuildingSet::EMPTY, BuildingSet::with)
}

/// The wire's reveal back in the engine's types (E16 M5 T5c).
fn inverse_reveal(r: &GameReveal) -> h3_game::GameReveal {
    let a = &r.adventure;
    h3_game::GameReveal {
        adventure: h3_game::AdventureReveal {
            viewer: PlayerId::new(a.viewer),
            // The areas by level, each row by row: the tiles in tile order (E16 M5 T7a1).
            tiles: a
                .areas
                .iter()
                .flat_map(|area| {
                    let width = usize::from(area.width);
                    area.tiles
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| **n > 0)
                        .map(move |(i, &n)| {
                            let view = a.palette[usize::try_from(n).unwrap() - 1];
                            let at = area.corner;
                            h3_game::RevealedTile {
                                pos: pos_back(Pos {
                                    x: at.x + u16::try_from(i % width).unwrap(),
                                    y: at.y + u16::try_from(i / width).unwrap(),
                                    level: at.level,
                                }),
                                explored: view.explored,
                                view: tile_back(view.view),
                            }
                        })
                })
                .collect(),
            heroes: a.heroes.iter().map(hero_back).collect(),
            objects: a.objects.iter().map(object_back).collect(),
            boats: a.boats.iter().map(boat_back).collect(),
            towns: a.towns.iter().copied().map(TownId::new).collect(),
            lost: h3_adventure::LostSight {
                heroes: r.lost.heroes.iter().copied().map(HeroId::new).collect(),
                objects: r.lost.objects.iter().map(ref_back).collect(),
                boats: r.lost.boats.iter().copied().map(pos_back).collect(),
                towns: r.lost.towns.iter().copied().map(TownId::new).collect(),
            },
        },
        heroes: r.heroes.iter().map(info_back).collect(),
        towns: r.towns.iter().map(town_back).collect(),
        garrisons: r.garrisons.iter().map(map_garrison_back).collect(),
        lost_garrisons: r.lost.garrisons.iter().map(ref_back).collect(),
    }
}

/// An object's reference back in the engine's types (E09 T69b: a lost object or garrison).
fn ref_back(at: &ObjectRef) -> (h3_adventure::ObjectTypeId, h3_adventure::Pos) {
    (Handle::from_raw(at.object_type), pos_back(at.anchor))
}

/// `r` with its objects in the wire's order.
fn sorted_reveal(r: &h3_game::GameReveal) -> h3_game::GameReveal {
    let mut r = r.clone();
    in_tile_order(&mut r.adventure.objects);
    in_place_order(&mut r.garrisons);
    r
}

#[test]
fn every_part_of_a_reveal_maps_back_and_round_trips() {
    let o = every_game_part(None, MonthKind::Normal);
    let a = &o.adventure;
    let engine = h3_game::GameReveal {
        adventure: h3_game::AdventureReveal {
            viewer: o.viewer,
            tiles: tiles(&a.tiles),
            heroes: a.heroes.clone(),
            objects: a.objects.clone(),
            boats: a.boats.clone(),
            towns: o.towns.iter().map(|t| t.town).collect(),
            // E09 T69b: what a Cover's hide took from the viewer.
            lost: h3_adventure::LostSight {
                heroes: vec![HeroId::new(3), HeroId::new(8)],
                objects: vec![(Handle::from_raw(5), h3_adventure::Pos::new(4, 2, 1))],
                boats: vec![h3_adventure::Pos::new(1, 1, 0)],
                towns: vec![TownId::new(2)],
            },
        },
        heroes: o.heroes.clone(),
        towns: o.towns.clone(),
        garrisons: o.garrisons.clone(),
        lost_garrisons: vec![(Handle::from_raw(7), h3_adventure::Pos::new(6, 3, 0))],
    };
    let wire = crate::map::game::reveal_view(&engine);
    assert_eq!(inverse_reveal(&wire), sorted_reveal(&engine));
    round_trips(&wire);
    // Packed (E16 M5 T7a1): each view once, one rectangle per level, 0 for an unchanged tile.
    let a = &wire.adventure;
    assert_eq!(
        text(&a.palette[0]),
        r#"{"explored":true,"view":{"Hidden":{}}}"#
    );
    assert_eq!(a.areas.len(), 2);
    assert!(a.palette.len() < engine.adventure.tiles.len(), "{a:?}");
    assert_eq!(
        text(&a.areas[1]),
        r#"{"corner":{"x":0,"y":0,"level":1},"width":7,"tiles":[0,0,0,0,0,0,2,4,0,0,0,0,0,0,0,6,0,0,0,0,0]}"#
    );
}

/// A reveal's tiles of the views `views` in tile order: spread over both levels with gaps, a
/// view used twice, explored and not.
fn tiles(views: &[TileView]) -> Vec<h3_game::RevealedTile> {
    let mut tiles: Vec<h3_game::RevealedTile> = views
        .iter()
        .chain(views)
        .zip(0..)
        .map(|(&view, i)| h3_game::RevealedTile {
            pos: h3_adventure::Pos::new(i * 2 % 7, i % 3, u8::from(i % 4 == 3)),
            explored: i % 2 == 0,
            view,
        })
        .collect();
    tiles.sort_by_key(|t| (t.pos.level, t.pos.y, t.pos.x));
    tiles
}

/// The wire's week's kind back in the engine's type.
pub(super) fn inverse_week(week: Week) -> WeekKind {
    match week {
        Week::Normal {} => WeekKind::Normal,
        Week::Creature { creature } => WeekKind::Creature(Handle::from_raw(creature)),
        Week::Of { creatures, bonus } => {
            WeekKind::of(creatures.into_iter().flatten().map(Handle::from_raw), bonus)
        }
    }
}

/// A trade back in the engine's types (v161).
pub(super) fn trade_back(t: Trade) -> h3_game::Trade {
    h3_game::Trade {
        heroes: t.heroes.map(HeroId::new),
        players: t.players.map(PlayerId::new),
        visited: t.visited,
    }
}

/// The wire's observation back in the engine's types, with `battle` for the battle's part.
fn inverse_game(
    g: &GameObservation,
    battle: Option<h3_battle::Observation>,
) -> h3_game::GameObservation {
    assert_eq!(g.battle, battle.as_ref().map(crate::map::observation));
    h3_game::GameObservation {
        viewer: PlayerId::new(g.viewer),
        day: g.day,
        month: match g.month {
            Month::Normal {} => MonthKind::Normal,
            Month::Creature { creature } => MonthKind::Creature(Handle::from_raw(creature)),
            Month::Plague {} => MonthKind::Plague,
        },
        week: inverse_week(g.week.clone()),
        month_name: g.month_name,
        week_name: g.week_name,
        players: g
            .players
            .iter()
            .map(|p| PlayerView {
                colour: p.colour,
                team: p.team,
                acting: p.acting,
                human: p.human,
                defeated: p.defeated.map(|d| h3_game::Defeat {
                    day: d.day,
                    why: match d.why {
                        DefeatReason::NoHeroNoTown => h3_game::DefeatReason::NoHeroNoTown,
                        DefeatReason::DaysOut => h3_game::DefeatReason::DaysOut,
                    },
                }),
                handicap: match p.handicap {
                    Handicap::None => h3_game::Handicap::None,
                    Handicap::Mild => h3_game::Handicap::Mild,
                    Handicap::Severe => h3_game::Handicap::Severe,
                },
                bonus: p.bonus.map(|b| match b {
                    StartBonus::Artifact => h3_game::Bonus::Artifact,
                    StartBonus::Gold => h3_game::Bonus::Gold,
                    StartBonus::Resource => h3_game::Bonus::Resource,
                }),
                faction: p.faction.map(Handle::from_raw),
            })
            .collect(),
        turn_group: g.turn_group.iter().copied().map(PlayerId::new).collect(),
        treasury: g.treasury.clone(),
        events_today: g.events_today.clone(),
        decision: g.decision.as_ref().map(decision_back),
        trade: g.trade.map(trade_back),
        heroes: g.heroes.iter().map(info_back).collect(),
        hero_looks: Arc::new(looks_back(&g.hero_looks)),
        hero_list: g.hero_list.iter().copied().map(HeroId::new).collect(),
        adventure: inverse(&g.adventure),
        towns: g.towns.iter().map(town_back).collect(),
        town_list: g.town_list.iter().copied().map(TownId::new).collect(),
        garrisons: g.garrisons.iter().map(map_garrison_back).collect(),
        tavern: g.tavern.each_ref().map(|t| t.as_ref().map(tavern_back)),
        battle,
        days_without_town: g.days_without_town,
        quick_combat: g.quick_combat,
        bonus_artifact: g.bonus_artifact.map(|given| h3_game::BonusArtifact {
            hero: HeroId::new(given.hero),
            artifact: Handle::from_raw(given.artifact),
            place: crate::map::game::place_to_engine(given.place),
        }),
        result: g.result.map(|r| h3_game::GameResult {
            winner: r.winner,
            why: end_reason_back(r.why),
        }),
        conditions: conditions_back(g.conditions),
        score: g.score.map(|s| h3_game::Score {
            base: s.base,
            total: s.total,
        }),
        end_town: g.end_town.as_ref().map(|t| h3_game::EndTown {
            name: t.name.clone(),
            listed: (t.listed).map(|l| (Handle::from_raw(l.faction), l.index)),
        }),
        obelisks: h3_game::ObeliskCount {
            visited: g.obelisks.visited,
            numbered: g.obelisks.numbered,
        },
        quests: g.quests.iter().map(quest_back).collect(),
    }
}

/// A quest of the log back in the engine's (E12 T17, v136; ADV-QST-011).
fn quest_back(q: &QuestLogEntry) -> h3_adventure::QuestLogEntry {
    h3_adventure::QuestLogEntry {
        object_type: Handle::from_raw(q.object_type),
        anchor: pos_back(q.anchor),
        mission: mission_back(&q.mission),
        deadline: q.deadline,
        reward: q.reward.as_ref().map(reward_back),
        variant: q.variant,
        seer: q.seer,
        hero: q.hero.map(HeroId::new),
    }
}

/// A quest's mission back in the engine's (E12 T17, v136).
fn mission_back(m: &QuestMission) -> MissionView {
    match m {
        QuestMission::Level { level } => MissionView::Level(*level),
        QuestMission::Primary { primary } => MissionView::Primary(*primary),
        QuestMission::DefeatHero { hero_type } => {
            MissionView::DefeatHero(hero_type.map(Handle::from_raw))
        }
        QuestMission::DefeatMonster { monster } => MissionView::DefeatMonster(
            monster.map(|m| (Handle::from_raw(m.creature), pos_back(m.anchor))),
        ),
        QuestMission::Artifacts { artifacts } => {
            MissionView::Artifacts(artifacts.iter().copied().map(Handle::from_raw).collect())
        }
        QuestMission::Creatures { creatures } => MissionView::Creatures(
            (creatures.iter())
                .map(|c| (Handle::from_raw(c.creature), c.count))
                .collect(),
        ),
        QuestMission::Resources { resources } => MissionView::Resources(amounts_back(resources)),
        QuestMission::Hero { hero_type } => MissionView::Hero(Handle::from_raw(*hero_type)),
        QuestMission::Player { player } => MissionView::Player(PlayerId::new(*player)),
    }
}

/// A quest log with every mission (E12 T17, v136; ADV-QST-011): both defeat missions with and
/// without their target, a Seer's Hut's reward and none, a deadline and none.
pub(super) fn every_quest() -> Vec<h3_adventure::QuestLogEntry> {
    let p = h3_adventure::Pos::new;
    let missions = [
        MissionView::Level(12),
        MissionView::Primary([5, 0, 3, u8::MAX]),
        MissionView::DefeatHero(Some(Handle::from_raw(61))),
        MissionView::DefeatHero(None),
        MissionView::DefeatMonster(Some((Handle::from_raw(70), p(6, 2, 1)))),
        MissionView::DefeatMonster(None),
        MissionView::Artifacts(vec![Handle::from_raw(7), Handle::from_raw(128)]),
        MissionView::Creatures(vec![(Handle::from_raw(13), 20), (Handle::from_raw(2), 1)]),
        MissionView::Resources(price()),
        MissionView::Hero(Handle::from_raw(8)),
        MissionView::Player(PlayerId::new(5)),
    ];
    let reward = h3_adventure::RewardRecord {
        hero: h3_heroes::HeroReward {
            experience: 2000,
            ..Default::default()
        },
        resources: vec![(Handle::from_raw(6), -500)],
        creatures: stacks(1),
    };
    (missions.into_iter().zip(0u16..))
        .map(|(mission, i)| h3_adventure::QuestLogEntry {
            // Two object types' handles: a hut's, then a guard's.
            object_type: Handle::from_raw(if i < 9 { 83 } else { 215 }),
            anchor: p(i, 3, 0),
            mission,
            deadline: (i % 2 == 0).then_some(u32::from(i) + 28),
            reward: (i % 3 == 0 && i < 9).then(|| reward.clone()),
            // v170 (E24 L9): the three variants, a hut's seer and none.
            variant: u8::try_from(i % 3).unwrap(),
            seer: (i < 9).then(|| u8::try_from(i + 39).unwrap()),
            // The first hero mission's, whose hero has a look of its own.
            hero: (i == 2).then_some(HeroId::new(4)),
        })
        .collect()
}

/// The wire's end reason back in the engine's (E10 T4, v92; the conditions' since v96).
pub(super) fn end_reason_back(why: EndReason) -> h3_game::EndReason {
    match why {
        EndReason::Conquest => h3_game::EndReason::Conquest,
        EndReason::NoHumanLeft => h3_game::EndReason::NoHumanLeft,
        EndReason::Goal { goal, player } => h3_game::EndReason::Goal {
            goal: match goal {
                GoalKind::Artifact => h3_game::GoalKind::Artifact,
                GoalKind::Creatures => h3_game::GoalKind::Creatures,
                GoalKind::Resources => h3_game::GoalKind::Resources,
                GoalKind::Upgrade => h3_game::GoalKind::Upgrade,
                GoalKind::Grail => h3_game::GoalKind::Grail,
                GoalKind::Hero => h3_game::GoalKind::Hero,
                GoalKind::Capture => h3_game::GoalKind::Capture,
                GoalKind::Monster => h3_game::GoalKind::Monster,
                GoalKind::Dwellings => h3_game::GoalKind::Dwellings,
                GoalKind::Mines => h3_game::GoalKind::Mines,
                GoalKind::Transport => h3_game::GoalKind::Transport,
            },
            player: PlayerId::new(player),
        },
        EndReason::Lost { loss, player } => h3_game::EndReason::Lost {
            loss: match loss {
                LossKind::Town => h3_game::LossKind::Town,
                LossKind::Hero => h3_game::LossKind::Hero,
            },
            player: PlayerId::new(player),
        },
        EndReason::TimeOut => h3_game::EndReason::TimeOut,
    }
}

/// The wire's conditions back in the engine's types (E10 T10a2b, v95).
fn conditions_back(c: Conditions) -> h3_game::ConditionsView {
    let town = TownId::new;
    h3_game::ConditionsView {
        victory: match c.victory {
            Victory::Standard {} => VictoryView::Standard,
            Victory::Special {
                goal,
                standard_also,
                computers_too,
            } => VictoryView::Special {
                goal: match goal {
                    Goal::Artifact { artifact } => GoalView::Artifact(Handle::from_raw(artifact)),
                    Goal::Creatures { creature, count } => GoalView::Creatures {
                        creature: Handle::from_raw(creature),
                        count,
                    },
                    Goal::Resources { resource, amount } => GoalView::Resources {
                        resource: Handle::from_raw(resource),
                        amount,
                    },
                    Goal::Upgrade {
                        town: t,
                        hall,
                        fort,
                    } => GoalView::Upgrade {
                        town: town(t),
                        hall,
                        fort,
                    },
                    Goal::Grail { town: t } => GoalView::Grail { town: t.map(town) },
                    Goal::Hero { hero_type } => GoalView::Hero(hero_type.map(Handle::from_raw)),
                    Goal::Capture { town: t } => GoalView::Capture(town(t)),
                    Goal::Monster {} => GoalView::Monster,
                    Goal::Dwellings {} => GoalView::Dwellings,
                    Goal::Mines {} => GoalView::Mines,
                    Goal::Transport { artifact, town: t } => GoalView::Transport {
                        artifact: Handle::from_raw(artifact),
                        town: town(t),
                    },
                },
                standard_also,
                computers_too,
            },
        },
        loss: match c.loss {
            Loss::Standard {} => LossView::Standard,
            Loss::Town { town: t } => LossView::Town(town(t)),
            Loss::Hero { hero_type } => LossView::Hero(hero_type.map(Handle::from_raw)),
            Loss::Time { days } => LossView::Time { days },
        },
    }
}

/// A tavern hero back in the engine's types (protocol v70, E09 T37a).
fn tavern_back(t: &TavernHero) -> h3_game::TavernHeroView {
    let h = t.hero;
    h3_game::TavernHeroView {
        hero: h3_game::TavernHero {
            id: HeroId::new(h.id),
            hero_type: Handle::from_raw(h.hero_type),
            level: h.level,
            experience: h.experience,
            primary: h.primary,
            mana: h.mana,
            carried: h.carried,
            formation: match h.formation {
                Formation::Loose => EngineFormation::Loose,
                Formation::Tight => EngineFormation::Tight,
            },
            tactics: h.tactics,
        },
        army: army_back(&t.army),
        skills: t
            .skills
            .iter()
            .map(|s| (Handle::from_raw(s.skill), s.level))
            .collect(),
        artifacts: t
            .artifacts
            .iter()
            .map(|&(place, a)| {
                let place = match place {
                    ArtifactPlace::Worn { position } => {
                        h3_heroes::ArtifactPlace::Worn(h3_heroes::Position(position.into()))
                    }
                    ArtifactPlace::Backpack { index } => {
                        h3_heroes::ArtifactPlace::Backpack(index.into())
                    }
                };
                (place, artifact_back(a))
            })
            .collect(),
    }
}

fn price() -> Vec<(h3_content::ResourceId, u32)> {
    vec![(Handle::from_raw(6), 1500), (Handle::from_raw(1), 2)]
}

/// One open decision of every kind, every offer's kind and every choice's.
fn every_decision() -> Vec<DecisionView> {
    let p = h3_adventure::Pos::new;
    let hero = HeroId::new(4);
    let (object_type, anchor) = (Handle::from_raw(70), p(5, 6, 1));
    let offers = [
        EngineOfferKind::Reveal { price: price() },
        EngineOfferKind::Pass,
        EngineOfferKind::Join,
        EngineOfferKind::JoinForGold { price: price() },
        EngineOfferKind::Pursue,
        EngineOfferKind::Fight,
        EngineOfferKind::Gift { price: Vec::new() },
        EngineOfferKind::Search,
        EngineOfferKind::OpenBox,
        EngineOfferKind::SearchPyramid,
        EngineOfferKind::Boat { price: price() },
        EngineOfferKind::Hire {
            creatures: vec![Handle::from_raw(3), Handle::from_raw(4)],
        },
        EngineOfferKind::Guarded {
            creature: Handle::from_raw(9),
            count_word: 3,
        },
        // E12 T15a (v134): a quest's question, without a reward and with one of every part.
        EngineOfferKind::Quest {
            reward: None,
            price: Vec::new(),
        },
        EngineOfferKind::Quest {
            reward: Some(Box::new(h3_adventure::RewardRecord {
                hero: h3_heroes::HeroReward {
                    experience: 500,
                    primary: [1, 0, -1, 2],
                    skills: vec![(Handle::from_raw(3), 2)],
                    mana: -5,
                    morale: 1,
                    luck: -1,
                    artifacts: vec![Handle::from_raw(7)],
                    spells: vec![Handle::from_raw(12)],
                },
                resources: vec![(Handle::from_raw(6), 1000), (Handle::from_raw(0), -2)],
                creatures: vec![EngineStack {
                    slot: 1,
                    creature: Handle::from_raw(9),
                    count: 4,
                }],
            })),
            price: price(),
        },
    ];
    let mut out: Vec<DecisionView> = offers
        .into_iter()
        .map(|kind| DecisionView::Offer {
            experience: match &kind {
                EngineOfferKind::Quest { reward, .. } if reward.is_some() => 525,
                _ => 0,
            },
            offer: h3_adventure::Offer {
                hero,
                object_type,
                anchor,
                kind,
            },
            guards: None,
            asking: None,
        })
        .collect();
    // E24 L5 (v170): the monsters that ask gold, named exactly.
    out.push(DecisionView::Offer {
        offer: h3_adventure::Offer {
            hero,
            object_type,
            anchor,
            kind: EngineOfferKind::JoinForGold { price: price() },
        },
        guards: None,
        asking: Some((Handle::from_raw(9), 35)),
    });
    // E24 M8 T3b (v126): a guarded artifact's question with its guards' first stack.
    out.push(DecisionView::Offer {
        offer: h3_adventure::Offer {
            hero,
            object_type,
            anchor,
            kind: EngineOfferKind::Fight,
        },
        guards: Some(h3_game::GuardsSeen {
            creature: Handle::from_raw(9),
            count_word: 2,
        }),
        asking: None,
        experience: 0,
    });
    let primaries = [
        EnginePrimary::Attack,
        EnginePrimary::Defense,
        EnginePrimary::Power,
        EnginePrimary::Knowledge,
    ];
    out.extend(primaries.map(|primary| {
        DecisionView::LevelUp(LevelUpView {
            hero,
            level: 5,
            primary,
            offers: [Handle::from_raw(2), Handle::from_raw(14)],
            levels: [1, 3],
        })
    }));
    out.push(DecisionView::Meeting {
        heroes: [hero, HeroId::new(7)],
    });
    out.push(DecisionView::ArmyDialog {
        hero,
        group: stacks(2),
        mine: Some((object_type, anchor)),
    });
    out.push(DecisionView::ArmyDialog {
        hero,
        group: Vec::new(),
        mine: None,
    });
    let choice = |kind| {
        DecisionView::Choice(h3_adventure::Choice {
            hero,
            object_type,
            anchor,
            kind,
        })
    };
    out.push(choice(EngineChoiceKind::Chest {
        gold: (Handle::from_raw(6), 1000),
        experience: 500,
    }));
    out.push(choice(EngineChoiceKind::Primary {
        skills: [EnginePrimary::Attack, EnginePrimary::Knowledge],
        amount: 2,
        price: price(),
        leave: true,
    }));
    out.push(DecisionView::University {
        visit: h3_adventure::UniversityVisit {
            hero,
            place: h3_adventure::UniversityPlace::Object {
                object_type,
                anchor,
            },
            skills: vec![
                Handle::from_raw(1),
                Handle::from_raw(2),
                Handle::from_raw(3),
            ],
            price: price(),
        },
        slots: vec![
            EngineSlot::Known,
            EngineSlot::NoRoom,
            EngineSlot::Barred,
            EngineSlot::Open,
        ],
    });
    // E09 T59b1 (v88): a town's University.
    out.push(DecisionView::University {
        visit: h3_adventure::UniversityVisit {
            hero,
            place: h3_adventure::UniversityPlace::Town(TownId::new(3)),
            skills: vec![Handle::from_raw(14)],
            price: price(),
        },
        slots: vec![EngineSlot::Open],
    });
    out.push(DecisionView::Hire(HireView {
        target: h3_adventure::HireTarget::Hero(hero),
        source: h3_game::HireSeen::Object {
            object_type,
            anchor,
        },
        creatures: vec![h3_game::HireCreature {
            creature: Handle::from_raw(12),
            count: 7,
            cost: price(),
        }],
    }));
    // E09 T27 (protocol v59): a town's recruitment, at an upgraded index and at a Portal.
    let town = TownId::new(2);
    out.push(DecisionView::Hire(HireView {
        target: h3_adventure::HireTarget::Garrison(town),
        source: h3_game::HireSeen::Town { town, index: 8 },
        creatures: vec![
            h3_game::HireCreature {
                creature: Handle::from_raw(15),
                count: 4,
                cost: price(),
            },
            h3_game::HireCreature {
                creature: Handle::from_raw(14),
                count: 4,
                cost: price(),
            },
        ],
    }));
    out.push(DecisionView::Hire(HireView {
        target: h3_adventure::HireTarget::Garrison(town),
        source: h3_game::HireSeen::Portal { town },
        creatures: vec![],
    }));
    // E08 T114a2: a map garrison's exchange, armed and removable, and empty and not.
    out.push(DecisionView::Exchange {
        hero,
        object: (object_type, anchor),
        removable: true,
        army: stacks(3),
    });
    out.push(DecisionView::Exchange {
        hero,
        object: (object_type, anchor),
        removable: false,
        army: Vec::new(),
    });
    // E09 T39a: a map Tavern.
    out.push(DecisionView::Tavern {
        hero,
        object_type,
        anchor,
    });
    // E08 T133b (v75): a market with every screen and each list, and one with none.
    let lot = |give, take| h3_game::Lot { give, take };
    let r = Handle::from_raw;
    out.push(DecisionView::Market(h3_game::MarketView {
        hero: Some(hero),
        place: h3_game::MarketSeen::Object {
            object_type,
            anchor,
        },
        offers: h3_game::MarketOffers {
            screens: vec![
                h3_game::MarketScreen::Trade,
                h3_game::MarketScreen::Transfer,
                h3_game::MarketScreen::Sell,
                h3_game::MarketScreen::Buy,
                h3_game::MarketScreen::SellArtifact,
            ],
            count: 5,
            trades: vec![h3_game::TradeOffer {
                give: r(0),
                take: r(6),
                lot: lot(1, 75),
            }],
            sales: vec![h3_game::SaleOffer {
                slot: 2,
                lots: vec![(r(6), lot(1, 17)), (r(0), lot(14, 1))],
            }],
            stock: vec![
                h3_game::StockEntry {
                    artifact: Some(Handle::from_raw(41)),
                    prices: price(),
                },
                h3_game::StockEntry {
                    artifact: None,
                    prices: Vec::new(),
                },
            ],
            // E09 T58b (v86): a worn place's sale and a backpack place's.
            artifacts: vec![
                h3_game::ArtifactSaleOffer {
                    place: h3_game::ArtifactPlace::Worn(h3_game::Position(13)),
                    artifact: Handle::from_raw(41),
                    prices: price(),
                },
                h3_game::ArtifactSaleOffer {
                    place: h3_game::ArtifactPlace::Backpack(7),
                    artifact: Handle::from_raw(2),
                    prices: Vec::new(),
                },
            ],
        },
        recipients: vec![PlayerId::new(0), PlayerId::new(3)],
    }));
    out.push(DecisionView::Market(h3_game::MarketView {
        hero: Some(hero),
        place: h3_game::MarketSeen::Object {
            object_type,
            anchor,
        },
        offers: h3_game::MarketOffers::default(),
        recipients: Vec::new(),
    }));
    // E09 T58a1 (v85): a town's window without a hero.
    out.push(DecisionView::Market(h3_game::MarketView {
        hero: None,
        place: h3_game::MarketSeen::Town(TownId::new(3)),
        offers: h3_game::MarketOffers::default(),
        recipients: vec![PlayerId::new(1)],
    }));
    // E08 T134a (v76): an Altar with both screens and each list, and one with none.
    out.push(DecisionView::Altar(h3_game::AltarView {
        hero,
        object_type,
        anchor,
        offers: h3_game::AltarOffers {
            screens: h3_game::AltarScreens {
                artifacts: true,
                creatures: true,
            },
            places: 23,
            artifacts: vec![
                h3_game::AltarArtifact {
                    place: h3_game::ArtifactPlace::Worn(h3_game::Position(17)),
                    artifact: Handle::from_raw(0),
                    experience: None,
                },
                h3_game::AltarArtifact {
                    place: h3_game::ArtifactPlace::Backpack(63),
                    artifact: Handle::from_raw(41),
                    experience: Some(3150),
                },
            ],
            stacks: vec![h3_game::AltarStack {
                slot: 6,
                each: 625,
                most: 4,
                experience: 2625,
            }],
            to_next_level: 1200,
        },
    }));
    out.push(DecisionView::Altar(h3_game::AltarView {
        hero,
        object_type,
        anchor,
        offers: h3_game::AltarOffers::default(),
    }));
    // E08 T134b1 (v77): a Hill Fort with a row of each state, and one with none.
    let gold = Handle::from_raw(6);
    let row = |slot, upgrade: Option<u16>, price: Vec<_>, state| h3_game::HillFortRowView {
        row: h3_game::HillFortRow {
            slot,
            creature: Handle::from_raw(13),
            count: 10,
            upgrade: upgrade.map(Handle::from_raw),
            price,
        },
        state,
    };
    out.push(DecisionView::HillFort(h3_game::HillFortView {
        hero,
        object_type,
        anchor,
        rows: vec![
            row(
                0,
                Some(14),
                vec![(gold, 125), (Handle::from_raw(5), 2)],
                h3_game::HillFortState::Affordable,
            ),
            row(3, None, vec![], h3_game::HillFortState::NoUpgrade),
            row(
                6,
                Some(26),
                vec![(gold, 56_250)],
                h3_game::HillFortState::TooDear,
            ),
        ],
        all: vec![(gold, 56_375), (Handle::from_raw(5), 2)],
        all_state: h3_game::HillFortState::TooDear,
    }));
    out.push(DecisionView::HillFort(h3_game::HillFortView {
        hero,
        object_type,
        anchor,
        rows: Vec::new(),
        all: Vec::new(),
        all_state: h3_game::HillFortState::NoUpgrade,
    }));
    // F5 (v112): a walk in progress.
    out.push(DecisionView::Walk { hero });
    out
}

/// A whole observation with every optional part present, over the hand-built adventure map.
/// The heroes' looks back in the engine's types (v114).
fn looks_back(l: &HeroLooks) -> h3_game::HeroLooks {
    let look = |l: &HeroLook| h3_game::HeroLook {
        name: l.name.clone(),
        portrait: l.portrait,
    };
    h3_game::HeroLooks {
        types: l
            .types
            .iter()
            .map(|t| (Handle::from_raw(t.hero_type), look(&t.look)))
            .collect(),
        heroes: l
            .heroes
            .iter()
            .map(|h| (HeroId::new(h.hero), look(&h.look)))
            .collect(),
    }
}

// covers: GAM-HER-006
#[test]
fn a_heros_look_on_the_wire_is_its_own_over_its_types() {
    let looks = observation(&every_game_part(None, MonthKind::Normal)).hero_looks;
    let look = |name: Option<&str>, portrait| HeroLook {
        name: name.map(std::string::String::from),
        portrait,
    };
    // Hero 5 of type 3: its own name and portrait; hero 4 of type 3: its own portrait over the
    // type's name; hero 4 of type 150: the type's name alone; hero 6 of type 3: the type's; hero
    // 6 of type 7: none; hero 5 of type 7: its own alone.
    assert_eq!(looks.of(5, 3), look(Some("Lord Haart II"), Some(155)));
    assert_eq!(looks.of(5, 7), look(Some("Lord Haart II"), Some(155)));
    assert_eq!(looks.of(4, 3), look(Some("Ser Pent"), Some(0)));
    assert_eq!(looks.of(4, 150), look(Some("Ölaf"), Some(0)));
    assert_eq!(looks.of(6, 3), look(Some("Ser Pent"), Some(17)));
    assert_eq!(looks.of(6, 7), HeroLook::default());
}

/// The heroes' looks with every field present and absent (v114, GAM-HER-006).
fn looks() -> h3_game::HeroLooks {
    let look = |name: Option<&str>, portrait| h3_game::HeroLook {
        name: name.map(std::string::String::from),
        portrait,
    };
    h3_game::HeroLooks {
        types: vec![
            (Handle::from_raw(3), look(Some("Ser Pent"), Some(17))),
            (Handle::from_raw(150), look(Some("Ölaf"), None)),
        ],
        heroes: vec![
            (HeroId::new(4), look(None, Some(0))),
            (HeroId::new(5), look(Some("Lord Haart II"), Some(155))),
        ],
    }
}

/// An own hero's facts with a morale and a luck change and cap of every source and side and two
/// stacks (v108).
fn facts() -> h3_game::HeroFacts {
    use h3_content::Affects as A;
    use h3_contracts::{BattleEffect as E, EffectSource as S};
    h3_game::HeroFacts {
        primary: [0, 99, 1, 42],
        morale: -128,
        luck: 127,
        mana_max: u16::MAX,
        alliance: true,
        morale_luck: vec![
            E::Morale {
                amount: 1,
                affects: A::Own,
                source: S::Skill {
                    skill: Handle::from_raw(3),
                    level: 2,
                },
            },
            E::Luck {
                amount: -1,
                affects: A::Enemy,
                source: S::Artifact(Handle::from_raw(9)),
            },
            E::MoraleAtMost {
                value: 0,
                affects: A::Both,
                source: S::Specialty,
            },
            E::LuckAtMost {
                value: 0,
                affects: A::Own,
                source: S::Visit { mark: 1 },
            },
            E::Morale {
                amount: 2,
                affects: A::Own,
                source: S::Building {
                    faction: Handle::from_raw(2),
                    index: 21,
                },
            },
            E::Luck {
                amount: 1,
                affects: A::Own,
                source: S::Temporary,
            },
        ],
        stacks: vec![
            h3_game::StackFacts {
                slot: 0,
                attack: 7,
                defense: 9,
                damage: [2, 3],
                health: 15,
                speed: 6,
                morale: 4,
                luck: -1,
            },
            h3_game::StackFacts {
                slot: 4,
                attack: 300,
                defense: 0,
                damage: [40, 50],
                health: 1000,
                speed: 255,
                morale: -128,
                luck: 3,
            },
        ],
    }
}

pub(super) fn every_game_part(
    decision: Option<DecisionView>,
    month: MonthKind,
) -> h3_game::GameObservation {
    let p = h3_adventure::Pos::new;
    let (ruleset, state) = super::battle();
    let details = h3_heroes::HeroDetails {
        hero_type: Handle::from_raw(33),
        level: 6,
        experience: 4500,
        offered: h3_heroes::OfferLevels {
            wisdom: 3,
            school: 5,
        },
        primary: [2, 1, 3, 4],
        skills: vec![(Handle::from_raw(7), 2), (Handle::from_raw(21), 1)],
        worn: vec![
            None,
            Some(Handle::from_raw(40).into()),
            Some(h3_heroes::ArtifactInstance::scroll(
                Handle::from_raw(1),
                Handle::from_raw(15),
            )),
        ],
        backpack: vec![Handle::from_raw(55).into()],
        spells: vec![Handle::from_raw(10), Handle::from_raw(12)],
        mana: 30,
    };
    let town = |fort, top: bool| TownView {
        town: TownId::new(2),
        anchor: p(9, 9, 0),
        owner: top.then_some(PlayerId::new(1)),
        faction: Handle::from_raw(4),
        // E09 T88 (v137): a map's name, or a listed one with its place.
        name: std::string::String::from(if top { "Arran" } else { "Castellatus" }),
        listed: (!top).then_some((Handle::from_raw(4), 0)),
        fort,
        capitol: top,
        built_today: !top,
        garrison: GarrisonView {
            level: if top { 3 } else { 1 },
            stacks: vec![GarrisonStackView {
                creature: Handle::from_raw(8),
                count_word: top.then_some(2),
                count: top.then_some(14),
            }],
            army: top.then(|| stacks(1)),
        },
        owner_facts: top.then(|| TownOwnerView {
            hall: 4,
            income: price(),
            garrison_hero: true,
        }),
        buildings: top.then(|| TownBuildingsView {
            built: set_back(1 << 63 | 0b1011),
            forbidden: set_back(1 << 5),
            available: h3_game::Counts::of(&[14, 0, 9, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 32_767], 14),
            portal: Some(h3_game::Summoned {
                creature: Handle::from_raw(8),
                count: 6,
            }),
            // E09 T47b: two spells at level 1, one at level 5, the Aurora built.
            guild: GuildSlots::EMPTY
                .with(0, 0, Handle::from_raw(9))
                .with(0, 1, Handle::from_raw(2))
                .with(4, 0, Handle::from_raw(64)),
            aurora: true,
            vortex: false,
            // E09 T68b: the Pond's week, 3 of the resource of handle 5.
            pond: Some(h3_game::PondDraw {
                resource: Handle::from_raw(5),
                amount: 3,
            }),
            // E24 M7 T4d1 (MCL-Q305): a town by the sea.
            water: true,
        }),
    };
    let garrison = |anchor, owner: Option<u8>, level: u8| {
        let ours = owner == Some(1);
        MapGarrisonView {
            object_type: Handle::from_raw(if ours { 33 } else { 219 }),
            anchor,
            owner: owner.map(PlayerId::new),
            garrison: GarrisonView {
                level,
                stacks: (level > 0)
                    .then(|| GarrisonStackView {
                        creature: Handle::from_raw(8),
                        count_word: (level >= 2).then_some(2),
                        count: (level >= 3).then_some(14),
                    })
                    .into_iter()
                    .collect(),
                army: ours.then(|| stacks(1)),
            },
            removable: ours.then_some(false),
        }
    };
    h3_game::GameObservation {
        viewer: PlayerId::new(1),
        day: 30,
        month,
        // A building's week of a level without an upgrade (E09 T26a2).
        week: WeekKind::of([Handle::from_raw(42)], 15),
        // E24 L5 (v170): the month's name kept beside it.
        month_name: Some(9),
        week_name: None,
        players: vec![
            // E10 T4 (v92): a computer defeated by the days, a human not defeated.
            PlayerView {
                colour: 0,
                team: 1,
                acting: false,
                human: false,
                defeated: Some(h3_game::Defeat {
                    day: 12,
                    why: h3_game::DefeatReason::DaysOut,
                }),
                // E10 T15c (v110): a handicap and a drawn bonus each (every value:
                // `each_handicap_and_drawn_bonus_maps_back_and_round_trips`).
                handicap: h3_game::Handicap::Mild,
                bonus: Some(h3_game::Bonus::Gold),
                faction: None,
            },
            PlayerView {
                colour: 3,
                team: 0,
                acting: true,
                human: true,
                defeated: None,
                handicap: h3_game::Handicap::Severe,
                bonus: Some(h3_game::Bonus::Resource),
                // E24 M6 T9 (v166): the viewer's own.
                faction: Some(Handle::from_raw(8)),
            },
        ],
        turn_group: vec![PlayerId::new(1)],
        treasury: vec![20, 5, 10, 5, 5, 5, 7500],
        events_today: vec![0, 2],
        decision,
        trade: None,
        heroes: vec![
            h3_game::HeroInfo {
                id: HeroId::new(4),
                hero_type: Handle::from_raw(33),
                details: Some(Arc::new(details)),
                quick: None,
                // E24 M6 T1b1 (v108): its facts, every kind of morale and luck effect.
                facts: Some(facts()),
            },
            h3_game::HeroInfo {
                id: HeroId::new(9),
                hero_type: Handle::from_raw(70),
                details: None,
                // E12 T32 (v146): another player's hero's quick view at level 2, its facts and
                // its stacks' words and counts.
                quick: Some(h3_game::HeroQuickView {
                    level: 2,
                    stacks: vec![
                        GarrisonStackView {
                            creature: Handle::from_raw(5),
                            count_word: Some(1),
                            count: Some(7),
                        },
                        GarrisonStackView {
                            creature: Handle::from_raw(9),
                            count_word: Some(4),
                            count: Some(60),
                        },
                    ],
                    facts: Some(h3_game::QuickFacts {
                        primary: [3, 1, 2, 4],
                        mana: 40,
                        morale: -2,
                        luck: 4,
                    }),
                    army: None,
                }),
                facts: None,
            },
        ],
        // A disposed hero's name and portrait, one with a name alone, and two heroes' own: one a
        // portrait alone (v114, GAM-HER-006).
        hero_looks: Arc::new(looks()),
        // The viewer's two heroes on the map in its list's order, not by id (E08 T141a, GAM-HER-003).
        hero_list: vec![HeroId::new(5), HeroId::new(4)],
        adventure: every_part(),
        towns: vec![
            town(FortLevel::None, false),
            town(FortLevel::Fort, true),
            town(FortLevel::Citadel, false),
            town(FortLevel::Castle, true),
        ],
        // E08 T114b: in object order, not the wire's: an own one by slot with its removable
        // flag, another's at a tavern level, a neutral one at level 0.
        // E24 L5 (v170): the viewer's own, in its list's order.
        town_list: vec![TownId::new(3), TownId::new(1)],
        garrisons: vec![
            garrison(p(9, 4, 0), Some(1), 3),
            garrison(p(3, 4, 0), Some(0), 2),
            garrison(p(3, 2, 1), None, 0),
        ],
        // E09 T37a: an empty slot 0 and a tavern hero with every part in slot 1.
        tavern: [
            None,
            Some(h3_game::TavernHeroView {
                hero: h3_game::TavernHero {
                    id: HeroId::new(44),
                    hero_type: Handle::from_raw(17),
                    level: 1,
                    experience: 62,
                    primary: [2, 1, 1, 1],
                    mana: 10,
                    carried: 7,
                    formation: EngineFormation::Tight,
                    tactics: false,
                },
                army: vec![EngineStack {
                    slot: 0,
                    creature: Handle::from_raw(3),
                    count: 21,
                }],
                skills: vec![(Handle::from_raw(1), 2)],
                artifacts: vec![
                    (
                        h3_heroes::ArtifactPlace::Worn(h3_heroes::Position(13)),
                        h3_heroes::ArtifactInstance {
                            artifact: Handle::from_raw(4),
                            spell: None,
                        },
                    ),
                    (
                        h3_heroes::ArtifactPlace::Backpack(4),
                        h3_heroes::ArtifactInstance {
                            artifact: Handle::from_raw(1),
                            spell: Some(Handle::from_raw(9)),
                        },
                    ),
                ],
            }),
        ],
        battle: Some(h3_battle::observe(&state, &ruleset, BattleSide::Attacker)),
        // E10 T4 (v92): the viewer's days and a conquest's result.
        days_without_town: Some(3),
        // E24 M8 T6c (v148): the viewer's Quick Combat on.
        quick_combat: true,
        bonus_artifact: Some(h3_game::BonusArtifact {
            hero: HeroId::new(1),
            artifact: Handle::from_raw(94),
            place: h3_heroes::ArtifactPlace::Worn(h3_heroes::Position(6)),
        }),
        result: Some(h3_game::GameResult {
            winner: Some(0),
            why: h3_game::EndReason::Conquest,
        }),
        // E10 T10a2b (v95): a transport and the time.
        conditions: h3_game::ConditionsView {
            victory: VictoryView::Special {
                goal: GoalView::Transport {
                    artifact: Handle::from_raw(5),
                    town: TownId::new(1),
                },
                standard_also: true,
                computers_too: false,
            },
            loss: LossView::Time { days: 90 },
        },
        // E10 T10c (v100): the viewer's score of the conquest.
        score: Some(h3_game::Score {
            base: 224,
            total: 291,
        }),
        // E24 M8 T10 (v163): the town the end's box names.
        end_town: Some(h3_game::EndTown {
            name: "Dorn".into(),
            listed: Some((Handle::from_raw(2), 5)),
        }),
        // E09 T81b1 (v125): the viewer's count of the Obelisks, 2 of 5.
        obelisks: h3_game::ObeliskCount {
            visited: 2,
            numbered: 5,
        },
        // E12 T17 (v136): the viewer's quest log, every mission.
        quests: every_quest(),
    }
}

#[test]
fn every_part_of_the_game_maps_back_and_round_trips() {
    let months = [
        MonthKind::Normal,
        MonthKind::Creature(Handle::from_raw(13)),
        MonthKind::Plague,
    ];
    let cases = every_decision()
        .into_iter()
        .map(Some)
        .chain([None])
        .zip(months.into_iter().cycle());
    for (decision, month) in cases {
        let mut o = every_game_part(decision, month);
        let wire = observation(&o);
        in_tile_order(&mut o.adventure.objects);
        in_place_order(&mut o.garrisons);
        assert_eq!(inverse_game(&wire, o.battle.clone()), o);
        round_trips(&wire);
    }
    // Without a battle, in a trade (v161).
    let mut o = h3_game::GameObservation {
        battle: None,
        trade: Some(h3_game::Trade {
            heroes: [HeroId::new(4), HeroId::new(9)],
            players: [PlayerId::new(1), PlayerId::new(0)],
            visited: true,
        }),
        ..every_game_part(None, MonthKind::Normal)
    };
    let wire = observation(&o);
    in_tile_order(&mut o.adventure.objects);
    in_place_order(&mut o.garrisons);
    assert_eq!(inverse_game(&wire, None), o);
    // E10 T3b1 (v89, GAM-TEM-003): a meeting's ally's hero, hero 9, with the details and the army
    // its visitor's owner sees.
    let mut o = every_game_part(None, MonthKind::Normal);
    let own = o.heroes[0].details.clone();
    let met = o
        .heroes
        .iter_mut()
        .find(|info| info.id == HeroId::new(9))
        .unwrap();
    met.details = own;
    // Since v146 the meeting's ally's hero's army is its quick view's (GAM-TEM-004).
    met.quick.as_mut().unwrap().army = Some(stacks(2));
    let wire = observation(&o);
    let army = wire.heroes[1].quick.as_ref().and_then(|q| q.army.as_ref());
    assert_eq!(army.map(Vec::len), Some(2));
    in_tile_order(&mut o.adventure.objects);
    in_place_order(&mut o.garrisons);
    assert_eq!(inverse_game(&wire, o.battle.clone()), o);
    round_trips(&wire);
}

/// E10 T15c (v110, GAM-HCP-001, GAM-BON-001): each handicap and each drawn bonus, and none,
/// map back and round-trip.
#[test]
fn each_handicap_and_drawn_bonus_maps_back_and_round_trips() {
    use h3_game::{Bonus, Handicap};
    for (handicap, bonus) in [
        (Handicap::None, None),
        (Handicap::Mild, Some(Bonus::Artifact)),
        (Handicap::Severe, Some(Bonus::Gold)),
        (Handicap::None, Some(Bonus::Resource)),
    ] {
        let mut o = every_game_part(None, MonthKind::Normal);
        o.players[1].handicap = handicap;
        o.players[1].bonus = bonus;
        let wire = observation(&o);
        in_tile_order(&mut o.adventure.objects);
        in_place_order(&mut o.garrisons);
        assert_eq!(inverse_game(&wire, o.battle.clone()), o);
        round_trips(&wire);
    }
}

/// The game's end on the wire (E10 T4, v92): each defeat's reason, each result's, with and
/// without a winner, and none of them; the observation maps back and round-trips.
#[test]
fn the_games_end_maps_back_and_round_trips() {
    let ends = [
        (
            Some(h3_game::DefeatReason::NoHeroNoTown),
            None,
            Some(h3_game::GameResult {
                winner: None,
                why: h3_game::EndReason::NoHumanLeft,
            }),
        ),
        (
            Some(h3_game::DefeatReason::DaysOut),
            Some(0),
            Some(h3_game::GameResult {
                winner: Some(1),
                why: h3_game::EndReason::NoHumanLeft,
            }),
        ),
        (None, Some(7), None),
    ];
    // E10 T10b1a (v96): every goal's kind, both losses' and the time's.
    let goals = [
        h3_game::GoalKind::Artifact,
        h3_game::GoalKind::Creatures,
        h3_game::GoalKind::Resources,
        h3_game::GoalKind::Upgrade,
        h3_game::GoalKind::Grail,
        h3_game::GoalKind::Hero,
        h3_game::GoalKind::Capture,
        h3_game::GoalKind::Monster,
        h3_game::GoalKind::Dwellings,
        h3_game::GoalKind::Mines,
        h3_game::GoalKind::Transport,
    ];
    let conditions = (goals.into_iter().map(|goal| h3_game::GameResult {
        winner: Some(1),
        why: h3_game::EndReason::Goal {
            goal,
            player: PlayerId::new(2),
        },
    }))
    .chain(
        [h3_game::LossKind::Town, h3_game::LossKind::Hero].map(|loss| h3_game::GameResult {
            winner: None,
            why: h3_game::EndReason::Lost {
                loss,
                player: PlayerId::new(3),
            },
        }),
    )
    .chain([h3_game::GameResult {
        winner: None,
        why: h3_game::EndReason::TimeOut,
    }])
    .map(|result| (None, None, Some(result)));
    for (why, days, result) in ends.into_iter().chain(conditions) {
        let mut o = h3_game::GameObservation {
            battle: None,
            days_without_town: days,
            quick_combat: false,
            result,
            ..every_game_part(None, MonthKind::Normal)
        };
        o.players[1].defeated = why.map(|why| h3_game::Defeat { day: 40, why });
        let wire = observation(&o);
        assert_eq!(
            (
                wire.players[1].defeated.map(|d| d.day),
                wire.days_without_town
            ),
            (why.map(|_| 40), days)
        );
        in_tile_order(&mut o.adventure.objects);
        in_place_order(&mut o.garrisons);
        assert_eq!(inverse_game(&wire, None), o);
        round_trips(&wire);
    }
}

/// The scenario's conditions on the wire (E10 T10a2b, v95; GAM-VIC-001): every goal with and
/// without the flags, every loss; the observation maps back and round-trips, a goal's monster
/// named by nothing.
#[test]
fn the_conditions_map_back_and_round_trip() {
    let town = TownId::new;
    let goals = [
        GoalView::Artifact(Handle::from_raw(7)),
        GoalView::Creatures {
            creature: Handle::from_raw(12),
            count: 300,
        },
        GoalView::Resources {
            resource: Handle::from_raw(6),
            amount: 100_000,
        },
        GoalView::Upgrade {
            town: town(2),
            hall: 1,
            fort: 2,
        },
        GoalView::Grail { town: None },
        GoalView::Grail {
            town: Some(town(3)),
        },
        GoalView::Hero(Some(Handle::from_raw(40))),
        GoalView::Hero(None),
        GoalView::Capture(town(0)),
        GoalView::Monster,
        GoalView::Dwellings,
        GoalView::Mines,
        GoalView::Transport {
            artifact: Handle::from_raw(128),
            town: town(1),
        },
    ];
    let victories = goals
        .into_iter()
        .zip([(false, true), (true, false)].into_iter().cycle())
        .map(
            |(goal, (standard_also, computers_too))| VictoryView::Special {
                goal,
                standard_also,
                computers_too,
            },
        )
        .chain([VictoryView::Standard]);
    let losses = [
        LossView::Standard,
        LossView::Town(town(4)),
        LossView::Hero(Some(Handle::from_raw(9))),
        LossView::Hero(None),
        LossView::Time { days: 112 },
    ];
    for (victory, loss) in victories.zip(losses.into_iter().cycle()) {
        let mut o = h3_game::GameObservation {
            battle: None,
            conditions: h3_game::ConditionsView { victory, loss },
            ..every_game_part(None, MonthKind::Normal)
        };
        let wire = observation(&o);
        assert_eq!(
            matches!(
                victory,
                VictoryView::Special {
                    goal: GoalView::Monster,
                    ..
                }
            ),
            matches!(
                wire.conditions.victory,
                Victory::Special {
                    goal: Goal::Monster {},
                    ..
                }
            )
        );
        in_tile_order(&mut o.adventure.objects);
        in_place_order(&mut o.garrisons);
        assert_eq!(inverse_game(&wire, None), o);
        round_trips(&wire);
    }
}

#[test]
fn the_games_json_is_serdes_default_form() {
    assert_eq!(text(&Month::Plague {}), r#"{"Plague":{}}"#);
    assert_eq!(
        text(&Decision::Meeting { heroes: [4, 7] }),
        r#"{"Meeting":{"heroes":[4,7]}}"#
    );
    assert_eq!(text(&OfferKind::Pass {}), r#"{"Pass":{}}"#);
    assert_eq!(text(&SlotState::NoRoom), r#""NoRoom""#);
    // E10 T4 (v92).
    assert_eq!(
        text(&Defeat {
            day: 9,
            why: DefeatReason::DaysOut
        }),
        r#"{"day":9,"why":"DaysOut"}"#
    );
    assert_eq!(
        text(&GameResult {
            winner: None,
            why: EndReason::NoHumanLeft
        }),
        r#"{"winner":null,"why":"NoHumanLeft"}"#
    );
    assert_eq!(
        text(&GameResult {
            winner: Some(0),
            why: EndReason::Goal {
                goal: GoalKind::Resources,
                player: 1
            }
        }),
        r#"{"winner":0,"why":{"Goal":{"goal":"Resources","player":1}}}"#
    );
    assert_eq!(
        text(&EndReason::Lost {
            loss: LossKind::Hero,
            player: 2
        }),
        r#"{"Lost":{"loss":"Hero","player":2}}"#
    );
    assert_eq!(text(&EndReason::TimeOut), r#""TimeOut""#);
    // E10 T15c (v110): a player's handicap and drawn bonus.
    assert_eq!(
        text(&Player {
            colour: 2,
            team: 1,
            acting: false,
            human: true,
            defeated: None,
            handicap: Handicap::Severe,
            bonus: Some(StartBonus::Resource),
            // E24 M6 T9 (v166).
            faction: Some(8),
        }),
        r#"{"colour":2,"team":1,"acting":false,"human":true,"defeated":null,"handicap":"Severe","bonus":"Resource","faction":8}"#
    );
    assert_eq!(
        text(&HireTarget::Hero { hero: 4 }),
        r#"{"Hero":{"hero":4}}"#
    );
    // E10 T10a2b (v95).
    assert_eq!(
        text(&Conditions {
            victory: Victory::Special {
                goal: Goal::Monster {},
                standard_also: true,
                computers_too: false,
            },
            loss: Loss::Time { days: 90 },
        }),
        r#"{"victory":{"Special":{"goal":{"Monster":{}},"standard_also":true,"computers_too":false}},"loss":{"Time":{"days":90}}}"#
    );
    assert_eq!(
        text(&Conditions {
            victory: Victory::Standard {},
            loss: Loss::Hero { hero_type: Some(3) },
        }),
        r#"{"victory":{"Standard":{}},"loss":{"Hero":{"hero_type":3}}}"#
    );
}
