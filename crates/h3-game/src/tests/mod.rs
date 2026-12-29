//! Tests of the game's rules bundle and setup (E08 T6a); the state, the starting armies' draw
//! and the turns in `state.rs` (T6b); the observation and the projection in `observe.rs`
//! (T8b1); the legal commands in `legal.rs` (T8b2a); the pending decisions in `decisions.rs`
//! (T14b); battles in `battles.rs` (T19a); the level-ups in play in `level_ups.rs` (T30); the
//! system actor's own commands in `system.rs` (E16 M5 T14). The rulesets are built in code (an application crate
//! takes no pack adapter as a dev-dependency).

mod aftermath;
mod allies;
mod altar;
mod banks;
mod battles;
mod calendar;
mod casts;
mod conditions;
mod day;
mod decisions;
mod defeat;
mod disguise;
mod dwellings;
mod end;
mod events;
mod exchanges;
mod factory;
mod facts;
mod garrisons;
pub(crate) mod glance;
mod goals;
mod handover;
mod held;
mod heroes;
mod hill_fort;
mod hiring;
mod income;
mod information;
mod jumps;
mod kinds;
mod legal;
mod level_ups;
pub(crate) mod levels;
mod manage;
mod markets;
mod mines;
mod moments;
mod monsters;
mod moves;
mod observe;
mod quest_log;
mod quest_records;
mod quests;
mod quick_battles;
mod quick_combat;
mod records;
mod rests;
mod revisits;
mod rewards;
mod scenario;
mod score;
mod shipyards;
mod specialty;
mod start;
mod state;
mod system;
mod tile_glance;
mod trades;
mod visions;
mod visitables;
mod walks;
pub(crate) mod world;
mod world_grail;

extern crate std;

use std::string::ToString;
use std::vec;
use std::vec::Vec;

use alloc::sync::Arc;
use core::num::{NonZeroU8, NonZeroU16, NonZeroU32};

use h3_adventure::{
    AdventurePack, AdventureParamsDef, AdventureRuleset, ArmyError, BattleTerrainsDef,
    CalendarParams, ChestDef, FindContentDef, FindDef, GiftDef, Gives, MapSetup, MonolithWay,
    MonsterParamsDef, ObjectKindDef, ObjectTypeDef, OnceBonus, Passage, PickupDef, Pos,
    PrimarySkill, PyramidDef, SetupError, StandError, StartingResourcesDef, TerrainMovementDef,
    TileSetup, Visit,
};
use h3_content::{
    ArtifactClass, ArtifactDef, ArtifactSlotDef, ArtifactTypeId, ContentKey, ContentPack,
    CreatureDef, CreatureInfoDef, CreatureTypeId, FactionDef, Formation, HeroClassDef, HeroEffect,
    HeroParamsDef, HeroTypeDef, HeroTypeId, PackManifest, ProfileDef, RaisedCreature, ResourceDef,
    Ruleset, SecondarySkillDef, SkillId, SpellCategory, SpellDef, SpellId, SpellSchoolDef,
    StartingStackDef, TerrainDef, TerrainId,
};
use h3_content_battle::{
    AbilityDef, BattleCreatureDef, BattlePack, BattleParamsDef, BattleRuleset, BattleSpellDef,
    BattlefieldDef, ObstacleDef, SpellAi, SpellMagic, SpellPolarity, SurrenderDef,
};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_towns::{
    BuildingDef, BuildingRoles, CreatureLineDef, Dwelling, GarrisonRow, Moat, TownDef, TownPack,
    TownParamsDef, TownRuleset,
};

use super::*;
use crate::treasury::Treasuries;

/// A command's events but the heroes' movement changes it tells last (SRV-Q26 (b), [`apply`]),
/// which `tests::moves` checks, and (E10 T4) the days without a town a check tells
/// ([`undated`]): for a test of the command's other events. The movement changes come after every
/// other event of each command in `events`.
pub(crate) fn moved(events: Vec<GameEvent>) -> Vec<GameEvent> {
    undated(events)
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::Adventure(h3_adventure::AdventureEvent {
                    kind: h3_adventure::AdventureEventKind::MovementChanged { .. },
                    ..
                })
            )
        })
        .collect()
}

/// A hero of `owner` on `pos` with nine imps, which no test moves (E10 T4): it keeps its owner in
/// the game when the owner's other heroes leave the map in a test that is not the end's
/// (GAM-END-001: [`setup`]'s players hold no town). Placed last, so the other heroes' ids and
/// setup draws stay; a Loner, so Orrin's status in the pool is the tests' heroes'.
pub(crate) fn bystander(owner: PlayerId, pos: Pos) -> GameHeroSetup {
    GameHeroSetup {
        hero_type: Some(HeroTypeId::from_raw(1)),
        owner,
        pos,
        army: HeroArmy::Custom(vec![ArmyStack {
            slot: 0,
            creature: IMP,
            count: 9,
        }]),
        formation: Formation::Loose,
        details: HeroDetailsSetup::default(),
        patrol: None,
    }
}

/// Keeps `state`'s players in the game for a test of a long run of days that is not the end's
/// (E10 T4; `tests::end`'s): [`setup`]'s players hold no town, so each would be out after seven
/// of its turns (GAM-END-002); their days are set back to 7, which no check tells (each turn
/// start still tells them: [`undated`]).
pub(crate) fn keep_days(state: &mut GameState) {
    for raw in (0..=u8::MAX).take(state.players()) {
        state.set_days_without_town(PlayerId::new(raw), Some(7));
    }
}

/// `events` but the days without a town (GAM-END-002, E10 T4: [`GameEvent::LastTownLost`],
/// [`GameEvent::DaysLeft`]), which `tests::end` checks: [`setup`]'s players hold no town, so the
/// first check after a command sets both players' days and each later turn start tells them.
pub(crate) fn undated(events: Vec<GameEvent>) -> Vec<GameEvent> {
    events
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::LastTownLost { .. } | GameEvent::DaysLeft { .. }
            )
        })
        .collect()
}

/// `events` but the quick views told after the command (E12 T32, ADV-INF-007:
/// [`GameEvent::HeroGlanced`], [`GameEvent::HeroStackGlanced`]), which `tests::glance`,
/// `tests::allies` and `h3-map`'s view properties check: [`setup`]'s two heroes stand in each
/// other's sight, so a change to either's army or facts tells the other player its view.
pub(crate) fn unglanced(events: Vec<GameEvent>) -> Vec<GameEvent> {
    events
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                GameEvent::HeroGlanced { .. } | GameEvent::HeroStackGlanced { .. }
            )
        })
        .collect()
}

/// The dig of the hero `hero` (E09 T82, TWN-DIG-001): listed for each hero with all its day's
/// points on a diggable tile, after `EndTurn`, the boats and the revisits.
pub(crate) fn dig(hero: u16) -> GameCommand {
    GameCommand::Adventure(h3_adventure::AdventureCommand::Dig {
        hero: HeroId::new(hero),
    })
}

pub(crate) fn key(text: &str) -> ContentKey {
    ContentKey::parse(text).unwrap()
}

fn creature(k: &str, speed: u8) -> CreatureDef {
    CreatureDef {
        key: key(k),
        speed,
        info: CreatureInfoDef::default(),
    }
}

fn war_machine(k: &str) -> CreatureDef {
    CreatureDef {
        info: CreatureInfoDef {
            flags: vec!["war_machine".into()],
            ..CreatureInfoDef::default()
        },
        ..creature(k, 0)
    }
}

pub(crate) fn manifest() -> PackManifest {
    PackManifest {
        id: "t".into(),
        version: "1".into(),
        depends: vec![],
    }
}

pub(crate) fn hero_type(k: &str, army: &[(&str, [u16; 2])], war_machines: &[&str]) -> HeroTypeDef {
    HeroTypeDef {
        key: key(k),
        name: "Hero".into(),
        class: key("t:knight"),
        skills: vec![],
        spell_book: false,
        spells: vec![],
        army: army
            .iter()
            .map(|(c, count)| StartingStackDef {
                creature: key(c),
                count: *count,
            })
            .collect(),
        war_machines: war_machines.iter().map(|m| key(m)).collect(),
        specialty: vec![],
    }
}

/// A core ruleset: the terrains `t:grass`, `t:rock` and (E08 T84b2) `t:water`, the creatures `t:imp` (speed 5, 50
/// gold), `t:gog` (speed 2, 100 gold) and the war machine `t:cart`, and the hero types `t:orrin` (imp 2-5, gog
/// 1-3), `t:loner` (no army), `t:crowd` (three stacks) and `t:gunner` (imp 1-1, the cart, gog
/// 2-2), in that order; `extra` adds a creature. The profile `t:faithful` enables no quirk,
/// `t:tile` ADV-QUIRK-5's (E08 T19a).
fn core(extra: bool) -> Ruleset {
    core_with(extra, "t:faithful")
}

/// [`core`] with the profile `profile`.
fn core_with(extra: bool, profile: &str) -> Ruleset {
    Ruleset::compile(&[core_pack(extra)], profile).unwrap()
}

/// [`core`]'s pack, before it compiles (E08 T20b2: the monsters' tests give it AI values).
pub(crate) fn core_pack(extra: bool) -> ContentPack {
    // The imp costs 50 gold and the gog 100: a surrender's price (E08 T19a).
    let costing = |k: &str, speed, gold| CreatureDef {
        info: CreatureInfoDef {
            cost: vec![(key("t:gold"), gold)],
            ..CreatureInfoDef::default()
        },
        ..creature(k, speed)
    };
    let mut creatures = vec![
        costing("t:imp", 5, 50),
        costing("t:gog", 2, 100),
        war_machine("t:cart"),
    ];
    if extra {
        creatures.push(creature("t:elf", 5));
    }
    ContentPack {
        terrains: ["t:grass", "t:rock", "t:water"]
            .iter()
            .map(|k| TerrainDef {
                key: key(k),
                name: "Terrain".into(),
            })
            .collect(),
        creatures,
        factions: vec![FactionDef {
            key: key("t:town"),
            name: "Town".into(),
            native_terrain: None,
        }],
        hero_classes: vec![HeroClassDef {
            key: key("t:knight"),
            name: "Knight".into(),
            faction: key("t:town"),
            primary: [1, 1, 1, 1],
            primary_gain: [[25, 25, 25, 25], [25, 25, 25, 25]],
            // E08 T29: every skill may be offered at a level-up.
            skill_weights: vec![
                (key("t:wits"), 4),
                (key("t:lore"), 3),
                (key("t:dark"), 2),
                (key("t:sense"), 1),
            ],
            offer_intervals: [6, 4],
        }],
        heroes: vec![
            hero_type("t:orrin", &[("t:imp", [2, 5]), ("t:gog", [1, 3])], &[]),
            hero_type("t:loner", &[], &[]),
            hero_type(
                "t:crowd",
                &[("t:imp", [1, 1]), ("t:imp", [1, 1]), ("t:gog", [1, 1])],
                &[],
            ),
            hero_type(
                "t:gunner",
                &[("t:imp", [1, 1]), ("t:gog", [2, 2])],
                &["t:cart"],
            ),
            // A spell book and Expert Wits (E08 T18b).
            HeroTypeDef {
                skills: vec![(key("t:wits"), 3)],
                spell_book: true,
                ..hero_type("t:sage", &[("t:imp", [1, 1])], &[])
            },
        ],
        resources: vec![ResourceDef {
            key: key("t:gold"),
            name: "Gold".into(),
        }],
        profiles: vec![
            ProfileDef {
                key: key("t:faithful"),
                quirks: vec![],
            },
            ProfileDef {
                key: key("t:tile"),
                quirks: vec![("quirk.adventure.obstacles_from_tile".to_string(), true)],
            },
            // The original's single-precision rates, Q-0005 (E08 T19a2b: Necromancy's count).
            ProfileDef {
                key: key("t:single"),
                quirks: vec![("quirk.battle.single_precision_rates".to_string(), true)],
            },
            // A monster's split from its tile, ADV-QUIRK-6 (E08 T20b2).
            ProfileDef {
                key: key("t:split"),
                quirks: vec![("quirk.adventure.split_from_tile".to_string(), true)],
            },
            // A battle with no human side decided at its start, AI-QUIRK-7 (E31's quick battle).
            ProfileDef {
                key: key("t:quick"),
                quirks: vec![("quirk.adventure.computer_quick_battle".to_string(), true)],
            },
            // A level's draws from the hero's seed, ADV-QUIRK-9 (E08 T29).
            ProfileDef {
                key: key("t:seeded"),
                quirks: vec![("quirk.adventure.level_up_from_seed".to_string(), true)],
            },
        ],
        // The hero model's content (E08 T18b): a book and a machine slot, the spell book, the
        // cart's artifact, a charm and a scroll without slot, a spell, Wits (+25/50/100 % spell points) and the hero parameters;
        // since T19a2a two ring positions with a ring, and Lore (+5/10/15 % experience).
        artifact_slots: [
            ("t:book_slot", 1, false),
            ("t:machine", 1, false),
            ("t:ring_slot", 2, true),
        ]
        .iter()
        .map(|&(k, count, backpack)| ArtifactSlotDef {
            key: key(k),
            name: "Slot".into(),
            count,
            backpack,
        })
        .collect(),
        artifacts: vec![
            ArtifactDef {
                effects: vec![HeroEffect::SpellBook],
                ..artifact("t:book", "t:book_slot")
            },
            ArtifactDef {
                war_machine: Some(key("t:cart")),
                ..artifact("t:cart_art", "t:machine")
            },
            // Carried in the backpack only; a scroll holds a spell of its own.
            ArtifactDef {
                slot: None,
                ..artifact("t:charm", "t:machine")
            },
            ArtifactDef {
                slot: None,
                effects: vec![HeroEffect::Scroll],
                ..artifact("t:scroll", "t:machine")
            },
            artifact("t:ring", "t:ring_slot"),
        ],
        spell_schools: vec![SpellSchoolDef {
            key: key("t:air"),
            name: "Air".into(),
            protection_rank: 0,
        }],
        spells: vec![
            SpellDef {
                key: key("t:gust"),
                name: "Gust".into(),
                category: SpellCategory::Combat,
                level: 1,
                schools: vec![key("t:air")],
                cost: [5, 4, 4, 4],
                power: 10,
                effect: [10, 10, 20, 30],
                granted_by_name_only: false,
            },
            // A level 3 spell (E08 T19a2b: Eagle Eye's learning needs Basic Sense).
            SpellDef {
                key: key("t:gate"),
                name: "Gate".into(),
                category: SpellCategory::Adventure,
                level: 3,
                schools: vec![key("t:air")],
                cost: [5, 4, 4, 4],
                power: 10,
                effect: [10, 10, 20, 30],
                granted_by_name_only: false,
            },
        ],
        skills: vec![
            SecondarySkillDef {
                key: key("t:wits"),
                name: "Wits".into(),
                levels: [2500, 5000, 10_000].map(|bp| vec![HeroEffect::MaxMana { bp }]),
            },
            SecondarySkillDef {
                key: key("t:lore"),
                name: "Lore".into(),
                levels: [500, 1000, 1500].map(|bp| vec![HeroEffect::ExperienceGain { bp }]),
            },
            // E08 T19a2b: Dark (Necromancy: 10/20/70 %, imps raised) and Sense (Wisdom).
            SecondarySkillDef {
                key: key("t:dark"),
                name: "Dark".into(),
                levels: [1000, 2000, 7000].map(|bp| {
                    vec![
                        HeroEffect::Necromancy {
                            bp,
                            unless_skill: None,
                        },
                        HeroEffect::Raises {
                            priority: 0,
                            creature: RaisedCreature::Creature(key("t:imp")),
                        },
                    ]
                }),
            },
            SecondarySkillDef {
                key: key("t:sense"),
                name: "Sense".into(),
                levels: [1, 2, 3].map(|levels| vec![HeroEffect::LearnLevel { levels }]),
            },
        ],
        hero_params: Some(HeroParamsDef {
            primary_min: [0, 0, 1, 1],
            primary_max: 99,
            backpack: 64,
            learn_level: 2,
            experience: vec![
                0, 1000, 2000, 3200, 4600, 6200, 8000, 10000, 12200, 14700, 17500, 20600,
            ],
            max_level: 74,
            wisdom: key("t:sense"),
            schools: vec![],
            mana_ceiling: 999,
            base_mana_regain: 1,
            regain_specialist_bonus: 1,
        }),
        ..ContentPack::new(manifest())
    }
}

fn artifact(k: &str, slot: &str) -> ArtifactDef {
    ArtifactDef {
        key: key(k),
        name: "Artifact".into(),
        class: ArtifactClass::Treasure,
        cost: vec![],
        slot: Some(key(slot)),
        war_machine: None,
        needs_skill: None,
        effects: vec![],
        parts: vec![],
        grail: false,
    }
}

/// An object type of increment 7 (E08 T62a), visited from beside.
fn reward(k: &str, kind: ObjectKindDef) -> ObjectTypeDef {
    ObjectTypeDef {
        key: key(k),
        name: "Reward".into(),
        visit: Visit::Neighbour,
        from_above: true,
        kind_mark: false,
        kind,
    }
}

/// [`reward`] entered rather than visited from the tile beside it (E08 T63a).
fn entered(k: &str, kind: ObjectKindDef) -> ObjectTypeDef {
    ObjectTypeDef {
        visit: Visit::Enter,
        ..reward(k, kind)
    }
}

/// An information object of kind `kind` (E12 T25): entered, not visited from above.
fn information(k: &str, kind: ObjectKindDef) -> ObjectTypeDef {
    ObjectTypeDef {
        from_above: false,
        ..entered(k, kind)
    }
}

/// A once-per-hero gift (E08 T62a).
fn gift(gives: Gives, prices: Vec<Vec<(ContentKey, u32)>>, leave: bool) -> ObjectKindDef {
    ObjectKindDef::Gift(GiftDef {
        gives,
        prices,
        admits: None,
        leave,
    })
}

/// A gift's choice of two primary skills (E08 T62a).
const fn choice(first: PrimarySkill, second: PrimarySkill, amount: u8) -> Gives {
    Gives::Choice {
        skills: [first, second],
        amount,
    }
}

/// The adventure part for `core`: maps up to 4 × 4 on one level, three players, armies of two
/// slots, a land table of 1300, 1360, 1430, 1500 for speeds 0 to 3, the original's starting
/// stack chances, a gold pile `t:pile` (5 to 10 hundreds), a Cartographer `t:chart`, a tent
/// `t:tent` and a guard `t:guard` of key 0.
pub(crate) fn part(core: &Ruleset) -> AdventureRuleset {
    part_with(core, vec![88, 25], 2)
}

/// [`part`] with other starting stack chances and army slots.
fn part_with(core: &Ruleset, chances: Vec<u8>, slots: u8) -> AdventureRuleset {
    AdventureRuleset::compile(core, &[adventure_pack(chances, slots)]).unwrap()
}

/// [`part_with`]'s pack (E08 T85b: the calendar's tests edit its parameters).
pub(crate) fn adventure_pack(chances: Vec<u8>, slots: u8) -> AdventurePack {
    let cost = NonZeroU16::new(100).unwrap();
    AdventurePack {
        terrains: vec![
            TerrainMovementDef {
                terrain: key("t:grass"),
                passage: Passage::Land(cost),
                pathfinding: None,
            },
            TerrainMovementDef {
                terrain: key("t:rock"),
                passage: Passage::Impassable,
                pathfinding: None,
            },
            // E08 T84b2: the sea a Shipyard's boat tile needs (`shipyards.rs`).
            TerrainMovementDef {
                terrain: key("t:water"),
                passage: Passage::Water(cost),
                pathfinding: None,
            },
        ],
        // A gold pile, and a Cartographer of grass for 2 500 gold (E08 T14b).
        object_types: vec![
            ObjectTypeDef {
                key: key("t:pile"),
                name: "Pile".into(),
                visit: Visit::Neighbour,
                from_above: true,
                kind_mark: false,
                kind: ObjectKindDef::Pickup(PickupDef::Resource {
                    resource: key("t:gold"),
                    amount: [5, 10],
                    multiplier: NonZeroU32::new(100).unwrap(),
                }),
            },
            ObjectTypeDef {
                key: key("t:chart"),
                name: "Chart".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::RevealTerrain {
                    terrains: vec![key("t:grass")],
                    price: vec![(key("t:gold"), 2500)],
                },
            },
            // A Keymaster's tent and a border guard of key 0 (E08 T15a).
            ObjectTypeDef {
                key: key("t:tent"),
                name: "Tent".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::KeyTent { key: 0 },
            },
            ObjectTypeDef {
                key: key("t:guard"),
                name: "Guard".into(),
                visit: Visit::Neighbour,
                from_above: true,
                kind_mark: false,
                kind: ObjectKindDef::KeyGuard { key: 0 },
            },
            // A special ground fought on the battlefield `t:holy` (E08 T20a2a).
            ObjectTypeDef {
                key: key("t:holy_ground"),
                name: "Holy ground".into(),
                visit: Visit::Enter,
                from_above: true,
                kind_mark: false,
                kind: ObjectKindDef::Ground {
                    battlefield: key("t:holy"),
                    no_native: false,
                },
            },
            // A wandering monster of the map's creature (E08 T20b1).
            ObjectTypeDef {
                key: key("t:monster"),
                name: "Monster".into(),
                visit: Visit::Neighbour,
                from_above: true,
                kind_mark: false,
                kind: ObjectKindDef::Monster { levels: None },
            },
            // E08 T62a: increment 7's pickups, teachers and finds (`rewards.rs`).
            reward(
                "t:chest",
                ObjectKindDef::Chest(ChestDef {
                    resource: key("t:gold"),
                    gold: vec![(100, 1500)],
                    artifact: vec![],
                    full_backpack: 1000,
                    experience_offset: 500,
                }),
            ),
            reward("t:artifact", ObjectKindDef::Artifact { classes: None }),
            reward("t:stone", gift(Gives::Experience(1000), vec![], false)),
            reward(
                "t:tree",
                gift(Gives::Level, vec![vec![(key("t:gold"), 1000)]], false),
            ),
            reward(
                "t:dear_tree",
                gift(Gives::Level, vec![vec![(key("t:gold"), 5000)]], false),
            ),
            reward(
                "t:arena",
                gift(
                    choice(PrimarySkill::Attack, PrimarySkill::Defense, 2),
                    vec![],
                    false,
                ),
            ),
            reward(
                "t:school",
                gift(
                    choice(PrimarySkill::Power, PrimarySkill::Knowledge, 1),
                    vec![vec![(key("t:gold"), 1000)]],
                    true,
                ),
            ),
            reward(
                "t:university",
                ObjectKindDef::University {
                    offers: 2,
                    price: vec![(key("t:gold"), 2000)],
                },
            ),
            reward(
                "t:tomb",
                ObjectKindDef::Find(FindDef {
                    draws: vec![(100, FindContentDef::Nothing)],
                    full_backpack: None,
                    question: true,
                    bonus: Some(OnceBonus {
                        morale: -3,
                        luck: 0,
                        mark: 0,
                    }),
                    leaves: false,
                    // E10 T3b2: the base pack's (ADV-VIS-006).
                    team: true,
                }),
            ),
            // E08 T62b1: Pandora's Box and a Pyramid of 4 imps and a stack of 2 gogs
            // (`records.rs`).
            reward("t:box", ObjectKindDef::PandoraBox),
            reward(
                "t:pyramid",
                ObjectKindDef::Pyramid(PyramidDef {
                    split: (key("t:imp"), 4),
                    fixed: (key("t:gog"), vec![2]),
                    level: 1,
                    looted: OnceBonus {
                        morale: 0,
                        luck: -2,
                        mark: 1,
                    },
                }),
            ),
            // E08 T62b2 (`events.rs`).
            reward("t:event", ObjectKindDef::Event),
            // E08 T63a: gifts and a University entered, as the base pack's are, for a guard's
            // visit after them (`rewards.rs`).
            entered(
                "t:in_arena",
                gift(
                    choice(PrimarySkill::Attack, PrimarySkill::Defense, 2),
                    vec![],
                    false,
                ),
            ),
            entered(
                "t:in_school",
                gift(
                    choice(PrimarySkill::Power, PrimarySkill::Knowledge, 1),
                    vec![vec![(key("t:gold"), 1000)]],
                    true,
                ),
            ),
            entered(
                "t:in_university",
                ObjectKindDef::University {
                    offers: 2,
                    price: vec![(key("t:gold"), 2000)],
                },
            ),
            entered("t:in_stone", gift(Gives::Experience(1000), vec![], false)),
            // E08 T84a: a gold mine, and an abandoned mine of 3 to 5 gogs fought on rock.
            entered(
                "t:mine",
                ObjectKindDef::Mine {
                    resource: key("t:gold"),
                    daily: 1000,
                    battle_terrain: None,
                },
            ),
            entered(
                "t:abandoned",
                ObjectKindDef::AbandonedMine {
                    guards: key("t:gog"),
                    count: [3, 5],
                    battle_terrain: Some(key("t:rock")),
                },
            ),
            // E08 T84b1: a Water Wheel.
            entered(
                "t:wheel",
                ObjectKindDef::WaterWheel {
                    resource: key("t:gold"),
                    first: 500,
                    later: 1000,
                },
            ),
            // E08 T84b2: a Shipyard building boats of type 1 for 1 500 gold, the original's twelve
            // offsets.
            entered(
                "t:shipyard",
                ObjectKindDef::Shipyard {
                    price: vec![(key("t:gold"), 1500)],
                    boat_type: 1,
                    offsets: vec![
                        (-2, 0),
                        (2, 0),
                        (-2, 1),
                        (2, 1),
                        (-1, 1),
                        (1, 1),
                        (0, 1),
                        (-2, -1),
                        (2, -1),
                        (-1, -1),
                        (1, -1),
                        (0, -1),
                    ],
                },
            ),
            // E09 T8a1: a town; E09 T18a: its spot by the original's two offsets.
            entered(
                "t:town",
                ObjectKindDef::Town {
                    boat_offsets: vec![(-1, 2), (1, 2)],
                },
            ),
            // E08 T105a1: a one-way entrance and exit of channel 0 (`jumps.rs`).
            entered(
                "t:entrance",
                ObjectKindDef::Monolith {
                    channel: 0,
                    way: MonolithWay::Entrance,
                },
            ),
            entered(
                "t:exit",
                ObjectKindDef::Monolith {
                    channel: 0,
                    way: MonolithWay::Exit,
                },
            ),
            // E08 T141a: a Prison and the Market of Time (`prisons.rs`).
            ObjectTypeDef {
                from_above: false,
                ..reward("t:prison", ObjectKindDef::Prison)
            },
            ObjectTypeDef {
                from_above: false,
                ..entered("t:market_of_time", ObjectKindDef::Empty)
            },
            // E08 T114a1: a garrison and an anti-magic one (`garrisons.rs`).
            entered("t:garrison", ObjectKindDef::Garrison { anti_magic: false }),
            entered(
                "t:anti_garrison",
                ObjectKindDef::Garrison { anti_magic: true },
            ),
            // E08 T115b: an Idol of Fortune (odd days luck, even days morale, day 7 both) and the
            // Sirens (`visitables.rs`).
            entered(
                "t:idol",
                ObjectKindDef::Bonus {
                    mark: 4,
                    days: [(0, 1), (1, 0), (0, 1), (1, 0), (0, 1), (1, 0), (1, 1)],
                    points: 0,
                    drain: false,
                },
            ),
            reward(
                "t:sirens",
                ObjectKindDef::Sirens {
                    mark: 13,
                    keep: (7, 10),
                },
            ),
            // E12 T15a: a Seer's Hut, entered and not from above (`quests.rs`).
            ObjectTypeDef {
                from_above: false,
                ..entered("t:seer", ObjectKindDef::SeerHut)
            },
            // E12 T15b: a Quest Guard, visited from a neighbour and from above (`quests.rs`).
            reward("t:quest_guard", ObjectKindDef::QuestGuard),
            // E12 T25: an Eye of the Magi, a Hut of the Magi and a Cover of Darkness, each entered
            // and not from above, both radii 2 (`information.rs`).
            information("t:magi_eye", ObjectKindDef::EyeOfTheMagi),
            information("t:magi_hut", ObjectKindDef::HutOfTheMagi { radius: 2 }),
            information("t:darkness", ObjectKindDef::CoverOfDarkness { radius: 2 }),
        ],
        params: Some(AdventureParamsDef {
            native_cost: cost,
            land_points: vec![1300, 1360, 1430, 1500],
            scouting_radius: 5,
            max_map_size: NonZeroU16::new(4).unwrap(),
            max_levels: NonZeroU8::new(1).unwrap(),
            max_players: NonZeroU8::new(3).unwrap(),
            army_slots: NonZeroU8::new(slots).unwrap(),
            max_stack_count: NonZeroU32::new(1_000_000).unwrap(),
            starting_stack_chances: chances,
            // E08 T19a: a battle on a coast tile is fought on rock and the shore.
            battle: Some(BattleTerrainsDef {
                underground: key("t:grass"),
                coast: key("t:rock"),
                coast_battlefield: key("t:shore"),
                sea: key("t:rock"),
                deck: key("t:deck"),
                boats: key("t:boats"),
            }),
            // The original's five dispositions and a sixth of aggression 3; the price to join in
            // gold (E08 T20b1).
            monsters: Some(MonsterParamsDef {
                aggression: vec![[-4, -4], [1, 7], [1, 10], [4, 10], [10, 10], [3, 3]],
                count_words: vec![5, 10],
                price_resource: key("t:gold"),
                growth_bp: 1000,
                growth_unit: NonZeroU16::new(16).unwrap(),
                growth_cap: NonZeroU32::new(4000).unwrap(),
            }),
            fly_cost: [cost; 4],
            water_walk_cost: [cost; 4],
            sea_points: [1500, 2250, 3000, 3750],
            sea_ground: [2, 3],
            flag_radius: 3,
            calendar: CalendarParams {
                week_days: NonZeroU8::new(7).unwrap(),
                month_weeks: NonZeroU8::new(4).unwrap(),
            },
            months: None,
            dwellings: None,
            market: None,
            spells: None,
            start: None,
            obelisks: None,
            rumours: None,
        }),
        // Difficulty 0 starts with 3 000 gold for a human, 1 with 2 000 (E08 T13a).
        starting_resources: [3000, 2000]
            .map(|gold| StartingResourcesDef {
                human: vec![(key("t:gold"), gold)],
                computer: vec![(key("t:gold"), 1)],
                computer_gold: [1, 1],
                computer_quarter: Vec::new(),
                computer_sevenths: 0,
                computer_movement: Vec::new(),
            })
            .to_vec(),
        ..AdventurePack::new(manifest())
    }
}

/// The battle part for `core` (E08 T19a): the imp (2/3, 1-2, 4 hit points), the gog (4/4, 2-3,
/// 13) and the elf, and the cart as an ammunition supply; the gust's battle row (castable by no
/// one); `slots` army slots, the original's field and war machine places, a spread loose formation
/// and a tight one from the second row down, no
/// morale or luck, surrenders at half the cost in gold; the shore; a boulder of two hexes on grass
/// and rock.
fn battle_part(core: &Arc<Ruleset>, slots: u8) -> BattleRuleset {
    battle_part_with(core, slots, |_| {})
}

/// [`battle_part`] with its pack edited.
pub(crate) fn battle_part_with(
    core: &Arc<Ruleset>,
    slots: u8,
    edit: impl FnOnce(&mut BattlePack),
) -> BattleRuleset {
    let row = |k: &str, attack, defense, damage: [u16; 2], hit_points| BattleCreatureDef {
        key: key(k),
        attack,
        defense,
        damage_min: damage[0],
        damage_max: damage[1],
        hit_points,
        shots: 0,
        casts: 0,
        abilities: vec![],
    };
    let mut creatures = vec![
        row("t:imp", 2, 3, [1, 2], 4),
        row("t:gog", 4, 4, [2, 3], 13),
        BattleCreatureDef {
            abilities: vec![AbilityDef::AmmoSupply],
            ..row("t:cart", 0, 5, [0, 0], 100)
        },
    ];
    if core.creature_count() > 3 {
        creatures.push(row("t:elf", 9, 5, [3, 5], 15));
    }
    let pack = BattlePack {
        // The coast's and, since E08 T20a2a, the holy ground's; since E08 T72 the deck and the
        // boats.
        battlefields: ["t:shore", "t:holy", "t:deck", "t:boats"]
            .map(|k| BattlefieldDef {
                key: key(k),
                own_obstacles: false,
                blocked: vec![],
                morale: vec![],
                luck: vec![],
                no_morale: false,
                no_luck: false,
                no_native: false,
                max_spell_level: None,
                no_creature_casts: false,
                expert_schools: vec![],
                expert_other_casts: false,
            })
            .to_vec(),
        obstacles: vec![ObstacleDef {
            key: key("t:boulder"),
            terrains: vec![key("t:grass"), key("t:rock")],
            battlefields: vec![],
            width: 2,
            height: 1,
            blocked: vec![(0, 0), (1, 0)],
            absolute: false,
        }],
        creatures,
        spells: vec![BattleSpellDef {
            key: key("t:gust"),
            polarity: SpellPolarity::Neutral,
            magic: SpellMagic::default(),
            counters: vec![],
            dispels: vec![],
            spares: vec![],
            tests_as: None,
            summons: None,
            ai: SpellAi::default(),
        }],
        battle: Some(BattleParamsDef {
            field_width: 17,
            field_height: 11,
            side_columns: 1,
            army_slots: slots,
            damage_roll_samples: 10,
            attack_bonus_per_point_percent: 5,
            attack_bonus_cap_percent: 300,
            defense_reduction_per_point_permille: 25,
            defense_reduction_cap_permille: 700,
            defend_bonus_percent: 20,
            defend_bonus_min: 1,
            ranged_full_damage_distance: 10,
            ranged_penalty_percent: 50,
            melee_penalty_percent: 50,
            morale_dice: 24,
            good_morale_chances: vec![0, 0, 0],
            bad_morale_chances: vec![0, 0, 0],
            luck_dice: 24,
            good_luck_chances: vec![0, 0, 0],
            war_machine_positions: vec![[1, 3], [1, 1], [1, 9]],
            bank_positions: [
                [[6, 3], [10, 3], [5, 5], [8, 5], [11, 5], [6, 7], [10, 7]],
                [[15, 0], [15, 10], [2, 10], [2, 0], [15, 5], [2, 5], [8, 0]],
            ]
            .map(|side| side[..usize::from(slots)].to_vec()),
            loose_formation: (1..=slots)
                .map(|n| (0..n).map(|i| i * 11 / n).collect())
                .collect(),
            // Other rows than the loose one's for every count (E12 T41).
            tight_formation: (1..=slots).map(|n| (1..=n).collect()).collect(),
            tactics_zone_columns: vec![3, 5, 7],
            surrender: Some(SurrenderDef {
                resource: key("t:gold"),
                cost_percent: 50,
            }),
            hero_casts_per_round: 1,
            side_stack_limit: 20,
            siege: None,
        }),
        ..BattlePack::new(manifest())
    };
    let mut pack = pack;
    edit(&mut pack);
    BattleRuleset::compile(Arc::clone(core), &[pack]).unwrap()
}

pub(crate) fn rules() -> GameRuleset {
    rules_with(vec![88, 25], 2)
}

/// [`rules`] with other starting stack chances and army slots.
fn rules_with(chances: Vec<u8>, slots: u8) -> GameRuleset {
    let core = Arc::new(core(false));
    let part = part_with(&core, chances, slots);
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// The town part without towns on `core` (E09 T5a2): what these tests' games bundle.
fn no_towns(core: &Ruleset) -> Arc<TownRuleset> {
    Arc::new(TownRuleset::empty(core))
}

const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const ORRIN: HeroTypeId = HeroTypeId::from_raw(0);

/// A 4 × 4 grass map with rock at (3, 3); two players (red and blue), a hero each: red's
/// Orrin with a custom army, blue's with its starting army.
/// Puts a Prison of the test part's `t:prison` holding `prisoner` on `(x, y)`, its one tile
/// blocked and visited from its neighbours (E08 T141a; the original's class 62), and `prisoner`
/// last among the setup's prisoners, so the Prisons in object order hold them in order.
pub(crate) fn imprison(
    rules: &GameRuleset,
    setup: &mut GameSetup,
    (x, y): (u16, u16),
    prisoner: GamePrisonerSetup,
) {
    setup.map.objects.push(h3_adventure::ObjectSetup {
        anchor: Pos::new(x, y, 0),
        blocked: h3_adventure::TileMask::from_bits(1),
        visitable: h3_adventure::TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:prison"),
        amount: None,
        drawn: h3_adventure::TileMask::default(),
        monster: None,
        guards: None,
        scenery: h3_adventure::Scenery::default(),
        class: 0,
        holds: h3_adventure::Holds::Nothing,
        owner: None,
    });
    setup.prisoners.push(prisoner);
}

/// A prisoner of `hero_type` with one Imp (E08 T141a): the test types' starting armies need not
/// fit.
pub(crate) fn held(hero_type: HeroTypeId) -> GamePrisonerSetup {
    GamePrisonerSetup {
        army: HeroArmy::Custom(vec![ArmyStack {
            slot: 0,
            creature: IMP,
            count: 1,
        }]),
        ..GamePrisonerSetup::of_type(hero_type)
    }
}

pub(crate) fn setup() -> GameSetup {
    let mut tiles = vec![
        TileSetup {
            terrain: TerrainId::from_raw(0),
            road: None,
            river: None,
            coast: false,
        };
        16
    ];
    tiles[15].terrain = TerrainId::from_raw(1);
    GameSetup {
        players: vec![
            PlayerSetup {
                colour: 0,
                human: true,
                team: 0,
                start: Default::default(),
                bonus: None,
                handicap: Default::default(),
            },
            PlayerSetup {
                colour: 1,
                human: true,
                team: 1,
                start: Default::default(),
                bonus: None,
                handicap: Default::default(),
            },
        ],
        difficulty: 1,
        map: MapSetup {
            width: 4,
            height: 4,
            levels: 1,
            tiles,
            objects: vec![],
            boats: vec![],
            grail: None,
        },
        heroes: vec![
            GameHeroSetup {
                hero_type: Some(ORRIN),
                owner: PlayerId::new(0),
                pos: Pos::new(0, 0, 0),
                army: HeroArmy::Custom(vec![ArmyStack {
                    slot: 1,
                    creature: IMP,
                    count: 9,
                }]),
                formation: Formation::Loose,
                details: HeroDetailsSetup::default(),
                patrol: None,
            },
            GameHeroSetup {
                hero_type: Some(ORRIN),
                owner: PlayerId::new(1),
                pos: Pos::new(2, 2, 0),
                army: HeroArmy::Starting,
                formation: Formation::Loose,
                details: HeroDetailsSetup::default(),
                patrol: None,
            },
        ],
        level_limit: 0,
        banned_skills: vec![],
        banned_spells: Vec::new(),
        banned_artifacts: Vec::new(),
        events: Vec::new(),
        towns: Vec::new(),
        allowed_heroes: Vec::new(),
        hero_masks: Vec::new(),
        prisoners: Vec::new(),
        custom_types: Vec::new(),
        hero_looks: Vec::new(),
        biographies: Vec::new(),
        roe: false,
        victory: Victory::Standard,
        loss: Loss::Standard,
        rumours: 0,
    }
}

fn error(edit: impl FnOnce(&mut GameSetup)) -> GameSetupError {
    let mut setup = setup();
    edit(&mut setup);
    setup.validate(&rules()).unwrap_err()
}

#[test]
fn a_setup_with_custom_and_starting_armies_validates() {
    assert_eq!(setup().validate(&rules()), Ok(()));
    // Players may skip colours.
    let mut setup = setup();
    setup.players[1].colour = 2;
    assert_eq!(setup.validate(&rules()), Ok(()));
}

// covers: GAM-CAL-004
#[test]
fn the_timed_events_are_checked() {
    // E08 T83a: two players, one resource (gold).
    let gold = h3_content::ResourceId::from_raw(0);
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let event = TimedEventSetup {
        players: vec![red, blue],
        human: true,
        computer: false,
        first_day: 1,
        interval: 7,
        resources: vec![(gold, -500)],
        message: 0,
    };
    let fine = |edit: fn(&mut TimedEventSetup)| {
        let mut setup = setup();
        let mut e = event.clone();
        edit(&mut e);
        setup.events = vec![event.clone(), e];
        setup.validate(&rules())
    };
    assert_eq!(fine(|_| {}), Ok(()));
    // For nobody, and without resources: kept, never firing or giving nothing.
    assert_eq!(fine(|e| e.players.clear()), Ok(()));
    assert_eq!(fine(|e| e.resources.clear()), Ok(()));
    let edits: [fn(&mut TimedEventSetup); 7] = [
        |e| e.players.reverse(),
        |e| e.players[1] = e.players[0],
        |e| e.players = vec![PlayerId::new(2)],
        |e| e.resources = vec![e.resources[0], e.resources[0]],
        |e| e.resources[0].1 = 0,
        |e| e.resources[0].0 = h3_content::ResourceId::from_raw(1),
        |e| e.first_day = 0,
    ];
    for edit in edits {
        assert_eq!(fine(edit), Err(GameSetupError::Event(1)));
    }
    let many = usize::from(u16::MAX) + 2;
    assert_eq!(
        error(|s| s.events = vec![event.clone(); many]),
        GameSetupError::Events(many)
    );
    // After the banned sets, before the heroes.
    let artifact = ArtifactTypeId::from_raw(u16::MAX);
    assert_eq!(
        error(|s| {
            s.banned_artifacts = vec![artifact];
            s.events = vec![TimedEventSetup {
                first_day: 0,
                ..event.clone()
            }];
        }),
        GameSetupError::BannedArtifact(artifact)
    );
    assert_eq!(
        error(|s| {
            s.events = vec![TimedEventSetup {
                first_day: 0,
                ..event.clone()
            }];
            s.heroes[0].hero_type = Some(HeroTypeId::from_raw(u16::MAX));
        }),
        GameSetupError::Event(0)
    );
}

// covers: GAM-SET-003
#[test]
fn the_game_checks_its_part_before_the_adventure() {
    // The difficulty first: the ruleset has rows 0 and 1.
    assert_eq!(
        error(|s| {
            s.difficulty = 2;
            s.players.clear();
        }),
        GameSetupError::Difficulty(2)
    );
    let player = PlayerSetup {
        colour: 0,
        human: true,
        team: 0,
        start: Default::default(),
        bonus: None,
        handicap: Default::default(),
    };
    assert_eq!(
        error(|s| s.players = vec![player; 256]),
        GameSetupError::Players(256)
    );
    assert_eq!(
        error(|s| s.players[1].colour = 0),
        GameSetupError::Colour(1)
    );
    assert_eq!(error(|s| s.players.reverse()), GameSetupError::Colour(1));
    assert_eq!(
        error(|s| s.players[1].colour = 3),
        GameSetupError::Colour(1)
    );
    // The banned skills after the players (E08 T29): the test pack has four.
    let unknown = SkillId::from_raw(4);
    assert_eq!(
        error(|s| {
            s.banned_skills = vec![SkillId::from_raw(0), unknown];
            s.heroes[1].hero_type = Some(HeroTypeId::from_raw(5));
        }),
        GameSetupError::BannedSkill(unknown)
    );
    // E08 T61b: the banned spells, then the banned artifacts, after the skills.
    let spell = SpellId::from_raw(u16::MAX);
    let artifact = ArtifactTypeId::from_raw(u16::MAX);
    assert_eq!(
        error(|s| {
            s.banned_skills = vec![unknown];
            s.banned_spells = vec![spell];
        }),
        GameSetupError::BannedSkill(unknown)
    );
    assert_eq!(
        error(|s| {
            s.banned_spells = vec![SpellId::from_raw(0), spell];
            s.banned_artifacts = vec![artifact];
        }),
        GameSetupError::BannedSpell(spell)
    );
    assert_eq!(
        error(|s| s.banned_artifacts = vec![ArtifactTypeId::from_raw(0), artifact]),
        GameSetupError::BannedArtifact(artifact)
    );
    let many = (usize::from(u16::MAX) + 2, usize::from(u16::MAX) + 1);
    let hero = setup().heroes[0].clone();
    assert_eq!(
        error(|s| s.heroes = vec![hero.clone(); many.0]),
        GameSetupError::Heroes(many.0)
    );
    // As many heroes as ids pass the game's count and reach the adventure's checks.
    assert!(matches!(
        error(|s| s.heroes = vec![hero; many.1]),
        GameSetupError::Adventure(SetupError::HeroTile { .. })
    ));
    assert_eq!(
        error(|s| s.heroes[1].hero_type = Some(HeroTypeId::from_raw(5))),
        GameSetupError::UnknownHeroType(HeroId::new(1))
    );
    assert_eq!(
        error(|s| {
            s.heroes[0].hero_type = Some(HeroTypeId::from_raw(5));
            s.heroes[0].army = HeroArmy::Starting;
        }),
        GameSetupError::UnknownHeroType(HeroId::new(0))
    );
    assert_eq!(
        error(|s| s.heroes[1].hero_type = Some(HeroTypeId::from_raw(1))),
        GameSetupError::StartingArmy(HeroId::new(1))
    );
}

// covers: GAM-TEM-001
#[test]
fn the_players_teams_come_from_the_setup() {
    let rules = rules();
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let mut allied = setup();
    allied.players[1].team = 0;
    let allies = GameState::new(&rules, &allied, 5).unwrap();
    assert_eq!(allies.team(blue), Some(0));
    assert_eq!(allies.team(PlayerId::new(3)), None);
    assert!(allies.adventure().allied(red, blue));
    let apart = GameState::new(&rules, &setup(), 5).unwrap();
    assert_eq!(apart.team(blue), Some(1));
    assert!(!apart.adventure().allied(red, blue));
    // The teams are state (game state hash v41).
    assert_ne!(allies.state_hash(), apart.state_hash());
    // Teams that are not dense are the adventure's refusal (E10 T3a: no check of the game's own).
    assert_eq!(
        error(|s| s.players[1].team = 2),
        GameSetupError::Adventure(SetupError::Team(2))
    );
}
#[test]
fn the_adventure_checks_the_rest() {
    assert_eq!(
        error(|s| s.players.push(PlayerSetup {
            colour: 3,
            human: true,
            team: 2,
            start: Default::default(),
            bonus: None,
            handicap: Default::default(),
        })),
        GameSetupError::Colour(2)
    );
    let mut three = setup();
    three.players = (0..3)
        .map(|colour| PlayerSetup {
            colour,
            human: true,
            team: colour,
            start: Default::default(),
            bonus: None,
            handicap: Default::default(),
        })
        .collect();
    assert_eq!(three.validate(&rules()), Ok(()));
    assert_eq!(
        error(|s| s.players.clear()),
        GameSetupError::Adventure(SetupError::Players(0))
    );
    assert_eq!(
        error(|s| s.heroes[1].pos = Pos::new(3, 3, 0)),
        GameSetupError::Adventure(SetupError::HeroTile {
            hero: HeroId::new(1),
            error: StandError::Terrain,
        })
    );
    // A starting army is checked whole by the game: three stacks do not fit two slots, whatever
    // the draw; a custom army goes to the adventure's checks.
    assert_eq!(
        error(|s| s.heroes[1].hero_type = Some(HeroTypeId::from_raw(2))),
        GameSetupError::StartingArmy(HeroId::new(1))
    );
    assert_eq!(
        error(|s| s.heroes[0].army = HeroArmy::Custom(vec![ArmyStack {
            slot: 2,
            creature: IMP,
            count: 1
        }])),
        GameSetupError::Adventure(SetupError::Army {
            hero: HeroId::new(0),
            error: ArmyError::SlotOutOfRange(2),
        })
    );
    assert_eq!(
        error(|s| s.heroes[0].army = HeroArmy::Custom(vec![])),
        GameSetupError::Adventure(SetupError::Army {
            hero: HeroId::new(0),
            error: ArmyError::Empty,
        })
    );
}

#[test]
fn the_parts_must_belong_to_the_core() {
    let other = Arc::new(core(true));
    let part = Arc::new(part(&other));
    let battle = Arc::new(battle_part(&other, 7));
    let towns = no_towns(&other);
    let ours = Arc::new(core(false));
    let new = |core: &Arc<Ruleset>, battle: BattleRuleset| {
        GameRuleset::new(
            Arc::clone(core),
            Arc::clone(&part),
            Arc::new(battle),
            Arc::clone(&towns),
        )
    };
    assert_eq!(
        GameRuleset::new(
            Arc::clone(&ours),
            Arc::clone(&part),
            Arc::clone(&battle),
            Arc::clone(&towns)
        ),
        Err(RulesetMismatch)
    );
    // The battle part too (E08 T19a).
    assert_eq!(new(&other, battle_part(&ours, 7)), Err(RulesetMismatch));
    // The coast's battlefield must be the battle part's, and every special ground's (E08
    // T20a2a).
    let fieldless = battle_part_with(&other, 7, |pack| pack.battlefields.clear());
    assert_eq!(new(&other, fieldless), Err(RulesetMismatch));
    let unholy = battle_part_with(&other, 7, |pack| pack.battlefields.truncate(1));
    assert_eq!(new(&other, unholy), Err(RulesetMismatch));
    // And the deck's and the boats' (E08 T72).
    for field in ["t:deck", "t:boats"] {
        let without = battle_part_with(&other, 7, |pack| {
            pack.battlefields.retain(|b| b.key.as_str() != field);
        });
        assert_eq!(new(&other, without), Err(RulesetMismatch), "{field}");
    }
    // The town part too (E09 T5a2).
    assert_eq!(
        GameRuleset::new(
            Arc::clone(&other),
            Arc::clone(&part),
            Arc::clone(&battle),
            no_towns(&ours)
        ),
        Err(RulesetMismatch)
    );
    let rules = GameRuleset::new(other, part, battle, towns).unwrap();
    assert_eq!(rules.core().creature_count(), 4);
    assert_eq!(rules.adventure().params().max_players(), 3);
    assert_eq!(rules.battle().battle().army_slots, 7);
    assert!(rules.towns().towns().is_empty());
}

#[test]
fn a_town_needs_its_siege() {
    // E09 T5a2: every faction with a town record has the battle part's siege record. The imp and
    // the gog become `t:town`'s levels 1 and 2, and the town record has the roles every record
    // needs; the battle part has no siege.
    let mut pack = core_pack(false);
    for (creature, level) in pack.creatures.iter_mut().zip([1, 2]) {
        creature.info.faction = Some(key("t:town"));
        creature.info.level = level;
    }
    let core = Arc::new(Ruleset::compile(&[pack], "t:faithful").unwrap());
    let mut roles: Vec<BuildingRoles> = (1..=4)
        .map(|level| BuildingRoles {
            hall: Some(level),
            ..BuildingRoles::default()
        })
        .collect();
    roles.extend((1..=3).map(|level| BuildingRoles {
        fort: Some(level),
        ..BuildingRoles::default()
    }));
    roles.extend((1..=2).map(|level| BuildingRoles {
        dwelling: Some(Dwelling {
            line: level,
            step: 0,
        }),
        ..BuildingRoles::default()
    }));
    roles.push(BuildingRoles {
        grail: true,
        ..BuildingRoles::default()
    });
    roles.push(BuildingRoles {
        silo: true,
        ..BuildingRoles::default()
    });
    let buildings = roles
        .into_iter()
        .zip(0_u8..)
        .map(|(roles, i)| BuildingDef {
            key: std::format!("b{i}"),
            name: "Building".into(),
            slot: None,
            original_id: None,
            supersedes: vec![],
            forbidden_with: None,
            auto_with: vec![],
            requires: vec![],
            cost: vec![],
            roles,
            war_machine: None,
        })
        .collect();
    let row = GarrisonRow {
        chance: 100,
        count: [1, 1],
    };
    let towns = TownPack {
        params: Some(TownParamsDef {
            gold: key("t:gold"),
            hall_gold: [500, 1000, 2000, 4000],
            grail_gold: 5000,
            reveal_radius: 5,
            level_2_dwelling_chance: 50,
            neutral_garrison: [row; 4],
            capitol_demoted_to: "b2".into(),
            week: h3_towns::WeekParams {
                creature_chance: [1, 4],
                creature_bonus: 5,
            },
            garrison_week: h3_towns::GarrisonWeekParams {
                odds: [40, 80],
                out_of: 101,
                weights: vec![2, 3, 4, 5, 4, 3],
                weeks: 8,
                upgrade: 5,
            },
            most_heroes: 8,
            hire_price: vec![(key("t:gold"), 2500)],
            guild_resources: [vec![key("t:gold")], vec![], vec![]],
            guild_slots: [5, 4, 3, 2, 1],
            spell_book_price: vec![(key("t:gold"), 500)],
            vortex_factor: 2,
            merchants_stock: vec![ArtifactClass::Treasure; 7],
            boat_price: vec![(key("t:gold"), 1000)],
            boat_type: 1,
            university_skills: vec![key("t:wits")],
            university_price: vec![(key("t:gold"), 2000)],
            transformer_into: key("t:imp"),
            transformer_dragons_into: key("t:gog"),
            pond_resources: vec![key("t:gold")],
            pond_amount: [1, 4],
            puzzle: h3_towns::PuzzleParams {
                pieces: 1,
                tile: 32,
                view: [32, 32],
                grail: [0, 0],
            },
            castle_gate_computer_points: 100,
        }),
        towns: vec![TownDef {
            faction: key("t:town"),
            moat: Moat::Absent,
            siege_obstacles: false,
            silo: vec![(key("t:gold"), 1)],
            creatures: vec![
                CreatureLineDef {
                    creatures: vec![key("t:imp")],
                },
                CreatureLineDef {
                    creatures: vec![key("t:gog")],
                },
            ],
            buildings,
            roe: true,
            tavern: vec![(key("t:knight"), 1)],
            guild: vec![],
            puzzle: h3_towns::Puzzle {
                order: vec![0],
                pieces: vec![h3_towns::PuzzlePiece {
                    x: 0,
                    y: 0,
                    width: 32,
                    height: 32,
                }],
                covers: vec![],
                touches: vec![],
            },
            names: vec![],
        }],
        ..TownPack::new(manifest())
    };
    let towns = TownRuleset::compile(&core, &[towns]).unwrap();
    assert_eq!(towns.towns().len(), 1);
    assert_eq!(
        GameRuleset::new(
            Arc::clone(&core),
            Arc::new(part(&core)),
            Arc::new(battle_part(&core, 7)),
            Arc::new(towns)
        ),
        Err(RulesetMismatch)
    );
}

#[test]
fn the_errors_read_well() {
    let hero = HeroId::new(2);
    let cases: Vec<(GameSetupError, &str)> = vec![
        (
            GameSetupError::Difficulty(5),
            "the ruleset has no difficulty 5",
        ),
        (GameSetupError::Players(300), "300 players are too many"),
        (
            GameSetupError::Colour(1),
            "player 1's colour is out of order",
        ),
        (GameSetupError::Heroes(70_000), "70000 heroes are too many"),
        (
            GameSetupError::UnknownHeroType(hero),
            "hero 2 has an unknown hero type",
        ),
        (
            GameSetupError::StartingArmy(hero),
            "hero 2's starting army does not fit an army",
        ),
        (
            GameSetupError::Hero(hero, h3_heroes::DetailsError::LevelZero),
            "hero 2: the level must be at least 1",
        ),
        (
            GameSetupError::BannedSkill(SkillId::from_raw(4)),
            "banned skill 4 is not the ruleset's",
        ),
        (
            GameSetupError::BannedSpell(SpellId::from_raw(9)),
            "banned spell 9 is not the ruleset's",
        ),
        (
            GameSetupError::BannedArtifact(ArtifactTypeId::from_raw(7)),
            "banned artifact 7 is not the ruleset's",
        ),
        (
            GameSetupError::Events(70_000),
            "70000 timed events are too many",
        ),
        (GameSetupError::Event(2), "timed event 2 is invalid"),
        (
            GameSetupError::Adventure(SetupError::Players(0)),
            "adventure: 0 players are outside the bounds",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
    assert_eq!(
        RulesetMismatch.to_string(),
        "the ruleset parts do not fit the core ruleset or each other"
    );
}
